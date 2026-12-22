//! The state of one sender connection and what it does with each event of the RTMP engine.
//!
//! Pattern: State machine over `rtmp-runtime`'s `ServerSession` (sans-I/O: bytes in, answers and events out).
//! The gate-before-forward rule (M6): the engine accepts `publish` itself (the stream key is NEVER handed to
//! it), so the answers of the call that contains `Publish` are HELD until OUR gate has said yes; nothing of a
//! connection is forwarded before, and on a refusal nothing is written and the connection is cut. While the
//! gate decides, the connection reads nothing more, so at most one read buffer is held, and the wait is
//! bounded by the publish deadline of the profile. Media after `publish`, on the published stream only, goes
//! to the hub as a `Frame`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use fs_broadcast_module::ObjectId;
use rtmp_runtime::server::{ServerEvent, ServerSession};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::OwnedSemaphorePermit;

use super::flv::FlvTags;
use super::path::parse;
use super::publishing::Publishing;
use crate::error::WireError;
use crate::live::Attach;
use crate::relay::Shared;
use crate::task::CancelToken;

pub struct Conn<'a> {
    pub shared: &'a Arc<Shared>,
    pub io: &'a mut TcpStream,
    pub cancel: CancelToken,
    pub session: ServerSession,
    pub flv: FlvTags,
    pub publishing: Option<Publishing>,
    /// The connection's place among the limited ones, held until it has published.
    pub permit: Option<OwnedSemaphorePermit>,
    /// When the publish must have been accepted.
    pub deadline: Instant,
    /// The last input completed something (an answer or an event): bytes that only trickle in do not count as life.
    pub progressed: bool,
}

pub async fn write(io: &mut TcpStream, bytes: &[u8], stall: Duration) -> Result<(), WireError> {
    tokio::time::timeout(stall, io.write_all(bytes))
        .await
        .map_err(|_| WireError::Timeout)??;
    Ok(())
}

impl Conn<'_> {
    /// How long a write may take: until the sender has published, the deadline applies to it too.
    fn write_limit(&self) -> Duration {
        let stall = self.shared.cfg.limits.write_stall;
        if self.publishing.is_some() {
            stall
        } else {
            stall.min(self.deadline.saturating_duration_since(Instant::now()))
        }
    }

    async fn send(&mut self, bytes: &[u8]) -> Result<(), WireError> {
        if bytes.is_empty() {
            return Ok(());
        }
        let stall = self.write_limit();
        write(self.io, bytes, stall).await
    }

    /// The bytes just read, in order. `Ok(false)` ends the connection cleanly.
    pub async fn input(&mut self, data: &[u8]) -> Result<bool, WireError> {
        let session = &mut self.session;
        // The engine never panics on garbage; a panic is still only this connection's end.
        let (out, events) =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| session.handle_data(data)))
                .map_err(|_| WireError::Protocol)?
                .map_err(|_| WireError::Protocol)?;
        self.progressed = !out.is_empty() || !events.is_empty();
        let mut held = Some(out);
        for event in events {
            match event {
                ServerEvent::Publish {
                    app, stream_key, ..
                } => {
                    if self.publishing.is_some() {
                        return Err(WireError::Protocol);
                    }
                    // Our gate decides; its answer is bounded by the publish deadline. No answer is written before.
                    let wait = self.deadline.saturating_duration_since(Instant::now());
                    let attached = match parse(&app, &stream_key) {
                        Some((id, key)) => tokio::time::timeout(wait, self.attach(id, &key))
                            .await
                            .map_err(|_| WireError::Timeout)?,
                        None => None,
                    };
                    // A refusal is a cut: nothing is written, nothing is forwarded.
                    let Some(p) = attached else {
                        return Ok(false);
                    };
                    self.publishing = Some(p);
                    self.permit = None;
                    if let Some(out) = held.take() {
                        self.send(&out).await?;
                    }
                }
                ServerEvent::Media { flv } => {
                    if let Some(p) = &self.publishing {
                        let frame = self.flv.frame(&flv)?;
                        p.live.hub.publish(p.serial, frame);
                    }
                }
                ServerEvent::Eof => return Ok(false),
                _ => {}
            }
        }
        if let Some(out) = held.take() {
            self.send(&out).await?;
        }
        Ok(true)
    }

    async fn attach(&self, id: ObjectId, key: &str) -> Option<Publishing> {
        let grant = self.shared.gate.authorize(id, key).await?;
        for _ in 0..3 {
            let live = self.shared.live_for(id, &grant.name).await;
            match live.attach(key, self.cancel.clone()).await {
                Ok(t) => {
                    return Some(Publishing {
                        live,
                        serial: t.serial,
                        armed: true,
                    });
                }
                Err(Attach::Ended) => self.shared.remove_live(&live).await,
                Err(Attach::Refused) => return None,
            }
        }
        None
    }
}
