//! Shared MIT-licensed core library for Arknights Damage Collector implementations.
//!
//! Provides the JSONL v5 wire protocol, buffered snapshot recorder, read-only `2.8.01` battle
//! context decoder (`Session`/`FetchPlan` + single-pass local and all-seat placement), and on
//! Windows x64: process/Authenticode verification, two-level single-instance mutexes, UAC
//! elevation worker transport, 60 Hz `camera_link` shared memory, and high-resolution sampling.

pub mod battle;
#[cfg(windows)]
pub mod camera_link;
pub mod clients;
#[cfg(windows)]
pub mod mutex;
pub mod protocol;
pub mod record;
#[cfg(windows)]
pub mod sampling;
pub mod stream;
#[cfg(windows)]
pub mod uac;
#[cfg(windows)]
pub mod windows;
pub mod worker;

pub use protocol::Phase;
pub use record::{Publication, Recorder};
pub use stream::Stream;
pub use worker::Message;

pub fn stage(name: &str, error: std::io::Error) -> std::io::Error {
    std::io::Error::new(error.kind(), format!("{name}: {error}"))
}
