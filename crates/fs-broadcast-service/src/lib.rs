//! `fs-broadcast-service`: the broadcast module as a service (one process per person) over fs-rpc. It serves the form source of the module
//! `broadcast` as `Guarded<BroadcastCore>` (rights: the owner only): the forms `rows@1.0.0` (the streams) and `single-record@1.2.0` (one
//! stream with its targets and its state, no key shown) and the commands `stream.list`, `stream.get`, `stream.create`, `stream.rename`,
//! `stream.stop`, `stream.delete` and `target.add` (the ones that change a stream take the revision the caller saw).
//! The media side is the own relay of the module only; no real target is offered before the vault review.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod errors;
mod forms;
mod one_time;
mod revision;
mod rows;
mod service;
mod start;
mod writes;

#[cfg(test)]
mod delivery_tests;

pub use catalog::{COMMANDS, FORMS};
pub use compose::{build, build_over};
pub use core::BroadcastCore;
pub use forms::{
    COMMAND_CREATE, COMMAND_DELETE, COMMAND_GET, COMMAND_LIST, COMMAND_RENAME, COMMAND_ROTATE_KEY,
    COMMAND_STOP, COMMAND_TARGET_ADD, FORM_RECORD, FORM_ROWS, LEVEL, PROGRAM, PROVIDER,
};
pub use service::BroadcastService;
pub use start::BroadcastModule;
