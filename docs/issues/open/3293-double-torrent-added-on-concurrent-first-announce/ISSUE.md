---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p3
epic: null
github-issue: 3293
spec-path: docs/issues/open/3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md
branch: "3293-double-torrent-added-on-concurrent-first-announce"
related-pr: null
last-updated-utc: "2026-12-15 07:51"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/ISSUE.md
    - packages/swarm-coordination-registry/src/swarm/registry.rs
    - packages/swarm-coordination-registry/src/statistics/event/handler.rs
    - docs/issues/open/3293-double-torrent-added-on-concurrent-first-announce/manual-verification-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3293 - Two first announces of a new torrent both send `TorrentAdded`

## Goal

A torrent that enters the registry produces exactly one `Event::TorrentAdded`, however many first
announces for it run at the same time, so `swarm_coordination_registry_torrents_total` always
equals the number of swarms the registry holds.

## Background

Read from the code while the specification of
[registry-peerless-removal-loses-announced-peer](../3290-registry-peerless-removal-loses-announced-peer/ISSUE.md)
was written, recorded there as out of scope with a task (T4) to confirm or refute it. This
specification confirms it (see [manual-verification-evidence.md](manual-verification-evidence.md)).
The defect is in code that exists today. It is independent of the peerless-removal bug, but both
change the same function (see "Interaction with the peerless-removal fix").

### What happens

`Registry::handle_announcement` (`packages/swarm-coordination-registry/src/swarm/registry.rs`),
branch `None` of `self.swarms.get(info_hash)`:

1. builds a new swarm handle;
2. calls `self.swarms.get_or_insert(*info_hash, new_swarm_handle)`, which inserts it, or, when
   another thread inserted the same key first, returns that entry and drops the new handle; and
3. sends `Event::TorrentAdded` unconditionally.

Two announces for the same new torrent can both get `None` at the first step, both reach
`get_or_insert`, and both send the event. One swarm exists; two `TorrentAdded` were sent. Both
peers end up in the one swarm that won, so the announces themselves are answered correctly.

### What is wrong for an operator

- `swarm_coordination_registry_torrents_total` (a gauge, one added per `TorrentAdded`, one taken
  off per `TorrentRemoved`) stays one too high for each collision. One `TorrentRemoved` follows
  when the swarm is removed. Nothing corrects the gauge until the restart.
- `swarm_coordination_registry_torrents_added_total` counts a torrent that was added once as two.

### Which expectation it violates

An event is an objective fact that happened once
([Events Are Objective Facts](../../../adrs/20260727000000_events_are_objective_facts.md)):
"the torrent was added" cannot be true twice for one swarm. The existing design note that
`TorrentAdded` is sent "when the torrent is announced for the first time" (comment of
`Registry::insert`) says the same. We found no test, document or code that treats "one event per
announce that found no swarm" as intended behaviour: the `TorrentAdded` handlers and the tests
assume one event per swarm.

### Consumers of the event

- `packages/swarm-coordination-registry/src/statistics/event/handler.rs`
  (`handle_torrent_added`): moves the gauge and the counter above. **Wrong** with two events.
- `packages/tracker-core/src/statistics/event/handler.rs` (`handle_torrent_added`): only logs
  `"Torrent added"` at debug level. A duplicate line, no effect on a metric.
- The `announcement` field carries the announcing peer's `PeerAnnouncement`. With two events, two
  different announcements claim to have added the torrent. No consumer reads the field today
  (both handlers ignore it).

### How often

The window is the time between `get` and `get_or_insert`, a few instructions, and it needs two
announces for a torrent that does not exist yet. It is rare on a real tracker, more likely for a
newly popular torrent that many peers announce to at once. The gauge error only grows with the
uptime. Evidence V1: 0 to 2 extra events per 20 000 new torrents, with announces made to collide.

### Reproduction outcome

**Reproduced** (2026-12-15, `torrust/develop` at `9461d90fe`): a temporary test with real
threads (eight worker threads, four announcers lined up by a barrier, 20 000 new torrents per run)
observed more `TorrentAdded` events than swarms and `torrents_total` above the number of swarms,
in three of four runs. A held interleaving is **not possible** at the registry boundary: the window
has no `.await` in it (evidence V2). See [manual-verification-evidence.md](manual-verification-evidence.md).

## Scope

### In Scope

- `Registry::handle_announcement`: `TorrentAdded` is sent only by the announce whose swarm handle
  is the one in the map.
- A maintained deterministic regression test (needs a small seam, see the test strategy).

### Out of Scope

- The ordering of `TorrentAdded` against a concurrent `TorrentRemoved` (the event is sent after the
  insert, not atomically with it). Between the insert and the send the swarm is empty, so the
  cleanup can remove it and send `TorrentRemoved` before this announce sends `TorrentAdded`. The
  recommended fix here (option A) only decides which announce sends; it does not close that window,
  and neither does the retry loop of the peerless-removal fix, which re-checks only after the swarm
  lock. AC4 of the peerless-removal specification orders the events of the *recreated* swarm, not
  the earlier `TorrentAdded` of the removed one. The gauges still end right (one `+1` and one `-1`
  per swarm), but the order is observable: if the statistics handler processes the cleanup's
  `TorrentRemoved` before the `TorrentAdded`, `swarm_coordination_registry_torrents_total` can read
  one too low (a transient `-1` for a lone torrent) until the add event is processed, and then ends
  right. This was raised in review and is not reproduced here. Whoever implements the peerless-removal fix
  decides whether to close the window (for example by sending `TorrentAdded` under the swarm lock
  while the entry is in the map) or to accept it; this specification does not.
- Correcting a gauge that is already wrong in a running tracker: it is right after the restart
  that deploys the fix.
- Changing the shape of `Event::TorrentAdded`.

## Architectural Decisions

- Related ADRs:
  [Events Are Objective Facts](../../../adrs/20260727000000_events_are_objective_facts.md).
- ADRs to create: None. The map stays lock-free.

### Fix options

| Option | What it does | Fixes the gauge | Notes |
| ------ | ------------ | --------------- | ----- |
| A | Send `TorrentAdded` only if the entry `get_or_insert` returned holds the handle this call built (`Arc::ptr_eq` on the two handles). | Yes | **Recommended.** Two lines, no new lock, no cost for an announce that does not collide. The decision is taken from the value `get_or_insert` returns, which is the map's own answer to "who won". |
| B | Use a map operation that reports whether it inserted. | Yes | `crossbeam-skiplist` 0.1.3 has no such return value for `get_or_insert` or `compare_insert`; it would need another primitive. Same effect as A with more code. |
| C | A lock (for example a mutex per insertion, or a read-write lock around the map). | Yes | Correct, but a lock on the first announce of every torrent or on every announce. Needs a benchmark. Not recommended. |
| D | Deduplicate in the statistics handler (track the info-hashes it has seen). | Partly | The handler keeps a set that grows with the torrents, and the event stream would stay wrong for other consumers. Violates the ADR. Not recommended. |

Recommendation: **A**. The loser's `Coordinator` is dropped without a side effect: `Coordinator::new`
sends no event.

## Interaction with the peerless-removal fix

The recommended fix of
[registry-peerless-removal-loses-announced-peer](../3290-registry-peerless-removal-loses-announced-peer/ISSUE.md)
(option B there) wraps the body of `handle_announcement` in a retry loop: when the announce finds
that the swarm it locked was removed, it starts again and re-enters the `None` branch. The two
fixes change the same branch, so:

- They must be **designed together or done one after the other, never in two parallel branches**:
  both rewrite the lines around `get_or_insert`, and the second to merge conflicts with the first.
- With this fix inside the loop each pass that creates a swarm sends one `TorrentAdded` only if it
  inserted that swarm. A re-created swarm after a removal then correctly sends a second
  `TorrentAdded`, after the `TorrentRemoved` of the old one, which is one event per swarm. The
  `ptr_eq` check compares the handle built in the current pass, so the retry needs no extra state.
- Preferred order: the peerless-removal fix first (it is a lost peer, the higher priority), then
  this one on top of its loop. If this one lands first, the peerless-removal implementer keeps the
  `ptr_eq` check when moving the branch into the loop.
- Both specifications share the test seam below if they extract the `None` branch into a private
  method; the implementer of the second one reuses it.

## Design and Ownership Review

- **Interface:** no public signature changes.
- **Invariants:** for one swarm there is exactly one `TorrentAdded`, sent by the call that put its
  handle in the map. Whether that swarm is still in the map when the event is sent is **not**
  guaranteed by this fix (see "Out of Scope"): there is a window between the insert and the send.
- **Lock order:** unchanged; the comparison is on two `Arc` pointers and needs no lock.
- **Design-review checkpoint:** after the regression test is green, check the retry loop of the
  peerless-removal fix (if it has landed) for a path that sends the event twice for one handle.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md).

- Analysis: done, in the background above. Hypothesis confirmed.
- Reproduction: **Reproduced** with a temporary real-threads test, evidence V1. It was reverted.
- Regression-test boundary: a unit test of `Registry`, see the next section.
- Red regression test: T1.
- Production fix: T2.
- Green tests and final recheck: T3 and T4.

## Regression Test Strategy

A deterministic test cannot hold the window through the public API (evidence V2). The seam: extract
the body of the `None` branch into a private method of `Registry` that takes the lookup miss as
given (it builds the handle, calls `get_or_insert`, sends `TorrentAdded` when it applies). The
extraction is a refactor with no behaviour change and is done in T1.

The unit test then plays the loser: it inserts a swarm for the info-hash directly (`Registry::insert`
or the map), calls the private method as the announce that had seen no swarm, and asserts with a
recording sender that **no** `TorrentAdded` was sent and that the peer is in the swarm that was
already there. A second test plays the winner (empty map) and asserts exactly one `TorrentAdded`.
The gauge test runs the winner first and then the loser through the same private method with one
recording sender (pre-seeding the swarm with `Registry::insert` sends no event, so the loser alone
would replay an empty list and prove nothing). It replays the recorded events into a `Repository`
and reads `swarm_coordination_registry_torrents_total` (the helper of evidence V1): one swarm, gauge
one.

The real-threads test of evidence V1 is not maintained (it is not deterministic); its code stays in
the evidence file so the final recheck (M2) can run it again. The tests are written with the
`write-unit-test` skill.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO | Regression test, seen red | Extract the `None` branch (no behaviour change), add the loser test and the winner test. The loser test fails on the current code; the failing command and output go in the evidence file. If the peerless-removal fix has landed, extract from its loop. Depends on nothing. |
| T2  | TODO | Fix | Option A: send `TorrentAdded` only when the entry returned by `get_or_insert` holds the handle built by this call. Depends on T1. |
| T3  | TODO | Green and design review | T1's tests and `cargo test -p torrust-tracker-swarm-coordination-registry` pass; the design-review checkpoint is done and recorded. Depends on T2. |
| T4  | TODO | Final recheck | The real-threads test of evidence V1 is run again on the fixed code, after the last production change: zero extra `TorrentAdded` in several runs, gauge equal to the swarms held. Recorded in the evidence file, the temporary test reverted. Depends on T3. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | The refactor and the tests with their red evidence | Local commit after the test design review; the loser test fails on purpose, so it is pushed together with T2. |
| T2   | The fix | Commit after focused validation. |
| T3   | Evidence of the green run and the design review | Commit with the evidence. |
| T4   | Final recheck evidence | Commit with the evidence. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec (#3293)
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-15 07:51 UTC - Claude Code (Claude Sonnet 5.5) - Draft written. The suspicion recorded as out of scope in the peerless-removal specification was confirmed: reproduced with real threads on `torrust/develop` at `9461d90fe`; a held interleaving is not possible at the registry boundary. All temporary code was reverted; this pull request changes only documents. - [evidence](manual-verification-evidence.md)
- 2026-12-15 12:39 UTC - Claude Code (Claude Sonnet 5.5) - GitHub issue #3293 created by the maintainer; the specification moved to `docs/issues/open/` with status `planned`.
- 2026-12-15 12:49 UTC - Claude Code (Claude Sonnet 5.5) - Review round 1 (CodeRabbit): the invariant no longer claims the swarm is in the map when the event is sent, and the insert-to-send window is named in Out of Scope with its owner; AC3 and the test strategy record the winner's event too; M3 uses the registered counter name.
- 2026-12-15 13:17 UTC - Claude Code (Claude Sonnet 5.5) - Review round 2 (CodeRabbit): Out of Scope now records the transient low gauge when the cleanup's `TorrentRemoved` is processed before `TorrentAdded`, for the peerless-removal implementer to weigh.

## Acceptance Criteria

- [ ] AC1: When an announce finds no swarm but another announce has inserted one before its
      `get_or_insert` (the loser of the regression test), no `TorrentAdded` is sent and the peer is
      added to the swarm that is in the map.
- [ ] AC2: An announce that inserts the swarm sends exactly one `TorrentAdded` (the winner test).
- [ ] AC3: The events of the winner and the loser, recorded by one sender in the same test and
      replayed into the statistics repository, leave `swarm_coordination_registry_torrents_total`
      equal to the number of swarms the registry holds (one).
- [ ] AC4: The loser test fails on the code before the fix and passes after it; both runs are in the
      evidence file.
- [ ] AC5: The real-threads test of evidence V1, run on the fixed code, reports zero extra
      `TorrentAdded` and a gauge equal to the swarms held, in several runs in a row.
- [ ] AC6: The existing tests of `handle_announcement` pass unchanged.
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
| M1  | Reproduce the bug before the fix | The temporary test of the evidence file, `cargo test -p torrust-tracker-swarm-coordination-registry stress_double -- --nocapture` | More `TorrentAdded` events than swarms in some runs; gauge above the swarms | DONE | `manual-verification-evidence.md` section V1 |
| M2  | Final like-for-like recheck after the fix | The same temporary test on the fixed code, several runs | Zero extra events; gauge equals the swarms held | TODO | `manual-verification-evidence.md` section V3 |
| M3  | First announce still works on a running tracker | Start the tracker, announce a new torrent, read the metrics endpoint | `swarm_coordination_registry_torrents_total` is 1 and `swarm_coordination_registry_torrents_added_total` is 1 | TODO | `manual-verification-evidence.md` section V4 |

Notes:

- The collision cannot be held on a running tracker from outside the process, so M1 and M2 use the
  package's test binary. M3 checks that the normal first announce still counts once.
- Every recorded command result names the Rust toolchain that produced it.

### Disposable Verification Scripts

The temporary test in the evidence file is the only disposable automation. It is a Rust test inside
the package (it needs crate-private items). Its code stays verbatim in the evidence file so M2 can
run it again.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |

## Risks and Trade-offs

- **The seam changes the code shape.** The extraction touches the same lines as the retry loop of
  the peerless-removal fix; see "Interaction with the peerless-removal fix" for the order.
- **`Arc::ptr_eq` on the handle.** It is correct while the handle built by the call is the value
  passed to `get_or_insert` and the map stores that same `Arc`. If the map type or the handle
  changes (a wrapper, a clone of the inner value), the check must be revisited; the winner test
  guards it.
- **Event order is untouched.** `TorrentAdded` is still sent after the insert and before the peer
  is added; its ordering against a concurrent removal belongs to the peerless-removal
  specification.
