//! The `Streams` contract on `StreamService`: the stream-level methods.
//!
//! Pattern: Adapter — each trait method calls the inherent method of the same concern, so callers
//! with and without the trait agree. Refusals come from the state functions, not from here.

use async_trait::async_trait;

use super::handle::StreamService;
use fs_broadcast_module::state::StreamEvent;
use fs_broadcast_module::{
    CheckResult, Created, Cursor, Error, Event, ObjectId, Page, Result, Revision, Secret, Status,
    Stream, Streams, Target, keys, not_possible,
};

use crate::keystore::KeyHash;
use crate::rows::StreamRow;

fn clean_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 200 || name.chars().any(char::is_control) {
        return Err(Error::InvalidInput(
            "the name must be 1 to 200 characters without control characters",
        ));
    }
    Ok(name.to_string())
}

impl StreamService {
    /// `rotate_key`, changing the stream only if it is still at the revision the caller saw (`None` = no check).
    /// The revision is compared and bumped inside the one critical section of the write lock.
    pub async fn rotate_key_if(&self, id: ObjectId, seen: Option<Revision>) -> Result<Secret> {
        let relay = self.relay()?.clone();
        let key = keys::generate()?;
        {
            let _w = self.repo.lock().await;
            let row = self.row(id).await?;
            Self::expect(&row, seen)?;
            self.keys.set_publisher_hash(id, &KeyHash::of(&key)).await?;
            // The row is written too: a new key is a change a reader must see as a new revision.
            self.repo.put(&row).await?;
        }
        let seen = self.generation(id);
        relay.stop_sender(id).await;
        self.finish_sender(id, Some(seen)).await;
        Ok(key)
    }

    /// `rename`, only if the stream is still at the revision the caller saw (`None` = no check), compared inside the write lock.
    pub async fn rename_if(
        &self,
        id: ObjectId,
        name: &str,
        seen: Option<Revision>,
    ) -> Result<Stream> {
        let name = clean_name(name)?;
        let _w = self.repo.lock().await;
        let mut row = self.row(id).await?;
        Self::expect(&row, seen)?;
        row.name = name;
        self.repo.put(&row).await?;
        let view = self.stream_view(&row);
        self.emit(Event::Stream(view.clone()));
        Ok(view)
    }

    /// `delete`, only if the stream is still at the revision the caller saw (`None` = no check), compared inside the write lock.
    pub async fn delete_if(&self, id: ObjectId, seen: Option<Revision>) -> Result<()> {
        let relay = self.relay()?.clone();
        let _w = self.repo.lock().await;
        let row = self.row(id).await?;
        Self::expect(&row, seen)?;
        if let Some(rt) = self.rt().get_mut(&id) {
            rt.apply(StreamEvent::DeleteAsked).map_err(Error::Refused)?;
        }
        relay.forget(id).await;
        self.repo.delete(id).await?;
        let targets: Vec<ObjectId> = row.targets.iter().map(|t| t.id).collect();
        self.keys.forget_stream(id, &targets).await?;
        self.rt().remove(&id);
        for t in &row.targets {
            self.emit(Event::Removed(t.id));
        }
        self.emit(Event::Removed(id));
        Ok(())
    }

    /// `stop`, only if the stream is still at the revision the caller saw (`None` = no check), compared inside the write lock.
    pub async fn stop_if(&self, id: ObjectId, seen: Option<Revision>) -> Result<Stream> {
        let row = {
            let _w = self.repo.lock().await;
            let row = self.row(id).await?;
            Self::expect(&row, seen)?;
            row
        };
        self.cancel_check(id);
        let seen = self.generation(id);
        self.relay()?.stop_sender(id).await;
        self.finish_sender(id, Some(seen)).await;
        self.finish_check(id).await;
        Ok(self.stream_view(&row))
    }
}

#[async_trait]
impl Streams for StreamService {
    async fn get(&self, id: ObjectId) -> Result<Option<Stream>> {
        Ok(self.repo.get(id).await?.map(|r| self.stream_view(&r)))
    }

    async fn list(&self, cursor: Option<&Cursor>) -> Result<Page<Stream>> {
        let start = cursor.and_then(|c| c.0.parse::<usize>().ok()).unwrap_or(0);
        let all = self.repo.all().await?;
        let items: Vec<_> = all
            .iter()
            .skip(start)
            .take(self.page.get())
            .map(|r| self.stream_view(r))
            .collect();
        let end = start + items.len();
        let next = (end < all.len()).then(|| Cursor(end.to_string()));
        Ok(Page { items, next })
    }

    async fn status(&self, id: ObjectId) -> Result<Status> {
        self.status_inner(id).await
    }

    async fn targets(&self, stream: ObjectId) -> Result<Vec<Target>> {
        let row = self.row(stream).await?;
        Ok(row
            .targets
            .iter()
            .map(|t| self.target_view(stream, t))
            .collect())
    }

    async fn create(&self, name: &str) -> Result<Created> {
        let name = clean_name(name)?;
        self.relay()?;
        let key = keys::generate()?;
        let row = StreamRow {
            id: ObjectId::new(),
            name,
            recording: false,
            revision: 0,
            targets: vec![],
        };
        {
            let _w = self.repo.lock().await;
            self.repo.put(&row).await?;
            self.keys
                .set_publisher_hash(row.id, &KeyHash::of(&key))
                .await?;
        }
        let stream = self.stream_view(&row);
        self.emit(Event::Stream(stream.clone()));
        Ok(Created {
            ingest_url: stream.ingest_url.clone(),
            stream,
            publisher_key: key,
        })
    }

    async fn rotate_key(&self, id: ObjectId) -> Result<Secret> {
        self.rotate_key_if(id, None).await
    }
    async fn rename(&self, id: ObjectId, name: &str) -> Result<Stream> {
        self.rename_if(id, name, None).await
    }
    async fn delete(&self, id: ObjectId) -> Result<()> {
        self.delete_if(id, None).await
    }
    async fn stop(&self, id: ObjectId) -> Result<Stream> {
        self.stop_if(id, None).await
    }

    async fn set_recording(&self, id: ObjectId, on: bool) -> Result<Stream> {
        let relay = self.relay()?.clone();
        if on && !relay.can_record() {
            return not_possible("recording.start");
        }
        let row = {
            let _w = self.repo.lock().await;
            let mut row = self.row(id).await?;
            row.recording = on;
            self.repo.put(&row).await?;
            row
        };
        if self
            .rt()
            .get(&id)
            .is_some_and(super::runtime::StreamRt::is_live)
        {
            relay.set_recording(id, on).await;
        }
        let view = self.stream_view(&row);
        self.emit(Event::Stream(view.clone()));
        Ok(view)
    }

    async fn add_target(
        &self,
        stream: ObjectId,
        name: &str,
        url: &str,
        key: &str,
    ) -> Result<Target> {
        self.add_target_if(stream, name, url, key, None).await
    }
    async fn edit_target(&self, id: ObjectId, name: &str, url: &str) -> Result<Target> {
        self.edit_target_inner(id, name, url).await
    }
    async fn set_target_key(&self, id: ObjectId, key: &str) -> Result<Target> {
        self.set_target_key_inner(id, key).await
    }
    async fn set_target_enabled(&self, id: ObjectId, enabled: bool) -> Result<Target> {
        self.set_target_enabled_inner(id, enabled).await
    }
    async fn remove_target(&self, id: ObjectId) -> Result<()> {
        self.remove_target_inner(id).await
    }
    async fn check(&self, stream: ObjectId) -> Result<Vec<CheckResult>> {
        self.check_inner(stream).await
    }
}
