---
doc-type: mutation-evidence
issue: 2902
package: torrust-tracker-core
status: completed
measured-utc: 2026-11-30T17:18:19Z
---

# Tracker Core Mutation Evidence

This is a bounded mutation-testing assessment for Issue #2902. The package has 361 generated mutants; the sample
below is the 128 mutants of the files the slices S4 and S5 worked on (the keys, the whitelist, the torrents, the announce
and scrape handlers). It is not a package score, a coverage target or a CI gate. The slices S1 to S5 also ran
hand-made named mutants for every file, recorded in the plans of [test-refactor-plans](test-refactor-plans/README.md);
those, not this tool run, found the survivors that led to new tests.

## Configuration

```text
RUSTFLAGS="--cap-lints=warn" cargo mutants \
  --package torrust-tracker-core \
  --all-features \
  --file '**/tracker-core/src/announce_handler.rs' \
  --file '**/tracker-core/src/scrape_handler.rs' \
  --file '**/tracker-core/src/torrent/**' \
  --file '**/tracker-core/src/authentication/**' \
  --file '**/tracker-core/src/whitelist/**' \
  --timeout 120 \
  --no-times \
  --output .tmp/2902-mutants.out \
  -- --lib
```

`cargo-mutants 27.0.0`, stable Rust 1.100.0. The run used the S5 branch at the commit
`test(tracker-core): [#2902] pin the wiring of the tracker core container` (the `develop` tip at `58155c853` plus the
S5 commits up to it). That is the tree before the zero-case test described under Missed; the retest of the
`count_peerless_torrents` mutants ran on the tree that contains that test. The baseline run without mutations ran the library unit tests of
the package and passed; doc tests and the integration test were not part of the run. The `.tmp` output is a
git-ignored working-session artifact. `--cap-lints=warn` follows the #1348 lesson (the workspace denies `unused`, which
would turn replaced bodies into unviable mutants).

## Results

128 mutants tested: **92 caught, 2 missed, 0 timeout, 34 unviable.** One missed mutant was then killed by a new test
(below); the other is recorded as a decision.

| File | Caught | Missed | Unviable |
| --- | ---: | ---: | ---: |
| `announce_handler.rs` | 8 | 0 | 6 |
| `scrape_handler.rs` | 1 | 0 | 2 |
| `authentication/handler.rs` | 4 | 0 | 5 |
| `authentication/key/mod.rs` | 4 | 0 | 2 |
| `authentication/key/peer_key.rs` | 12 | 0 | 7 |
| `authentication/key/repository/in_memory.rs` | 5 | 0 | 1 |
| `authentication/key/repository/persisted.rs` | 3 | 0 | 1 |
| `authentication/service.rs` | 4 | 0 | 0 |
| `torrent/manager.rs` | 5 | 1 | 0 |
| `torrent/persisted_downloads.rs` | 6 | 0 | 2 |
| `torrent/repository/in_memory.rs` | 17 | 1 | 4 |
| `torrent/services.rs` | 3 | 0 | 3 |
| `whitelist/authorization.rs` | 6 | 0 | 0 |
| `whitelist/manager.rs` | 3 | 0 | 0 |
| `whitelist/repository/in_memory.rs` | 7 | 0 | 0 |
| `whitelist/repository/persisted.rs` | 4 | 0 | 0 |
| `whitelist/setup.rs` | 0 | 0 | 1 |

### Missed

1. `torrent/repository/in_memory.rs:198`: replace `InMemoryTorrentRepository::count_peerless_torrents` with `1`. The
   test of row 40 that counts peerless torrents expected exactly 1, so a method that always returned 1 passed it. A
   test of the zero case was added (`it_should_count_no_peerless_torrents_when_every_torrent_has_peers`); the
   mutants returning 0 and 1 were run again and both are caught. The hand-made sweep of row 40 had killed only the
   mutant that returns 0.
2. `torrent/manager.rs:117`: replace `TorrentsManager::log_aggregate_swarm_metadata` with `()`. The function only writes
   two `tracing::info!` lines. No test captures log output, and the plan of row 41 decided that the log arguments (lines
   120 to 123 and 131 to 132) are not worth a log-capturing harness. No production behavior changes. Selected
   action: none; recorded in `lessons.md`.

### Unviable

All 34 failed to build; none is a lint failure (see the configuration). The reasons, read from the per-mutant logs:

| Reason | Mutants | Examples |
| --- | ---: | --- |
| The replaced return type has no `Default` implementation (`E0277`) | 27 | the constructors of the handlers and lookups (`new_public`, `PersistedDownloads::enabled`), `assign_ip_address_to_peer` (`IpAddr`), the `KeysHandler` methods returning `Ok(Default::default())`, `generate_key`, `Key::random`, `Key::from_str`, `InMemoryTorrentRepository::get` |
| The generated replacement names a type that is not in scope (`E0433`) | 4 | the four `PeerKey::expiry_time` replacements (`Some(DateTime::new())` and its siblings) |
| A `const fn` cannot call the non-const `Default::default()` (`E0015`) | 2 | the replacements of `PeersWanted::only` and `PeersWanted::from_client_request`, which are `const fn` |
| The operator replacement is not valid in a let chain | 1 | the `&&` of `assign_ip_address_to_peer` replaced by the other boolean operator |

These are behavior-changing mutants the tool could not try. They are covered instead by the hand-made named
mutants of the plans, which were written to compile (for example the peer address assignment mutants A15-A17 of the
announce plan, which replace the `&&` the tool could not, and the field-swap mutants of the torrent services S1-S12),
and by the other mutants caught in the same functions.

## Scope And Limitations

- The tool generates only function-body and operator replacements. It cannot reach the decisions the plans pinned by
  hand: wiring of the container, the cutoff arithmetic of the torrents manager, the policy of the announce data or
  the shared-repository checks. The container and the `databases/`, `statistics/` and error files were not part of this
  sample; their hand-made mutants are in the plans of rows 1 to 27 and 44.
- No score target and no CI gate. The 92 caught mutants show that the tests react to the replacements the tool can build;
  they do not measure test quality.

## Follow-Up

None selected. The surviving log-only mutant is recorded in `lessons.md`.
