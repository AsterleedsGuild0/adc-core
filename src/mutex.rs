//! Two-level Windows named mutexes preventing collector and inline-hook conflicts.
//!
//! 1. `acquire_collector_instance` (`Local\ArknightsDamageCollector`) enforces a single active
//!    collector per user session so open-source and external collectors never double-poll or
//!    interleave archives into the same capture directory unless explicitly opted in.
//! 2. `acquire_hook_instance` (`Local\ArknightsInstanceCollectorHook-<pid>`) enforces exclusive
//!    inline-detour ownership for a target game PID so two hook collectors can never dismantle
//!    each other's patched entry points.
use std::{
    io,
    os::windows::io::{FromRawHandle, OwnedHandle},
    ptr::null,
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, SetLastError},
    System::Threading::CreateMutexW,
};

pub const COLLECTOR_MUTEX_NAME: &str = "Local\\ArknightsDamageCollector";
pub const HOOK_MUTEX_PREFIX: &str = "Local\\ArknightsInstanceCollectorHook-";

fn create_exclusive_mutex(name: &str, already_exists_msg: &str) -> io::Result<OwnedHandle> {
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: NUL-terminated UTF-16 name; null security attributes use default token DACL.
    unsafe { SetLastError(0) };
    let handle = unsafe { CreateMutexW(null(), 0, wide.as_ptr()) };
    let error = unsafe { GetLastError() };
    if handle.is_null() {
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    // SAFETY: CreateMutexW returned a non-null owned handle, released by OwnedHandle.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    if error == ERROR_ALREADY_EXISTS {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            already_exists_msg,
        ));
    }
    Ok(handle)
}

/// Acquires the session-wide collector mutex. The error message matches the overlay's
/// translation key (`overlay/win32/src/text.rs`).
pub fn acquire_collector_instance() -> io::Result<OwnedHandle> {
    create_exclusive_mutex(COLLECTOR_MUTEX_NAME, "another collector is already running")
}

/// Acquires the per-PID inline-hook mutex for a target `Arknights.exe` process.
pub fn acquire_hook_instance(pid: u32) -> io::Result<OwnedHandle> {
    let name = format!("{HOOK_MUTEX_PREFIX}{pid}");
    create_exclusive_mutex(
        &name,
        "another hook collector is already attached to this game process",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_mutex_is_exclusive_per_pid() {
        let test_pid = std::process::id().wrapping_add(0x7000_0000);
        let first = acquire_hook_instance(test_pid).expect("first lock succeeds");
        let second = acquire_hook_instance(test_pid);
        assert!(
            second
                .as_ref()
                .is_err_and(|err| err.kind() == io::ErrorKind::AlreadyExists)
        );
        drop(first);
        let third = acquire_hook_instance(test_pid);
        assert!(third.is_ok());
    }
}
