//! Ordered stream dispatcher translating worker `Message`s into protocol `Event`s and
//! `Publication` records while maintaining deduplication and flush barriers.
use std::{io, ops::ControlFlow};

use crate::{
    protocol::{Event, Phase},
    record::{Publication, RoundHistory},
    stage,
    worker::Message,
};

pub struct Stream {
    pub id: u64,
    pub sequence: u64,
    last: Option<(u64, Phase, bool)>,
    history: RoundHistory,
}

impl Stream {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            sequence: 0,
            last: None,
            history: RoundHistory::default(),
        }
    }

    /// The connecting notice retires the last stream on the pipe. An earlier attach
    /// attempt may already have announced this one with a Loading event.
    pub fn connect_worker(&mut self, last_id: &mut u64) {
        if self.sequence != 0 {
            *last_id += 1;
            *self = Self::new(*last_id);
        }
    }

    /// Consume messages as they arrive: never collapse a pipe batch into its final phase.
    pub fn dispatch(
        &mut self,
        messages: impl IntoIterator<Item = io::Result<Message>>,
        mut emit: impl FnMut(Event) -> io::Result<()>,
        mut append: impl FnMut(Publication<'_>) -> io::Result<()>,
    ) -> io::Result<ControlFlow<()>> {
        for message in messages {
            let message = message?;
            let stopped = matches!(message, Message::Stopped);
            let (phase, frame) = match message {
                Message::Recording(enabled) => {
                    append(Publication::Recording(enabled))
                        .map_err(|error| stage("write_capture", error))?;
                    continue;
                }
                Message::Waiting | Message::Stopped => (Phase::Loading, None),
                Message::InvalidFrame => (Phase::Rechecking, None),
                Message::State(phase) => (phase, None),
                Message::Frame(frame) => {
                    let phase = if frame.ended {
                        Phase::Settling
                    } else if frame.operators.is_empty() {
                        Phase::Starting
                    } else {
                        Phase::Capturing
                    };
                    (phase, Some(frame))
                }
                Message::Failure {
                    stage,
                    os_error,
                    detail,
                } => {
                    let suffix = os_error
                        .map(|code| format!(" [Win32 {code}]"))
                        .unwrap_or_default();
                    return Err(io::Error::other(format!(
                        "worker/{stage}: {detail}{suffix}"
                    )));
                }
            };
            let (round_marker, estimated) = frame
                .as_ref()
                .map_or((0, false), |f| (f.round_marker, f.estimated));
            let key = (round_marker, phase, estimated);
            if frame
                .as_ref()
                .is_none_or(|frame| !frame.ended && frame.operators.is_empty())
            {
                self.history.resume();
            }
            let observation = frame.and_then(|f| self.history.observe(f));
            // Sampling faster than the game can yield an identical live tick. It is
            // not a missing observation and must not reset the consumer's rate window.
            if phase == Phase::Capturing && observation.is_none() && self.last == Some(key) {
                continue;
            }
            self.sequence += 1;
            if self.last != Some(key) {
                emit(Event {
                    stream_id: self.id,
                    sequence: self.sequence,
                    round_marker,
                    phase,
                    estimated,
                })?;
                self.last = Some(key);
                // A new local group can start empty. Flush in FIFO order even if a
                // later message in this batch resumes capture before the next poll.
                if observation.is_none()
                    && (matches!(
                        phase,
                        Phase::Loading | Phase::Preparing | Phase::Restarting | Phase::Settling
                    ) || (phase == Phase::Starting && round_marker != 0))
                {
                    append(Publication::Flush).map_err(|error| stage("write_capture", error))?;
                }
            }
            if let Some(observation) = observation {
                append(Publication::Snapshot(self.id, self.sequence, observation))
                    .map_err(|error| stage("write_capture", error))?;
            }
            if stopped {
                return Ok(ControlFlow::Break(()));
            }
        }
        Ok(ControlFlow::Continue(()))
    }
}
