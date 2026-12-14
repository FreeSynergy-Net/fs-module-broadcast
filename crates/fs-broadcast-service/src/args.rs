//! The text arguments of a command, and the stream a call names.
//!
//! Pattern: Parameter Object - the arguments by path, nothing else taken and nothing twice; an unknown or doubled one is a refusal with
//! its field and reason, never dropped.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_broadcast_module::ObjectId;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Invocation, Refusal, Value};

use crate::forms::refuse;

/// The arguments `stream.list` takes.
pub(crate) const LIST_ARGS: [&str; 1] = ["cursor"];
/// The arguments `stream.create` takes.
pub(crate) const CREATE_ARGS: [&str; 1] = ["name"];
/// The arguments `stream.rename` takes.
pub(crate) const RENAME_ARGS: [&str; 2] = ["id", "name"];
/// The arguments `stream.get`, `stream.stop` and `stream.delete` take.
pub(crate) const ID_ARGS: [&str; 1] = ["id"];
/// The arguments `target.add` takes (`id` is the stream).
pub(crate) const TARGET_ADD_ARGS: [&str; 4] = ["id", "name", "url", "key"];

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse(kinds::BAD_ARGUMENTS, format!("{field}: {why}"))
}

/// The text values by path; a path that is not in `allowed` or that comes twice is refused with the reason.
pub(crate) fn collect(
    args: &[Value],
    allowed: &[&str],
) -> Result<BTreeMap<String, String>, Refusal> {
    let mut got = BTreeMap::new();
    for a in args {
        if !allowed.contains(&a.path.as_str()) {
            return Err(bad(
                &a.path,
                format!("unknown argument (allowed: {})", allowed.join(", ")),
            ));
        }
        if got.insert(a.path.clone(), a.text.clone()).is_some() {
            return Err(bad(&a.path, "given twice"));
        }
    }
    Ok(got)
}

/// The id of a stream as the text of the wire says it (a `urn:uuid:` in front does not count).
///
/// # Errors
/// The text is no id.
pub(crate) fn read_id(text: &str) -> Result<ObjectId, Refusal> {
    text.strip_prefix("urn:uuid:")
        .unwrap_or(text)
        .parse()
        .map_err(|_| bad("id", "is not the id of a stream"))
}

/// The id a call names: `record` or the argument `id` (the same one).
///
/// # Errors
/// Both name different streams, none is named, or the text is no id.
pub(crate) fn target(c: &Invocation, id: Option<&String>) -> Result<ObjectId, Refusal> {
    let given = |t: Option<&str>| t.filter(|t| !t.is_empty()).map(ToOwned::to_owned);
    let bare = |t: &str| t.strip_prefix("urn:uuid:").unwrap_or(t).to_owned();
    match (
        given(c.record.as_deref()).map(|t| bare(&t)),
        given(id.map(String::as_str)).map(|t| bare(&t)),
    ) {
        (Some(r), Some(a)) if r != a => Err(bad("id", "`record` and `id` name different streams")),
        (Some(t), _) | (None, Some(t)) => read_id(&t),
        (None, None) => Err(bad("id", "is missing (or the record)")),
    }
}
