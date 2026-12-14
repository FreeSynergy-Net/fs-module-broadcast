//! Cut test T4: no key text in the log, an export, an error or the history.
//!
//! A publisher key and a target key are made and used; then every place a key must not be is searched for the
//! key text: the activity log of the store, the stored rows, every view and every error (as text and as `Debug`).

use std::sync::Arc;

use async_trait::async_trait;
use fs_broadcast_module::{
    CancelToken, CheckResult, Error, ObjectId, Relay, RelayStatus, Streams, TargetSpec,
};
use fs_broadcast_store::{Repo, StreamService};
use fs_objects::traits::ActivityLog;
use fs_objects::{ActivityFilter, TursoStore};

const TARGET_KEY: &str = "T4-target-key-4f9a1c77";

/// A relay that only listens nowhere: the service needs one to create a stream.
struct Quiet;

#[async_trait]
impl Relay for Quiet {
    fn ingest_base(&self) -> String {
        "rtmp://127.0.0.1:1935/live".into()
    }
    fn can_record(&self) -> bool {
        false
    }
    async fn is_own_address(&self, _: &str, _: u16) -> bool {
        false
    }
    async fn stop_sender(&self, _: ObjectId) {}
    async fn apply_target(&self, _: ObjectId, _: TargetSpec, _: bool) {}
    async fn drop_target(&self, _: ObjectId) {}
    async fn set_recording(&self, _: ObjectId, _: bool) {}
    async fn status(&self, _: ObjectId) -> Option<RelayStatus> {
        None
    }
    async fn check(&self, _: Vec<TargetSpec>, _: CancelToken) -> Vec<CheckResult> {
        vec![]
    }
    async fn forget(&self, _: ObjectId) {}
}

fn leaks(text: &str, secrets: &[&str]) -> bool {
    secrets.iter().any(|s| text.contains(s))
}

#[tokio::test]
async fn no_key_text_in_the_log_an_export_an_error_or_the_history() {
    let store = Arc::new(
        TursoStore::open_with(":memory:", fs_objects::testing::options())
            .await
            .unwrap(),
    );
    let service = StreamService::new(store.clone());
    assert!(service.attach(Arc::new(Quiet)));

    let created = service.create("T4 stream").await.unwrap();
    let publisher = created.publisher_key.expose().to_string();
    let target = service
        .add_target(
            created.stream.id,
            "far end",
            "rtmps://example.org/live",
            TARGET_KEY,
        )
        .await
        .unwrap();
    let secrets = [publisher.as_str(), TARGET_KEY];
    let mut seen: Vec<String> = Vec::new();

    // Errors: a bad key, an unknown target, an address with the key inside.
    for err in [
        service
            .set_target_key(target.id, "bad key/with slash")
            .await
            .unwrap_err(),
        service
            .set_target_key(ObjectId::new(), TARGET_KEY)
            .await
            .unwrap_err(),
        service
            .add_target(
                created.stream.id,
                "x",
                &format!("rtmp://h/a?{TARGET_KEY}"),
                "",
            )
            .await
            .unwrap_err(),
    ] {
        seen.push(format!("{err} {err:?} "));
        assert!(matches!(
            err,
            Error::InvalidInput(_) | Error::NotFound(_) | Error::InvalidUrl(_)
        ));
    }

    // Views, the status and the answer of `create` (its Debug), as text.
    seen.push(format!("{:?} {:?} ", created.stream, created));
    seen.push(format!(
        "{target:?} {:?} ",
        service.targets(created.stream.id).await.unwrap()
    ));
    seen.push(format!(
        "{:?} ",
        service.status(created.stream.id).await.unwrap()
    ));
    seen.push(format!("{:?} ", service.list(None).await.unwrap()));

    // The history: every entry of the activity log (the private rows are written without one).
    let log = store.activities(&ActivityFilter::default()).await.unwrap();
    seen.push(format!("{log:?} "));

    // The export of the rows: what the repo hands out as rows carries no secret.
    let repo = Repo::new(store.clone());
    let rows = repo.all().await.unwrap();
    seen.push(format!(
        "{rows:?} {} ",
        serde_json::to_string(&rows).unwrap()
    ));

    assert!(
        !leaks(&seen.join(" "), &secrets),
        "a key text reached a place it must not"
    );
    assert!(!rows.is_empty() && rows[0].targets[0].has_key);
    assert!(log.is_empty(), "the private store writes no activity log");
}
