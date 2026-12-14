//! What the broadcast module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! owner, ports and private data folder). The wait for the person "me" is the shell's (`serve_late`), not the module's.

#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_rpc::{ServerIdentity, Start};

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::BroadcastService;

/// The broadcast module as a service. It has no sample of its own and never starts without its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct BroadcastModule;

impl ModuleService for BroadcastModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module broadcast (forms rows, single-record; commands stream.list, stream.get, stream.create, stream.rename, stream.stop, stream.delete, target.add); the actor is the connection.",
        )
    }
}

impl DoorStart for BroadcastModule {
    type Doors = BroadcastService;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start).await
    }
}
