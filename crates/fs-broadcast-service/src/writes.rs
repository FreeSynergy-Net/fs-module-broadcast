//! The commands that change a stream: `stream.create`, `stream.rename`, `stream.stop`, `stream.delete` and `target.add`.
//!
//! Pattern: Command (one method per command over the ports of the module) - the text values of the wire checked into the values of the
//! module once, a failure of the port as a `Refusal`. Every command on an existing stream needs the revision the caller saw
//! (`expect`) and refuses with `conflict` when the stream was written since (the check stands before the change; making it one step
//! inside the store is a card in CHECKLIST.md). The actor is the connection, never an argument. A key is never in an answer.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_broadcast_module::Streams;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};

use fs_broadcast_module::ObjectId;

use crate::args::{CREATE_ARGS, ID_ARGS, RENAME_ARGS, TARGET_ADD_ARGS, bad, collect, target};
use crate::commands::{done, no_expect};
use crate::core::BroadcastCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::revision::revision_of;

impl BroadcastCore {
    /// The stream a call names, after the revision the caller saw was found to be the current one.
    async fn seen(&self, c: &Invocation, id: Option<&String>) -> Result<ObjectId, Refusal> {
        let id = target(c, id)?;
        let seen = c
            .expected_revision()
            .as_ref()
            .and_then(revision_of)
            .ok_or_else(|| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    format!(
                        "{} needs the revision the caller saw in `expect`",
                        c.command
                    ),
                )
            })?;
        let now = self
            .streams
            .revision(id)
            .await
            .map_err(|e| refusal_of(&e))?;
        if now != seen {
            return Err(refuse(
                kinds::CONFLICT,
                format!("changed by someone else (revision {})", now.number()),
            ));
        }
        Ok(id)
    }

    pub(crate) async fn create(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &CREATE_ARGS)?;
        if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
            return Err(bad(&c.command, "is about the set: `record` must be empty"));
        }
        no_expect(c)?;
        let made = self
            .streams
            .create(got.get("name").map_or("", String::as_str))
            .await
            .map_err(|e| refusal_of(&e))?;
        // The publisher key is in `made` once and goes no further here: its delivery is a card (CHECKLIST.md).
        Ok(done(&made.stream.id.to_string(), "stream-created"))
    }

    pub(crate) async fn rename(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &RENAME_ARGS)?;
        let id = self.seen(c, got.get("id")).await?;
        let renamed = self
            .streams
            .rename(id, got.get("name").map_or("", String::as_str))
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&renamed.id.to_string(), "stream-renamed"))
    }

    pub(crate) async fn stop(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &ID_ARGS)?;
        let id = self.seen(c, got.get("id")).await?;
        let stopped = self.streams.stop(id).await.map_err(|e| refusal_of(&e))?;
        Ok(done(&stopped.id.to_string(), "stream-stopped"))
    }

    pub(crate) async fn delete(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &ID_ARGS)?;
        let id = self.seen(c, got.get("id")).await?;
        self.streams.delete(id).await.map_err(|e| refusal_of(&e))?;
        Ok(done(&id.to_string(), "stream-deleted"))
    }

    pub(crate) async fn target_add(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &TARGET_ADD_ARGS)?;
        let id = self.seen(c, got.get("id")).await?;
        let added = self
            .streams
            .add_target(
                id,
                got.get("name").map_or("", String::as_str),
                got.get("url").map_or("", String::as_str),
                got.get("key").map_or("", String::as_str),
            )
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(&added.id.to_string(), "target-added"))
    }
}
