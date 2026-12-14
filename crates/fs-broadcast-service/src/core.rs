//! The broadcast module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands `stream.list`,
//! `stream.get`, `stream.create`, `stream.rename`, `stream.stop`, `stream.delete` and `target.add`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the ports of the module (`Streams`, here the `StreamService` of the store).
//! The order check -> change -> report stands once in `Guarded<BroadcastCore>`. Deviation: nothing can be taken back yet, so `changes`
//! is empty and `command_of` names nothing; the door answers `unknown-change` to every revert. Rights are asked by `Guarded` and,
//! once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use std::sync::Arc;

use fs_broadcast_module::{Cursor, Streams};
use fs_broadcast_store::StreamService;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_types::Utc;

use crate::args::read_id;
use crate::catalog::declared;
use crate::errors::refusal_of;
use crate::forms::{
    COMMAND_CREATE, COMMAND_DELETE, COMMAND_GET, COMMAND_LIST, COMMAND_RENAME, COMMAND_ROTATE_KEY,
    COMMAND_STOP, COMMAND_TARGET_ADD, LEVEL, PROVIDER, Served, refuse, served,
};
use crate::one_time::OneTimeKeys;
use crate::rows::{row, whole};

/// The broadcast module over its streams, and the rules that say who may.
pub struct BroadcastCore {
    pub(crate) streams: Arc<StreamService>,
    pub(crate) once: OneTimeKeys,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

impl BroadcastCore {
    /// The module over `streams`; `rules` say who may.
    #[must_use]
    pub fn new(streams: Arc<StreamService>, rules: Box<dyn RightsRules>) -> Self {
        Self {
            streams,
            once: OneTimeKeys::default(),
            rules,
            declared: declared(),
        }
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let cursor = match q.cursor.trim() {
            "" => None,
            c => Some(Cursor(c.to_owned())),
        };
        let listed = self
            .streams
            .list(cursor.as_ref())
            .await
            .map_err(|e| refusal_of(&e))?;
        let mut page = Page::default();
        for s in &listed.items {
            let revision = self
                .streams
                .revision(s.id)
                .await
                .map_err(|e| refusal_of(&e))?;
            page.records.push(row(s, revision));
        }
        page.may = vec![COMMAND_CREATE.to_owned()];
        if let Some(next) = listed.next {
            page.next = next.0;
        }
        Ok(page)
    }

    /// One stream, by its id as the scope.
    pub(crate) async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        let id = read_id(scope)?;
        let found = self
            .streams
            .get(id)
            .await
            .map_err(|e| refusal_of(&e))?
            .ok_or_else(|| refuse(kinds::UNKNOWN_RECORD, "no stream with this id"))?;
        let revision = self
            .streams
            .revision(id)
            .await
            .map_err(|e| refusal_of(&e))?;
        let targets = self.streams.targets(id).await.map_err(|e| refusal_of(&e))?;
        // The key made or rotated a moment ago is handed over with the first read of the stream and is gone after it.
        let key = self.once.take(id);
        let mut page = Page::default();
        page.records = vec![whole(&found, revision, &targets, key.as_ref())];
        page.total = Some(1);
        Ok(page)
    }
}

impl ModuleRead for BroadcastCore {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the new record.
    }
}

impl ModuleCore for BroadcastCore {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_CREATE => self.create(c).await,
            COMMAND_RENAME => self.rename(c).await,
            COMMAND_STOP => self.stop(c).await,
            COMMAND_ROTATE_KEY => self.rotate_key(c).await,
            COMMAND_DELETE => self.delete(c).await,
            COMMAND_TARGET_ADD => self.target_add(c).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// Nothing can be taken back yet.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command: `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
