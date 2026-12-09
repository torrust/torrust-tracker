---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3095
spec-path: docs/issues/closed/3095-peerkey-expiry-by-construction/ISSUE.md
branch: "3095-peerkey-expiry-by-construction"
related-pr: 3185
last-updated-utc: "2026-12-09 18:06"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/tracker-core/src/authentication/key/peer_key.rs
    - packages/tracker-core/src/authentication/key/mod.rs
    - packages/tracker-core/src/authentication/handler.rs
    - packages/tracker-core/src/databases/driver/mod.rs
    - packages/rest-api-runtime-adapter/src/v1/adapters/auth_key.rs
    - docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3095 - Make PeerKey Enforce the Maximum Key Expiry by Construction

Related: #3055 (added `MAX_KEY_EXPIRY` and checks it where the tracker creates keys; this issue is its follow-up),
issues #3051 and #3093 (the latter independent: the MySQL column width) and finding F3 of
[`docs/issues/closed/2902-1347-add-tests-tracker-core/`](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md)
(`Key` derives `Deserialize` without validation).

Parent EPIC: none (maintainer decision Q6, below). No EPIC fits: #773 (the 2024 key overhaul) is closed, #1347 is
test coverage and #2993 is about secrets.

## Goal

No `PeerKey` can exist with an expiry above `key::MAX_KEY_EXPIRY`, so `PeerKey::expiry_time()` and `Display` cannot
panic and the `# Panics` section of `PeerKey::expiry_time` goes. A stored row above the maximum is handled by an explicit,
documented decision (Q3), not by a latent panic.

## Background

### What happens

`PeerKey` couples the secret `Key` with `valid_until: Option<DurationSinceUnixEpoch>` (`None` means a permanent
key). It has two `pub` fields and derives `Serialize` and `Deserialize`. Any code can therefore build one with an
expiry that has no calendar date (above 8210266876799 seconds, `chrono::DateTime<Utc>::MAX_UTC`). For such a key
`expiry_time()` unwraps a `None` in `torrust-clock` (`conv/mod.rs:48`) and panics, and so does `Display`, which
calls it. A stored row alone does not panic: no production path formats a loaded key (the REST adapter formats
only a key it has just created, and #3055 evidence V1 step 10 shows a tracker that loads such rows with no panic).
The panic needs a caller that formats such a key, such as a struct literal or a future reader. **Reproduced** on `torrust/develop` (`7db78c6a5`) on 2026-12-02, see
[`manual-verification-evidence.md`](manual-verification-evidence.md) V1.

### Where a `PeerKey` is built (verified, evidence V2)

| Site                                                         | Expiry source                              | Maximum checked today        |
| ------------------------------------------------------------ | ------------------------------------------ | ---------------------------- |
| `key::generate_key`                                          | `expiry_from_now`                          | yes (#3055)                  |
| `KeysHandler::add_expiring_peer_key` (`pub(crate)`)          | caller's `expiry_from_now`                 | yes, by the caller           |
| `databases::driver::peer_key_from_row` (all three stores, `load_keys` and `get_key_from_keys`) | stored `valid_until` via `parse_valid_until` | **no**: it rejects only negative values |
| Tests in `tracker-core` (many struct literals)               | literals                                   | not applicable               |
| Outside `tracker-core`                                       | none builds one; the REST adapter and one contract test read it | not applicable |

So after #3055 the open doors are: (1) a database row above the maximum (written by hand, or stored by the bug #3055
fixed), (2) a struct literal in a dependent crate (a public type of `torrust-tracker-core`), (3) the derived
`Deserialize`, which also skips `Key::new` (F3). Nothing in the workspace deserializes a `PeerKey` today, so (3) is
latent.

### The loading decision is a startup decision

`load_keys` collects `peer_key_from_row` over all rows, so one row that returns an error fails the whole load.
`src/app.rs:378` turns that into `Error::InitialPersistenceLoad`, so a **private** tracker does not start (a public
one skips the key load, so it still starts), and the REST `reload_keys` fails on any tracker. This is already what a
negative `valid_until` does. A validating loader would apply the same to a row above the maximum, so a database that
holds such a row would stop a private tracker from starting after the upgrade. Today such a row loads fine. Decision: Q3.

### Impact

Low today: the panic needs a hand-written row or a future caller. The value is the invariant: a public type that
cannot hold an invalid value, and the removal of the `# Panics` section of `PeerKey::expiry_time`.

## Design

The invariant belongs to the expiry, not to the key. The secret `Key` stays out of scope (Q5).

### Options considered

**Option A: a `KeyExpiry` newtype (decided, Q1).** `pub struct KeyExpiry(DurationSinceUnixEpoch)` with a private
field, `KeyExpiry::new(Duration) -> Result<Self, ExpiryTooLate>` (or `TryFrom<Duration>`), `as_duration()`, and an
infallible `date_time()` (the logic of today's `expiry_time`). `PeerKey { pub key: Key, pub valid_until:
Option<KeyExpiry> }` keeps public fields: an invalid state is unrepresentable because the field type cannot hold it.
Serde: `#[serde(try_from = "Duration", into = "Duration")]` on `KeyExpiry`, so the serialized form of a `PeerKey` is
unchanged (`{"secs":..,"nanos":..}`, the shape that #108 once changed by accident) and an out-of-range value fails to
deserialize. `expiry_from_now` returns `KeyExpiry`, so the checks of #3055 move into the type and cannot be forgotten.
Churn: every struct literal `valid_until: Some(d)` becomes `Some(KeyExpiry::new(d)?)`; `PeerKey::expiry_time()` can
stay as a thin infallible wrapper. It keeps `None` as the permanent key, as #979 decided (the `0` sentinel was
rejected there).

**Option B: private fields and `PeerKey::new(key, Option<Duration>) -> Result<Self, _>`.** Fields become private, with
accessors `key()` and `valid_until()`; serde through `#[serde(try_from = "PeerKeyDto")]`. No new type, but a larger
break: every field access (`peer_key.valid_until`, `peer_key.key`) in the workspace changes, struct literals become
fallible constructor calls, and the invariant is checked at the key level while the rule is about the expiry.
Discarded: a wider break for the same guarantee.

**Option C: keep the public type, validate only on load (reject in `parse_valid_until`).** Closes the database door
only; a struct literal or a deserialized payload still panics. Discarded: it does not meet the goal. Effort is the
only reason to prefer it, and the maintainer wants the right design before 4.0.0.

### Name of the type (decided, Q2)

`KeyExpiry`, in `packages/tracker-core/src/authentication/key/key_expiry.rs`, re-exported from `authentication::key`
next to `MAX_KEY_EXPIRY` and `PeerKey`, with its error type `ExpiryTooLate` beside it. A search of the issues, the specs
and the code history found no earlier type or name for it. Alternatives discarded:

| Name            | Why it was discarded                                                                                     |
| --------------- | -------------------------------------------------------------------------------------------------------- |
| `ValidUntil`    | Mirrors the field name but says nothing about the domain; it would read as a timestamp, not a rule.      |
| `PeerKeyExpiry` | Ties the type to `PeerKey`, while the rule is about an expiry time and the type is reusable.              |
| `ExpiringKey`   | A retired name for a whole key (#171, #215, renamed `PeerKey` in #979); reusing it would mislead readers. |
| `Expiry`        | Too generic for a public type of a crate that other domains (whitelist, sessions) may also use.           |

### Effects

- **REST API**: no change. Requests are already rejected with `400` (#3055); responses format the expiry from a
  `KeyExpiry`, which cannot fail. The REST resource keeps `valid_until` as a plain number plus `expiry_time` (#120).
- **Stores**: `peer_key_from_row` builds the `KeyExpiry`; an out-of-range value is `Error::MalformedDatabaseRecord`
  with a message naming the maximum (never the key: it is a secret). Insert paths already hold a `PeerKey`, so the
  `i64::try_from` in the stores cannot fail for it.
- **Public API (breaking)**: `PeerKey::valid_until` changes type; `generate_key` and `KeysHandler` keep their
  signatures; `KeyExpiry` and its error are new `pub` items. `MAX_KEY_EXPIRY` stays `pub`.
  `torrust-tracker-core` is not published yet (row 14 of #2583, `BLOCKED` at 0.1.0), so no semver bump is owed; the
  change is recorded in that row's note, as the break of EPIC #1488 SI-25 is for the release notes of the first
  publish.
- **Sub-second part (Q4)**: see the decisions below.

## Decisions of the Maintainer

Q1 to Q6 were answered by the maintainer on 2026-12-08.

- **Q1. Design: Option A**, the `KeyExpiry` newtype.
- **Q2. Name: `KeyExpiry`** in `authentication::key` (alternatives and reasons above).
- **Q3. A stored row above the maximum: (a) plus (d).** `peer_key_from_row` rejects it as
  `Error::MalformedDatabaseRecord`, with a message that names the maximum and never the key. On a private tracker one
  such row stops the startup (`Error::InitialPersistenceLoad`), and `reload_keys` fails on any tracker; this is what a
  negative `valid_until` does today. The upgrade notes document how an operator repairs such a row (set it to a valid
  expiry, or remove the key). The other options were discarded: (b) skipping the row with a warning can lose a key
  silently, and (c) clamping changes stored data without telling anyone.
- **Q4. Truncate to whole seconds** when a `KeyExpiry` is built (the stores keep no fractions, so what is in memory is
  what is stored). Cost: `key::verify_key_expiration` (`key/mod.rs`) compares the full `Duration` today
  (`valid_until < current_time`), so a key expires up to one second earlier than now. Tests that pin the fraction get a
  new expectation: `it_should_ignore_the_fraction_of_a_second_which_no_store_keeps`,
  `it_should_expire_a_key_only_strictly_after_its_expiry_time`, the `with_nanoseconds` case of
  `it_should_generate_a_key_that_expires_at_now_plus_its_lifetime`, and the property
  `it_should_expire_a_key_exactly_when_its_expiry_is_before_now`. The change is listed in the breaking-change notes.
- **Q5. `Key` validation is a separate issue.** F3 (`Key` derives `Deserialize` without `Key::new`'s check) is not
  part of #3095. The fix needs `TryFrom<String> for Key` plus `#[serde(try_from = "String")]` and its own tests (the
  precedent is #976). The issue is filed after this spec is merged.
- **Q6. Parent EPIC: none.** The issue stays standalone.

## Scope

### In Scope

- `KeyExpiry`, `PeerKey` and every construction and read site in the workspace (production and tests).
- `peer_key_from_row` and the three stores' load paths (Q3), and the whole-second rule of `verify_key_expiration` (Q4).
- Removal of the `# Panics` section of `PeerKey::expiry_time` and of the "built directly" caveat in
  `MAX_KEY_EXPIRY`'s docs. (`Key::random` has its own `# Panics` section; it is not part of this issue.)
- Docs, the upgrade note of Q3 and the breaking-change entry in the #2583 row of `torrust-tracker-core`.

### Out of Scope

- The MySQL `valid_until` column width: #3093 widened it to `BIGINT`, so all three stores can hold a row above the
  maximum and the driver tests cover all three.
- A migration that rewrites existing rows.
- Validation of `Key` (Q5, its own issue).

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known. The decisions are recorded here.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md): analysis and reproduction are done
([evidence](manual-verification-evidence.md) V1, V2); the regression tests are written and run red first (T2), then
the fix (T3 to T5), then the green run and a like-for-like recheck (T6).

## Regression Test Strategy

| Boundary                                  | Test (sketch)                                                                                              |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Expiry type or constructor (unit)         | the maximum is accepted; one second above is rejected; `expiry_time()` of the maximum does not panic        |
| `peer_key_from_row` (unit)                | a stored value above the maximum gives the Q3 outcome; the maximum loads; a negative value still fails      |
| Serde (unit)                              | a payload above the maximum fails to deserialize; a valid `PeerKey` round-trips with the unchanged format   |
| Driver suite (SQLite, PostgreSQL, MySQL)  | a row above the maximum written with raw SQL gives the Q3 outcome on `load_keys` and `get_key_from_keys`    |
| Startup (`src/app.rs`, integration)       | a private tracker with such a row fails to start with the documented error that names the maximum and no key; a public tracker still starts |

Written first and seen red where they can compile against the current API (the loader and driver tests); the
type-level tests need the new API and are proven by mutate-then-restore (remove the check).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status      | Task                                                         | Notes / Expected Output                                                  |
| --- | ----------- | ------------------------------------------------------------ | ------------------------------------------------------------------------ |
| T0  | DONE        | Analyze and reproduce                                        | [Evidence](manual-verification-evidence.md) V1 to V3.                    |
| T1  | DONE        | Maintainer answers Q1 to Q6                                  | Recorded in "Decisions of the Maintainer". Implementation starts only after the spec is merged and he says go. |
| T2  | DONE        | Loader and driver regression tests, run red                  | Red output recorded in the evidence.                                     |
| T3  | DONE        | Add `KeyExpiry`, its constructor and serde beside the existing code | Compiles on its own: `PeerKey`, `expiry_from_now` and `generate_key` are unchanged. Unit tests per the strategy; mutate-then-restore. |
| T4  | DONE        | One compiling increment: `PeerKey::valid_until` becomes `Option<KeyExpiry>`, `expiry_from_now` returns `KeyExpiry`, and every construction and read site (production, then tests) migrates | Workspace compiles and its tests run; `PeerKey::expiry_time` has no `# Panics` section. |
| T5  | DONE        | Loader decision (Q3), whole-second rule (Q4), docs, upgrade note, break entry in the #2583 row 14 note | Behavior documented where operators read it. |
| T6  | DONE        | Green run, `linter all`, like-for-like recheck               | Evidence V4: a stored row above the maximum on a real tracker.           |
| T7  | DONE        | Review loop, completion review                               | Checks green, reviews addressed; PR 3185 merged.                         |

## Commit Points

| Task  | Coherent change set                                  | Commit policy                                        |
| ----- | ---------------------------------------------------- | ---------------------------------------------------- |
| T2    | Failing loader and driver tests plus red evidence    | Commit after focused validation and required review. |
| T3    | The type, constructor, serde and their unit tests (additive; the workspace still compiles) | Commit after focused validation and required review. |
| T4    | The field change, `expiry_from_now` and the migration of all sites in one compiling increment | Commit after focused validation and required review. |
| T5-T6 | Loader behavior, docs, notes and green evidence      | Commit after focused validation and required review. |

Tests follow the `write-unit-test` skill and a progressive test-development loop: each test-producing task makes the
smallest behavior-focused increment; after it passes focused validation, it gets an explicit test-design review before
the next one starts, with the prose-first Arrange-Act-Assert comparison (write temporary prose for each section,
refactor until the code expresses it, remove the redundant prose). The review is recorded in `test-design-review.md`
in this folder. After the final increment the work stops for maintainer review before final verification, commit or
pull request.

The regression tests of T2 are the exception to "passes before its review": they are written first to fail, and their
red run is the evidence (`fix-bug` step 4), so they are committed with that evidence and no test-design review yet.
Their test-design review happens when they pass, at the end of T5, together with the tests of T3 and T4; each
increment of T3 and T4 follows the loop as written.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/closed/3095-peerkey-expiry-by-construction/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Design questions Q1 to Q6 answered by the maintainer
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 18:07 UTC - Claude Code (Claude Sonnet 5.5) - Verified the claims against `develop` `7db78c6a5`, reproduced the panic and the unvalidated `Deserialize`, found that a stored row above the maximum would abort startup if rejected, drafted the spec with options and open questions - [evidence](manual-verification-evidence.md)
- 2026-12-08 18:01 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer answered Q1 to Q6 in the session (A, `KeyExpiry`, reject plus repair note, truncate, `Key` in its own issue, no EPIC); spec updated with the decisions and with the findings of the first review round
- 2026-12-09 08:54 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer said go after the spec PR (#3152) merged. T2: red tests committed with the red run in the evidence. T3: `KeyExpiry` with unit tests, mutate-then-restore. T4: `PeerKey::valid_until` is an `Option<KeyExpiry>` and every site migrated; the PostgreSQL and MySQL driver tests write the row with raw SQL and pass against containers. T5: the #2583 row 14 note carries the break and the repair step (the repository has no upgrade-notes file; the SI-25 break is recorded the same way). Test-design review in [`test-design-review.md`](test-design-review.md)
- 2026-12-09 09:05 UTC - Claude Code (Claude Sonnet 5.5) - T6: M2 (old build accepts the row, reload 200) and M3 (new build: startup refused with the maximum named and no key, reload 500 with the detail in the log, repaired row starts) run on a private SQLite tracker - [evidence](manual-verification-evidence.md) V4 and V5
- 2026-12-09 18:06 UTC - Claude Code (Claude Sonnet 5.5) - PR 3185 merged (review round 1 of CodeRabbit answered; the maintainer ACKed the head) and issue #3095 closed. Spec archived to `docs/issues/closed/`, checkpoints and acceptance verification ticked from the merged evidence.

## Acceptance Criteria

- [x] AC1: A `PeerKey` with an expiry above `MAX_KEY_EXPIRY` cannot be built by any public API (constructor, serde
      or store loading); `expiry_time()` and `Display` cannot panic and `PeerKey::expiry_time` has no `# Panics` section.
- [x] AC2: A stored row above the maximum follows the documented Q3 outcome on all three stores, with no panic and
      no key in the message (MySQL included: #3093 widened its column).
- [x] AC3: Deserializing a `PeerKey` above the maximum fails; the serialized form of a valid `PeerKey` is unchanged.
- [x] AC4: The REST API behavior is unchanged (same responses for the requests of #3055).
- [x] AC5: The break is recorded in the note of row 14 (`torrust-tracker-core`) of #2583, and the repair step for a stored row above the maximum is in the upgrade notes.
- [x] AC6: `verify_key_expiration` compares whole seconds (Q4), and the four tests named in Q4 state the new rule.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`; `cargo test -p torrust-tracker-core -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server`;
  the SQLite driver suite and, with `--features db-compatibility-tests`, PostgreSQL and MySQL; pre-commit and
  pre-push checks.

### Manual Verification Scenarios

| ID  | Scenario                                              | Human-oriented command/steps                                                        | Expected Result                              | Status | Evidence                                     |
| --- | ----------------------------------------------------- | ----------------------------------------------------------------------------------- | -------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Before: the panic and the unvalidated `Deserialize`   | Temporary test, `cargo test -p torrust-tracker-core --lib`                          | Two panics, one accepted payload             | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Before: a stored row above the maximum on an unchanged private tracker | Build `develop`; a private tracker config with SQLite; write the row with `sqlite3` (`INSERT INTO keys ... 8210266876800`); start the tracker; `GET /api/v1/keys/reload` (the same steps as #3055 evidence V1 step 10) | Today: starts, reload `200`, no panic | DONE | `manual-verification-evidence.md` section V4 |
| M3  | After: the same row on the fixed build, in three runs | Run 1 (startup): the row is present; start the private tracker. Run 2 (reload): start with a valid database, insert the row with `sqlite3` while the tracker runs, call `GET /api/v1/keys/reload`. Run 3 (repair): repair the row and start again | Run 1: the tracker refuses to start before any listener opens, and the log error names the maximum and no key. Run 2: `reload` returns a failure response and the log carries the detail. Run 3: the tracker starts | DONE | `manual-verification-evidence.md` section V5 |

M3 runs after the last production change, including changes made for review findings. The startup load runs before any listener opens (`complete_startup` calls `load_data_from_database` before `start_jobs`), so a tracker that holds the row cannot answer `reload`: that is why the startup and the reload are separate runs. `GET /keys/reload` returns no key, so the checks are the startup result and the log lines, not a body.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | DONE   | Unit tests of `KeyExpiry` and of `PeerKey` (`peer_key_with_a_bounded_expiry`) in `tracker-core`; evidence V4/V5. |
| AC2   | DONE   | Shared driver test `it_should_reject_a_stored_expiry_after_the_maximum_key_expiry` on SQLite, MySQL and PostgreSQL; evidence V5 (real private tracker, three runs). |
| AC3   | DONE   | `peer_key_with_a_bounded_expiry` tests: serialized form literal and rejected payload after the maximum. |
| AC4   | DONE   | The REST crates compile unchanged and their tests pass in the CI of PR 3185. |
| AC5   | DONE   | Row 14 note of [#2583](../../open/2583-1669-first-publish-of-workspace-crates/ISSUE.md), with the repair commands (MySQL form added in review round 1). |
| AC6   | DONE   | `verify_key_expiration` tests in `authentication/key/mod.rs`, rewritten to the whole-second rule. |

## Risks and Trade-offs

- **A database with a row above the maximum stops a private tracker from starting** (Q3 (a)). Mitigation: the error names the maximum, and the upgrade notes document the repair (Q3 (d)).
- **Keys expire up to one second earlier** after the whole-second rule (Q4). Mitigation: documented; the stores never kept more.
- **A wide public break** (field type or private fields) in `torrust-tracker-core`. Mitigation: before 4.0.0 and before its first publish; recorded in the #2583 note; Option A keeps field access and the wire format.
- **Many test literals change.** Mitigation: a small test helper, kept in the crate's test support.
- The maximum depends on `chrono`; the pinning test of #3055 already guards it.

## Implementation Completion Review

- Retrospective: not needed. The implementation followed the spec; the only discoveries (the cfg-gating of the shared driver test helpers and the MySQL key-column width of the test key) are recorded in the commits and the evidence, and change nothing in the design.
- After implementation, compare the result with this specification and create `implementation-retrospective.md`
  when there are material discoveries; otherwise add a progress-log entry that says why none was needed.

## References

- Related issues: #3055, #3051, #3093
- Related ADRs: none
