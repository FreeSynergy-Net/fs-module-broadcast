//! Compare-and-set: the revision is compared and bumped in one critical section, so of two writers who saw the same revision one wins
//! and the other gets `Conflict` with the current revision; nothing is lost.

mod common;

use std::sync::Arc;

use fs_broadcast_module::{Error, Revision, Streams};
use fs_broadcast_store::StreamService;
use fs_objects::TursoStore;

async fn service() -> Arc<StreamService> {
    let store = Arc::new(
        TursoStore::open_with(":memory:", fs_objects::testing::options())
            .await
            .unwrap(),
    );
    let service = StreamService::new(store);
    assert!(service.attach(Arc::new(common::Quiet)));
    service
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_writers_who_saw_the_same_revision_one_wins_and_one_conflicts() {
    for round in 0..20 {
        let service = service().await;
        let id = service.create("start").await.unwrap().stream.id;
        let seen = service.revision(id).await.unwrap();
        let (a, b) = (service.clone(), service.clone());
        let (ra, rb) = tokio::join!(
            tokio::spawn(async move { a.rename_if(id, "from a", Some(seen)).await }),
            tokio::spawn(async move { b.rename_if(id, "from b", Some(seen)).await }),
        );
        let (ra, rb) = (ra.unwrap(), rb.unwrap());
        let now = service.revision(id).await.unwrap();
        assert_eq!(
            now,
            Revision::read(seen.number() + 1),
            "round {round}: one write, not two"
        );
        let (won, lost) = match (ra, rb) {
            (Ok(w), Err(l)) | (Err(l), Ok(w)) => (w, l),
            other => panic!("round {round}: exactly one must win: {other:?}"),
        };
        assert!(
            matches!(lost, Error::Conflict(c) if c == now),
            "the conflict names the current revision"
        );
        let kept = service.get(id).await.unwrap().unwrap().name;
        assert_eq!(
            kept, won.name,
            "no lost update: the winner's name is what is stored"
        );
    }
}

#[tokio::test]
async fn a_stale_revision_is_refused_for_every_changing_call() {
    let service = service().await;
    let id = service.create("s").await.unwrap().stream.id;
    let old = service.revision(id).await.unwrap();
    service.rename_if(id, "t", Some(old)).await.unwrap();
    let now = service.revision(id).await.unwrap();
    assert!(now > old);
    assert!(
        matches!(service.rename_if(id, "u", Some(old)).await, Err(Error::Conflict(c)) if c == now)
    );
    assert!(matches!(service.stop_if(id, Some(old)).await, Err(Error::Conflict(c)) if c == now));
    assert!(
        matches!(service.rotate_key_if(id, Some(old)).await, Err(Error::Conflict(c)) if c == now)
    );
    assert!(matches!(
        service.add_target_if(id, "x", "rtmps://example.org/live", "", Some(old)).await,
        Err(Error::Conflict(c)) if c == now
    ));
    assert!(matches!(service.delete_if(id, Some(old)).await, Err(Error::Conflict(c)) if c == now));
    assert_eq!(
        service.revision(id).await.unwrap(),
        now,
        "a refused call changes nothing"
    );
    service.delete_if(id, Some(now)).await.unwrap();
}
