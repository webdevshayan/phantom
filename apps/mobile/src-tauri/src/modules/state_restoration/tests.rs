//! Coverage for atomic snapshots: round trips, truncation, foreign
//! versions, quarantine and idempotent removal.

use std::fs;

use super::*;

struct WorkDir(std::path::PathBuf);

impl WorkDir {
    fn fresh(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "phantom-store-test-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("workdir");
        WorkDir(dir)
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Sample {
    name: String,
    count: u32,
}

#[test]
fn snapshots_round_trip_with_versioning() {
    let dir = WorkDir::fresh("roundtrip");
    let path = dir.0.join("sample.bin");
    let value = Sample {
        name: String::from("alpha"),
        count: 3,
    };
    write_snapshot(&path, &value).expect("write");
    let back: Sample = read_snapshot(&path)
        .expect("read")
        .expect("some");
    assert_eq!(value, back);
}

#[test]
fn a_missing_snapshot_is_empty_not_an_error() {
    let dir = WorkDir::fresh("missing");
    let path = dir.0.join("ghost.bin");
    let back: Option<Sample> = read_snapshot(&path).expect("read");
    assert!(back.is_none());
}

#[test]
fn the_store_directory_is_owner_only() {
    let dir = WorkDir::fresh("private");
    let store = dir.0.join("vault");
    ensure_private_dir(&store).expect("prepare");
    assert!(store.is_dir(), "the store directory is created");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&store).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "group and world hold no bits");
    }
    // Preparing an existing store is a normal day: no error, and the
    // mode stays strict even if something loosened it before.
    ensure_private_dir(&store).expect("prepare again");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&store).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}

#[test]
fn atomic_writes_leave_no_temp_files() {
    let dir = WorkDir::fresh("atomic");
    let path = dir.0.join("sample.bin");
    write_snapshot(&path, &Sample::default()).expect("write 1");
    write_snapshot(
        &path,
        &Sample {
            name: String::from("b"),
            count: 2,
        },
    )
    .expect("write 2");
    let entries: Vec<_> = fs::read_dir(&dir.0).expect("dir").collect();
    assert_eq!(entries.len(), 1, "only the snapshot remains");
    let back: Sample = read_snapshot(&path).expect("read").expect("some");
    assert_eq!(back.name, "b");
}

#[test]
fn truncated_snapshots_are_malformed() {
    let dir = WorkDir::fresh("trunc");
    let path = dir.0.join("sample.bin");
    fs::write(&path, [0x01, 0x02, 0x03]).expect("3 bytes");
    let out: Result<Option<Sample>, SnapshotError> = read_snapshot(&path);
    assert!(matches!(out, Err(SnapshotError::Malformed)));
}

#[test]
fn foreign_versions_are_rejected_with_the_wanted_version() {
    let dir = WorkDir::fresh("version");
    let path = dir.0.join("sample.bin");
    let payload = bincode::serialize(&Sample::default()).expect("payload");
    let mut bytes = 2u32.to_le_bytes().to_vec();
    bytes.extend_from_slice(&payload);
    fs::write(&path, &bytes).expect("write");
    let out: Result<Option<Sample>, SnapshotError> = read_snapshot(&path);
    assert!(matches!(
        out,
        Err(SnapshotError::Version { found: 2, want: 1 })
    ));
}

#[test]
fn forgiving_loads_quarantine_corrupt_files() {
    let dir = WorkDir::fresh("forgive");
    let store = SessionStore::new(dir.0.clone());
    fs::write(store.dir().join("flags.bin"), b"garbage").expect("corrupt");
    let out: Result<Sample, SnapshotError> = store.load_forgiving("flags.bin");
    assert!(out.is_err(), "the caller still sees the reason");
    assert!(
        store.dir().join("flags.bin.bad").exists(),
        "the file is quarantined"
    );
    assert!(!store.dir().join("flags.bin").exists());
    let fresh: Sample = store.load_forgiving("flags.bin").expect("default");
    assert_eq!(fresh, Sample::default());
}

#[test]
fn remove_is_idempotent() {
    let dir = WorkDir::fresh("remove");
    let store = SessionStore::new(dir.0.clone());
    store.save("sample.bin", &Sample::default()).expect("save");
    store.remove("sample.bin").expect("remove");
    store.remove("sample.bin").expect("remove again");
    let back: Option<Sample> = store.load("sample.bin").expect("read");
    assert!(back.is_none());
}
