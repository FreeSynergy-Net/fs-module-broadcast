//! `RelayProfile`: the numbers of the relay, as data.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as `data/relay-profile.toml` and is read by code. The limits
//! against hostile peers are security floors: a profile may only tighten them (smaller or shorter), never weaken them; the floors
//! are the numbers below and stay in code (CLAUDE.md 7a.10). The tuning (`pacing`) must only be sensible (not zero, max at least min).

use std::time::Duration;

use serde::Deserialize;

use crate::config::Limits;
use crate::front::Front;

const STANDARD: &str = include_str!("../data/relay-profile.toml");

/// The most bytes a profile may let the relay queue per target before frames are dropped (the shipped default; a profile may only lower it).
pub(crate) const QUEUE_BYTES_CEILING: usize = 8 * 1024 * 1024;
/// The most bytes a profile may let the relay queue for one recording (the shipped default; a profile may only lower it).
pub(crate) const RECORD_QUEUE_BYTES_CEILING: usize = 64 * 1024 * 1024;

/// Why a profile is not accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    /// The text is not a profile (the cause is not quoted).
    #[error("the profile could not be read")]
    Unreadable,
    /// A value is zero or makes no sense.
    #[error("the profile names a value that makes no sense for {0}")]
    Nonsense(&'static str),
    /// A limit is weaker than the floor of the code.
    #[error("the profile is weaker than the floor for {0}")]
    WeakerThanFloor(&'static str),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLimits {
    max_chunk: u32,
    max_message: usize,
    handshake_timeout_secs: u64,
    idle_timeout_secs: u64,
    write_stall_secs: u64,
    connect_timeout_secs: u64,
    answer_timeout_secs: u64,
    max_amf: usize,
    max_connections: usize,
    publish_deadline_secs: u64,
    recorder_finish_secs: u64,
    max_csids: usize,
    max_in_progress_bytes: usize,
    max_amf_depth: usize,
    max_amf_values: usize,
    pre_auth_bytes: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPacing {
    retry_min_secs: u64,
    retry_max_secs: u64,
    queue_bytes: usize,
    record_queue_bytes: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    limits: RawLimits,
    pacing: RawPacing,
    front: Option<RawFront>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFront {
    host: String,
    port: u16,
}

/// The tuning of the relay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pacing {
    pub retry_min: Duration,
    pub retry_max: Duration,
    pub queue_bytes: usize,
    pub record_queue_bytes: usize,
}

/// The limits and the tuning of the relay.
#[derive(Clone, Debug)]
pub struct RelayProfile {
    limits: Limits,
    pacing: Pacing,
    front: Option<Front>,
}

impl RelayProfile {
    /// The shipped default profile.
    ///
    /// # Panics
    /// Never for a build that passes its tests: the shipped file is checked by them.
    pub fn standard() -> Self {
        Self::from_toml(STANDARD).expect("the shipped profile is valid")
    }

    /// A profile from TOML text; refused if a value makes no sense or a limit is weaker than its floor.
    pub fn from_toml(text: &str) -> Result<Self, ProfileError> {
        let raw: Raw = toml::from_str(text).map_err(|_| ProfileError::Unreadable)?;
        let l = &raw.limits;
        let secs = Duration::from_secs;
        // (name, the value, the floor): a limit above its floor is weaker. The floors are the limits of the legacy relay.
        let checks: [(&'static str, u64, u64); 16] = [
            ("max_chunk", u64::from(l.max_chunk), 16 * 1024 * 1024),
            ("max_message", l.max_message as u64, 16 * 1024 * 1024),
            ("handshake_timeout_secs", l.handshake_timeout_secs, 10),
            ("idle_timeout_secs", l.idle_timeout_secs, 30),
            ("write_stall_secs", l.write_stall_secs, 60),
            ("connect_timeout_secs", l.connect_timeout_secs, 10),
            ("answer_timeout_secs", l.answer_timeout_secs, 10),
            ("max_amf", l.max_amf as u64, 8 * 1024),
            ("max_connections", l.max_connections as u64, 64),
            ("publish_deadline_secs", l.publish_deadline_secs, 10),
            ("recorder_finish_secs", l.recorder_finish_secs, 10),
            ("max_csids", l.max_csids as u64, 64),
            (
                "max_in_progress_bytes",
                l.max_in_progress_bytes as u64,
                32 * 1024 * 1024,
            ),
            ("max_amf_depth", l.max_amf_depth as u64, 16),
            ("max_amf_values", l.max_amf_values as u64, 1024),
            ("pre_auth_bytes", l.pre_auth_bytes as u64, 256 * 1024),
        ];
        for (name, value, floor) in checks {
            if value == 0 {
                return Err(ProfileError::Nonsense(name));
            }
            if value > floor {
                return Err(ProfileError::WeakerThanFloor(name));
            }
        }
        let p = &raw.pacing;
        if p.retry_min_secs == 0 || p.retry_max_secs < p.retry_min_secs {
            return Err(ProfileError::Nonsense("retry"));
        }
        if p.queue_bytes == 0 || p.record_queue_bytes == 0 {
            return Err(ProfileError::Nonsense("queue_bytes"));
        }
        if p.queue_bytes > QUEUE_BYTES_CEILING {
            return Err(ProfileError::WeakerThanFloor("queue_bytes"));
        }
        if p.record_queue_bytes > RECORD_QUEUE_BYTES_CEILING {
            return Err(ProfileError::WeakerThanFloor("record_queue_bytes"));
        }
        let front = raw.front.map(|f| Front::new(f.host, f.port)).transpose()?;
        Ok(Self {
            front,
            limits: Limits {
                max_chunk: l.max_chunk,
                max_message: l.max_message,
                handshake_timeout: secs(l.handshake_timeout_secs),
                idle_timeout: secs(l.idle_timeout_secs),
                write_stall: secs(l.write_stall_secs),
                connect_timeout: secs(l.connect_timeout_secs),
                answer_timeout: secs(l.answer_timeout_secs),
                max_amf: l.max_amf,
                max_connections: l.max_connections,
                publish_deadline: secs(l.publish_deadline_secs),
                recorder_finish: secs(l.recorder_finish_secs),
                max_csids: l.max_csids,
                max_in_progress_bytes: l.max_in_progress_bytes,
                max_amf_depth: l.max_amf_depth,
                max_amf_values: l.max_amf_values,
                pre_auth_bytes: l.pre_auth_bytes,
            },
            pacing: Pacing {
                retry_min: secs(p.retry_min_secs),
                retry_max: secs(p.retry_max_secs),
                queue_bytes: p.queue_bytes,
                record_queue_bytes: p.record_queue_bytes,
            },
        })
    }

    /// The TLS front senders reach the relay through, if the profile names one.
    pub fn front(&self) -> Option<Front> {
        self.front.clone()
    }

    /// The limits against slow, silent or hostile peers.
    pub const fn limits(&self) -> Limits {
        self.limits
    }

    pub(crate) const fn pacing(&self) -> Pacing {
        self.pacing
    }
}
