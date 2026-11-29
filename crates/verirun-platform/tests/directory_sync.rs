#![forbid(unsafe_code)]

//! Pins for the platform seam's directory sync: an existing
//! directory syncs cleanly on both platforms, and a path that
//! names nothing fails rather than reporting a durability
//! success nothing backs.

use std::fs;
use std::path::PathBuf;

fn scratch_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "verirun-platform-sync-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir creates");
    dir
}

#[test]
fn sync_directory_accepts_an_existing_directory() {
    let dir = scratch_dir("existing");
    fs::write(dir.join("entry.txt"), b"bytes").expect("entry writes");
    let result = verirun_platform::sync_directory(&dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(result.is_ok(), "sync failed: {result:?}");
}

#[test]
fn sync_directory_rejects_a_missing_directory() {
    let dir = scratch_dir("missing");
    let _ = fs::remove_dir_all(&dir);
    assert!(
        verirun_platform::sync_directory(&dir).is_err(),
        "a missing directory must not report a successful sync"
    );
}
