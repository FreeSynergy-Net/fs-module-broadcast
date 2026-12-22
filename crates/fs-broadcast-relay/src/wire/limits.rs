//! The chunk and AMF bounds of the engine, built from our profile limits.
//!
//! Pattern: Builder (the engine's own `for_profile` presets, replaced field by field from [`Limits`]) - every bound comes from the
//! profile (data with floors), none from the crate. One place for both the ingest (server) and the egress (client) session.

use broadcast_core::Profile;
use rtmp_runtime::amf0::Amf0Limits;
use rtmp_runtime::chunk::ChunkLimits;

use crate::config::Limits;

/// The chunk reassembly bounds of `lim`.
pub(crate) fn chunk_of(lim: &Limits) -> ChunkLimits {
    ChunkLimits::for_profile(Profile::Server)
        .with_max_chunk_size(lim.max_chunk)
        .with_max_message_len(u32::try_from(lim.max_message).unwrap_or(u32::MAX))
        .with_max_csids(lim.max_csids)
        .with_max_in_progress_bytes(lim.max_in_progress_bytes)
}

/// The AMF0 bounds of `lim`.
pub(crate) fn amf_of(lim: &Limits) -> Amf0Limits {
    Amf0Limits::for_profile(Profile::Server)
        .with_max_depth(lim.max_amf_depth)
        .with_max_values(lim.max_amf_values)
}
