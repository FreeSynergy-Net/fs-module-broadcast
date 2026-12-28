//! Settings of the relay.
//!
//! Pattern: Builder — `RelayConfig::new()` has safe defaults; `with_*` methods change one thing. The
//! hooks that only tests may use are behind the `test-hooks` feature. There is no way to switch off
//! certificate checking.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use fs_broadcast_module::RecordingSink;

use crate::front::Front;
use crate::profile::{QUEUE_BYTES_CEILING, RelayProfile};

/// Limits against slow, silent or hostile peers.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Largest chunk size a peer may announce.
    pub max_chunk: u32,
    /// Largest message accepted.
    pub max_message: usize,
    /// Time allowed for the handshake.
    pub handshake_timeout: Duration,
    /// A sender that sends nothing for this long is treated as dropped.
    pub idle_timeout: Duration,
    /// A write that makes no progress for this long ends the connection to a target.
    pub write_stall: Duration,
    /// Time allowed for TCP and TLS.
    pub connect_timeout: Duration,
    /// Time allowed for an answer to a command.
    pub answer_timeout: Duration,
    /// Largest command message (AMF) accepted; nested values are parsed recursively.
    pub max_amf: usize,
    /// Connections accepted at once.
    pub max_connections: usize,
    /// Time from connecting to a accepted `publish`.
    pub publish_deadline: Duration,
    /// Time a closing recording may take before it is cut off.
    pub recorder_finish: Duration,
    /// Most chunk streams a sender may have open at once (a flood of chunk stream ids stops here).
    pub max_csids: usize,
    /// Most bytes of unfinished messages held across all chunk streams of one sender.
    pub max_in_progress_bytes: usize,
    /// Deepest nesting of an AMF command a sender may send.
    pub max_amf_depth: usize,
    /// Most values in one AMF command.
    pub max_amf_values: usize,
    /// Most bytes one connection may send before its `publish` is accepted (handshake and commands only).
    pub pre_auth_bytes: usize,
}

impl Default for Limits {
    /// The limits of the shipped profile (`data/relay-profile.toml`).
    fn default() -> Self {
        RelayProfile::standard().limits()
    }
}

/// Everything a host can set.
#[derive(Clone)]
pub struct RelayConfig {
    pub(crate) bind: SocketAddr,
    pub(crate) limits: Limits,
    pub(crate) grace: Duration,
    pub(crate) retry_min: Duration,
    pub(crate) retry_max: Duration,
    pub(crate) queue_bytes: usize,
    pub(crate) record_queue_bytes: usize,
    pub(crate) sink: Option<Arc<dyn RecordingSink>>,
    pub(crate) extra_roots: Vec<Vec<u8>>,
    pub(crate) front: Option<Front>,
}

impl Default for RelayConfig {
    fn default() -> Self {
        let pacing = RelayProfile::standard().pacing();
        Self {
            bind: SocketAddr::from(([127, 0, 0, 1], 0)),
            limits: Limits::default(),
            grace: fs_broadcast_module::Profile::standard().grace(),
            retry_min: pacing.retry_min,
            retry_max: pacing.retry_max,
            queue_bytes: pacing.queue_bytes,
            record_queue_bytes: pacing.record_queue_bytes,
            sink: None,
            extra_roots: Vec::new(),
            front: RelayProfile::standard().front(),
        }
    }
}

impl RelayConfig {
    /// Defaults: loopback, an OS-chosen port, no recording sink.
    pub fn new() -> Self {
        Self::default()
    }
    /// Where to listen. The default is `127.0.0.1` on a port the OS picks. Ingest is plain RTMP, so only a loopback address is
    /// accepted (`RtmpRelay::start` refuses any other with [`StartError::NotLoopback`]): a TLS front on the same machine forwards to
    /// loopback and its address goes into [`front`](Self::front).
    #[must_use]
    pub fn bind(mut self, addr: SocketAddr) -> Self {
        self.bind = addr;
        self
    }
    /// The TLS front that forwards to the relay: senders are told `rtmps://<front host>:<front port>/live`; without a front the loopback
    /// address is told as `rtmp://`, and nothing beyond loopback is ever told as plain `rtmp://`.
    #[must_use]
    pub fn front(mut self, front: Front) -> Self {
        self.front = Some(front);
        self
    }
    /// Limits against slow, silent or hostile peers.
    #[must_use]
    pub fn limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }
    /// Pauses between tries to reach a lost target: grow from `min` to `max`, with jitter.
    #[must_use]
    pub fn retry(mut self, min: Duration, max: Duration) -> Self {
        self.retry_min = min;
        self.retry_max = max.max(min);
        self
    }
    /// Bytes queued per target before frames are dropped up to the next keyframe; never above the floor of the profile.
    #[must_use]
    pub fn queue_bytes(mut self, bytes: usize) -> Self {
        self.queue_bytes = bytes.clamp(1, QUEUE_BYTES_CEILING);
        self
    }
    /// Where recordings go.
    #[must_use]
    pub fn sink(mut self, sink: Arc<dyn RecordingSink>) -> Self {
        self.sink = Some(sink);
        self
    }
    /// Test only: a shorter time for `interrupted`.
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn grace_for_tests(mut self, grace: Duration) -> Self {
        self.grace = grace;
        self
    }
    /// Test only: trust one more root certificate (DER), next to the built-in roots.
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn trust_root_for_tests(mut self, der: Vec<u8>) -> Self {
        self.extra_roots.push(der);
        self
    }
}
