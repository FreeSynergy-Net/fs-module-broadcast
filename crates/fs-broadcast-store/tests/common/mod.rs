//! Helpers shared by the tests of the store.

use async_trait::async_trait;
use fs_broadcast_module::{CancelToken, CheckResult, ObjectId, Relay, RelayStatus, TargetSpec};

/// A relay that only listens nowhere: the service needs one to create a stream.
pub struct Quiet;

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
