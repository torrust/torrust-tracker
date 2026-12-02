---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p3
epic: null
github-issue: 2986
spec-path: docs/issues/open/2986-replace-testenv-listener-start-sleep/ISSUE.md
branch: "2986-replace-testenv-listener-start-sleep"
related-pr: null
last-updated-utc: "2026-12-02 18:10"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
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
guarantee the listeners ran; tests that need a processed event already use bounded waits. That
helper is a separate decision and is not changed here unless the evidence for this issue shows it
interacts with the sleep removal (see open question Q2).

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
  states the reason and that no unused constant remains.

## Design Options

| Option | Description | Production change | Verdict |
| ------ | ----------- | ----------------- | ------- |
| A | Remove the sleep. The subscription happens before `run_jobs` returns, so buffered events reach the listeners. Record the reason in a comment and prove it with a test plus repeated runs. | None | **Recommended** |
| B | Keep a wait, but make it event-based: wrap each spawned listener future in the fixture and signal a `oneshot` when it starts, or wait until it has handled a probe event. | None (the listener API stays) | Fallback if the evidence disproves A |
| C | Give the `run_*_event_listener` functions a readiness signal (for example a returned `Notify` or a started handle). | Yes (public listener API) | Rejected unless A and B cannot work |
| D | Poll with a bounded timeout for an observable effect (for example the listener's "started" log or a metric). | None | Rejected: the effect exists only after the first event, so it needs a probe event that pollutes the metrics the tests assert on |

Why A first: the fixture's whole problem is a wait for something that cannot be observed to
matter. When the channel already buffers events from the moment of subscription, "ready" is true
at `run_jobs` return, and any extra wait is wrong by construction. B and C add machinery to wait
for a state that the channel already guarantees. A "joined start handle" (awaiting the
`JoinHandle`) is not an option: the handle completes only when the listener ends.

Where the evidence disagrees, B is preferred over C (it keeps production code unchanged).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | TODO | Prove the hypothesis with a test | Add a test in `packages/tracker-core/tests/` that starts a `TestEnv`, sends a download-completed announce immediately, and waits with a bounded timeout for the counter. It must pass with and without the sleep (it guards the contract, it is not a red test). Run a probe where the subscription is moved inside the spawned task (temporary, reverted) to show the test can fail; record it in `manual-verification-evidence.md`. |
| T2 | TODO | Remove the sleep (Option A) | Delete the sleep and the `todo`; add a comment with the reason (subscription before spawn, 65,536-event buffer). If T1 shows the contract is false, stop and update this spec to Option B or C before changing more. |
| T3 | TODO | Repeated-run evidence | 300 runs of a listener-dependent test and 100 runs of the whole tracker-core integration binary, as in #2953, plus the same under CPU load. Record the commands and results. |
| T4 | TODO | Completion review | Re-review the acceptance criteria against the evidence; record the review in the progress log. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The test, with the probe recorded as evidence | Commit after focused validation and required review. |
| T2 | The sleep removal and its comment | Commit after focused validation and required review. |
| T3 | The evidence file | Commit after the runs finish. |

Sign every commit with GPG and use a Conventional Commit message with the `tracker-core` test
scope.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted
- [ ] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created (#2986) and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 18:10 UTC - Claude Code (Claude Sonnet 5.5) - Wrote the spec for the existing issue
  #2986 from the code on `develop` (`7db78c6a5`). The parent EPIC is not decided: see open
  question Q1.

## Acceptance Criteria

- [ ] AC1: The fixed `tokio::time::sleep` in `TestEnv::run_jobs` and its `todo` are gone.
- [ ] AC2: A comment in `run_jobs` records why the listeners are ready when it returns (or, with
      Options B or C, the readiness wait is bounded by one absolute deadline and fails, not hangs,
      when a listener dies before it is ready).
- [ ] AC3: A maintained test shows that an event sent right after the environment started is
      handled by the listeners.
- [ ] AC4: 300 runs of a listener-dependent test and 100 runs of the whole tracker-core
      integration binary pass, also under CPU load, with the commands recorded.
- [ ] AC5: No production code changes, or, if Option C was needed, this spec was updated and
      approved before the production change.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core --test integration`
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Probe that the new test can fail | Temporarily subscribe inside the spawned task in `run_jobs`, run the new test, revert | The test fails; after the revert it passes | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Repeated runs of one listener-dependent test | Loop `cargo test -p torrust-tracker-core --test integration <test>` 300 times | 300 passes | TODO | `manual-verification-evidence.md` section V2 |
| M3 | Repeated runs of the whole binary, idle and under CPU load | Loop the binary 100 times, once idle and once with a CPU stress process | 100 passes each | TODO | `manual-verification-evidence.md` section V3 |
| M4 | Time saved | Time one full binary run before and after | The run is shorter by about 100 ms per started environment | TODO | `manual-verification-evidence.md` section V4 |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | TODO | Diff of `test_env.rs` |
| AC2 | TODO | Diff of `test_env.rs` |
| AC3 | TODO | The new test |
| AC4 | TODO | V2, V3 |
| AC5 | TODO | Diff stat |

## Risks and Trade-offs

- **The hypothesis is wrong.** A listener may need something the subscription does not give (for
  example a swallowed `Lagged` or a first-poll side effect). Mitigation: T1 comes first; the
  probe and the repeated runs decide; the fallback is Option B.
- **Hidden reliance on the 100 ms.** A test may pass today only because the sleep gives
  listeners time to finish earlier work, such as the `load_persisted_metrics` effects or a
  previous environment's listeners on the same database. Mitigation: the 100-run binary evidence
  under load; investigate any failure before touching other helpers.
- **Faster start exposes other races.** Removing the delay may widen races in other tests that
  use the single `yield_now()` after announces. Mitigation: those tests already use bounded
  waits for the effects they assert on; any exposed race is a bug to file separately (Q2).
- **Low priority.** The change saves about 100 ms per started environment and removes a timing guess; it
  is not a bug fix, so it must not block bug and security work.

## Open Questions

- **Q1 (parent EPIC).** Proposed parent: EPIC #2392 (test isolation), whose purpose is a robust
  suite without flaky tests. Its stated scope is shared resources (ports, images, paths,
  process-global state), which a timing guess is not, so the fit is partial. The other candidate
  is EPIC #1347. `epic` stays `null` until the maintainer decides; the bot cannot link
  sub-issues.
- **Q2.** Should the `yield_now()` calls in the announce helpers get their own issue if the
  repeated runs show them fragile? Decide from the T3 evidence.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry explaining why none was needed.

## References

- Issue: #2986
- Related issues and PRs: #2953 (PRs #2954, #2964, #2970), EPIC #2392, EPIC #1347
- Closed spec: `docs/issues/closed/2953-fix-persisted-downloads-integration-test-race/ISSUE.md`
- Code: `packages/tracker-core/tests/common/test_env.rs`, `packages/events/src/bus.rs`,
  `packages/events/src/broadcaster.rs`, `packages/udp-server/src/testing/environment.rs`
