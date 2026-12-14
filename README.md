# fs-module-broadcast

The broadcast module: a broadcast (a live stream) is an event with a source, a stored work or a live input, and targets. The relay, server and core code of the old program fs-broadcast moves here, by responsibility; targets such as stream services are connection packages.

## Status

Working version, only lightly tested, may change. Stage 1 of the move (MB-4) is a plain move of the code of the old program fs-broadcast (v0.0.2 66b71768 + test fix edec2f29) into four crates:

- `fs-broadcast-module`: the kinds and rules (stream and target states, refusals, URL value objects) and the ports `Relay`, `Gate`, `RecordingSink`, `Streams`.
- `fs-broadcast-store`: the ports over a private store without an activity log, and the port `KeyStore` (publisher-key hashes and target keys never go into logged objects, logs, errors or exports).
- `fs-broadcast-relay`: RTMP in, RTMP/RTMPS out, FLV recording, frames untouched. A security crate (sockets, TLS, hostile input); it was moved whole with its tests.
- `fs-broadcast-service`: the module as a service (forms rows and single-record, commands stream.list/get/create/rename/stop/delete/rotate-key and target.add). The publisher key of a new or rotated stream is handed over once, as the value `publisher-key` of the first read of the stream, and never again.

The numbers (relay limits, grace time, page size) are data in `data/*.toml`; the hard limits against hostile peers are floors in code that a profile can only tighten. Changes to a stream take the revision the caller saw and are compared inside the store's lock.

Known gaps: only some commands exist (no check, recording or target edit commands yet); a restart before the owner read the key forgets it (rotate then); the rows (names, addresses) are in the private store without an activity log, only the secrets must stay out of it; some smaller limits are still code defaults.

Only the module's own relay is a target; real targets (stream services) come later as connection packages, after the vault review. The test with a real ffmpeg publisher is skipped when `TEST_FS_BROADCAST_NO_FFMPEG` is set. See CHECKLIST.md for what is open.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
