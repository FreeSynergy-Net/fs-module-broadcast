//! Mapping of the foreign errors of this crate onto the module's `Error`.
//!
//! Pattern: Adapter — the cause of a store or JSON failure is dropped on purpose: it could carry a key or a path
//! (`Error::Store` and `Error::Corrupt` have fixed wording).

use fs_broadcast_module::{Error, Result};

/// `.mapped()?` turns a store or JSON result into the module's `Result`.
pub(crate) trait Mapped<T> {
    fn mapped(self) -> Result<T>;
}

impl<T> Mapped<T> for fs_objects::Result<T> {
    fn mapped(self) -> Result<T> {
        self.map_err(|_| Error::Store)
    }
}

impl<T> Mapped<T> for serde_json::Result<T> {
    fn mapped(self) -> Result<T> {
        self.map_err(|_| Error::Corrupt)
    }
}
