//! The packed catalog of the module: its commands and the forms it offers.
//!
//! Pattern: Registry (data, not code) - the ONE place is `catalog/` of the repository, the folder the module package ships; no copy and no
//! link in the crate. Texts are in `texts/` next to it.

/// The commands of the module, as `catalog/commands.json` declares them.
pub const COMMANDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/commands.json"
));
/// The forms of the module, as `catalog/forms.json` declares them.
pub const FORMS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/forms.json"
));

use fs_kernel_interfaces::module::Declaration;
use fs_kernel_module::{CommandKind, declaration, read_commands};

use crate::forms::{
    COMMAND_DELETE, COMMAND_GET, COMMAND_RENAME, COMMAND_ROTATE_KEY, COMMAND_STOP,
    COMMAND_TARGET_ADD,
};

/// What `catalog/commands.json` declares.
pub(crate) fn declared() -> Declaration {
    // The list and the creation are about the set, the others about one record.
    let commands = read_commands(COMMANDS, |key| match key {
        COMMAND_GET | COMMAND_RENAME | COMMAND_STOP | COMMAND_DELETE | COMMAND_TARGET_ADD
        | COMMAND_ROTATE_KEY => CommandKind::Record,
        _ => CommandKind::Set,
    })
    .expect("the embedded commands.json reads");
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}
