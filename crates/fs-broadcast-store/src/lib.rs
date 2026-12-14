//! `fs-broadcast-store`: the streams of the broadcast module on the object store, and the port `KeyStore` for every secret.
//!
//! `StreamService` implements the ports `Streams`, `Streaming` and `Gate` of `fs-broadcast-module` over a private
//! store without an activity log (rows: names and addresses) and over a `KeyStore` (publisher-key hashes and target keys).
//! A key never goes into a versioned AS2 object, a log line, an error, an export or the history. Moved from
//! `fs-broadcast-core` (fs-broadcast v0.0.2 66b71768 + test fix edec2f29, main 9efcbf0d): `repo/` and the storage half of `service/`.
//!
//! Pattern: Facade — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions
)]

mod error;
mod keystore;
mod repo;
mod revision;
mod rows;
mod service;
mod unlogged_keys;

pub use keystore::{KeyHash, KeyStore};
pub use repo::Repo;
pub use revision::Revision;
pub use rows::{StreamRow, TargetRow};
pub use service::StreamService;
pub use unlogged_keys::UnloggedKeyStore;
