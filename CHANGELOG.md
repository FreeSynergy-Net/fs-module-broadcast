# Changelog

Version = tag.

## Unreleased

Working version, only lightly tested, may change.

- Changed (AI-assisted by Claude Sonnet 5.5): `FolderSink` makes the recording folder with mode 0700 and each recording file with mode 0600 on Unix (a recording is the person's own material); row in `tests/folder_mode.rs`.

- Changed (breaking, untagged; AI-assisted by Claude Sonnet 5.5): `RelayConfig::advertise(host)` is replaced by `RelayConfig::front(Front)`; `Front::new(host, port)` checks a DNS name or IP address and a non-zero port, the profile gets an optional `[front]` table (`host`, `port`; none shipped). With a front senders are told `rtmps://host:port/live` (the scheme is a floor in code); without one the loopback address is told as `rtmp://`. Rows in `tests/addresses.rs` and `tests/profile.rs`.

- Added (AI-assisted by Claude Sonnet 5.5): the limit `pre_auth_bytes` of the relay profile (shipped 64 KiB, floor 256 KiB, a profile may only tighten): the most bytes one connection may send before its `publish` is accepted; over it the connection ends (`WireError::Limit`). Rows in `tests/limits.rs` and `tests/profile.rs`.

- The test of an informational connect status before the answer to `connect` ignores case: a refusal code written in lower case is still a refusal (card of Advisor4; AI-assisted by Claude Sonnet 5.5).
- Slice (c) of the `rml_rtmp` replacement (AI-assisted by Claude Sonnet 5.5): the egress client runs on `rtmp-runtime`'s `ClientSession` (handshake, chunking, `connect`, `createStream` and `publish` by the engine, our limits as profile data); the old own wire files are gone. Changed (behaviour): script data (`onMetaData`) goes out at timestamp 0 (the engine has no timestamp for it; before it carried the frame's own time); the relay's clock for audio and video is unchanged and never goes back. A `NetConnection.Connect.*` status that is no refusal before the answer to `connect` is ignored, as before. The note that a key travels readable is given only once `connect` was accepted, as before.
- Slices (a) and (b) of the `rml_rtmp` replacement (user decision 22.12.2026, Advisor4 pick): the ingest of the relay runs on `rtmp-runtime` 0.14.2 (exact pin, no tokio feature, `forbid(unsafe_code)`) and `broadcast-core` 0.1.2; the handshake, chunking, commands and acknowledgements are the engine's, every bound is OUR profile (new data with floors in `data/relay-profile.toml`: `max_csids`, `max_in_progress_bytes`, `max_amf_depth`, `max_amf_values`; `max_chunk`, `max_message`, `max_amf` are mapped onto the engine's limits). `rml_rtmp` stays for the egress client and the test helper until slices (c) and (d); it leaves `Cargo.toml` in the last one.
- The stream key stays in OUR gate: the engine never sees it. The answers of the call that contains `publish` are held until the gate says yes; on a refusal nothing is written and the connection is cut.
- Changed (behaviour): a refused `publish` (wrong key, unknown stream, a second publish on one connection) is CUT without `NetStream.Publish.BadName` (before: that answer, then the cut). An unauthorized client sees only the answers to `connect` and `createStream`, never `Publish.Start`.
- Changed (behaviour): a peer that only trickles bytes is cut at the idle timeout as before, but the clock now restarts on a completed message or answer, not on every byte (same result as before, said here because the reader changed).
- Changed (behaviour): the handshake answers only after C0 and C1 are both in (before: after the first byte); a client that sends C0 alone gets nothing until the rest arrives.
- Media enters through ONE bounded conversion (`src/ingest/flv.rs`): the engine emits one FLV tag per message; types 8, 9, 18 only, the size field must match the bytes and stay under the message limit, the timestamp is 24 bits plus the extension byte. The RTMP data message `@setDataFrame` + `onMetaData` comes out of the engine in the FLV script form; the wrapper is put back so targets and the recording see the wire form as before (a sender that sent `onMetaData` without the wrapper now has it too).
