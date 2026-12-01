---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p1
epic: null
github-issue: 3055
spec-path: docs/issues/closed/3055-key-expiry-beyond-domain-maximum/ISSUE.md
branch: "3055-key-expiry-beyond-domain-maximum"
related-pr: 3104
last-updated-utc: "2026-12-01 14:40"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/tracker-core/src/authentication/key/mod.rs
    - packages/tracker-core/src/authentication/key/peer_key.rs
    - packages/tracker-core/src/authentication/handler.rs
    - packages/tracker-core/src/databases/driver/mod.rs
    - packages/rest-api-runtime-adapter/src/v1/adapters/auth_key.rs
    - packages/axum-rest-api-server/tests/server/v1/contract/context/auth_key.rs
---

<!-- skill-link: create-issue -->

# Issue #3055 - Reject a Key Expiry Beyond the Domain Maximum With a Duration Error

Related: #3051 (the clock overflow, fixed), whose spec review found this bug, #3095 (the `PeerKey` invariant, a
follow-up of this issue), and #3093 (the MySQL column that
cannot hold an expiry after 2038), found while analyzing this one.

## Goal

The domain defines the maximum expiry of an authentication key. A request for a key that would expire after it
gets `400` "invalid auth key duration" on every path, nothing is stored, and nothing panics.

## Background

### What happens

A key's expiry is `now + seconds_valid`, kept as a `DurationSinceUnixEpoch` (unsigned 64-bit seconds). The only
check today is that the sum fits the clock (#3051). Two ranges below that pass the check and then fail:

1. **Beyond the largest calendar date** (expiry above 8210266876799 seconds, year 262142; for example
   `seconds_valid` 10^13). The key is created, **stored in the database and loaded in memory**. Then the REST
   adapter builds the response with `PeerKey::expiry_time()`, which converts the expiry to a `chrono` date with an
   `unwrap()` and panics. The client gets an empty reply and never learns the key that now exists.
2. **Beyond what the stores hold** (expiry above `i64::MAX` seconds; for example `seconds_valid` 2^63). The
   SQLite, PostgreSQL and MySQL stores convert the expiry with `i64::try_from` and fail with
   `Error::MalformedDatabaseRecord`, which becomes `PeerKeyError::DatabaseError`, `AuthKeyError::Database` and a
   `500` that carries the store's error text. Nothing is stored.

Both happen on the three paths: `POST /api/v1/keys` with a random key, the same with a pre-generated key, and
the generate-key endpoint `POST /api/v1/key/{seconds_valid}`.

### Why

The domain has no maximum expiry of its own. The `u64` range came with `std::time::Duration`; nobody chose it.
So the limit is set by accident, by whichever collaborator is narrower: `chrono` for the date, the signed 64-bit
columns for the stores. The domain promises that every expiring key has a date (`PeerKey::expiry_time`, the
`expiry_time` field of the API resource, `Display`), so it cannot accept an expiry that has no date.

### Which contract it violates

A duration the tracker cannot honour is a client error: the pre-existing overflow case answers `400` "invalid
auth key duration". The same answer is expected here. `PeerKey::expiry_time` documents its panic as "extremely
unlikely, happening roughly 292.5 billion years from now"; a client-controlled `u64` makes it trivial, and the
real limit is much lower (year 262142).

### Impact

Only a holder of an admin token can reach these endpoints. Observable today: for range 1, an empty reply, a
panic line in the log and a stored key nobody was told about (it stays valid until removed); for range 2, a
`500` that suggests a server fault and exposes the database driver's error text. The tracker keeps serving and
restarts cleanly with such keys stored.

### Reproduction

**Reproduced** against a real tracker and at the unit seam on 2026-11-30. See
[`manual-verification-evidence.md`](manual-verification-evidence.md).

## Decision

The limit is a domain rule, checked before anything is stored (maintainer decision, 2026-11-30). Persistence is
an implementation detail: every store must hold what the domain allows, and the domain does not learn its limit
from a store. The alternative, mapping `MalformedDatabaseRecord` on insert to a duration error, was rejected: it
turns a database error into a client error, depends on each driver behaving alike, validates after the attempt,
and does not cover range 1 at all.

The maximum is **the largest expiry that has a calendar date**: 8210266876799 seconds since the Unix epoch
(`chrono::DateTime::<Utc>::MAX_UTC`, `+262142-12-31 23:59:59 UTC`). It is not an arbitrary lower limit: it is
what the existing promise "an expiring key has an expiry date" already implies. It is far below `i64::MAX`, so
range 2 is rejected by the same rule and the stores' conversion can no longer fail for a key the domain made.

Changes in `torrust-tracker-core`:

| Item                                   | Change                                                                                         |
| -------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `key::MAX_KEY_EXPIRY` (new, `pub`)     | `DurationSinceUnixEpoch` of 8210266876799 seconds, documented as the largest expiry with a date |
| `key::expiry_from_now` (new, `pub(crate)`) | `fn(lifetime: Duration) -> Result<DurationSinceUnixEpoch, DurationOverflow>`: the one place that computes an expiry; fails when the sum overflows the clock or exceeds `MAX_KEY_EXPIRY` |
| `key::generate_key`                    | uses it; same signature                                                                        |
| `KeysHandler::add_peer_key`            | the pre-generated branch uses it in place of its own `CurrentClock::now_add` check             |
| `key::DurationOverflow`, `PeerKeyError::DurationOverflow` | messages and docs say "exceeds the maximum key expiry", not only "overflows the clock"; the fields do not change |
| `PeerKey::expiry_time`                 | `# Panics` doc states the real limit and that keys made by `generate_key` and `KeysHandler` never reach it |

No REST change is needed: both handlers already answer `AuthKeyError::DurationOverflow` with `400`.

## Scope

### In Scope

- The items in the table above and their unit tests.
- A unit test that pins `MAX_KEY_EXPIRY` to `chrono::DateTime::<Utc>::MAX_UTC`, so a `chrono` change is noticed.
- A driver test next to the shared driver suite (`databases/driver/mod.rs`, `run_maximum_key_expiry_test`): a key
  that expires at `MAX_KEY_EXPIRY` is stored and loaded unchanged. The SQLite and PostgreSQL driver tests call it
  after `run_tests`. The MySQL driver test does not until #3093; see Risks.
- REST contract tests for the three paths, with both example values.

### Out of Scope

- The MySQL `valid_until` column (`INT(10)`, 32-bit): #3093.
- Making `PeerKey` enforce the maximum by construction (private fields and a validating constructor), so that
  `expiry_time` cannot panic for any `PeerKey`, including one loaded from a database row written before this fix
  or by hand. Today `valid_until` is a `pub` field. It changes the public type and every place that builds a
  `PeerKey`, so the maintainer decided on 2026-11-30 to track it in its own issue: #3095.
- Rows already stored with an expiry above the maximum by this bug. Loading them does not panic (evidence V1,
  step 10); only formatting their expiry as a date does. No migration is planned.
- The name of `Error::MalformedDatabaseRecord` for an insert whose value does not fit (no record is malformed),
  and the store error text in the `500` body. Candidate follow-ups.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known. The decision above is recorded here.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. Analysis: no domain maximum; the `unwrap()` in the date conversion and the `i64::try_from` in the stores are
   where the two ranges surface (hypothesis above, confirmed by the panic location and the `500` text).
2. Reproduction: real tracker plus a temporary unit test, recorded in
   [`manual-verification-evidence.md`](manual-verification-evidence.md) (**Reproduced**).
3. Regression-test boundary: see below.
4. Red run recorded before the fix (T2).
5. Fix (T3), then green run and like-for-like recheck against a real tracker after the last production change
   (T4).

## Regression Test Strategy

The tests use the stopped test clock where the exact boundary matters. Example values: `B1` = an expiry one
second above `MAX_KEY_EXPIRY`; `B2` = `seconds_valid` 2^63.

| Boundary                                         | Test (sketch)                                                                 | Why this boundary                                            |
| ------------------------------------------------ | ----------------------------------------------------------------------------- | ------------------------------------------------------------ |
| `key::generate_key` (unit)                       | an expiry equal to `MAX_KEY_EXPIRY` is accepted; `B1` and `B2` return `DurationOverflow` | The causal seam for the random paths.                |
| `KeysHandler::add_peer_key` (unit)               | random and pre-generated: `B1` and `B2` return `PeerKeyError::DurationOverflow`, and no key is stored or loaded in memory | The pre-generated branch has its own check today. |
| `KeysHandler::generate_expiring_peer_key` (unit) | `B1` and `B2` return `PeerKeyError::DurationOverflow`                         | The API behind the generate-key endpoint.                    |
| `MAX_KEY_EXPIRY` (unit)                          | equals `DateTime::<Utc>::MAX_UTC`; `expiry_time()` of a key at the maximum does not panic | Pins the constant to its reason.                 |
| Driver suite                                     | a key expiring at `MAX_KEY_EXPIRY` is stored and loaded unchanged             | Proves each store holds the domain maximum.                  |
| REST contract (three paths)                      | `400` "invalid auth key duration" for 10^13 and 2^63 seconds                  | The behaviour clients see; the reproduction, automated.      |

Written first and run red against the unfixed code: the `KeysHandler` tests (`B1` returns `Ok`, `B2` returns
`DatabaseError`) and the contract tests (empty reply, `500`). The `generate_key` and `MAX_KEY_EXPIRY` tests need
the new constant, so they are added with the fix and proven by mutate-then-restore (remove the maximum check).
The driver test is green before and after on SQLite and PostgreSQL: it guards the stores, not this fix.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                                                   | Notes / Expected Output                                                        |
| --- | ------ | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| T0  | DONE   | Analyze, reproduce against a real tracker and at the unit seam                         | Evidence sections V1 and V2.                                                   |
| T1  | DONE   | Write the `KeysHandler` and REST contract regression tests                             | Tests compile against the current API.                                         |
| T2  | DONE   | Run them red and record the output                                                     | `Ok` or `DatabaseError` in place of `DurationOverflow`; empty reply and `500`. Evidence V2b. |
| T3  | DONE   | Fix: `MAX_KEY_EXPIRY`, the shared expiry function, both callers, messages and docs; add the `generate_key`, constant and driver tests | Mutate-then-restore proves the new unit tests. Evidence V2c. |
| T4  | DONE   | Green run, `linter all`, like-for-like recheck against a real tracker                  | The ten steps of V1: `400` for requests 2 to 7, nothing stored. Evidence V3.   |
| T5  | DONE        | Review loop, completion review                                                         | Checks green, reviews addressed.                                               |

## Commit Points

| Task  | Coherent change set                                         | Commit policy                                        |
| ----- | ----------------------------------------------------------- | ---------------------------------------------------- |
| T1-T2 | Failing regression tests plus red evidence                  | Commit after focused validation and required review. |
| T3    | Production change and the tests that need the new constant  | Commit after focused validation and required review. |
| T4    | Green and recheck evidence                                  | Commit after focused validation and required review. |

Tests follow the `write-unit-test` skill. The test-design review (the prose-first Arrange-Act-Assert comparison)
of each passing increment is recorded in `test-design-review.md` in this folder, before maintainer review and
commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3055-key-expiry-beyond-domain-maximum/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-30 17:14 UTC - Claude Code (Claude Fable 5.2) - Analyzed and reproduced the bug; found the date-conversion panic and the MySQL column limit (#3093); maintainer chose a domain maximum checked before storing, with the panic folded into this issue; spec drafted - [evidence](manual-verification-evidence.md)
- 2026-11-30 17:21 UTC - Claude Code (Claude Fable 5.2) - Maintainer decided that the `PeerKey` invariant is a separate issue; #3095 filed; spec-only PR next
- 2026-12-01 09:46 UTC - Claude Code (Claude Fable 5.2) - Spec PR #3096 merged (maintainer ACK on its head commit); T1 and T2 done: twelve `KeysHandler` and REST contract cases written and seen red - [evidence](manual-verification-evidence.md) section V2b
- 2026-12-01 09:50 UTC - Claude Code (Claude Fable 5.2) - T3 done: `MAX_KEY_EXPIRY` and `expiry_from_now`, used by `generate_key` and the pre-generated branch; the affected packages and the three driver suites pass; six mutations each fail the expected tests - [evidence](manual-verification-evidence.md) section V2c
- 2026-12-01 09:51 UTC - Claude Code (Claude Fable 5.2) - T4 done: the ten steps of V1 repeated on the fixed build: `400` on the six requests, only the control key stored, no panic; test-design review written - [evidence](manual-verification-evidence.md) section V3, [test-design review](test-design-review.md)
- 2026-12-01 09:51 UTC - Claude Code (Claude Fable 5.2) - Completion review: the result matches the Decision table. Small differences, none material: the driver test is a separate entry point (`run_maximum_key_expiry_test`) and not a line of `run_tests`, so MySQL can leave it out; the rule counts whole seconds; a test-only `InMemoryKeyRepository::is_empty`; a notice of the limit in the REST API docs of the auth key context. No retrospective needed
- 2026-12-01 14:12 UTC - Claude Code (Claude Fable 5.2) - T5 done: fix PR #3104 merged (one round of review fixes; approved by `da2ce7`, maintainer ACK on its head commit) and issue #3055 closed on GitHub; spec archived to `docs/issues/closed/`. The MySQL call to `run_maximum_key_expiry_test` stays with #3093
- 2026-12-01 14:40 UTC - Claude Code (Claude Fable 5.2) - Review of the archive PR #3111: the archive commit had ticked the reviewer checkpoint and the acceptance criteria, which the author of the work must not do. They are unticked again: no reviewer recorded a criterion-level validation, and the approval and the ACK of #3104 name a commit. The Acceptance Verification table holds the author's evidence for each criterion

## Acceptance Criteria

- [ ] AC1: `key::MAX_KEY_EXPIRY` exists, equals the largest `chrono` UTC date in seconds, and is documented.
- [ ] AC2: `key::generate_key` accepts an expiry equal to the maximum and returns `DurationOverflow` above it.
- [ ] AC3: `KeysHandler::add_peer_key` (random and pre-generated) and `generate_expiring_peer_key` return
      `PeerKeyError::DurationOverflow` above the maximum, and store nothing.
- [ ] AC4: the three REST paths answer `400` "invalid auth key duration" for 10^13 and 2^63 seconds, with no
      panic and no key stored.
- [ ] AC5: a key expiring at the maximum is stored and loaded unchanged by SQLite and PostgreSQL (MySQL: see
      Risks).
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`; `cargo test -p torrust-tracker-core -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server`;
  the PostgreSQL and MySQL driver suites (`--features db-compatibility-tests`); the pre-commit and pre-push
  checks.

### Manual Verification Scenarios

| ID  | Scenario                                    | Human-oriented command/steps                                          | Expected Result                                                              | Status | Evidence                                     |
| --- | ------------------------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Before the fix: ten steps on a real tracker | The `curl` requests, the database query and the restart of V1         | Empty replies and three stored keys for 10^13; `500` for 2^63; `200` control | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Before the fix: date-conversion boundary    | Temporary test, `cargo test -p torrust-tracker-core`                  | Panic from 8210266876800 seconds                                             | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | After the fix: the same ten steps as M1     | The same commands against the fixed build                             | `400` for requests 2 to 7; only the control key stored; no panic in the log  | DONE   | `manual-verification-evidence.md` section V3 |

The M3 recheck runs after the last production change, including changes made for review findings.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | DONE   | `key::MAX_KEY_EXPIRY` and its doc; test `it_should_pin_the_maximum_key_expiry_to_the_last_second_that_has_a_calendar_date`; mutation M5 (evidence V2c) |
| AC2   | DONE   | `generate_key` tests in `when_the_key_would_expire_after_the_maximum_key_expiry`; mutations M1 to M4 (evidence V2c) |
| AC3   | DONE   | The six `KeysHandler` cases: red in evidence V2b, green in V2c; mutations M1 and M6 |
| AC4   | DONE   | The six REST contract cases: red in V2b, green in V2c; the real tracker in V3 |
| AC5   | DONE   | `it_should_save_and_load_a_key_that_expires_at_the_maximum_key_expiry` passes in the SQLite and PostgreSQL driver suites (evidence V2c); MySQL: not run, #3093 |

The acceptance-criteria checkboxes above are left for the reviewer to tick.

## Risks and Trade-offs

- **MySQL cannot hold the maximum until #3093 is fixed.** The driver test would fail on MySQL. This fix was ready
  before #3093, so the MySQL driver test does not call `run_maximum_key_expiry_test`; a comment there names #3093,
  which adds the call. Until then MySQL keeps answering `500` for an expiry between 2038 and the maximum, as today.
- The maximum depends on `chrono`'s range. Mitigation: the pinning test; the constant is a literal, so a
  `chrono` change fails a test and does not silently move the limit.
- `DurationOverflow` now names two causes (the clock and the maximum). Mitigation: the message and docs say so;
  the clock case is unreachable in practice once the maximum applies, but `now_add` stays checked.
- A `PeerKey` built outside `generate_key` and `KeysHandler` can still carry an expiry above the maximum: #3095.

## Implementation Completion Review

- Retrospective: `Not needed`: no material discovery (see the progress log)
- After implementation, compare the result with this specification. Create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this folder when there are invalidated assumptions, material
  design changes, unexpected validation findings or reusable lessons; otherwise add a progress-log entry that says
  why the work had no material discovery.

## References

- Related issues: #3051, #3093, #3095
- Related ADRs: none
