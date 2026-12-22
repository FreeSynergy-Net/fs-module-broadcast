//! RTMP on the wire, over `rtmp-runtime`'s sans-I/O sessions.
//!
//! Pattern: Adapter - the engine does handshake, chunking and commands; these files add the sockets, the timeouts and the
//! limits (our profile, never the crate's defaults), and keep every payload as it came.

mod client;
mod dial;
mod limits;
mod tls;

pub use client::{Client, Opened};
pub use dial::{DialFailure, Dialer};
pub(crate) use limits::{amf_of, chunk_of};
pub use tls::Tls;

use tokio::io::{AsyncRead, AsyncWrite};

/// Anything we can speak RTMP over: a TCP stream or a TLS stream.
pub trait Duplex: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Duplex for T {}
