---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: 2392
github-issue: 3449
spec-path: docs/issues/open/3449-2392-test-binds-default-health-check-port/ISSUE.md
branch: "3449-test-binds-default-health-check-port-spec"
related-pr: 3452
last-updated-utc: "2026-12-31 10:21"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/issues/open/2392-test-isolation/EPIC.md
    - docs/issues/closed/2906-2392-fixed-port-metrics-test-concurrent-runs/ISSUE.md
    - docs/issues/open/2395-2392-e2e-runner-dynamic-host-ports/ISSUE.md
    - tests/protocol/announce_port_parity.rs
    - tests/common/workspace.rs
    - tests/AGENTS.md
    - packages/configuration/src/v3_0_0/health_check_api.rs
---

<!-- skill-link: create-issue -->

# Issue #3449 - Stop the Announce Port Parity Test From Binding the Default Health-Check Port

Parent EPIC: #2392 - Test Isolation (`docs/issues/open/2392-test-isolation/EPIC.md`)

## Goal

The `protocol-announce-port-parity` integration test passes whatever else uses port `1313` on the
machine, and no integration test that starts the tracker through the shared fixture can bind the
default health-check address again without failing at once.

## Background

The tracker always starts its health-check API: the `[health_check_api]` section is not optional,
and when a configuration leaves it out the service listens on the default address
`127.0.0.1:1313` (`packages/configuration/src/v3_0_0/health_check_api.rs`).

`tests/protocol/announce_port_parity.rs` (test binary `protocol-announce-port-parity`, added on
2026-12-11 for issue #3169) starts a real tracker with its own configuration. That configuration
puts the HTTP and the UDP tracker on `0.0.0.0:0`, so the operating system picks their ports, but
it has no `[health_check_api]` section. What happens:

1. The test starts the tracker with its configuration.
2. The tracker binds the HTTP and UDP trackers on free ports, then the health-check API on the
   default `127.0.0.1:1313`.
3. When another process holds port `1313`, the bind fails, the tracker does not start, and the
   test fails with
   `ServiceStartup { service: "health check API", ... AddrInUse }`
   before it sends one announce.

The failure has nothing to do with what the test checks (announce ports). It violates the EPIC's
isolation rule 2 (prefer OS-assigned ports) and requirement 1 of `tests/AGENTS.md` (use port `0`
for bind addresses by default). The tracker itself is not wrong: the defect is in the test.

Processes that can hold port `1313` on a machine:

- **Another run of the same test**, from another checkout. The window is short (the test runs for
  about 40 ms), so two overlapping full-suite runs collide rarely.
- **A tracker started with the default configuration**, for example by hand or by a verification
  script. The test fails for as long as that tracker runs.
- **The E2E runner.** Its tracker container publishes host port `1313`
  (`src/console/ci/e2e/runner.rs`, `"1313:1313/tcp"`) for the whole run; removing that fixed host
  port is #2395.

Observed: on 2026-12-29 a pre-push hook run (`cargo test --workspace`) failed in
`it_should_give_the_same_announce_port_verdict_on_both_protocols` with the error above while
another run used the same machine; a retry passed. What held the port was not observed.

Reproduced on 2026-12-30 on `develop` at `7b94e011a` (`manual-verification-evidence.md`, V1):
with `127.0.0.1:1313` held the test fails at once; the built binary was started twice at the same
time, 100 times, and 97 of the 200 runs failed, with 97 health-check `AddrInUse` errors.

No other test has the defect. The whole workspace suite was run twice: with default features and
`127.0.0.1:1313` held (V1c in the evidence), and with all features and the four default ports held,
TCP `1313`, `1212` and `7070` and UDP `6969` (V1d). Only this test binary failed in both runs. Every other tracker configuration
under `tests/` sets the health-check address. It uses port `0`, except in child-process tests that
need a known port: `cli-configuration`, which tells configuration sources apart by their ports, and
one `lifecycle-shutdown-policy` test, which gives the tracker a port it holds itself. The shared
`ephemeral*()` configurations of `packages/test-helpers` use port `0`. The shared-resource audit (#2394) could not
find the defect: the test was added after it.

## Scope

### In Scope

- Give the test's configuration a `[health_check_api]` section with
  `bind_address = "127.0.0.1:0"`, as the other integration tests have.
- Add a guard to `start_tracker_with_config` (`tests/common/workspace.rs`), the function that
  `TrackerApplicationFixture::start` and `restart` use to start the tracker: before the start, it
  loads the configuration as the tracker does and panics, with a message that says what to add,
  when the port of the health-check address is not `0`. A missing section or address loads as the
  default port `1313`, so it is refused too. Of the 13 test binaries
  that use the fixture, 12 already pass it; the other one is the test this issue repairs.
- Add maintained tests of the guard: it refuses a configuration with no `[health_check_api]`
  section, one whose section has no `bind_address`, and one with a fixed port.
- Add to `tests/AGENTS.md` that the health-check API always starts, that its default address is
  `127.0.0.1:1313`, and that every test configuration sets it to port `0`.

### Out of Scope

- The tracker's default health-check address and making the health-check API optional: both change
  the product.
- A guard for the default addresses of the other listeners. They do not start unless the
  configuration names them, and no test leaves their address out.
- The child-process tests under `tests/common/native_tracker/`: they do not use the fixture and
  already choose their health-check port.
- The fixed host ports of the E2E runner (#2395).

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none expected.

The maintainer approved the approach on 2026-12-30, in a Claude Code session, with the words
"I approve your recommendations", in answer to these recommendations: fix the test with port
`0`; add the guard to the fixture; document the rule in `tests/AGENTS.md`; limit the guard to the
health-check address; and say in the EPIC that the test fails for as long as any process holds
port `1313`.

The approved guard read the configuration text in `TrackerApplicationFixture::start`. The review of
PR #3452 by da2ce7 suggested checking the loaded configuration in `start_tracker_with_config`
instead. This specification adopts it (progress log, 2026-12-31): the check sees what the tracker will use, including an
inherited per-value override, and the root package needs no TOML parser.

Alternatives considered:

| Alternative | Decision | Advantages | Disadvantages |
| --- | --- | --- | --- |
| Port `0` in the test's configuration | Chosen | The operating system picks a free port at bind time, so no shared resource is left; it is what the other tests do. | None known. |
| Another fixed port | Rejected | One line. | Moves the collision: two runs of the test still share the port, and so does any other user of it. |
| A fixed port on a random loopback address, as in #2906 | Rejected | Concurrent runs do not collide. | Linux only; this test has no contract on a fixed port, so the fixed port buys nothing. |
| Make the health-check API optional and turn it off in the test | Rejected | The test would start nothing it does not use. | Changes the product's configuration. |
| Change the default address to port `0` | Rejected | No test could bind `1313` by mistake. | Changes the tracker's behavior for users; the container health check and the documentation rely on port `1313`. |
| Set the address with a `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable | Rejected | No change to the configuration text. | Changes process-global state from an in-process test (EPIC rule 5). |
| The fixture adds the section when it is missing | Rejected | A test author cannot make the mistake. | The configuration written in the test is no longer the one the tracker runs. |
| The fixture refuses a configuration whose health-check port is not `0` (guard) | Chosen | The mistake fails every run with a clear message, also when port `1313` is free; the test's configuration stays the whole truth. | The fixture loads the configuration once more before the start; a future test that needs a fixed health-check port has to relax the rule. |
| The guard reads the configuration text instead of the loaded configuration | Rejected | Refuses a missing section by name, before any loading. | Needs a TOML parser in the root package; does not see a `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable. |
| Fix and document only, no guard | Rejected | Smallest change. | Nothing maintained fails when the section is forgotten again; the test fails only while something holds the port. |
| A guard in the test that holds port `1313` before the tracker starts (the #2906 shape) | Rejected | Does not read the configuration. | The guard itself would make two runs collide on port `1313`. |

Not assessed: using one of the shared configurations of `tests/common/configuration.rs` instead of
the test's own text. The guard covers both shapes.

The approved recommendations did not include a separate test of the guard. CodeRabbit and da2ce7
both noted in the review of PR #3452 that nothing maintained would fail if the guard were removed.
The author recommended tests of the guard to the maintainer in a Claude Code session. The
maintainer's next message there, on 2026-12-31, was "There is a new review from Cameron on PR 3452,
fix the findings". It does not mention the tests. The author reads it as covering them, because
that review suggests them too; the maintainer has not confirmed this reading in words.

## Design and Ownership Review

- Interface: `TrackerApplicationFixture::start` and `start_tracker_with_config` keep their
  signatures. The guard loads the workspace's configuration file with
  `bootstrap::config::initialize_configuration`, the function the application start uses, and
  checks the result before the tracker starts; it owns no resource. The workspace exists by then
  and its `TempDir` is removed when the guard panics.
- Ownership and lifetime: unchanged. The health-check listener on port `0` is released by the
  existing fixture shutdown on the success, failure and drop paths.
- Deadline: the change adds no awaited readiness operation.
- `TrackerApplicationFixture::restart` starts the tracker through the same function, so the guard
  runs there again.
- Design-review checkpoint: after the guard's first red and green runs (T2, T3), review it as the
  Test Development Loop says before T4.

### Test Development Loop

T2 and T3 change test code, so they follow the progressive test-development loop of the
`write-unit-test` skill (`.claude/skills/write-unit-test/SKILL.md`): work in the smallest
behavior-focused increment; after each passing increment, review its design with the prose-first
Arrange-Act-Assert comparison, and record the review in `manual-verification-evidence.md` before
the next increment starts. The review judges helper boundaries by named actions and abstraction
level, not caller count. Stop for the maintainer's review after the last increment, before the
commit.

## Bug-Fix Process

The defect is in a test, not in tracker behavior. Follow `.claude/skills/fix-bug/SKILL.md`:

1. Analysis: done (Background).
2. Real-artifact reproduction: done while drafting, outcome **Reproduced** (V1 in
   `manual-verification-evidence.md`); T1 repeats it on the `develop` the work starts from.
3. Regression boundary: the fixture's guard (Regression Test Strategy).
4. Red: with the guard added and the test's configuration unchanged, a single run of
   `protocol-announce-port-parity` fails with the guard's message while port `1313` is free.
5. Fix: the `[health_check_api]` section in the test's configuration.
6. Green and recheck: the test passes; then the like-for-like recheck of V1 (V2).

## Regression Test Strategy

A unit test cannot show the defect: it is a collision between processes, and the faulty value is a
default that a configuration text leaves out. The maintained guard is the check in
`start_tracker_with_config`. It is deterministic: every run of a fixture-based test binary
whose configuration leaves the health-check address on its default fails, whether or not port
`1313` is in use.

The guard has its own maintained tests, because the 13 binaries that use the fixture have valid
configurations after the fix and would still pass without it. Three tests call the fixture and
expect the guard's panic, each by text that only the guard's message has (`[health_check_api]`; the
start error says `health check API`): no `[health_check_api]` section, a section with no `bind_address`, and a
fixed port. The guard panics before a tracker starts, so the tests bind no port and can share one
binary. They go in an existing test binary of the fixture where they fit
(`tests/lifecycle/fixture_shutdown_assertion.rs` is the precedent), otherwise in a new one. They run
with no `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable in the environment, as every fixture-based
test does, and their documentation says so.

The guard and its tests are proven by:

- the red run of step 4 above (the faulty configuration, port `1313` free); and
- one mutation check, reverted after its run: with the guard removed and port `1313` free, the
  three tests, run one at a time (`-- --test-threads=1`), fail because no panic arrives. In
  parallel, two of them load the same address `127.0.0.1:1313`, and the second can meet the start
  error of the tracker instead.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Reproduce on the `develop` the work starts from | V1a and V1b repeated and recorded. Depends on nothing. |
| T2 | TODO | Add the guard to the fixture with its tests, and prove it red | The three tests of the guard pass; the guard's message in a single run of `protocol-announce-port-parity` with port `1313` free, recorded; the other 12 fixture-based binaries pass. Depends on T1. |
| T3 | TODO | Fix the test's configuration | `cargo test --test protocol-announce-port-parity` passes; the mutation check recorded; design review recorded. Depends on T2. |
| T4 | TODO | Document the rule in `tests/AGENTS.md` | The Test Infrastructure Requirements name the health-check default and the port-`0` rule. The Execution Model names the tests of the guard as an exception to the single `#[tokio::test]` runner per binary: they start no tracker. Depends on T3. |
| T5 | TODO | Recheck | V2 recorded; `linter all` passes. Depends on T3. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Reproduction evidence | Documentation-only commit. |
| T2-T3 | Guard, its tests, the test fix and their evidence. They go together: the guard alone leaves the test red. | Commit after the design review and the maintainer's review. |
| T4 | `tests/AGENTS.md` | Commit after `linter all`. |
| T5 | Recheck evidence and spec progress | Documentation-only commit. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2392-test-binds-default-health-check-port/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records the exception of `create-issue` that applies
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md` (each reproduction and recheck row is `DONE`, or `BLOCKED` with a recorded accepted limitation)
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../../../agents/orchestration.md#agents-and-artifacts))
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-30 17:03 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification as a bug and a
  sub-issue of EPIC #2392, at the maintainer's decision of 2026-12-30 recorded in the EPIC.
  Reproduced the defect on `develop` at `7b94e011a` and ran the workspace suite with the default
  ports held: only `protocol-announce-port-parity` fails (V1 in
  `manual-verification-evidence.md`). The maintainer approved the approach on 2026-12-30 in a
  Claude Code session, with the words "I approve your recommendations" (Architectural Decisions).
- 2026-12-30 17:47 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft on 2026-12-30 in a
  Claude Code session, with the words "Approve, create issue". Created GitHub issue #3449 and moved
  the spec from `docs/issues/drafts/` to `docs/issues/open/`. GitHub stored no issue type: the
  contributor account cannot set one, so a maintainer sets the type `Bug`. The spec-only pull
  request comes first (default of `create-issue`).
- 2026-12-30 17:53 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3452 against
  `develop`.
- 2026-12-31 09:43 UTC - Claude Code (Claude Opus 5.6) - First review round of PR #3452 (Greptile, CodeRabbit
  and da2ce7). Corrected the number of fixture-based binaries (13), the ports held in each
  workspace run, the count of V1b (runs, not pairs) and the V1a commands. Design changes: the guard
  checks the loaded configuration in `start_tracker_with_config`, and it gets maintained tests, at
  the maintainer's instruction of 2026-12-31 to fix the findings (Architectural Decisions).
- 2026-12-31 10:20 UTC - Claude Code (Claude Opus 5.6) - Second review of PR #3452 by da2ce7. Correction of
  the entry before this one: the maintainer's instruction did not mention the tests of the guard;
  that it covers them is the author's reading (Architectural Decisions).

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria
unticked.

- [ ] AC1: With `127.0.0.1:1313` held by another process,
  `cargo test --test protocol-announce-port-parity` passes.
- [ ] AC2: 100 pairs of the built `protocol-announce-port-parity` binary, each pair started at the
  same time, have no failure.
- [ ] AC3: `TrackerApplicationFixture::start` panics before the tracker starts, with a message that
  names the `[health_check_api]` section and port `0`, when the loaded configuration has a
  health-check port that is not `0`, which includes a configuration with no health-check address; the 13 fixture-based test binaries
  of this specification pass,
  and maintained tests cover the three refused configurations of the Regression Test Strategy.
- [ ] AC4: `cargo test --workspace --all-features` passes with TCP ports `1313`, `1212` and `7070`
  and UDP port `6969` held on `0.0.0.0`.
- [ ] AC5: `tests/AGENTS.md` says that the health-check API always starts, names its default
  address, requires port `0` for it in test configurations, and names the tests of the guard as an
  exception to the single runner per binary.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test --test protocol-announce-port-parity`
- `cargo test --workspace --all-features` (the guard runs in every fixture-based binary)

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| V1 | Reproduce | Hold `127.0.0.1:1313` and run the test; start the built binary twice at once, 100 times; run the workspace suite with port `1313` held, then with all features and the four default ports held | The test fails with the health-check `AddrInUse` error; no other test fails | DONE | `manual-verification-evidence.md` section V1 (outcome: Reproduced) |
| V2 | Recheck | The same steps on the fixed code; of the two suite runs, only the one with all features and the four ports held | The test passes with the port held; 200 of 200 runs pass; the workspace suite passes | TODO | `manual-verification-evidence.md` section V2 |

Evidence policy: every recorded command result names the toolchain that produced it, and the
evidence file follows `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`. V2 runs after the last
change to test code, including changes made to answer review findings.

### Disposable Verification Scripts

None planned. The port holder is a few lines of Python given inline in the evidence file; it is
not test code, and a Rust program would need a build for a socket that only has to stay bound.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |

## Risks and Trade-offs

- **An inherited `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable can make the guard fail.** When the
  environment moves the health-check address to a fixed port, every fixture-based test fails with
  the guard's message although its configuration is right. That is intended: the tracker would
  bind that port. When the variable moves the address to port `0`, the three tests of the guard
  fail instead, because the guard accepts what it loads. Accepted: the failure is visible, no test
  passes by mistake, and the remedy is to unset the variable. Running these tests in a child
  process without the variable would cost more than the case is worth.
- **The rule is stricter than the need.** A fixed health-check port on a per-run loopback address
  would be isolated too, and the guard refuses it. No test needs one; the test that does relaxes
  the guard and says why.
- **Tests that do not use the fixture are not guarded.** Today these are the child-process tests,
  which choose their health-check port. `tests/AGENTS.md` (T4) covers a new one.
- **Assumption:** nothing relies on this test binding port `1313`. The test never calls the
  health-check API.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If the work invalidates an assumption of this spec, changes its design materially, or finds
  something reusable, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this folder; otherwise add a progress-log
  entry that says why none was needed.
- An independent reviewer that receives this folder-style specification writes its result as a
  JSON reply file in this folder's `agent-replies/`.

## References

- Parent EPIC: #2392
- #2906: the same kind of defect in another test, already repaired
- Fixed E2E host ports: #2395
- The test: #3169, `tests/protocol/announce_port_parity.rs`
