//! Our RTMP publishing client.
//!
//! Pattern: Adapter over `rtmp-runtime`'s `ClientSession` (handshake, chunking, `connect`, `createStream` and `publish` in one sans-I/O
//! state machine whose limits are OUR profile, never the crate's defaults). This file adds the socket, the deadlines and the outbox, so
//! a read never has to write in the middle of a select. Media goes out exactly as it came. The far end's own words are never kept: an
//! `Error` event is only a yes or a no. Deviation: none.

use std::time::Duration;

use broadcast_core::Profile;
use rtmp_runtime::client::{ClientEvent, ClientLimits, ClientSession, RtmpClientConfig};
use rtmp_runtime::flv::PublishMessage;
use rtmp_runtime::ids::Timestamp;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::Duplex;
use super::limits::{amf_of, chunk_of};
use crate::config::Limits;
use crate::error::WireError;
use crate::frame::{Frame, Kind};

/// How [`Client::open`] ended, when the connection itself held.
pub enum Opened {
    /// The far end accepted `publish`: media may flow.
    Ready(Box<Client>),
    /// `connect` was accepted and no key was given, so nothing more was asked (the connection is dropped).
    ConnectOnly,
    /// An explicit no to `connect`.
    ConnectRefused,
    /// An explicit no to `createStream` or `publish`.
    PublishRefused,
}

/// How [`Client::open`] failed, and whether the far end had accepted `connect` before (a key is only sent after that).
pub struct OpenFailure {
    pub error: WireError,
    pub connected: bool,
}

/// One RTMP connection as the publishing side.
pub struct Client {
    io: Box<dyn Duplex>,
    session: ClientSession,
    buf: Vec<u8>,
    outbox: Vec<u8>,
    refused: bool,
    stall: Duration,
}

/// The bytes read at once.
const READ_BUFFER: usize = 16 * 1024;

/// A `NetConnection.Connect.*` status that is no refusal (a refusal ends in `Rejected`, `Failed`, `InvalidApp`, `AppShutdown` or `Closed`; the
/// comparison ignores case, so a refusal written in lower case is still a refusal).
fn is_news(code: &str) -> bool {
    let code = code.to_ascii_lowercase();
    code.starts_with("netconnection.connect.")
        && !["rejected", "failed", "invalidapp", "appshutdown", "closed"]
            .iter()
            .any(|refusal| code.ends_with(refusal))
}

fn protocol<E>(_: E) -> WireError {
    WireError::Protocol
}

impl Client {
    /// Handshake, `connect`, and (with a key) `createStream` and `publish`. The whole opening has one deadline.
    pub async fn open(
        io: Box<dyn Duplex>,
        limits: Limits,
        app: &str,
        tc_url: &str,
        key: Option<&str>,
    ) -> Result<Opened, OpenFailure> {
        let engine = ClientLimits::for_profile(Profile::Server)
            .with_chunk(chunk_of(&limits))
            .with_amf0(amf_of(&limits));
        let mut config = RtmpClientConfig::for_profile(Profile::Server).with_limits(engine);
        config.app = app.into();
        config.tc_url = Some(tc_url.into());
        config.stream_key = key.unwrap_or_default().into();
        let mut session = ClientSession::new(config);
        let first = session.start();
        let client = Self {
            io,
            session,
            buf: vec![0; READ_BUFFER],
            outbox: first,
            refused: false,
            stall: limits.write_stall,
        };
        let deadline = limits.handshake_timeout + limits.answer_timeout * 3;
        let mut connected = false;
        let done =
            tokio::time::timeout(deadline, client.opening(key.is_some(), &mut connected)).await;
        match done {
            Ok(Ok(opened)) => Ok(opened),
            Ok(Err(error)) => Err(OpenFailure { error, connected }),
            Err(_) => Err(OpenFailure {
                error: WireError::Timeout,
                connected,
            }),
        }
    }

    async fn opening(mut self, with_key: bool, connected: &mut bool) -> Result<Opened, WireError> {
        self.flush().await?;
        loop {
            for event in self.step().await? {
                match event {
                    ClientEvent::Connected { .. } => {
                        *connected = true;
                        if !with_key {
                            return Ok(Opened::ConnectOnly);
                        }
                    }
                    ClientEvent::Publishing => {
                        self.flush().await?;
                        return Ok(Opened::Ready(Box::new(self)));
                    }
                    // An `onStatus` that merely informs (a `NetConnection.Connect.*` code that is no refusal) before the answer to
                    // `connect` is not a no: the engine reports every status that is not `Publish.Start` as an error, we judge the code.
                    ClientEvent::Error { code, .. } if !*connected && is_news(&code) => {}
                    ClientEvent::Error { .. } => {
                        return Ok(if *connected {
                            Opened::PublishRefused
                        } else {
                            Opened::ConnectRefused
                        });
                    }
                    ClientEvent::Closed => return Err(WireError::Closed),
                    _ => {}
                }
            }
            self.flush().await?;
        }
    }

    /// Read bytes, feed the engine, queue what it answers. Cancel-safe up to the read; the rest does not wait.
    async fn step(&mut self) -> Result<Vec<ClientEvent>, WireError> {
        let n = self.io.read(&mut self.buf).await?;
        if n == 0 {
            return Err(WireError::Closed);
        }
        let (out, events) = self.session.handle_data(&self.buf[..n]).map_err(protocol)?;
        self.outbox.extend(out);
        Ok(events)
    }

    /// Wait for bytes and read them. Cancel-safe. Look at the result with [`Client::take_error`].
    pub async fn read_step(&mut self) -> Result<(), WireError> {
        for event in self.step().await? {
            match event {
                ClientEvent::Error { .. } => self.refused = true,
                ClientEvent::Closed => return Err(WireError::Closed),
                _ => {}
            }
        }
        Ok(())
    }

    /// Write what is waiting (acks, pongs).
    pub async fn flush(&mut self) -> Result<(), WireError> {
        if self.outbox.is_empty() {
            return Ok(());
        }
        let out = std::mem::take(&mut self.outbox);
        self.io.write_all(&out).await?;
        self.io.flush().await?;
        Ok(())
    }

    /// Whether the far end said no since the last look.
    pub fn take_error(&mut self) -> bool {
        std::mem::take(&mut self.refused)
    }

    /// Send one frame, untouched, with its timestamp. Returns the bytes written.
    pub async fn send_frame(&mut self, f: &Frame) -> Result<u64, WireError> {
        let at = Timestamp::from_millis(f.timestamp);
        let bytes = match f.kind {
            Kind::Audio => self.session.send_audio(at, &f.payload),
            Kind::Video => self.session.send_video(at, &f.payload),
            Kind::Data => self
                .session
                .send_publish_message(&PublishMessage::Metadata(f.payload.to_vec())),
        }
        .map_err(protocol)?;
        let n = bytes.len() as u64;
        self.outbox.extend(bytes);
        self.flush().await?;
        Ok(n)
    }

    /// Say goodbye politely. Errors do not matter.
    pub async fn close(&mut self) {
        if let Ok(bytes) = self.session.close_publish() {
            self.outbox.extend(bytes);
            let _ = tokio::time::timeout(self.stall, self.flush()).await;
        }
        let _ = self.io.shutdown().await;
    }
}

#[cfg(test)]
mod tests {
    use super::is_news;

    #[test]
    fn an_informational_connect_status_is_news_and_a_refusal_is_not_whatever_its_case() {
        assert!(is_news("NetConnection.Connect.Chatty"));
        assert!(is_news("netconnection.connect.chatty"));
        for refusal in [
            "NetConnection.Connect.Rejected",
            "netconnection.connect.rejected",
            "NetConnection.Connect.INVALIDAPP",
            "NetStream.Publish.BadName",
        ] {
            assert!(!is_news(refusal), "{refusal}");
        }
    }
}
