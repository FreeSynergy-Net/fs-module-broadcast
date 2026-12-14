//! `OneTimeKeys`: the publisher key of a stream, held for the one hand-over to its owner.
//!
//! Pattern: Hand-over slot (a mailbox that is emptied by reading) - the key is made by the store and kept there only as a hash. The
//! command answer (`Applied.text`) is a code for people and may be logged, so the key does NOT travel in it: it is held here, in memory
//! only, until the owner opens the stream (the first read of the form `single-record` after `stream.create` or `stream.rotate-key`
//! takes it out). A second read never shows it; a restart forgets it (then the owner rotates the key). It is never written, never
//! printed (`Secret` hides itself in `Debug`) and only the owner can read the form (the rules of the door).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_broadcast_module::{ObjectId, Secret};

/// The keys waiting for their owner, by stream.
#[derive(Default)]
pub(crate) struct OneTimeKeys(Mutex<HashMap<ObjectId, Secret>>);

impl OneTimeKeys {
    fn slots(&self) -> std::sync::MutexGuard<'_, HashMap<ObjectId, Secret>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Hold `key` for the owner of `stream` (a key held before is replaced).
    pub(crate) fn put(&self, stream: ObjectId, key: Secret) {
        self.slots().insert(stream, key);
    }

    /// Hand the key over: it is gone after this.
    pub(crate) fn take(&self, stream: ObjectId) -> Option<Secret> {
        self.slots().remove(&stream)
    }

    /// Forget the key of a stream that is gone.
    pub(crate) fn drop_stream(&self, stream: ObjectId) {
        self.slots().remove(&stream);
    }
}
