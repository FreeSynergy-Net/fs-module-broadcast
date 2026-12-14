//! The hand-over of the publisher key: create -> the key is shown once -> publishing with it works; nowhere persistent; never twice.
//!
//! Pattern: Object Mother (small helpers) - the core is driven the way the door drives it (`create`, `record_page`, `rotate_key`),
//! with the real store on a file and the real relay (which asks the `Gate` of the store, as an RTMP sender would).

#![allow(clippy::result_large_err, clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;

use fs_broadcast_module::{Gate, ObjectId};
use fs_broadcast_relay::{RelayConfig, RtmpRelay};
use fs_broadcast_store::StreamService;
use fs_kernel_interfaces::module::{Invocation, RevisionToken, Value};
use fs_kernel_rights::OwnerOnly;
use fs_objects::TursoStore;
use fs_objects::traits::UnloggedObjects;

use crate::core::BroadcastCore;

fn files_under(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files_under(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn call(
    command: &str,
    args: &[(&str, &str)],
    record: Option<&str>,
    expect: Option<u64>,
) -> Invocation {
    let mut c = Invocation::default();
    c.command = command.to_owned();
    c.record = record.map(str::to_owned);
    c.args = args.iter().map(|(k, v)| Value::new(k, v)).collect();
    c.expect = expect.and_then(|n| RevisionToken::from_wire_text(&n.to_string()));
    c
}

fn shown_key(page: &fs_kernel_interfaces::module::Page) -> Option<String> {
    page.records[0]
        .values
        .iter()
        .find(|v| v.path == "publisher-key")
        .map(|v| v.text.clone())
}

#[tokio::test]
async fn the_key_is_shown_once_and_publishing_with_it_works() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(
        TursoStore::open_with(
            dir.path().join("private.db"),
            fs_objects::testing::options(),
        )
        .await
        .unwrap(),
    );
    let streams = StreamService::new(store.clone() as Arc<dyn UnloggedObjects>);
    let relay = RtmpRelay::start(streams.clone(), RelayConfig::new())
        .await
        .unwrap();
    streams.attach(relay.clone());
    let core = BroadcastCore::new(
        streams.clone(),
        Box::new(OwnerOnly::new(fs_objects::testing::owner())),
    );

    // Create: the answer is a code and the id, never the key.
    let made = core
        .create(&call("stream.create", &[("name", "show")], None, None))
        .await
        .unwrap();
    let all_answers = format!("{made:?}");
    let id_text = made.record.clone();
    let id: ObjectId = id_text.parse().unwrap();

    // The first read shows the key; with it the relay's gate (the question every sender is asked) says yes.
    let first = core.record_page(&id_text).await.unwrap();
    let key = shown_key(&first).expect("the first read shows the key once");
    assert_eq!(key.len(), 64);
    assert!(
        !all_answers.contains(&key),
        "the answer of the command carries no key"
    );
    assert!(
        streams.authorize(id, &key).await.is_some(),
        "publishing with the delivered key works"
    );
    assert!(streams.authorize(id, "wrong").await.is_none());

    // The second read never shows it.
    let second = core.record_page(&id_text).await.unwrap();
    assert!(shown_key(&second).is_none());
    assert!(!format!("{second:?}").contains(&key));

    // Rotate: a new key is handed over once; the old one stops at once.
    let rev = streams.revision(id).await.unwrap().number();
    let rotated = core
        .rotate_key(&call(
            "stream.rotate-key",
            &[("id", &id_text)],
            None,
            Some(rev),
        ))
        .await
        .unwrap();
    assert!(!format!("{rotated:?}").contains(&key));
    let key2 =
        shown_key(&core.record_page(&id_text).await.unwrap()).expect("the new key is shown once");
    assert_ne!(key, key2);
    assert!(
        streams.authorize(id, &key).await.is_none(),
        "the old key is dead"
    );
    assert!(streams.authorize(id, &key2).await.is_some());
    assert!(shown_key(&core.record_page(&id_text).await.unwrap()).is_none());

    // A stale revision is a conflict that names the current one, and changes nothing.
    let stale = core
        .rotate_key(&call(
            "stream.rotate-key",
            &[("id", &id_text)],
            None,
            Some(rev),
        ))
        .await
        .unwrap_err();
    assert!(format!("{stale:?}").contains("revision"));

    // Nowhere persistent: not in any file of the private store (only the hashes are), and no activity log entry exists.
    relay.shutdown().await;
    drop(core);
    drop(streams);
    drop(store);
    let mut files = Vec::new();
    files_under(dir.path(), &mut files);
    files.first().expect("the private store has files on disk");
    for f in files {
        let bytes = std::fs::read(&f).unwrap();
        for k in [&key, &key2] {
            assert!(
                !bytes.windows(k.len()).any(|w| w == k.as_bytes()),
                "a publisher key is in {}",
                f.display()
            );
        }
    }
}
