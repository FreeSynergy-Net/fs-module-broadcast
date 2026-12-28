//! `Front`: the TLS front that senders reach the relay through.
//!
//! Pattern: Value Object - a checked host name or address and a port. Ingest is plain RTMP on loopback, so a front on the same machine
//! terminates TLS and forwards to the relay; senders are told the front's address, and its scheme is `rtmps` (a floor in code, never data).

use std::net::IpAddr;

use crate::profile::ProfileError;

/// The scheme senders are told with a front. A floor in code: nothing but `rtmps` is advertised beyond loopback.
const SCHEME: &str = "rtmps";

/// The host name or address and the port of the TLS front.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Front {
    host: String,
    port: u16,
}

impl Front {
    /// A front at `host` and `port`; refused if the host is empty, too long, or not a DNS name or an IP address (no scheme, path, port or
    /// blank in it), or the port is zero.
    ///
    /// # Errors
    /// [`ProfileError::Nonsense`] naming `front`.
    pub fn new(host: impl Into<String>, port: u16) -> Result<Self, ProfileError> {
        let host = host.into();
        if port == 0 || !fit(&host) {
            return Err(ProfileError::Nonsense("front"));
        }
        Ok(Self { host, port })
    }

    /// The ingest address senders are told: `rtmps://host:port/live`.
    pub(crate) fn ingest_base(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        format!("{SCHEME}://{host}:{}/live", self.port)
    }
}

/// An IP address, or a DNS name of labels of letters, digits and hyphens (a label neither starts nor ends with a hyphen).
fn fit(host: &str) -> bool {
    if host.parse::<IpAddr>().is_ok() {
        return true;
    }
    host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}
