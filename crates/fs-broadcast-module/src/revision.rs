//! `Revision`: how often a stream row was written.
//!
//! Pattern: Value Object (Newtype) - the number a reader saw and hands back to say "change it only if it is still this one".

/// The revision of a stream row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(u64);

impl Revision {
    /// The revision a number on the wire says.
    #[must_use]
    pub const fn read(number: u64) -> Self {
        Self(number)
    }

    /// The number, for the wire.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }

    /// The revision after one more write.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}
