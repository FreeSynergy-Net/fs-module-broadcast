//! `UnloggedKeyStore`: the `KeyStore` on a private store without an activity log.
//!
//! Pattern: Repository over `UnloggedObjects` — all secrets are ONE object (a key book) in a store the host keeps
//! apart from the hub and from logged data; writes that read first are serialised by a lock. The vault door replaces
//! this backing later (card in CHECKLIST.md). Nothing here touches the activity log.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use fs_broadcast_module::{ObjectId, Result, Secret};
use fs_objects::traits::UnloggedObjects;
use fs_objects::{Envelope, StoredObject};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::error::Mapped;
use crate::keystore::{KeyHash, KeyStore};

const BOOK_TYPE: &str = "LiveStreamKeyBook";
const CONTENT_TYPE: &str = "application/vnd.freesynergy.streaming-keys+json";
const BOOK_ID: &str = "0194f2a0-0000-7000-8000-4b455942474b";

/// The content of the one stored object. Its text is never printed.
#[derive(Default, Serialize, Deserialize)]
struct KeyBook {
    publisher: BTreeMap<String, String>,
    targets: BTreeMap<String, String>,
}

/// The keys of one module instance, in a private unlogged store.
pub struct UnloggedKeyStore {
    store: Arc<dyn UnloggedObjects>,
    lock: Mutex<()>,
}

impl UnloggedKeyStore {
    /// A key book in `store`, which must be kept apart from the hub and from logged data.
    pub fn new(store: Arc<dyn UnloggedObjects>) -> Self {
        Self {
            store,
            lock: Mutex::new(()),
        }
    }

    fn book_id() -> ObjectId {
        BOOK_ID.parse().expect("the book id is a constant UUIDv7")
    }

    async fn read(&self) -> Result<KeyBook> {
        match self.store.read_unlogged(Self::book_id()).await.mapped()? {
            Some(obj) => serde_json::from_value(obj.content).mapped(),
            None => Ok(KeyBook::default()),
        }
    }

    async fn write(&self, book: &KeyBook) -> Result<()> {
        let mut env = Envelope::new(BOOK_TYPE, "keys");
        env.id = Self::book_id();
        let obj = StoredObject::new(env, CONTENT_TYPE, serde_json::to_value(book).mapped()?);
        self.store.put_unlogged(obj).await.mapped()
    }
}

#[async_trait]
impl KeyStore for UnloggedKeyStore {
    async fn publisher_hash(&self, stream: ObjectId) -> Result<Option<KeyHash>> {
        Ok(self
            .read()
            .await?
            .publisher
            .get(&stream.to_string())
            .cloned()
            .map(KeyHash::from_stored))
    }

    async fn set_publisher_hash(&self, stream: ObjectId, hash: &KeyHash) -> Result<()> {
        let _w = self.lock.lock().await;
        let mut book = self.read().await?;
        book.publisher
            .insert(stream.to_string(), hash.stored().to_string());
        self.write(&book).await
    }

    async fn target_key(&self, target: ObjectId) -> Result<Option<Secret>> {
        Ok(self
            .read()
            .await?
            .targets
            .get(&target.to_string())
            .cloned()
            .map(Secret::new))
    }

    async fn set_target_key(&self, target: ObjectId, key: Option<&Secret>) -> Result<()> {
        let _w = self.lock.lock().await;
        let mut book = self.read().await?;
        match key {
            Some(k) => book
                .targets
                .insert(target.to_string(), k.expose().to_string()),
            None => book.targets.remove(&target.to_string()),
        };
        self.write(&book).await
    }

    async fn forget_stream(&self, stream: ObjectId, targets: &[ObjectId]) -> Result<()> {
        let _w = self.lock.lock().await;
        let mut book = self.read().await?;
        book.publisher.remove(&stream.to_string());
        for t in targets {
            book.targets.remove(&t.to_string());
        }
        self.write(&book).await
    }
}
