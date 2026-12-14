//! The stored rows.
//!
//! Pattern: Adapter between our types and JSON — a row holds NO secret: the publisher-key hash and the
//! target keys live behind the port `KeyStore` (a target row only says `has_key`). That is the change against the legacy
//! rows (fs-broadcast v0.0.2 66b71768 + test fix edec2f29, main 9efcbf0d, path crates/fs-broadcast-core/src/repo/rows.rs).

use fs_broadcast_module::ObjectId;
use serde::{Deserialize, Serialize};

/// One stream with its targets: the content of one stored object.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StreamRow {
    /// Id.
    pub id: ObjectId,
    /// Name.
    pub name: String,
    /// Records when live.
    pub recording: bool,
    /// How often the row was written (the revision a caller saw and hands back as `expect`); 0 for a row written before it existed.
    #[serde(default)]
    pub revision: u64,
    /// Its targets, in the order they were added.
    pub targets: Vec<TargetRow>,
}

/// One target. The key is not here: it is in the `KeyStore`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TargetRow {
    /// Id.
    pub id: ObjectId,
    /// Name.
    pub name: String,
    /// Address, never with a key.
    pub url: String,
    /// A key is kept for this target in the `KeyStore`.
    pub has_key: bool,
    /// Switched on.
    pub enabled: bool,
}
