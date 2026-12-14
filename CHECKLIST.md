# Checklist: fs-module-broadcast

Idea: module-broadcast = a Broadcast event (source + targets); the relay/server/core code MOVES in from the legacy program fs-broadcast.

These are the open items for this repo.

- [ ] MB-4: MOVE the relay and core code of fs-broadcast into this module (code and tests move; fs-broadcast gets "replaced by"); the own relay is the only target for now - stage 1 is on branch unreviewed/mb4-core-move (four crates, moved from fs-broadcast v0.0.2 66b71768 + test fix edec2f29, main 9efcbf0d); open: review, landing, then fs-broadcast gets "replaced by"
- [x] licence files like the sibling repos (2026-12-14)


## MB-4 stage 1: open items

- [ ] Retire `streaming.capnp` (draft 0.1, no consumer; the module serves its own commands, the kinds become type descriptions): a card in the contract repo fs-kernel-interfaces; no file of it lives here.
- [ ] WATCH `rml_rtmp` 0.8 (unreleased since 2023-04-29): it stays behind the own trait of the relay; because it parses hostile input in a security crate, check a maintained alternative BEFORE V1 and keep the hostile and race tests as the guard.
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
- [ ] Before the first tag: refuse or warn on a bind address that is not loopback unless a TLS front is in place
- [ ] Before the first tag: the door and the command log never record the arguments of `target.add` (it carries the target key as an argument): mark the argument secret and add a test row beside the key-privacy test
- [ ] Before V1: a budget for wrong publisher keys per source; recording size caps and file mode 0600; one deadline per target exchange; bounds on live streams and targets; the remaining code defaults of the relay as profile data
- [ ] Before V1: full test and full review of the relay with mutants (security module)

- [ ] Windows runner: install ffmpeg and ffprobe in the Windows check (a step in the generated windows caller, data of the blueprint) so that the three ffmpeg tests of the relay (through the relay to two more relays and a recording, AV1 as enhanced RTMP, a target added while live) run there; until then they are skipped with a visible note on Windows only

- [ ] Before the first tag: the one-time publisher key may be read only by a person in person (the read carries the audience of people in person), never consumed or seen by an AI or a module seat acting for the owner; add a test row
- [ ] The memory bounds `queue_bytes` and `record_queue_bytes` of the relay pacing have no ceiling yet: put them under the tighten-only floors of the relay profile
- [ ] After CN-1: a platform channel or mailing list as a broadcast TARGET kind (one more kind behind the target trait, limits as a profile per `CONTRACT-connection.md`; plan `PLAN-cooperation-platforms.md` rev 9)

Prepared with the help of an AI assistant (Claude).
