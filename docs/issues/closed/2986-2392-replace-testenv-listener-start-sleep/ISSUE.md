---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p3
epic: 2392
github-issue: 2986
spec-path: docs/issues/closed/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
branch: "2986-close-out"
related-pr: 3229
last-updated-utc: "2026-12-11 18:19"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
    - docs/issues/open/2392-test-isolation/EPIC.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/closed/2953-fix-persisted-downloads-integration-test-race/ISSUE.md
    - packages/tracker-core/tests/common/test_env.rs
    - packages/tracker-core/tests/integration.rs
    - packages/events/src/bus.rs
    - packages/events/src/broadcaster.rs
    - packages/tracker-core/src/statistics/event/listener.rs
    - packages/swarm-coordination-registry/src/statistics/event/listener.rs
    - packages/udp-server/src/testing/environment.rs
---

<!-- skill-link: create-issue -->

# Issue #2986 - Replace the fixed listener-start sleep in the tracker-core TestEnv

Parent EPIC: #2392 - Test Isolation (`docs/issues/open/2392-test-isolation/EPIC.md`)

## Goal

`TestEnv::run_jobs` no longer sleeps a fixed 100 ms after spawning the event listeners. Either the
sleep is removed with a recorded, tested reason why the listeners are ready when `run_jobs`
returns, or it is replaced by an explicit readiness signal with a bounded wait.

## Background

### What the code does (verified on `develop`, 2026-12-02)

`TestEnv::run_jobs` (`packages/tracker-core/tests/common/test_env.rs`) spawns up to three
listeners (swarm statistics, in-memory statistics and, with
`persistent_torrent_completed_stat`, persistent completed statistics) and then does:

```rust
// Give the event listeners some time to start
// todo: they should notify when they are ready
tokio::time::sleep(std::time::Duration::from_millis(100)).await;
```

It is the only fixed start sleep found in the tracker-core tests. The other `sleep` calls in the
tracker-core tests are poll intervals inside bounded waits (`wait_for_global_downloads_persisted`,
`integration.rs`).

The sleep costs 100 ms per started environment, and some tests start two environments to simulate
a restart (`integration.rs`: 13 `TestEnv::started` calls, two of the tests start two environments).
It is also a timing guess: on a loaded host it is either unneeded or, if it were needed, not
enough. #2953 was a race of the same kind in this environment (a wait that assumed a background
task had finished; PRs #2954, #2964, #2970).

### Is the sleep needed? Evidence from the code

- Each listener receives its `Receiver` as an argument. `run_jobs` creates it synchronously with
  `event_bus.receiver()`, before `tokio::spawn`. `receiver()` calls
  `Broadcaster::subscribe()` (`packages/events/src/bus.rs`,
  `packages/events/src/broadcaster.rs`), which is `tokio::sync::broadcast::Sender::subscribe`.
- A `broadcast` receiver created by `subscribe` sees every value sent after that call. The channel
  capacity is 65,536 events (`CHANNEL_CAPACITY`), so a handful of test events cannot lag it.
- Therefore an event sent after `run_jobs` returns is already buffered for each listener, whether
  or not its task has been polled yet. The listener loop (`dispatch_events`,
  `dispatch_in_memory_events`, `dispatch_persistent_completed_statistics_events`) reads from that
  receiver, so it handles the buffered event when it first runs.
- The persisted metrics are loaded in `TestEnv::start` before `run_jobs`
  (`load_persisted_metrics(...).await`), so no listener depends on the sleep for that state.
- The `udp-server` test environment already relies on this contract: its comment says "Subscribe
  before the server can publish" (`packages/udp-server/src/testing/environment.rs`), and it has
  no start sleep.
- The three listener `run_*_event_listener` functions only clone `Arc`s and spawn. Nothing in
  them runs before the receive loop that a test could need to wait for. The only thing a
  "started" log line adds is the `tracing::info!` text.

The hypothesis is that the sleep is dead weight. This must be proved by the evidence in the
acceptance criteria, not only by reading the code.

### Related timing guess that stays out of scope

`announce_peer_started` and `announce_peer_completed` call `yield_now()` once after the
announcement ("Give time to the event listeners to process the event"). One yield does not
guarantee the listeners ran. Most tests that need a processed event use a bounded wait, but one
does not: `it_should_reset_in_session_completed_downloads_after_a_persistence_free_restart`
(`integration.rs`) asserts that the first environment's in-session downloads total is 1, which is
the in-memory listener's effect, with only that single yield and the 100 ms sleep of the second
`TestEnv::started` between the `completed` announce and the assertion. Removing the sleep removes
that margin, so this change gives that test a bounded wait (task T2). The helpers themselves are a
separate decision and are not changed here unless the evidence for this issue shows it interacts
with the sleep removal (see open question Q2).

## Scope

### In Scope

- `TestEnv::run_jobs` in `packages/tracker-core/tests/common/test_env.rs`: remove the fixed sleep
  or replace it with a bounded readiness wait.
- A maintained test that fails if a listener misses an event sent right after the environment
  started.
- The comment that records why the listeners are ready.
- Repeated-run evidence (see the Verification Plan).

### Out of Scope

- Production listener behavior. No production code changes unless Option C below is chosen after
  Option A is disproved (the spec then says so before implementation).
- The `yield_now()` calls in the announce helpers and the polling intervals of
  `wait_for_global_downloads_persisted`.
- Other test environments (`udp-server`, `axum-http-server`): they use their own start
  mechanisms and have no fixed start sleep.
- The `hung-component-tracker` `std::thread::sleep(POLL_INTERVAL)` polls, which are bounded waits.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260727000000_events_are_objective_facts.md` (the event bus contract
  the listeners consume), `docs/adrs/20260902074438_adopt_supervised_cancellation_tree_for_shutdown.md`
  (the listener tasks and their cancellation).
- ADRs to create: `None known`. This is a test-fixture change. Create one only if a production
  readiness API is introduced (Option C).

## Design and Ownership Review

The fixture owns the listener tasks (`Listeners`: token, drop guard, join handles). The change
keeps that ownership unchanged.

- **Public interface:** unchanged (`TestEnv::new`, `start`, `started`, `stop`).
- **Ownership:** normal, failure and drop paths are those of `Listeners` today. Option A adds
  nothing to own. Option B adds one `oneshot` or `Notify` per listener, owned by the spawned
  closure; a listener that panics before signalling must make the wait fail, not hang.
- **Deadline:** if a readiness wait is added (Options B or C), it is bounded by one absolute
  deadline for all listeners, created once in `run_jobs`, as `Listeners::stop` does with
  `LISTENERS_STOP_TIMEOUT`.
- **Post-slice design-review checkpoint:** after the test and the change, check that the comment
  states the reason and that no unused constant remains, and complete the test design review
  described in the Test Development Loop.

### Test Development Loop

Follow the progressive test-development loop of the `write-unit-test` skill
(`.claude/skills/write-unit-test/SKILL.md`): work in the smallest behavior-focused increment, review
each passing increment with the prose-first Arrange-Act-Assert comparison, record each review in
`manual-verification-evidence.md`, commit the reviewed increment before the next, and stop for
maintainer review before the final verification (T3).

## Design Options

| Option | Description | Production change | Verdict |
| ------ | ----------- | ----------------- | ------- |
| A | Remove the sleep. The subscription happens before `run_jobs` returns, so buffered events reach the listeners. Record the reason in a comment and prove it with a test plus repeated runs. | None | **Recommended** |
| B | Keep a wait, but make it event-based: wrap each spawned listener future in the fixture and signal a `oneshot` when it starts, or wait until it has handled a probe event. | None (the listener API stays) | Fallback if the evidence disproves A |
| C | Give the `run_*_event_listener` functions a readiness signal (for example a returned `Notify` or a started handle). | Yes (public listener API) | Rejected unless A and B cannot work |
| D | Poll with a bounded timeout for an observable effect (for example the listener's "started" log or a metric). | None | Rejected: it waits for something the subscription already guarantees, so it adds a poll without adding a guarantee |

Why A first: the fixture's whole problem is a wait for something that cannot be observed to
matter. When the channel already buffers events from the moment of subscription, "ready" is true
at `run_jobs` return, and any extra wait is wrong by construction. B and C add machinery to wait
for a state that the channel already guarantees. A "joined start handle" (awaiting the
`JoinHandle`) is not an option: the handle completes only when the listener ends.

Where the evidence disagrees, B is preferred over C (it keeps production code unchanged).

## Bug-Fix Process

Not applicable. This is a task: no behavior is broken, a timing guess is removed.

## Regression Test Strategy

Not applicable. The test added in T1 guards the readiness contract; it is not a regression test of
a defect.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Prove the hypothesis with a test | Add a test in `packages/tracker-core/tests/integration.rs` that starts a `TestEnv` and, right after `started()` returns, publishes a `PeerDownloadCompleted` event on the swarm bus sender, with no announce and no yield (as `number_of_swarm_bus_listeners` does), then waits with a bounded timeout for the effect of each of the three listeners, which all handle that event: the environment has persistence enabled, and the test asserts the swarm statistics listener's effect, the in-memory downloads counter and the persisted global downloads (database and counter, with `wait_for_global_downloads_persisted`). A late subscription in any one of them then fails the test. A swarm publishes that event only for a peer already in the swarm, and `announce_peer_started` ends with a `yield_now()` that lets the listener tasks run, so an announce-based test would stay green for a listener that subscribes late; publishing directly avoids that. The two existing tests that count three receivers right after `started()` show that the listeners are subscribed; this test adds that a listener handles an event published at that moment. It passes with and without the sleep (it guards the contract, it is not a red test). The probe needs two temporary changes together, both reverted: move the subscription inside the spawned task and remove the sleep. With only one of them the 100 ms or the yield hides the late subscription. Record the probe in `manual-verification-evidence.md`. |
| T2 | DONE | Remove the sleep (Option A) | Delete the sleep and the `todo`; add a comment with the reason (subscription before spawn, 65,536-event buffer). Give `it_should_reset_in_session_completed_downloads_after_a_persistence_free_restart` a bounded wait for the first environment's in-session downloads total before it asserts it (extend the wait helper so its polling loop can wait on one counter: `wait_for_global_downloads_persisted` cannot be reused, because it needs persistence and a persisted total, and that test runs with `database = None` and no persistent listener, so it would panic). If T1 shows the contract is false, stop and update this spec to Option B or C before changing more. |
| T3 | DONE | Repeated-run evidence | After the design review and the maintainer's review of T1 and T2: 300 runs of a listener-dependent test and 100 runs of the whole tracker-core integration binary, as in #2953, each idle and under CPU load. Record the commands and results. |
| T4 | DONE | Completion review | Re-review the acceptance criteria against the evidence; record the review in the progress log. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The test, with the probe recorded as evidence | Commit after the test passes and its design review is recorded (prose-first Arrange-Act-Assert comparison). |
| T2 | The sleep removal, its comment and the bounded wait in the restart test | Commit after the tests pass, the design review of the changed fixture is recorded and the maintainer has reviewed. |
| T3 | The evidence file | Commit after the runs finish. |

Sign every commit with GPG and use a Conventional Commit message with the `tracker-core` test
scope.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created (#2986) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification (none so far)
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 18:10 UTC - Claude Code (Claude Sonnet 5.5) - Wrote the spec for the existing issue
  #2986 from the code on `develop` (`7db78c6a5`). The parent EPIC is not decided: see open
  question Q1.
- 2026-12-03 17:28 UTC - Claude Code (Claude Sonnet 5.5) - Addressed da2ce7's review of the first head: the
  test and probe design, the restart test without a bounded wait, M2 to M4, the test-development
  loop, option D, the template items and Q1 (audit: `docs/pr-reviews/pr-3150-review/PR-REVIEW.md`).
  This spec-only PR's head branch is `2986-replace-testenv-listener-start-sleep`, without the
  `-spec` suffix that `create-feature-branch` asks for; renaming it would need a new PR. After the
  merge, delete the fork branch `josecelano-bot:2986-replace-testenv-listener-start-sleep` before
  creating the implementation branch of that name from `develop`.
- 2026-12-03 18:16 UTC - Claude Code (Claude Sonnet 5.5) - Addressed CodeRabbit's review 6175216550: the T1 row
  now covers the three listeners and the M1 row names both probe changes. Addressed da2ce7's
  second review 6175774829: the restart test's wait extends the helper instead of reusing it, the
  PR description was corrected, and this entry and the stamp were added.
- 2026-12-11 12:28 UTC - Claude Code (Claude Opus 5.5) - Implementation started from `develop`. T1 done: the
  test passes with the sleep and fails 3 of 3 times under the two-change probe (V1). The spec's
  `epic` is now 2392, after the maintainer linked #2986 as its subissue.
- 2026-12-11 12:31 UTC - Claude Code (Claude Opus 5.5) - T2 done: the 100 ms sleep and its `todo` are gone from
  `TestEnv::run_jobs`, replaced by a comment with the reason, and the persistence-free restart test
  waits for the in-session total with the new `wait_for_in_session_downloads`. The whole binary
  passed three times. Stopped here for the maintainer's review before T3.
- 2026-12-11 13:28 UTC - Claude Code (Claude Opus 5.5) - Review round on PR #3220: the polling helper moved
  to `tests/common` as `wait_until` with one absolute deadline and a final comparison, tested for a
  success after the deadline; the folder was renamed to the subissue convention
  (`2986-2392-...`); `status` and `related-pr` were updated; M4 counts 14 environments (audit:
  `docs/pr-reviews/pr-3220-review/PR-REVIEW.md`).
- 2026-12-11 17:12 UTC - Claude Code (Claude Sonnet 5.5) - T3 done after the merge of PR 3220: 300 of 300 passes of the
  listener-dependent test and 100 of 100 of the whole binary, each idle and under 32 busy loops
  (V2, V3); the single-threaded run fell from 2.83 s to 1.42 s (V4). The loop commands and results
  are in `manual-verification-evidence.md`.
- 2026-12-11 17:13 UTC - Claude Code (Claude Sonnet 5.5) - T4 done: acceptance criteria and checkpoints reviewed against the
  evidence, Q2 answered (no issue for the `yield_now()` calls), no retrospective needed. This PR
  closes #2986; the spec moves to `closed/` in a close-out PR after the merge.
- 2026-12-11 17:23 UTC - Claude Code (Claude Sonnet 5.5) - Review round on PR 3229: the acceptance-criteria checkboxes are
  unticked again, because the author does not tick them (`implement-task`, Boundaries); the
  status table keeps the evidence for the reviewer. V4 now also times the default parallel run
  (no saving, as the spec expected), the evidence file records the loop script and how a pass is
  counted, and its time range was corrected (audit: `docs/pr-reviews/pr-3229-review/PR-REVIEW.md`).
- 2026-12-11 18:19 UTC - Claude Code (Claude Sonnet 5.5) - Close-out after the merge of PR 3229 (which closes #2986) and of
  PRs 3150 and 3220: the maintainer reviewed the evidence of both and ACKed them, so the acceptance
  criteria and the reviewer checkpoint are ticked here, as the close-out of sub-issue 3201 did; the status is
  `done` and the folder moved to `docs/issues/closed/`. The independent-reply checkpoint is left
  unchecked because no reviewer received this folder-style specification as a reply file.

## Acceptance Criteria

- [x] AC1: The fixed `tokio::time::sleep` in `TestEnv::run_jobs` and its `todo` are gone.
- [x] AC2: A comment in `run_jobs` records why the listeners are ready when it returns (or, with
      Options B or C, the readiness wait is bounded by one absolute deadline and fails, not hangs,
      when a listener dies before it is ready).
- [x] AC3: A maintained test shows that an event sent right after the environment started is
      handled by the listeners.
- [x] AC4: 300 runs of a listener-dependent test and 100 runs of the whole tracker-core
      integration binary pass, also under CPU load, with the commands recorded.
- [x] AC5: No production code changes, or, if Option C was needed, this spec was updated and
      approved before the production change.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core --test integration`
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Probe that the new test can fail | Temporarily make both changes of the T1 probe: subscribe inside the spawned task in `run_jobs` and remove the 100 ms sleep (with only the first, the task subscribes during the sleep and the test can pass); run the new test; revert both | The test fails; after the revert it passes | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Repeated runs of one listener-dependent test, idle and under CPU load | Loop `cargo test -p torrust-tracker-core --test integration <test>` 300 times, once idle and once with a CPU stress process | 300 passes each | DONE | `manual-verification-evidence.md` section V2 |
| M3 | Repeated runs of the whole binary, idle and under CPU load | Loop the binary 100 times, once idle and once with a CPU stress process | 100 passes each | DONE | `manual-verification-evidence.md` section V3 |
| M4 | Time saved | Time one full binary run before and after, with `-- --test-threads=1` (the default runs tests in parallel threads, so the saving does not add up, and the two 500 ms `STILL_PENDING_AFTER` tests in `test_env.rs` bound the default time from below) | The single-threaded run is shorter by about 100 ms per started environment (14 environments with the new test of T1, about 1.4 s; measure both runs on the tree that has the new test); a default run shows little or no difference | DONE | `manual-verification-evidence.md` section V4 |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | Diff of `test_env.rs`: no `tokio::time::sleep(100ms)` or `todo` left in `run_jobs` |
| AC2 | DONE | Comment in `run_jobs` (subscription before spawn, 65,536-event buffer) |
| AC3 | DONE | `it_should_make_every_listener_handle_an_event_published_right_after_the_environment_is_started` (V1) |
| AC4 | DONE | V2 (300 of 300 idle, 300 of 300 loaded), V3 (100 of 100 idle, 100 of 100 loaded) |
| AC5 | DONE | Diff stat: only `tests/` files of tracker-core and docs changed |

## Risks and Trade-offs

- **The hypothesis is wrong.** A listener may need something the subscription does not give (for
  example a swallowed `Lagged` or a first-poll side effect). Mitigation: T1 comes first; the
  probe and the repeated runs decide; the fallback is Option B.
- **Hidden reliance on the 100 ms.** A test may pass today only because the sleep gives
  listeners time to finish earlier work, such as the `load_persisted_metrics` effects or a
  previous environment's listeners on the same database. Mitigation: the 100-run binary evidence
  under load; investigate any failure before touching other helpers.
- **Faster start exposes other races.** Removing the delay may widen races in other tests that
  use the single `yield_now()` after announces. Mitigation: the restart test that had no bounded wait gets
  one (T2); the other tests use bounded waits for the effects they assert on; any exposed race
  is a bug to file separately (Q2).
- **Low priority.** The change saves about 100 ms per started environment and removes a timing guess; it
  is not a bug fix, so it must not block bug and security work.

## Open Questions

- **Q1 (parent EPIC).** Proposed parent: EPIC #2392 (test isolation), whose purpose is a robust
  suite without flaky tests. Its stated scope is shared resources (ports, images, paths,
  process-global state), which a timing guess is not, so the fit is partial. EPIC #1347 is no
  candidate: its progress log (the 2026-12-02 18:04 UTC entry on `develop`) lists #2986 among the
  follow-ups filed and handled outside that EPIC. `epic` stays `null` until the maintainer
  decides; the bot cannot link sub-issues.
- **Q2.** Should the `yield_now()` calls in the announce helpers get their own issue if the
  repeated runs show them fragile? Decide from the T3 evidence. Answer (2026-12-11 17:13 UTC): no issue.
  The 800 runs of V2 and V3 (idle and under full CPU load) had no failure, and the tests that
  announce through those helpers are among the 19 of V3, so the evidence shows no fragility.

## Implementation Completion Review

- Retrospective: `Not needed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry explaining why none was needed.
- Review (2026-12-11 17:13 UTC): all five acceptance criteria are met with evidence (the sleep and its `todo` are gone,
  `run_jobs` records the reason, the T1 test guards the contract and failed 3 of 3 times under the
  probe, 800 repeated runs passed, only `tests/` files and docs changed). No retrospective was
  needed: the work matched the spec, the review rounds changed the helper design (one shared
  deadline-checked poller) but not the approach, and the lessons are in the PR audit records.

## References

- Issue: #2986
- Related issues and PRs: #2953 (PRs #2954, #2964, #2970), EPIC #2392; EPIC #1347 (its progress log lists #2986 as handled outside it)
- Closed spec: `docs/issues/closed/2953-fix-persisted-downloads-integration-test-race/ISSUE.md`
- Code: `packages/tracker-core/tests/common/test_env.rs`, `packages/events/src/bus.rs`,
  `packages/events/src/broadcaster.rs`, `packages/udp-server/src/testing/environment.rs`
