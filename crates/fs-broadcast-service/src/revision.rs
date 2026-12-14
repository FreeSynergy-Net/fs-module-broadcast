//! The revision of a stream on the wire.
//!
//! Pattern: Adapter - the `Revision` of the port is the `rev` of the object, and the contract's ONE way to carry it is the
//! `RevisionToken` (`RecordView.revision` out, `Invocation.expect` in). This file is the only place that turns one into the other.

use fs_broadcast_module::Revision;
use fs_kernel_interfaces::module::RevisionToken;

/// The token a row carries for a revision.
pub(crate) fn token_of(revision: Revision) -> Option<RevisionToken> {
    RevisionToken::from_wire_text(&revision.number().to_string())
}

/// The revision a token says; a token that is no revision of this module is none.
pub(crate) fn revision_of(token: &RevisionToken) -> Option<Revision> {
    token.wire().parse().ok().map(Revision::read)
}
