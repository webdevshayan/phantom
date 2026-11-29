//! The binding between the pure core and the platform shell. It owns
//! the three domain values, one file-backed session store, and nothing
//! else. All decisions stay in the modules.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::modules::feature_flags::FlagRegistry;
use crate::modules::form_saving::FormVault;
use crate::modules::spaces::SpaceBook;
use crate::modules::state_restoration::SessionStore;

pub mod command;

/// The shell entry, re-exported so the binary reads `shell::run()`.
pub use command::run;

/// Everything the shell can touch, managed as shell state.
pub struct Core {
    pub book: Mutex<SpaceBook>,
    pub vault: Mutex<FormVault>,
    pub flags: Mutex<FlagRegistry>,
    pub store: SessionStore,
}

impl Core {
    /// Restore from disk. Corrupt snapshots quarantine themselves and
    /// fall back to defaults; the launch never fails over stale bytes.
    pub fn from_dir(dir: PathBuf) -> Self {
        let store = SessionStore::new(dir);
        let book = store
            .load_forgiving::<SpaceBook>("spaces.bin")
            .unwrap_or_default();
        let mut vault = store
            .load_forgiving::<FormVault>("form_drafts.bin")
            .unwrap_or_default();
        vault.purge_expired(now_secs());
        let flags = store
            .load_forgiving::<FlagRegistry>("flags.bin")
            .unwrap_or_default();
        Core {
            book: Mutex::new(book),
            vault: Mutex::new(vault),
            flags: Mutex::new(flags),
            store,
        }
    }
}

/// Monotonic seconds since the epoch. The core never reads the wall
/// clock elsewhere; the shell passes `now` where it matters.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
