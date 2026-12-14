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
- [ ] Publisher-key delivery: `stream.create` and key rotation must hand the key to the owner once (a secret field of the form, never an answer text); today the service does not deliver it, so a created stream cannot be published to yet.
- [ ] More commands in the service: key rotation, `stream.check`, recording on/off, target edit/key/enable/remove (the store already offers them).
- [ ] `expect` is checked before the change; make it one step inside the store lock (compare-and-set).
- [ ] Defaults as data (CLAUDE.md 7a.10): the relay `Limits` and `RelayConfig` defaults, `INTERRUPT_GRACE`, the page size of `Streams::list` (100) and the name limits stay code defaults of the legacy; ship them as a profile.
- [ ] The rows (names, addresses) are in the private unlogged store as in the legacy; decide whether they move into logged AS2 objects (only the secrets must stay out of the log).
- [ ] `Streams`/`Gate` implementation lives in the store crate (`StreamService`); cut the gate and the runtime state into their own objects when the module kinds of stage 2 arrive.
- [ ] The capnp dependencies of the legacy server, client and bin are dropped with the move (fs-broadcast-server, -client, -simple and -bin are not moved: programs hold no code, CLAUDE.md section 12).
- [ ] Upgrades named in MB-0 (dependency candidates of the legacy checklist) are re-checked on the pinned set of this repo; the dev `[patch]` block of the workspace goes before any release.
- [ ] Release caller and `semver` workflow like the siblings once the packages are published; the Windows job (`windows.yml`) is on from the start.
- [ ] Windows: the relay test `tests/windows.rs` and the Windows job must be green (first run on the CI).

Prepared with the help of an AI assistant (Claude).
