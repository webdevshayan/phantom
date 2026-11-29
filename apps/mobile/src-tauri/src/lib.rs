//! Phantom mobile core. Modules are pure Rust: no platform glue, no
//! network, no shell types. The shell binding is feature-gated.

pub mod ipc;
pub mod modules;
pub mod theme;

#[cfg(feature = "shell")]
pub mod shell;
