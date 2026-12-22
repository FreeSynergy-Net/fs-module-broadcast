# Checklist: fs-module-broadcast

Idea: module-broadcast = a Broadcast event (source + targets); the relay/server/core code MOVES in from the legacy program fs-broadcast.

These are the open items for this repo.

- [x] 22.12. MB-4: MOVE the relay and core code of fs-broadcast into this module (code and tests move; fs-broadcast gets "replaced by"); the own relay is the only target for now - stage 1 is on branch unreviewed/mb4-core-move (four crates, moved from fs-broadcast v0.0.2 66b71768 + test fix edec2f29, main 9efcbf0d); open: review, landing, then fs-broadcast gets "replaced by" (landed on main: 5363aa4 is an ancestor of origin/main; fs-broadcast still has to get "replaced by")
- [x] licence files like the sibling repos (2026-12-14)


## MB-4 stage 1: open items

- [ ] Retire `streaming.capnp` (draft 0.1, no consumer; the module serves its own commands, the kinds become type descriptions): a card in the contract repo fs-kernel-interfaces; no file of it lives here.
- [ ] DECIDED (user, 22.12.2026), PICKED (Advisor4, 22.12.): replace `rml_rtmp` 0.8 (no release since 2023-04-29, no maintained fork) by `rtmp-runtime` 0.14.2 (fishloa/rust-broadcast; `#![forbid(unsafe_code)]`, sans-I/O, MIT OR Apache-2.0, typed caller-set limits ChunkLimits and Amf0Limits); fallback `kodecs-rtmp` 0.4.2; `rtmp-rs` and `xiu` are out. Spike on a branch, both SECURITY rows on its head. Musts: M1 default-features = false, no tokio feature, exact pin `=0.14.2`, only the relay crate names it, behind the relay trait; M2 our limits are data with floors in our wrapper, mapped onto ChunkLimits and Amf0Limits (never the crate's defaults), incl. max_in_progress_bytes and max_csids per connection; M3 cargo-deny green for rtmp-runtime and its broadcast-common, broadcast-core, broadcast-net (licences), grep those three for unsafe and report the count (Advisor4 reads any line not behind forbid(unsafe)); M4 the existing hostile and race tests stay UNCHANGED and green, plus three new rows (a chunk-size announcement above the ceiling is refused; a message_len above the limit is consumed and not buffered; csid flooding stops at max_csids); M5 the handshake randomness comes from the OS source behind our port if the crate lets the caller pass the bytes (say what it does). SCOPE (read 22.12., corrects the first guess): rml_rtmp is named in ingest/{conn,session}.rs AND the whole EGRESS client side wire/{amf,client,handshake,link,mod,reader,reply}.rs (the relay also pushes to targets as an RTMP client) plus the test helpers tests/common/{raw,raw_ext,sink_serve,status}.rs and hostile_media.rs, places.rs. The data model differs: rml_rtmp hands raw RTMP messages (type, timestamp, payload) that the hub fans out as frames; `rtmp-runtime`'s ServerSession does handshake, chunking and commands itself and emits FLV tag bytes (`Media { flv }`, header prefix on the first), and publish acceptance is decided by its config (`with_expected_stream_key`), not by an async gate call per request (our gate authorizes app path + key through the store): so the spike must (a) turn FLV tags into our Frame (kind, timestamp, payload) at ONE place, (b) keep the gate's refusal (the crate would accept `publish` first, we then cut the connection: the refusal text and timing differ, say so in the rows), (c) use its ClientSession for the targets. Estimate: a package of its own (several days), not a one-hour swap.
- [ ] K1 before V1: a cargo-fuzz target over our wrapper's handshake and ingest.
- [ ] K2 later: WHIP (`str0m`) and SRT (`srt-tokio`), each behind the same ingest trait, each with its own SECURITY rows.
- [ ] The vault door replaces the backing of `KeyStore` (today `UnloggedKeyStore`, one key book in a private store without an activity log); no vault tag before M1-M6.
- [ ] Only the module's own relay is a target; no real target (stream service) before the vault review (cut M3).
- [ ] Stage 2 after fs-kernel-types 0.1.13: the kind `BroadcastEvent` (a broadcast is an event with a source and targets), the licence check `may(Distribute)`, the media kinds.
- [ ] The relay is a security crate (sockets, TLS, hostile input): ONE normal Opus review before landing; full test, full review and mutation tests before V1 (CLAUDE.md section 4, hard limit 2).
- [x] Publisher-key delivery (2026-12-14): `stream.create` and the new `stream.rotate-key` hand the key to the owner once, as the value `publisher-key` of the first read of the form `single-record` (held in memory only, never in the answer text, never stored); test `delivery_tests` (create, publish with the key, second read empty, rotate, no file holds the key). Card: a restart before the owner read the key forgets it (then rotate); a dedicated secret field type in the form contract would show it as a secret in the frontend.
- [ ] More commands in the service: `stream.check`, recording on/off, target edit/key/enable/remove (the store already offers them; key rotation is done, 2026-12-14).
- [x] `expect` is compared and the revision bumped inside the store lock (2026-12-14): `rename_if`, `delete_if`, `stop_if`, `rotate_key_if`, `add_target_if`; `Error::Conflict` names the current revision; tests `cas` (20 rounds of two concurrent writers, one wins, one conflicts, no lost update).
- [x] Defaults as data (2026-12-14): the relay `Limits` and `RelayConfig` defaults (`data/relay-profile.toml`), `INTERRUPT_GRACE` and the page size 100 (`data/profile.toml`) are read from shipped TOML; the floors (the legacy limits) stay in code and a profile can only tighten them (tests `profile`).
- [ ] Still code defaults: the name limit (200 characters), the key limit (1024), the 2 KiB address limit, the feed buffer (256), the relay's TLS and protocol constants; a profile for the settings module (the permit/settings profile store) replaces the file profile later, nothing picks its own profile.
- [ ] The rows (names, addresses) are in the private unlogged store as in the legacy; decide whether they move into logged AS2 objects (only the secrets must stay out of the log).
- [ ] `Streams`/`Gate` implementation lives in the store crate (`StreamService`); cut the gate and the runtime state into their own objects when the module kinds of stage 2 arrive.
- [ ] The capnp dependencies of the legacy server, client and bin are dropped with the move (fs-broadcast-server, -client, -simple and -bin are not moved: programs hold no code, CLAUDE.md section 12).
- [ ] Upgrades named in MB-0 (dependency candidates of the legacy checklist) are re-checked on the pinned set of this repo; the dev `[patch]` block of the workspace goes before any release.
- [ ] Release caller and `semver` workflow like the siblings once the packages are published; the Windows job (`windows.yml`) is on from the start.
- [ ] Windows: the relay test `tests/windows.rs` and the Windows job must be green (first run on the CI).

- [ ] Before the first tag (review of the relay): small chunk and message limits until publishing is accepted (today a 16 MiB reserve per connection before authentication, times 64 connections)
- [x] 22.12. Before the first tag: refuse or warn on a bind address that is not loopback unless a TLS front is in place (done: `RtmpRelay::start` refuses any bind but loopback with `StartError::NotLoopback`; a TLS front on the same machine forwards to loopback and its name goes into `advertise`; a front on another machine, RTMPS ingest and the scheme and port the front advertises are a card at the relay; the plain hop from a front to the relay stays on the machine)
- [ ] Before the first tag: with a front, the advertised ingest address is the front's (scheme rtmps fixed in code as a floor, the front's host and port as data in the relay profile `[front] host, port`; without `[front]` the loopback address is told); kit rows: the advertised address uses rtmps with a front, and nothing beyond loopback is advertised as rtmp://
- [ ] Before the first tag: the door and the command log never record the arguments of `target.add` (it carries the target key as an argument): mark the argument secret and add a test row beside the key-privacy test (card at fs-kernel-interfaces, carried by C6 after a design with C4: a `secret` flag on a command parameter plus a kit row; check first whether the typed-secret contract and the forms `secret` parameter already cover it; this line stays open until then)
- [ ] Before V1: a budget for wrong publisher keys per source; recording size caps and file mode 0600; one deadline per target exchange; bounds on live streams and targets; the remaining code defaults of the relay as profile data
- [ ] Before V1: full test and full review of the relay with mutants (security module)

- [ ] Windows runner: install ffmpeg and ffprobe in the Windows check (a step in the generated windows caller, data of the blueprint) so that the three ffmpeg tests of the relay (through the relay to two more relays and a recording, AV1 as enhanced RTMP, a target added while live) run there; until then they are skipped with a visible note on Windows only

- [ ] Before the first tag: the one-time publisher key may be read only by a person in person (the read carries the audience of people in person), never consumed or seen by an AI or a module seat acting for the owner; add a test row
- [x] 22.12. The memory bounds `queue_bytes` and `record_queue_bytes` of the relay pacing have no ceiling yet: put them under the tighten-only floors of the relay profile (done: tighten-only ceilings 8 MiB and 64 MiB in profile.rs, the builder clamps)
- [ ] After CN-1: a platform channel or mailing list as a broadcast TARGET kind (one more kind behind the target trait, limits as a profile per `CONTRACT-connection.md`; plan `PLAN-cooperation-platforms.md` rev 9)

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. A restart before the owner reads the publisher key forgets it, so the owner must rotate
- [ ] 21.12. Before the first tag: small chunk and message limits, because today 16 MiB is reserved per connection before authentication, times 64 connections
- [ ] 21.12. Before the first tag: the door and command log must not record the arguments of target.add (the target key) · Mark the argument secret and add a test row beside the key-privacy test.
- [ ] 21.12. Before the first tag: the one-time publisher key may be read only by a person in person · Never consumed or seen by an AI or by a module seat acting for the owner; add a test row.
- [ ] 21.12. Broadcast gates before its tag · pre-auth limits, non-loopback bind, the door argument secrecy, the person key read in person, queue floors
- [ ] 21.12. Broadcast module · Module landed; relay work and the platform target card still open (started)
- [ ] 21.12. Broadcast platform card · card 359c856 needs a row for landing; the next checklist commit fixes the date prefix and the wording of the contract file names (started)
- [ ] 21.12. Decide whether names and addresses move from the private unlogged store into logged AS2 objects (secrets stay out of the log) (decision needed)
- [ ] 21.12. Drop the capnp dependencies of the legacy server, client and binary with the move · The legacy binaries fs-broadcast-server, -client, -simple and -bin are not moved (programs hold no code).
- [ ] 21.12. More service commands: stream.check, recording on and off, target edit, key, enable and remove · Key rotation is done; the store already offers the rest.
- [ ] 21.12. Only the module's own relay is a target for now; no real stream service before the vault review (cut M3) (decision needed)
- [ ] 21.12. Platform channel or mailing list as a broadcast target · One more kind behind the target trait, limits as a profile, after the common connection base exists
- [ ] 21.12. Question: four-crate split right, relay moved whole, service re-cut to module handlers (decision needed)
- [ ] 21.12. queue_bytes and record_queue_bytes of the relay pacing get a ceiling under the tighten-only floors of the relay profile
- [ ] 21.12. Re-check the upgrades named in MB-0 on the pinned set; the dev [patch] block goes before any release
- [ ] 21.12. Remaining code defaults: name limit (200 characters), key limit (1024), address limit (2 KiB), feed buffer (256), relay TLS and protocol constants · Move them into the settings profile store later.
- [ ] 21.12. Retire or keep the draft streaming contract file · Draft with no other consumer; card to retire or reduce to the kinds (decision needed)
- [ ] 21.12. Secret field type in the form contract, so the frontend shows the publisher key as a secret · Waits for the form contract change.
- [ ] 21.12. Secrets: legacy secret file in the store, or behind the vault door from the start (decision needed)
- [ ] 21.12. Source tag or main head for the move · Tag v0.0.2 versus main commit; differs only by a checklist commit (decision needed)
- [ ] 21.12. Stage 2: the kind BroadcastEvent (a broadcast is an event with a source and targets), the licence check may(Distribute), and the media kinds · Waits for fs-kernel-types 0.1.13.
- [ ] 21.12. Stream keys must not sit in the versioned store · Target keys and the publisher-key hash go behind one key store port with a private unlogged backing; never in object history, logs or exports; a test row checks no key text appears
- [ ] 21.12. Streams and Gate implementation lives in the store crate; cut gate and runtime state into their own objects with stage 2
- [ ] 21.12. The vault door replaces the backing of KeyStore (today an unlogged key book) · No vault tag before M1 to M6.
- [ ] 21.12. Who may stream behind a gate port · The publisher-key check of the streaming ingest stays behind the module's gate port; the relay only asks it
- [ ] 21.12. Windows runner: install ffmpeg and ffprobe in the Windows check, so the three ffmpeg relay tests run there · Today they are skipped on Windows with a visible note; the step belongs in the generated Windows caller.
- [ ] 21.12. Windows: the relay test tests/windows.rs and the Windows job must be green on the first CI run
