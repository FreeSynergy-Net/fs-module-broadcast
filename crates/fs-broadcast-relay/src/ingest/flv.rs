//! The one conversion of the ingest: an FLV tag of the RTMP engine into our `Frame`.
//!
//! Pattern: Adapter (`rtmp-runtime` hands one FLV tag per media event, the relay forwards `Frame`s).
//! It is bounded and strict: the first event carries the 13-byte FLV file header, every event is
//! exactly one tag (type 8, 9 or 18 only, the size field matching the bytes, not above the message
//! limit), the timestamp is the 24 low bits plus the extension byte. Anything else cuts the connection.

use bytes::Bytes;

use crate::error::WireError;
use crate::frame::{Frame, Kind};

/// The FLV file header (9 bytes) and the first `PreviousTagSize` (4 bytes).
const FILE_HEADER: usize = 13;
/// A tag header: type, size (3), timestamp (3), extension (1), stream id (3).
const TAG_HEADER: usize = 11;
/// The `PreviousTagSize` after a tag.
const TRAILER: usize = 4;

/// AMF0 string `onMetaData` and the AMF0 string `@setDataFrame` that wraps it on the RTMP wire.
const ON_META_DATA: &[u8] = &[
    2, 0, 10, b'o', b'n', b'M', b'e', b't', b'a', b'D', b'a', b't', b'a',
];
const SET_DATA_FRAME: &[u8] = &[
    2, 0, 13, b'@', b's', b'e', b't', b'D', b'a', b't', b'a', b'F', b'r', b'a', b'm', b'e',
];

/// Reads the media events of one connection, in order.
pub struct FlvTags {
    seen_header: bool,
    max_payload: usize,
}

impl FlvTags {
    /// `max_payload`: the largest tag payload accepted (the message limit of the profile).
    pub const fn new(max_payload: usize) -> Self {
        Self {
            seen_header: false,
            max_payload,
        }
    }

    /// The frame of one media event.
    ///
    /// # Errors
    /// `Protocol` for a missing header, an unknown type, a size that does not match the bytes or a truncated tag; `Limit` above the size limit.
    pub fn frame(&mut self, flv: &[u8]) -> Result<Frame, WireError> {
        let mut rest = flv;
        if !self.seen_header {
            if rest.len() < FILE_HEADER || &rest[..3] != b"FLV" {
                return Err(WireError::Protocol);
            }
            rest = &rest[FILE_HEADER..];
            self.seen_header = true;
        }
        if rest.len() < TAG_HEADER + TRAILER {
            return Err(WireError::Protocol);
        }
        let kind = Kind::from_type_id(rest[0]).ok_or(WireError::Protocol)?;
        let size = usize::from(rest[1]) << 16 | usize::from(rest[2]) << 8 | usize::from(rest[3]);
        if size > self.max_payload {
            return Err(WireError::Limit);
        }
        if rest.len() != TAG_HEADER + size + TRAILER {
            return Err(WireError::Protocol);
        }
        let ts = u32::from(rest[7]) << 24
            | u32::from(rest[4]) << 16
            | u32::from(rest[5]) << 8
            | u32::from(rest[6]);
        let body = &rest[TAG_HEADER..TAG_HEADER + size];
        // The engine turns the RTMP data message `@setDataFrame` + `onMetaData` into the FLV script form (`onMetaData` alone). The relay always
        // forwarded the RTMP wire form (targets expect the wrapper), so it is put back here, once: sender and target see the same bytes as before.
        let payload = if kind == Kind::Data && body.starts_with(ON_META_DATA) {
            let mut v = Vec::with_capacity(SET_DATA_FRAME.len() + body.len());
            v.extend_from_slice(SET_DATA_FRAME);
            v.extend_from_slice(body);
            Bytes::from(v)
        } else {
            Bytes::copy_from_slice(body)
        };
        Ok(Frame::new(kind, ts, payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(kind: u8, ts: u32, payload: &[u8]) -> Vec<u8> {
        let n = u32::try_from(payload.len()).unwrap();
        let mut v = vec![kind];
        v.extend_from_slice(&n.to_be_bytes()[1..]);
        v.extend_from_slice(&ts.to_be_bytes()[1..]);
        v.push(ts.to_be_bytes()[0]);
        v.extend([0, 0, 0]);
        v.extend_from_slice(payload);
        v.extend((n + 11).to_be_bytes());
        v
    }

    fn with_header(t: &[u8]) -> Vec<u8> {
        let mut v = b"FLV\x01\x05\0\0\0\x09\0\0\0\0".to_vec();
        v.extend_from_slice(t);
        v
    }

    #[test]
    fn the_first_event_has_the_header_and_the_timestamp_has_its_extension_byte() {
        let mut f = FlvTags::new(1024);
        let a = f
            .frame(&with_header(&tag(9, 0x0102_0304, &[0x17, 1, 0])))
            .unwrap();
        assert_eq!((a.kind, a.timestamp), (Kind::Video, 0x0102_0304));
        let b = f.frame(&tag(8, 5, &[0xaf, 1])).unwrap();
        assert_eq!((b.kind, b.timestamp, b.payload.len()), (Kind::Audio, 5, 2));
    }

    #[test]
    fn an_unknown_type_an_oversize_a_truncated_and_a_padded_tag_are_refused() {
        let mut f = FlvTags::new(8);
        let first = with_header(&tag(18, 0, &[2, 0, 1, b'x']));
        assert!(f.frame(&first).is_ok());
        assert!(
            matches!(f.frame(&tag(7, 0, &[1])), Err(WireError::Protocol)),
            "unknown type"
        );
        assert!(
            matches!(f.frame(&tag(9, 0, &[0; 9])), Err(WireError::Limit)),
            "oversize"
        );
        let mut cut = tag(9, 0, &[1, 2, 3]);
        cut.truncate(cut.len() - 5);
        assert!(
            matches!(f.frame(&cut), Err(WireError::Protocol)),
            "truncated"
        );
        let mut padded = tag(9, 0, &[1]);
        padded.push(0);
        assert!(
            matches!(f.frame(&padded), Err(WireError::Protocol)),
            "trailing byte"
        );
        assert!(
            matches!(
                FlvTags::new(8).frame(&tag(9, 0, &[1])),
                Err(WireError::Protocol)
            ),
            "no file header on the first event"
        );
    }

    #[test]
    fn the_script_form_gets_its_rtmp_wrapper_back_and_other_data_is_untouched() {
        let mut f = FlvTags::new(1024);
        let mut meta = ON_META_DATA.to_vec();
        meta.extend_from_slice(&[3, 0, 0, 9]);
        let a = f.frame(&with_header(&tag(18, 0, &meta))).unwrap();
        assert_eq!(&a.payload[..SET_DATA_FRAME.len()], SET_DATA_FRAME);
        assert_eq!(&a.payload[SET_DATA_FRAME.len()..], meta.as_slice());
        assert!(a.header, "still recognised as the metadata message");
        let other = f.frame(&tag(18, 0, &[2, 0, 1, b'x'])).unwrap();
        assert_eq!(other.payload.as_ref(), &[2, 0, 1, b'x']);
    }

    #[test]
    fn the_timestamp_wraps_with_its_32_bits_and_a_size_field_lying_is_refused() {
        let mut f = FlvTags::new(1024);
        let t = f.frame(&with_header(&tag(8, u32::MAX, &[1]))).unwrap();
        assert_eq!(t.timestamp, u32::MAX);
        let mut lie = tag(8, 0, &[1, 2]);
        lie[3] = 9;
        assert!(matches!(f.frame(&lie), Err(WireError::Protocol)));
    }
}
