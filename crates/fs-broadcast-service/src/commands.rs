//! The two commands that only read: `stream.list` and `stream.get` (the ones that change are in `writes.rs`).
//!
//! Pattern: Command (one method per command over the ports of the module) - the text values of the wire checked into the values of the
//! module once, a failure of the port as a `Refusal`. The actor is the connection, never an argument; whether the caller may is asked
//! by `Guarded` (the rules of the owner) before `apply`. None of them changes anything.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_broadcast_module::{Cursor, Streams};
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};

use crate::args::{ID_ARGS, LIST_ARGS, bad, collect, target};
use crate::core::BroadcastCore;
use crate::errors::refusal_of;
use crate::forms::refuse;

pub(crate) fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

pub(crate) fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

impl BroadcastCore {
    pub(crate) async fn list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
            return Err(bad(&c.command, "is about the set: `record` must be empty"));
        }
        let cursor = got
            .get("cursor")
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .map(|c| Cursor(c.to_owned()));
        let page = self
            .streams
            .list(cursor.as_ref())
            .await
            .map_err(|e| refusal_of(&e))?;
        let more = page.next.is_some();
        Ok(done(
            &page.next.map(|n| n.0).unwrap_or_default(),
            &format!(
                "stream-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &ID_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = self
            .streams
            .get(id)
            .await
            .map_err(|e| refusal_of(&e))?
            .ok_or_else(|| refuse(kinds::UNKNOWN_RECORD, "no stream with this id"))?;
        Ok(done(&found.id.to_string(), "stream-found"))
    }
}
