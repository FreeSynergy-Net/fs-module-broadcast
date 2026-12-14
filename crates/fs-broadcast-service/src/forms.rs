//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "broadcast";
/// The module name of the socket and the data folder (`broadcast.sock`).
pub const PROGRAM: &str = "broadcast";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of streams; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One stream as a whole (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// `stream.list`: the streams, paged.
pub const COMMAND_LIST: &str = "stream.list";
/// `stream.get`: one stream by id (read).
pub const COMMAND_GET: &str = "stream.get";
/// `stream.create`: a new stream (the publisher key is not delivered yet, see CHECKLIST.md).
pub const COMMAND_CREATE: &str = "stream.create";
/// `stream.rename`: changes the name at the revision the caller saw.
pub const COMMAND_RENAME: &str = "stream.rename";
/// `stream.stop`: ends a running sender or a check; the sender can connect again.
pub const COMMAND_STOP: &str = "stream.stop";
/// `stream.delete`: removes a stream with its targets at the revision the caller saw.
pub const COMMAND_DELETE: &str = "stream.delete";
/// `stream.rotate-key`: a new publisher key; the old one stops at once and a running sender is ended. The new key is handed over once.
pub const COMMAND_ROTATE_KEY: &str = "stream.rotate-key";
/// `target.add`: a new target (own relay only is a card; the key is a field that is never shown again).
pub const COMMAND_TARGET_ADD: &str = "target.add";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one stream.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
