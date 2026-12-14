# fs-module-broadcast

The broadcast module: a broadcast (a live stream) is an event with a source, a stored work or a live input, and targets. The relay, server and core code of the old program fs-broadcast moves here, by responsibility; targets such as stream services are connection packages.

## Status

Working version, only lightly tested, may change. Stage 1 of the move (MB-4) is a plain move of the code of the old program fs-broadcast (v0.0.2 66b71768 + test fix edec2f29) into four crates:

- `fs-broadcast-module`: the kinds and rules (stream and target states, refusals, URL value objects) and the ports `Relay`, `Gate`, `RecordingSink`, `Streams`.
- `fs-broadcast-store`: the ports over a private store without an activity log, and the port `KeyStore` (publisher-key hashes and target keys never go into logged objects, logs, errors or exports).
- `fs-broadcast-relay`: RTMP in, RTMP/RTMPS out, FLV recording, frames untouched. A security crate (sockets, TLS, hostile input); it was moved whole with its tests.
- `fs-broadcast-service`: the module as a service (forms rows and single-record, a first set of commands). The publisher key is not delivered yet, so a created stream cannot be published to yet.

Only the module's own relay is a target; real targets (stream services) come later as connection packages, after the vault review. The test with a real ffmpeg publisher is skipped when `TEST_FS_BROADCAST_NO_FFMPEG` is set. See CHECKLIST.md for what is open.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
