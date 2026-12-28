//! The recording folder and its files are private to their owner (Unix modes; Windows has none to set).
#![cfg(unix)]

mod common;

use std::os::unix::fs::PermissionsExt;

use common::rig::scratch;
use fs_broadcast_module::RecordingStart;
use fs_broadcast_module::{ObjectId, RecordingSink};
use fs_broadcast_relay::FolderSink;

#[tokio::test]
async fn a_new_recording_folder_and_its_file_are_readable_by_their_owner_only() {
    let base = scratch("mode");
    let dir = base.0.join("recordings").join("deeper");
    let sink = FolderSink::new(&dir);
    let start = RecordingStart {
        stream: ObjectId::new(),
        name: "s".to_owned(),
        from: chrono::Utc::now(),
    };
    let writer = sink.create(&start).await.unwrap();
    drop(writer);
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&dir), 0o700, "the folder made for the recordings");
    let file = std::fs::read_dir(&dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(mode(&file), 0o600, "the recording file");
}
