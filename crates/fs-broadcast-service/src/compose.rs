//! The ONE way the broadcast module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the private data folder, the owner (ready, never asked for here) and who on a connection is a person come
//! from the composition root; no owner, a data folder that is not private or a store that fails make no module. The composition wires
//! module + store + `KeyStore` + the OWN relay (no real target is offered before the vault review). The rows and the key book are in one
//! private store without an activity log (`private.db` in the data folder); a vault door replaces the key backing later.

use std::io;
use std::sync::Arc;

use fs_broadcast_relay::{RelayConfig, RtmpRelay};
use fs_broadcast_store::StreamService;
use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_objects::traits::UnloggedObjects;
use fs_objects::{OpenOptions, TursoStore};
use fs_rpc::{Ports, Start, prepare_data_dir};

use crate::core::BroadcastCore;
use crate::service::BroadcastService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-broadcast-service";

/// The module over its private store `private.db` in [`Start::data`], with its own relay. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be made, the
/// store cannot be opened or the relay cannot listen.
pub async fn build(start: &Start) -> io::Result<BroadcastService> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let file = prepare_data_dir(start.data())?.join("private.db");
    let store = TursoStore::open_with(&file, OpenOptions::default().with_owner(me.clone()))
        .await
        .map_err(io::Error::other)?;
    let store: Arc<dyn UnloggedObjects> = Arc::new(store);
    let streams = StreamService::new(store);
    let relay = RtmpRelay::start(streams.clone(), RelayConfig::new())
        .await
        .map_err(io::Error::other)?;
    streams.attach(relay);
    Ok(build_over(streams, me, ports))
}

/// The module over streams (with a relay attached) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over(streams: Arc<StreamService>, me: PersonRef, ports: Ports) -> BroadcastService {
    let core = BroadcastCore::new(streams, Box::new(OwnerOnly::new(me)));
    BroadcastService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
