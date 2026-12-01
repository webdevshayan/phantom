//! Boot diagnostics for the windowed shell.
//!
//! The release build runs without a console, so anything printed during
//! startup is lost and a failure looks like a silent exit. This module
//! gives startup two observable outputs: a timestamped boot log, and a
//! native error dialog on fatal failures.

use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Location of the boot log, one append-only file in the user's temp
/// directory. The temp directory is used instead of the profile because it
/// exists and is writable even when profile resolution itself fails.
pub fn log_path() -> PathBuf {
    std::env::temp_dir().join("phantom-boot.log")
}

/// Appends one timestamped line to the boot log. A failed write is dropped:
/// a broken log must never break startup.
pub fn log(line: &str) {
    let stamped = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => format!("[{}] {line}", elapsed.as_secs()),
        Err(_) => format!("[?] {line}"),
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        let _ = writeln!(file, "{stamped}");
    }
}

/// Installs the panic hook so panics reach the boot log even while
/// unwinding through the windowed entry point.
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log(&format!("panic: {info}"));
        previous(info);
    }));
}

/// Renders a panic payload as human-readable text.
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// Blocks with a native error dialog describing a fatal startup failure.
/// The dialog is the last resort: it fires only when the shell cannot come
/// up at all, and always points at the boot log.
#[cfg(windows)]
pub fn fatal_error(message: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let title = wide("Phantom");
    let body = wide(&format!(
        "{message}\n\nDetails were written to the boot log:\n{}",
        log_path().display()
    ));
    unsafe {
        MessageBoxW(
            None,
            PCWSTR::from_raw(body.as_ptr()),
            PCWSTR::from_raw(title.as_ptr()),
            MB_ICONERROR | MB_OK | MB_SETFOREGROUND,
        );
    }
}

#[cfg(not(windows))]
pub fn fatal_error(message: &str) {
    eprintln!("phantom: fatal: {message}");
}
