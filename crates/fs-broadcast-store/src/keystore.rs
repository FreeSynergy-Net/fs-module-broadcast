//! The port `KeyStore`: where the publisher-key hashes and the target keys are kept.
//!
//! Pattern: Repository (interface) — ONE port for every secret of the module, so the backing can be swapped
//! (Strangler): today a private unlogged store, later the door of the vault module. A key never goes into a
//! versioned AS2 object (fs-objects keeps every write in its activity log for good), never into a log line, an error,
//! an export or the history.

use async_trait::async_trait;
use fs_broadcast_module::{ObjectId, Result, Secret, keys};

/// The hash kept of a publisher key (`sha256:<hex>`); it prints `[hidden]`.
#[derive(Clone, PartialEq, Eq)]
pub struct KeyHash(String);

impl KeyHash {
    /// The hash of `key`.
    pub fn of(key: &Secret) -> Self {
        Self(keys::hash(key.expose()))
    }

    /// A hash read back from the store.
    pub(crate) fn from_stored(text: String) -> Self {
        Self(text)
    }

    /// The text to store.
    pub(crate) fn stored(&self) -> &str {
        &self.0
    }

    /// Whether `key` has this hash, compared in constant time; `None` (no such stream) answers `false` at the same cost.
    pub fn matches(kept: Option<&Self>, key: &str) -> bool {
        keys::matches(kept.map(Self::stored), key)
    }
}

impl std::fmt::Debug for KeyHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[hidden]")
    }
}

/// Keeps the secrets of the module. Every read of a missing entry is `None`, not an error.
#[async_trait]
pub trait KeyStore: Send + Sync {
    /// The hash of the publisher key of a stream.
    async fn publisher_hash(&self, stream: ObjectId) -> Result<Option<KeyHash>>;
    /// Keep the hash of a new publisher key (replaces the old one at once).
    async fn set_publisher_hash(&self, stream: ObjectId, hash: &KeyHash) -> Result<()>;
    /// The key of a target.
    async fn target_key(&self, target: ObjectId) -> Result<Option<Secret>>;
    /// Keep a target key, or remove it with `None`.
    async fn set_target_key(&self, target: ObjectId, key: Option<&Secret>) -> Result<()>;
    /// Forget the hash of a stream and the keys of its targets.
    async fn forget_stream(&self, stream: ObjectId, targets: &[ObjectId]) -> Result<()>;
}
