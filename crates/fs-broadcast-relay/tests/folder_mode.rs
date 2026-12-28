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
    assert_eq!(
        mode(&base.0.join("recordings")),
        0o700,
        "the parent made on the way"
    );
    let file = std::fs::read_dir(&dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(mode(&file), 0o600, "the recording file");
}

#[tokio::test]
async fn an_existing_folder_that_group_or_others_can_use_is_refused() {
    let base = scratch("mode-existing");
    let start = RecordingStart {
        stream: ObjectId::new(),
        name: "s".to_owned(),
        from: chrono::Utc::now(),
    };
    for (mode, ok) in [
        (0o755, false),
        (0o770, false),
        (0o701, false),
        (0o700, true),
    ] {
        let dir = base.0.join(format!("existing-{mode:o}"));
        std::fs::create_dir(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).unwrap();
        let made = FolderSink::new(&dir).create(&start).await;
        assert_eq!(made.is_ok(), ok, "an existing folder of mode {mode:o}");
    }
}

#[tokio::test]
async fn a_link_in_the_place_of_the_folder_is_refused() {
    let base = scratch("mode-link");
    let real = base.0.join("real");
    std::fs::create_dir(&real).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o700)).unwrap();
    let link = base.0.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let start = RecordingStart {
        stream: ObjectId::new(),
        name: "s".to_owned(),
        from: chrono::Utc::now(),
    };
    assert!(
        FolderSink::new(&link).create(&start).await.is_err(),
        "a link is not followed"
    );
    assert!(
        FolderSink::new(&real).create(&start).await.is_ok(),
        "the folder itself is fine"
    );
}
