---
doc-type: issue-lessons
issue: 2902
package: torrust-tracker-core
---

# Tracker Core Testing Lessons

Candidate lessons collected while working on Issue #2902. Promoting any of them into `docs/testing/`, the
skills or a production change is a separate decision after this issue, per the
[subissue guidelines](../../open/1347-overhaul-packages-testing/subissue-spec-guidelines.md). The
[findings register](ISSUE.md#findings-register) holds each finding's text and owner; this file records the lesson
and the issue that owns the work.

## Follow-Up Candidates

| Source | Candidate | Evidence |
| --- | --- | --- |
| Finding F4, [whitelist plan](test-refactor-plans/whitelist-persisted-and-manager-tests.md) | Make the whitelist add and remove idempotent under concurrent identical calls. | Tracked as [#3052](https://github.com/torrust/torrust-tracker/issues/3052), spec in PR #3053: 199 of 200 concurrent duplicate adds failed on SQLite. Fixed by #3061, which added its own concurrent add and remove tests; no further test is owed in this package. |
| Finding F7, [key module plan](test-refactor-plans/authentication-key-mod-tests.md) | Return an error instead of panicking when a random expiring key's duration overflows the clock. | Tracked as [#3051](https://github.com/torrust/torrust-tracker/issues/3051), spec in PR #3054: `generate_key` unwraps `now_add`, and the REST add-key and generate-key endpoints reach it with `u64::MAX`. Fixed by #3064 (`generate_key` returns `Result<PeerKey, DurationOverflow>`), which added its own overflow tests; no further test is owed in this package. |
| Finding F8, the follow-up of F7 | An expiry above `i64::MAX` seconds gives a 500 from the stores. | Tracked as [#3055](https://github.com/torrust/torrust-tracker/issues/3055); found by the session of #3051. |
| Finding F3, [peer key plan](test-refactor-plans/authentication-peer-key-tests.md) | Decide whether `Key` should keep a `Deserialize` derive that skips `Key::new`. | Recorded without change (maintainer decision, 2026-11-25): no code deserializes a `Key` or `PeerKey` from untrusted input today, so it is a latent bypass for a future caller, not a bug. |
| Finding F1, [server drivers plan](test-refactor-plans/databases-server-drivers-tests.md) | Make the MySQL and PostgreSQL driver suites report a visible skip instead of `ok` when their environment variable is unset, and publish their coverage. | Decided in S3: the README and `packages/AGENTS.md` commands are corrected; the visible skip and the Codecov coverage are a separate issue (Q2) that is not opened yet. |
| [Crate root record](test-refactor-plans/crate-root-and-test-support-no-change.md) | Decide whether `TRACKER_CORE_LOG_TARGET` needs a pinned value, and whether `peer_tests.rs` (a test of `primitives::peer::Peer` serialization) belongs in `primitives`. | The mutant that changes the constant survives all 387 unit tests; the serialization test checks code that lives in `primitives`. Both are recorded without change. |
| [Torrents manager plan](test-refactor-plans/torrent-manager-tests.md) | Capture log output in tests, or accept log-only functions as untested. | The mutants that replace `log_aggregate_swarm_metadata` with `()` survive; the debug lines have no behavior to assert without a logger. Recorded in [mutation-evidence.md](mutation-evidence.md); also an equivalent mutant: the manager's peerless check repeats the registry's. |
| [Crate root record](test-refactor-plans/crate-root-and-test-support-no-change.md) | Remove or use the persistent-statistics branch of the test helper `initialize_handlers`. | No test reaches lines 144 to 156 of `test_helpers.rs`; handlers with persistent statistics are tested through the container. |

## Testing Lessons

- **A rebase can change the code a plan was written against.** #3042 changed the key length rule, the key errors
  and the debug output while S4 was in review. Plans and records that cite a base commit, a test count or a coverage
  figure must be re-derived after a rebase, not patched: the first re-measurement of S4 reused the old deltas and
  the review caught it. Measure the head and the base from empty coverage targets in the same session.
- **Put an assertion where the rule lives.** The clearing done by `reset_with` was pinned only by a test of the
  handler that calls it, so the repository's own reset test passed with a `reset_with` that did not clear. A mutant of
  a collaborator is a reason to strengthen the collaborator's own test.
- **Rewrite a mutant that does not compile instead of dropping it.** `unused = "deny"` and `dropping_references` reject the
  obvious edits; `drop(...)` of an owned value or an `if` guard with an impossible condition keep the mutant
  compilable.
- **A quickcheck property must reach its accepted branch.** A property over an arbitrary `String` almost never
  produced a valid key; coverage showed it. Build the input from an alphabet that is mostly valid.
- **Run the mutation sweep before writing "no change", also for files at 100% line coverage.** Rows 38, 40, 43 and 44
  were "no change" or "delegation" in the ledger and covered by line; the sweeps found a return value no test read, five
  public methods nobody called, a scrape that could reveal a rejected torrent's swarm, and seven wiring mutants. The
  `rstest` table of the scrape handler adds no measured line, so coverage cannot show such a gap.
- **Mutate a value to more than one value.** The test of the peerless count expected exactly 1, so the hand-made mutant
  that returned 0 died and the tool's mutant that returned 1 lived. Add the zero case, or run both replacements.
- **A container is wiring: test the sharing, not the services.** A service built over its own fresh repository
  compiles and passes its own tests. One test per shared collaborator (add through one service, observe through the
  other) kills every such mutant.
- **A mock with `times(1)` pins "reads only once".** The announce test that allows one read of the persisted downloads
  fails if a torrent already in memory is looked up again, which no assertion on the result could show.
- **After a rebase, measure head and base from empty targets in one session.** The review of S4 found every cell of the
  first re-measurement equal to the base plus the earlier deltas and asked for a clean measurement; a script that measures the head, reverts the slice's `packages/` diff, measures the
  base and restores keeps the two comparable. Keep such a script out of a volatile scratch folder: one was lost to a
  cleanup during the final measurement and had to be recreated.
- **Create the audit record before the first reply to a review.** The S4 pull request replied to seven threads first and
  logged the late start.
