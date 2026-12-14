//! Targets: add, edit, key, switch, remove.
//!
//! Pattern: Command-like methods over the repo — each reads the row under the write lock, applies the
//! rule (address check, key rule, refusal while sending), writes, then tells the relay and the feed.
//! A key never leaves this file except into the row and the relay's `TargetSpec`.

use fs_broadcast_module::state::{TargetEvent, next_target};
use fs_broadcast_module::{
    Error, Event, ObjectId, Refusal, Result, Revision, Secret, Target, TargetSpec, TargetState,
    TargetUrl, keys,
};

use super::handle::StreamService;
use crate::rows::{StreamRow, TargetRow};

fn clean_key(key: &str) -> Result<Option<Secret>> {
    if key.is_empty() {
        return Ok(None);
    }
    if !keys::is_sendable(key) {
        return Err(Error::InvalidInput("the key is not acceptable"));
    }
    Ok(Some(Secret::new(key)))
}

impl StreamService {
    pub(super) async fn spec(&self, row: &TargetRow) -> Result<TargetSpec> {
        Ok(TargetSpec {
            id: row.id,
            url: TargetUrl::parse(&row.url)?,
            key: self.keys.target_key(row.id).await?,
        })
    }

    /// The specs of the enabled targets of a stream; one that cannot be built is left out.
    pub(super) async fn enabled_specs(&self, row: &StreamRow) -> Vec<TargetSpec> {
        let mut specs = Vec::new();
        for t in row.targets.iter().filter(|t| t.enabled) {
            if let Ok(spec) = self.spec(t).await {
                specs.push(spec);
            }
        }
        specs
    }

    /// Set a target's runtime state through the state function, and return the new view.
    pub(super) fn step_target(&self, stream: &StreamRow, i: usize, ev: TargetEvent) -> Target {
        let t = &stream.targets[i];
        let current = self.target_view(stream.id, t).state;
        let state = next_target(current, ev);
        let mut guard = self.rt();
        let rt = guard.entry(stream.id).or_default();
        let note = rt.targets.get(&t.id).and_then(|k| k.note);
        rt.targets
            .insert(t.id, super::runtime::TargetRt { state, note });
        drop(guard);
        self.target_view(stream.id, t)
    }

    fn live(&self, stream: ObjectId) -> bool {
        self.rt()
            .get(&stream)
            .is_some_and(super::runtime::StreamRt::is_live)
    }

    async fn tell_relay(&self, row: &StreamRow, i: usize) -> Result<()> {
        if self.live(row.id) {
            let t = &row.targets[i];
            self.relay()?
                .apply_target(row.id, self.spec(t).await?, t.enabled)
                .await;
        }
        Ok(())
    }

    /// `add_target`, only if the stream is still at the revision the caller saw (`None` = no check), compared inside the write lock.
    pub async fn add_target_if(
        &self,
        stream: ObjectId,
        name: &str,
        url: &str,
        key: &str,
        seen: Option<Revision>,
    ) -> Result<Target> {
        let url = TargetUrl::parse(url)?;
        let key = clean_key(key)?;
        self.refuse_own(&url).await?;
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(Error::InvalidInput("the name must not be empty"));
        }
        let _w = self.repo.lock().await;
        let mut row = self.row(stream).await?;
        Self::expect(&row, seen)?;
        let id = ObjectId::new();
        row.targets.push(TargetRow {
            id,
            name: name.into(),
            url: url.to_string(),
            has_key: key.is_some(),
            enabled: true,
        });
        self.keys.set_target_key(id, key.as_ref()).await?;
        self.repo.put(&row).await?;
        let i = row.targets.len() - 1;
        let live = self.live(stream);
        let view = self.step_target(&row, i, TargetEvent::Enabled { live });
        self.tell_relay(&row, i).await?;
        self.emit(Event::Target(view.clone()));
        Ok(view)
    }

    async fn refuse_own(&self, url: &TargetUrl) -> Result<()> {
        match self.relay() {
            Ok(r) if r.is_own_address(url.host(), url.port()).await => {
                Err(Error::InvalidInput("the address is this relay's own"))
            }
            _ => Ok(()),
        }
    }

    async fn find(&self, id: ObjectId) -> Result<(StreamRow, usize)> {
        self.repo
            .find_target(id)
            .await?
            .ok_or(Error::NotFound("target"))
    }

    pub(super) async fn edit_target_inner(
        &self,
        id: ObjectId,
        name: &str,
        url: &str,
    ) -> Result<Target> {
        let new = TargetUrl::parse(url)?;
        self.refuse_own(&new).await?;
        let _w = self.repo.lock().await;
        let (mut row, i) = self.find(id).await?;
        if self.target_view(row.id, &row.targets[i]).state == TargetState::Sending {
            return Err(Error::Refused(Refusal::TargetSending));
        }
        let old = TargetUrl::parse(&row.targets[i].url)?;
        let t = &mut row.targets[i];
        if !old.keeps_key_for(&new) {
            t.has_key = false;
            self.keys.set_target_key(id, None).await?;
        }
        t.url = new.to_string();
        if !name.trim().is_empty() {
            t.name = name.trim().into();
        }
        self.repo.put(&row).await?;
        let live = self.live(row.id);
        let view = self.step_target(&row, i, TargetEvent::Edited { live });
        self.tell_relay(&row, i).await?;
        self.emit(Event::Target(view.clone()));
        Ok(view)
    }

    pub(super) async fn set_target_key_inner(&self, id: ObjectId, key: &str) -> Result<Target> {
        let key = clean_key(key)?;
        let _w = self.repo.lock().await;
        let (mut row, i) = self.find(id).await?;
        row.targets[i].has_key = key.is_some();
        self.keys.set_target_key(id, key.as_ref()).await?;
        self.repo.put(&row).await?;
        let live = self.live(row.id);
        let view = self.step_target(&row, i, TargetEvent::Edited { live });
        self.tell_relay(&row, i).await?;
        self.emit(Event::Target(view.clone()));
        Ok(view)
    }

    pub(super) async fn set_target_enabled_inner(
        &self,
        id: ObjectId,
        enabled: bool,
    ) -> Result<Target> {
        let _w = self.repo.lock().await;
        let (mut row, i) = self.find(id).await?;
        row.targets[i].enabled = enabled;
        self.repo.put(&row).await?;
        let live = self.live(row.id);
        let ev = if enabled {
            TargetEvent::Enabled { live }
        } else {
            TargetEvent::Disabled
        };
        let view = self.step_target(&row, i, ev);
        self.tell_relay(&row, i).await?;
        self.emit(Event::Target(view.clone()));
        Ok(view)
    }

    pub(super) async fn remove_target_inner(&self, id: ObjectId) -> Result<()> {
        let _w = self.repo.lock().await;
        let (mut row, i) = self.find(id).await?;
        row.targets.remove(i);
        self.keys.set_target_key(id, None).await?;
        self.repo.put(&row).await?;
        if let Some(rt) = self.rt().get_mut(&row.id) {
            rt.targets.remove(&id);
        }
        if let Ok(relay) = self.relay() {
            relay.drop_target(id).await;
        }
        self.emit(Event::Removed(id));
        Ok(())
    }
}
