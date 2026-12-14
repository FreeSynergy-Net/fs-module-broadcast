//! A refusal of the module as the refusal of the contract.
//!
//! Pattern: Adapter - an `Error` of the module as the `Refusal` of the module contract, each with its status and reason. The wording
//! of the module's errors is fixed and holds no key, so it can be passed on as it is.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_broadcast_module::Error;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::kinds;

use crate::forms::refuse;

/// The refusal for an error of the module.
#[must_use]
pub(crate) fn refusal_of(why: &Error) -> Refusal {
    match why {
        Error::NotFound(what) => refuse(kinds::UNKNOWN_RECORD, format!("no {what} with this id")),
        Error::Refused(_) | Error::InvalidUrl(_) | Error::InvalidInput(_) => {
            refuse(kinds::REJECTED, why.to_string())
        }
        Error::Conflict(now) => refuse(
            kinds::CONFLICT,
            format!("changed by someone else (revision {})", now.number()),
        ),
        Error::Unsupported(_) => refuse(kinds::UNSUPPORTED, why.to_string()),
        Error::NoRelay | Error::Store | Error::Corrupt => refuse(kinds::INTERNAL, why.to_string()),
    }
}
