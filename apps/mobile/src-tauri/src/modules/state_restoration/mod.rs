//! Byte-level snapshots with atomic replacement. A crash can never
//! truncate a snapshot: writes go to a temp file, then rename. Corrupt
//! or foreign payloads restore as empty instead of failing the launch.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use thiserror::Error;

#[cfg(test)]
mod tests;

pub const SNAPSHOT_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("storage failure: {0}")]
    Io(#[from] io::Error),
    #[error("snapshot is malformed")]
    Malformed,
    #[error("snapshot version {found} is not supported; this build wants {want}")]
    Version { found: u32, want: u32 },
}

/// Write `value` under `path` with versioning and atomic replacement.
pub fn write_snapshot<T: Serialize>(path: &Path, value: &T) -> Result<(), SnapshotError> {
    let payload = bincode::serialize(value).map_err(|_| SnapshotError::Malformed)?;
    let mut bytes = Vec::with_capacity(payload.len() + 4);
    bytes.extend_from_slice(&SNAPSHOT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&payload);
    write_atomic(path, &bytes)
}

/// Read a snapshot. `Ok(None)` means "no snapshot yet"; malformed or
/// unknown-version payloads surface as typed errors the caller can
/// forgive.
pub fn read_snapshot<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, SnapshotError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(SnapshotError::Io(e)),
    };
    decode_snapshot(&bytes)
}

fn decode_snapshot<T: DeserializeOwned>(bytes: &[u8]) -> Result<Option<T>, SnapshotError> {
    if bytes.len() < 4 {
        return Err(SnapshotError::Malformed);
    }
    let (version_bytes, payload) = bytes.split_at(4);
    let version_bytes: [u8; 4] = version_bytes
        .try_into()
        .map_err(|_| SnapshotError::Malformed)?;
    let version = u32::from_le_bytes(version_bytes);
    if version != SNAPSHOT_VERSION {
        return Err(SnapshotError::Version {
            found: version,
            want: SNAPSHOT_VERSION,
        });
    }
    bincode::deserialize(payload)
        .map(Some)
        .map_err(|_| SnapshotError::Malformed)
}

/// Temp-file-then-rename write so a crash never truncates the target.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SnapshotError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Create `dir` when missing and lock it to the owner: 0700 on unix,
/// whatever the process umask says. Snapshots hold user-typed content;
/// group and world must never hold a read bit.
pub fn ensure_private_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// All snapshots of one install live in one directory with fixed names.
#[derive(Clone, Debug)]
pub struct SessionStore {
    dir: PathBuf,
}

impl SessionStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn save<T: Serialize>(&self, name: &str, value: &T) -> Result<(), SnapshotError> {
        write_snapshot(&self.dir.join(name), value)
    }

    pub fn load<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, SnapshotError> {
        read_snapshot(&self.dir.join(name))
    }

    /// Corrupt or foreign snapshots are a normal day, not a crash: the
    /// file is quarantined beside the original and the caller falls
    /// back to a default.
    pub fn load_forgiving<T: DeserializeOwned + Default>(
        &self,
        name: &str,
    ) -> Result<T, SnapshotError> {
        match self.load::<T>(name) {
            Ok(Some(value)) => Ok(value),
            Ok(None) => Ok(T::default()),
            Err(e) => {
                let source = self.dir.join(name);
                let quarantine = self.dir.join(format!("{}.bad", name));
                let _ = fs::rename(&source, &quarantine);
                Err(e)
            }
        }
    }

    pub fn remove(&self, name: &str) -> Result<(), SnapshotError> {
        match fs::remove_file(self.dir.join(name)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(SnapshotError::Io(e)),
        }
    }
}
