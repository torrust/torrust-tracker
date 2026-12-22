---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3290
spec-path: docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/ISSUE.md
branch: "3290-registry-peerless-removal-loses-announced-peer-spec"
related-pr: null
last-updated-utc: "2026-12-15 12:39"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - packages/swarm-coordination-registry/src/swarm/registry.rs
    - packages/swarm-coordination-registry/src/swarm/coordinator.rs
    - packages/swarm-coordination-registry/src/statistics/event/handler.rs
    - docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/manual-verification-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3290 - Peerless swarm removal can lose a peer that announces at the same time

## Goal

An announce that runs at the same time as the removal of a peerless swarm never loses its peer, and
the `swarm_coordination_registry_peer_connections_total` gauge always equals the number of peers
the registry holds.

## Background

Found by CodeRabbit while it reviewed the draft specification for BEP 21 partial seeds (PR #3267).
It was read from the code there and not reproduced. This specification reproduces it (see
[manual-verification-evidence.md](manual-verification-evidence.md)). The defect is in code that
exists today; it is not part of the BEP 21 feature.

### What happens

The torrent cleanup job calls `Registry::remove_peerless_torrents`
(`packages/swarm-coordination-registry/src/swarm/registry.rs`). For each swarm it:

1. locks the swarm and asks whether it is empty (`meets_retaining_policy`);
2. releases the lock;
3. removes the swarm's entry from the map (`swarm_handle.remove()`); and
4. sends `Event::TorrentRemoved`.

`Registry::handle_announcement` first takes the swarm's entry from the map and then locks the
swarm to add the peer. Nothing makes these two operations exclude each other:

1. A swarm exists and is empty (its last peer expired).
2. An announce for that torrent takes the entry from the map. The entry is still there.
3. The cleanup checks the swarm (empty) and removes the entry from the map. The announce already
   holds the entry, so the removal does not stop it. The removal can happen before or after the
   announce locks the swarm; the result is the same.
4. The announce locks the swarm and adds its peer. The coordinator sends `Event::PeerAdded`.
5. The swarm is no longer in the map. It is dropped when the announce returns, with the peer in
   it. No `Event::PeerRemoved` is sent, because nobody removed the peer.

### What is wrong for a user or an operator

- **The peer is lost.** The tracker answered the announce, but the peer is in no swarm. Other
  peers do not get it in their announce responses until it announces again (the default announce
  interval is 120 seconds). The response to the racing announce itself reports an empty swarm.
- **The gauge stays too high.** The statistics handler
  (`packages/swarm-coordination-registry/src/statistics/event/handler.rs`) adds one to
  `swarm_coordination_registry_peer_connections_total` (label `peer_role`) on `PeerAdded` and takes
  one off on `PeerRemoved`. `handle_torrent_removed` only moves the torrent metrics. So each
  occurrence leaves the gauge one above the real number of peers, and nothing corrects it until
  the tracker restarts. `swarm_coordination_registry_peers_added_total` also counts a peer that
  the registry does not hold.

### Which expectation it violates

- A successful announce (not `stopped`) leaves the peer in the swarm of its torrent.
- The peer events describe the peers of the registry: every `PeerAdded` is for a peer that the
  registry holds until a `PeerRemoved` for it
  ([Events Are Objective Facts](../../../adrs/20260727000000_events_are_objective_facts.md)).

### How often

`remove_peerless_torrents` is enabled by default (`core.tracker_policy.remove_peerless_torrents`).
The window is short: the announce must take the entry before the cleanup removes it and add the
peer after the cleanup checked the swarm. It needs a torrent that is empty when the cleanup pass
reaches it, which is common, because the same job removes inactive peers just before. A stress
test with real threads lost 6 to 18 peers in 40 000 announces that were made to collide with the
cleanup (evidence V2). On a real tracker it is rare for one announce, but the gauge error only
grows with the uptime.

### Reproduction outcome

**Reproduced** (2026-12-14, `develop` at `290f4d594`): a temporary test at the registry boundary
holds the interleaving and observes the lost peer, the missing `PeerRemoved` and the gauge at `1`
with zero peers in the registry. A second temporary test without a held interleaving observes the
same with real threads. It was not reproduced on a running tracker: the window cannot be held from
outside the process. See [manual-verification-evidence.md](manual-verification-evidence.md).

## Scope

### In Scope

- `Registry::remove_peerless_torrents` and `Registry::handle_announcement`: a peer is only added
  to a swarm that is in the map, and a swarm is only removed while it is empty.
- `Registry::remove` (no production caller today, used by tests): it removes the entry without the
  swarm lock, so it must follow the same rule or the invariant has a hole.
- A maintained regression test at the registry boundary for the held interleaving.

### Out of Scope

- Changing the events or adding one. The fix keeps the peers and the events in step; it does not
  repair the gauge afterwards.
- Correcting a gauge that is already wrong in a running tracker. It is right again after the
  restart that deploys the fix.
- Other orderings in the registry that this work may read but does not fix. One was read from the
  code and then reproduced on 2026-12-15: two first announces for the same torrent can both find
  no swarm in `handle_announcement`, and both send `TorrentAdded`, although `get_or_insert` keeps
  one swarm; `swarm_coordination_registry_torrents_total` ends one too high. It is treated in its own
  specification,
  [3293-double-torrent-added-on-concurrent-first-announce](../3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md)
  (issue #3293). The two fixes change the same branch of `handle_announcement`, so they are done
  one after the other.
- BEP 21 partial seeds. Task T9 of that specification (the partial-seed gauge) waits for this fix,
  because the new gauge is moved by the same events.

## Architectural Decisions

- Related ADRs:
  [Events Are Objective Facts](../../../adrs/20260727000000_events_are_objective_facts.md).
- ADRs to create: None known. The fix keeps the lock-free map and adds a rule for when an entry may
  be removed and used; it is recorded in the code documentation of the registry. If the
  implementation chooses option D below (a lock around the whole map), that is a design change of
  the registry and needs an ADR first.

### Fix options

| Option | What it does | Fixes the lost peer | Fixes the gauge | Notes |
| ------ | ------------ | ------------------- | --------------- | ----- |
| A | The cleanup keeps the swarm lock from the check until the entry is removed. | No | No | Not enough alone. An announce that already holds the entry adds its peer after the removal. Tried: the held interleaving still fails and the stress test still loses peers (evidence V3). |
| B | A, and the announce checks after it locked the swarm that the entry is still in the map (`Entry::is_removed`); if not, it starts again and finds or creates the current swarm. | Yes | Yes | **Recommended.** Tried as a prototype: both temporary tests pass and the package tests pass (evidence V3). Small change, no new lock, no cost for an announce that does not collide. |
| C | Same as B, but the swarm records that it was removed (a flag in `Coordinator`, set under its lock) and the announce reads the flag. | Yes | Yes | Same behaviour as B without relying on the map entry's state. Choose it if `Entry::is_removed` turns out not to be enough, for example for a handle that is not a map entry. |
| D | A read-write lock around the map: announces take it shared, the cleanup exclusive. | Yes | Yes | Correct, but every announce takes one more lock and the cleanup stops all announces while it runs. Needs a benchmark and an ADR. Not recommended. |
| E | Reconcile on `TorrentRemoved`: the removal sends `PeerRemoved` for the peers left in the swarm, or the statistics handler corrects the gauge. | No | Yes | The peer is still lost. The removal cannot see a peer that is added after it. Not recommended. |

Recommendation: **B**. With A the cleanup removes the entry only while it holds the swarm lock and
the swarm is empty. With the re-check the announce adds a peer only while it holds the swarm lock
and the entry is in the map. Both decisions are taken under the same lock, so one of them always
sees the other.

The implementer decides where `TorrentRemoved` is sent. Sent while the swarm lock is held, an
announce that starts again cannot send `TorrentAdded` for the new swarm before `TorrentRemoved` for
the old one. Sent after the lock is released (as the prototype did), the two events can arrive in
the other order; the gauges still end right. AC4 asks for the first.

## Design and Ownership Review

- **Interface:** no public signature changes. `handle_announcement`, `remove_peerless_torrents`
  and `remove` keep their arguments and return values.
- **Invariants:**
  - A peer is added to a swarm only while the caller holds the swarm lock and the swarm's entry is
    in the map.
  - An entry is removed by the cleanup only while the caller holds the swarm lock and the swarm
    does not meet the retaining policy.
  - For one info-hash, every `PeerAdded` is followed by a `PeerRemoved` before the
    `TorrentRemoved` of its swarm.
- **Lock order:** the only lock is the swarm's own mutex. The map is lock-free, so removing the
  entry while the swarm lock is held cannot deadlock. No code path holds two swarm locks.
- **Deadline:** the announce's retry loop ends when it finds or inserts an entry that is not
  removed. Each pass that fails means a cleanup removed that swarm between the lookup and the
  lock, which the cleanup job does once per interval per swarm. No timeout is added.
- **Design-review checkpoint:** after the regression test is green, review the retry loop and the
  place where `TorrentRemoved` is sent, before the stress test and the documentation.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md).

- Analysis: done, in the background above. Hypothesis confirmed.
- Reproduction: **Reproduced** with temporary tests, evidence V1 and V2. The tests were reverted.
- Regression-test boundary: a unit test of `Registry`, see the next section.
- Red regression test: T1.
- Production fix: T2.
- Green tests and final recheck: T3 and T5.

## Regression Test Strategy

The smallest deterministic maintained boundary is a unit test of `Registry` in
`packages/swarm-coordination-registry/src/swarm/registry.rs`. It is the causal seam: the defect is
the order of two registry operations, and the wrong outcome (the peer is not in the registry, the
events have a `PeerAdded` without a `PeerRemoved`) is observable there without a network, a clock
or the statistics listener.

The test holds the interleaving in the way evidence V1 did:

1. On a current-thread runtime, the test makes an empty swarm and locks it.
2. It spawns the cleanup and lets it run until it waits for the lock.
3. It spawns the announce and lets it run until it holds the entry and waits for the lock. The
   tokio mutex gives the lock in the order of the requests.
4. It releases the lock and waits for both.
5. It asserts that the registry holds the announced peer, and that the recorded events have no
   `PeerAdded` without a later `PeerRemoved` for a peer that the registry does not hold.

The temporary test let the spawned tasks advance with repeated `tokio::task::yield_now()`. The
maintained test must not depend on a number of yields that only happens to be enough: the
implementer finds a signal for "the task waits for the lock" or shows in the test design review
why the yields are deterministic on a current-thread runtime. The test is written with the
`write-unit-test` skill.

A gauge assertion through the statistics handler is added in the same test module or next to the
handler tests (the events of the race replayed into a `Repository`), so the operator-visible
symptom is guarded too.

The stress test with real threads (evidence V2) is not deterministic. It is kept out of the
maintained suite and is run by hand for the final recheck (M2).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO | Regression test, seen red | The maintained unit test of the held interleaving, with the registry and gauge assertions. It fails on the current code. The failing command and output are in the evidence file. Depends on nothing. |
| T2  | TODO | Fix | Option B: the cleanup removes under the swarm lock, the announce re-checks the entry and starts again. `Registry::remove` follows the same rule. The registry's code documentation states the invariants. Depends on T1. |
| T3  | TODO | Green and design review | T1's test and `cargo test -p torrust-tracker-swarm-coordination-registry` pass. The design-review checkpoint is done and recorded. Depends on T2. |
| T4  | DONE | Second ordering | Done in a separate session: the double `TorrentAdded` described in "Out of Scope" was **reproduced** and is treated in the separate specification [3293-double-torrent-added-on-concurrent-first-announce](../3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md) (issue #3293; its evidence file has the reproduction). Nothing is fixed here. |
| T5  | TODO | Final recheck | The stress test of evidence V2 is run again on the fixed code, after the last production change: zero peers lost, gauge equal to the peers held. Recorded in the evidence file, the temporary test reverted. Depends on T3. |
| T6  | TODO | Tell the BEP 21 specification | The BEP 21 partial seeds specification is updated: the risk is a confirmed bug with this issue number, and T9 depends on it. Depends on the GitHub issue (#3290, created). |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | The regression test and its red evidence | Local commit after the test design review; the test fails on purpose, so it is pushed together with T2. |
| T2   | The fix and the code documentation | Commit after focused validation. |
| T3   | Evidence of the green run and the design review | Commit with the evidence. |
| T4   | Evidence, and the draft specification if the ordering is real | Commit after `linter all`. |
| T5   | Final recheck evidence | Commit with the evidence. |
| T6   | The BEP 21 specification update | Commit after `linter all`, in the pull request the maintainer chooses. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (ACK on PR #3273)
- [x] GitHub issue created and issue number added to this spec (#3290)
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation (#3273)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-14 16:30 UTC - Claude Code (Claude Fable 5.2) - Draft written. The suspicion from the review of PR #3267 was confirmed: reproduced with a held interleaving and with a stress test on `develop` at `290f4d594`. Option A alone was tried and is not enough; a prototype of option B passes. All temporary code was reverted; this pull request changes only documents. - [evidence](manual-verification-evidence.md)
- 2026-12-15 07:53 UTC - Claude Code (Claude Sonnet 5.5) - GitHub issue #3290 created as the maintainer asked (bugs are opened, not kept as drafts); the spec moved from `drafts/` to `open/3290-registry-peerless-removal-loses-announced-peer/`. The maintainer is not starting the implementation now because other issues have higher priority. The issue Type is not set: the bot account cannot set it, so the maintainer sets Bug. - [issue](https://github.com/torrust/torrust-tracker/issues/3290)
- 2026-12-15 12:39 UTC - Claude Code (Claude Sonnet 5.5) - T4 done in a separate session: the double `TorrentAdded` ordering was reproduced with real threads on `torrust/develop` at `9461d90fe` and is treated in the separate specification [3293-double-torrent-added-on-concurrent-first-announce](../3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md) (issue #3293). The out-of-scope bullet, T4 and AC7 above now say so. The two fixes change the same branch of `handle_announcement` and are done one after the other.
- 2026-12-15 12:50 UTC - Claude Code (Claude Sonnet 5.5) - Wording fix from review of PR 3291: the out-of-scope bullet no longer says the double `TorrentAdded` was "not reproduced" (it was reproduced, see the entry above). The insert-to-send window of `TorrentAdded` that issue #3293 leaves open is named in its specification; this issue's fix decides whether to close it.

## Acceptance Criteria

- [ ] AC1: When an announce (not `stopped`) and `remove_peerless_torrents` run in the held
      interleaving of the regression test, the registry holds the announced peer afterwards
      (`get_swarm_peers` returns it).
- [ ] AC2: In the same interleaving, the recorded events replayed into the statistics repository
      leave `swarm_coordination_registry_peer_connections_total` for the peer's role equal to the
      number of peers the registry holds.
- [ ] AC3: The regression test fails on the code before the fix and passes after it; both runs are
      in the evidence file.
- [ ] AC4: In the same interleaving, `TorrentRemoved` for the removed swarm is recorded before
      `TorrentAdded` for the swarm the announce creates.
- [ ] AC5: The stress test of evidence V2, run on the fixed code, reports zero peers lost and a
      gauge equal to the peers held, in three runs in a row.
- [ ] AC6: A swarm that is empty and has no concurrent announce is still removed, and a swarm with
      peers is still kept (the existing tests of `remove_peerless_torrents` pass unchanged).
- [x] AC7: The double `TorrentAdded` ordering is recorded as confirmed (with a draft specification)
      or refuted. Confirmed; it is treated in the separate specification [3293-double-torrent-added-on-concurrent-first-announce](../3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md).
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-swarm-coordination-registry`
- `cargo test -p torrust-tracker-core` (it calls the registry through the in-memory repository)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Reproduce the bug before the fix | The two temporary tests of the evidence file, `cargo test -p torrust-tracker-swarm-coordination-registry race_repro -- --nocapture --test-threads=1` | The held interleaving loses the peer and leaves the gauge at 1; the stress test loses peers | DONE | `manual-verification-evidence.md` sections V1 and V2 |
| M2  | Final like-for-like recheck after the fix | The same temporary tests, on the fixed code, after the last production change | The peer is in the registry, the gauge equals the peers held, the stress test loses none in three runs | TODO | `manual-verification-evidence.md` section V4 |
| M3  | Cleanup still works on a running tracker | The `manual-torrent-cleanup-e2e` skill: a peer announces, expires, and the cleanup removes the torrent | The torrent is removed and the metrics endpoint shows `swarm_coordination_registry_peer_connections_total` at 0 for that role | TODO | `manual-verification-evidence.md` section V5 |

Notes:

- The race itself cannot be held on a running tracker from outside the process, so M1 and M2 use
  the package's test binary at the registry boundary. M3 checks on a real tracker that the fix
  did not break the normal cleanup.
- Every recorded command result names the Rust toolchain that produced it.

### Disposable Verification Scripts

The two temporary tests in the evidence file are the only disposable automation. They are Rust
tests inside the package (they need crate-private items). The held interleaving becomes the
maintained regression test in T1. The stress test is not maintained because it is not
deterministic; its code stays verbatim in the evidence file so M2 can run it again.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | DONE                   | Confirmed; separate specification `docs/issues/open/3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md` and its evidence file |

## Risks and Trade-offs

- **The retry loop could spin.** It repeats only when a cleanup removed the swarm between the
  announce's lookup and its lock. The cleanup visits each swarm once per pass, so a second pass of
  the loop is already unlikely. The design review confirms there is no path that repeats without
  progress.
- **`Entry::is_removed` semantics.** The prototype relies on `crossbeam-skiplist` 0.1.3 marking the
  entry as removed before `remove()` returns. The implementer confirms it in the crate's
  documentation; if it is not guaranteed, option C replaces it.
- **Holding the swarm lock a little longer in the cleanup.** The removal from the map and, for
  AC4, the event send happen under the lock of a swarm that is empty and about to disappear. Only
  an announce for that same torrent can wait for it.
- **The regression test's interleaving could become false.** If the implementation changes where
  the announce takes the entry, the test may no longer hold the old window and pass for the wrong
  reason. T1's red run and the test design review guard this; the stress test is the second check.
- **Assumption:** `Registry::remove` has no production caller (checked on `develop` at
  `290f4d594`). If one is added before the fix, it has the same defect.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related PRs: #3267 (draft specification for BEP 21 partial seeds; its review found this, and its
  task T9 depends on this fix)
- Related ADRs: `docs/adrs/20260727000000_events_are_objective_facts.md`
- Evidence: [manual-verification-evidence.md](manual-verification-evidence.md)
