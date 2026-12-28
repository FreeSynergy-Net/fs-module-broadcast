//! One sender's connection.
//!
//! Pattern: Adapter over `rtmp-runtime`'s `ServerSession` (handshake, chunking, commands and media in one
//! sans-I/O engine whose limits are OUR profile, never the crate's defaults). This file adds the socket,
//! the read buffer, the deadlines and the idle timeout; `conn.rs` holds the gate-before-forward rule.
//! Limits, deadlines and panics end this connection only.

use std::time::Instant;

use broadcast_core::Profile;
use rtmp_runtime::server::{RtmpServerConfig, ServerLimits, ServerSession};
use tokio::io::AsyncReadExt;

use crate::wire::{amf_of, chunk_of};
use tokio::net::TcpStream;
use tokio::sync::OwnedSemaphorePermit;

use std::sync::Arc;

use super::conn::Conn;
use super::flv::FlvTags;
use super::publishing::Publishing;
use crate::config::Limits;
use crate::error::WireError;
use crate::relay::Shared;
use crate::task::CancelToken;

/// Serve one connection until it ends; tell the live stream if the sender was its current one.
pub async fn serve(shared: Arc<Shared>, mut io: TcpStream, permit: OwnedSemaphorePermit) {
    let _ = io.set_nodelay(true);
    let cancel = CancelToken::default();
    let mut publishing = None;
    let run = run(&shared, &mut io, cancel.clone(), &mut publishing, permit);
    let outcome = tokio::select! {
        r = run => r,
        () = cancel.cancelled() => Ok(()),
    };
    if let Err(e) = outcome {
        tracing::debug!("sender connection ended: {e}");
    }
    if let Some(p) = publishing {
        p.release().await;
    }
}

/// The engine's configuration: every bound comes from the profile (data with floors), none from the crate.
fn config_of(lim: &Limits) -> RtmpServerConfig {
    let limits = ServerLimits::for_profile(Profile::Server)
        .with_chunk(chunk_of(lim))
        .with_amf0(amf_of(lim))
        .with_max_command_len(lim.max_amf);
    RtmpServerConfig::for_profile(Profile::Server).with_limits(limits)
}

/// The bytes read at once (and so the most one connection can hold while our gate decides).
const READ_BUFFER: usize = 32 * 1024;

async fn run(
    shared: &Arc<Shared>,
    io: &mut TcpStream,
    cancel: CancelToken,
    publishing: &mut Option<Publishing>,
    permit: OwnedSemaphorePermit,
) -> Result<(), WireError> {
    let lim = shared.cfg.limits;
    let deadline = Instant::now() + lim.publish_deadline;
    let mut c = Conn {
        shared,
        io,
        cancel,
        session: ServerSession::new(config_of(&lim)),
        flv: FlvTags::new(lim.max_message),
        publishing: publishing.take(),
        permit: Some(permit),
        deadline,
        progressed: false,
    };
    let result = serve_bytes(&mut c, deadline).await;
    *publishing = c.publishing.take();
    result
}

async fn serve_bytes(c: &mut Conn<'_>, deadline: Instant) -> Result<(), WireError> {
    let lim = c.shared.cfg.limits;
    let (mut buf, mut last_message) = (vec![0u8; READ_BUFFER], Instant::now());
    let mut before_publish = 0usize;
    loop {
        let now = Instant::now();
        let idle = lim
            .idle_timeout
            .saturating_sub(now.duration_since(last_message));
        let wait = if c.publishing.is_some() {
            idle
        } else {
            // Until it has published, the handshake and the commands all fit in the publish deadline.
            idle.min(deadline.saturating_duration_since(now))
        };
        if wait.is_zero() {
            return Err(WireError::Timeout);
        }
        let n = match tokio::time::timeout(wait, c.io.read(&mut buf)).await {
            Ok(Ok(0)) => return Err(WireError::Closed),
            Ok(Ok(n)) => n,
            Ok(Err(_)) => return Err(WireError::Io),
            Err(_) => return Err(WireError::Timeout),
        };
        if let Some(p) = &c.publishing {
            p.live.hub.count_in(n);
        } else {
            // Until its `publish` is accepted a peer may send only the handshake and its commands: the bytes it may send are bounded.
            before_publish = before_publish.saturating_add(n);
            if before_publish > lim.pre_auth_bytes {
                return Err(WireError::Limit);
            }
        }
        if !c.input(&buf[..n]).await? {
            return Ok(());
        }
        // Only a completed message or answer is life: a peer that trickles bytes is cut off at the idle timeout.
        if c.progressed {
            last_message = Instant::now();
        }
    }
}
