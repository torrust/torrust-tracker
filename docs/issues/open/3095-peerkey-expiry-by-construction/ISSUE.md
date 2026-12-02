---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3095
spec-path: docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md
branch: "3095-peerkey-expiry-by-construction-spec"
related-pr: null
last-updated-utc: "2026-12-02 18:07"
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
---

<!-- skill-link: create-issue -->

# Issue #3095 - Make PeerKey Enforce the Maximum Key Expiry by Construction

Related: #3055 (added `MAX_KEY_EXPIRY` and checks it where the tracker creates keys; this issue is its follow-up),
issues #3051 and #3093 (the latter independent: the MySQL column width) and finding F3 of
[`docs/issues/closed/2902-1347-add-tests-tracker-core/`](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md)
(`Key` derives `Deserialize` without validation).

Parent EPIC: none. No EPIC fits: #1347 is test coverage, and F3 is only a source of context. Proposal for the
maintainer: leave it standalone.

## Goal

No `PeerKey` can exist with an expiry above `key::MAX_KEY_EXPIRY`, so `PeerKey::expiry_time()` and `Display` cannot
panic and the `# Panics` section of `expiry_time` goes. A stored row above the maximum is handled by an explicit,
documented decision, not by a latent panic.

## Background

### What happens

`PeerKey` has two `pub` fields and derives `Serialize` and `Deserialize`. Any code can therefore build one with an
expiry that has no calendar date (above 8210266876799 seconds, `chrono::DateTime<Utc>::MAX_UTC`). For such a key
`expiry_time()` unwraps a `None` in `torrust-clock` (`conv/mod.rs:48`) and panics, and so does `Display`, which
calls it. **Reproduced** on `torrust/develop` (`7db78c6a5`) on 2026-12-02, see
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
fixed), (2) a struct literal in a dependent crate (a public type of a published crate), (3) the derived
`Deserialize`, which also skips `Key::new` (F3). Nothing in the workspace deserializes a `PeerKey` today, so (3) is
latent.

### The loading decision is a startup decision

`load_keys` collects `peer_key_from_row` over all rows, so one row that returns an error fails the whole load.
`src/app.rs:378` turns that into `Error::InitialPersistenceLoad` (the tracker does not start), and the REST
`reload_keys` fails too. This is already what a negative `valid_until` does. A validating loader would apply the same
to a row above the maximum, so a database that holds such a row would stop the tracker from starting after the
upgrade. Today such a row loads fine and only formatting it panics (#3055, evidence V1 step 10). See Q3.

### Impact

Low today: the panic needs a hand-written row or a future caller. The value is the invariant: a public type that
cannot hold an invalid value, and the removal of the only `# Panics` in the key API.

## Design Options

The invariant belongs to the expiry, not to the key text. All options keep `Key` out of scope (F3 for `Key` is
Q5).

**Option A: a `KeyExpiry` newtype (recommended).** `pub struct KeyExpiry(DurationSinceUnixEpoch)` with a private
field, `KeyExpiry::new(Duration) -> Result<Self, ExpiryTooLate>` (or `TryFrom<Duration>`), `as_duration()`, and an
infallible `date_time()` (the logic of today's `expiry_time`). `PeerKey { pub key: Key, pub valid_until:
Option<KeyExpiry> }` keeps public fields: an invalid state is unrepresentable because the field type cannot hold it.
Serde: `#[serde(try_from = "Duration", into = "Duration")]` on `KeyExpiry`, so the serialized form of a `PeerKey` is
unchanged (`{"secs":..,"nanos":..}`) and an out-of-range value fails to deserialize. `expiry_from_now` returns
`KeyExpiry`, so the checks of #3055 move into the type and cannot be forgotten. Churn: every struct literal
`valid_until: Some(d)` becomes `Some(KeyExpiry::new(d)?)`; `PeerKey::expiry_time()` can stay as a thin infallible
wrapper.

**Option B: private fields and `PeerKey::new(key, Option<Duration>) -> Result<Self, _>`.** Fields become private, with
accessors `key()` and `valid_until()`; serde through `#[serde(try_from = "PeerKeyDto")]`. Smaller conceptual surface
(no new type) but a larger break: every field access (`peer_key.valid_until`, `peer_key.key`) in the workspace
changes, struct literals become fallible constructor calls, and the invariant is checked at the key level while the
rule is about the expiry.

**Option C: keep the public type, validate only on load (reject in `parse_valid_until`).** Closes the database door
only; a struct literal still panics. Rejected as a final design: it does not meet the goal. It remains the minimal
interim step if the maintainer prefers a smaller change first.

**Recommendation: A.** It puts the rule in the one type that has it, keeps `PeerKey` field access and the wire
format, and makes `expiry_time()` total. Effort is not the reason: B is not cheaper (a wider break), and C is the only
smaller option and does not close the problem. The break is acceptable before 4.0.0 and goes into the 4.0.0 notes.

### Effects

- **REST API**: no change. Requests are already rejected with `400` (#3055); responses format the expiry from a
  `KeyExpiry`, which cannot fail.
- **Stores**: `peer_key_from_row` builds the `KeyExpiry`; an out-of-range value is `Error::MalformedDatabaseRecord`
  with a message naming the maximum (never the key: it is a secret). Insert paths already hold a `PeerKey`, so the
  `i64::try_from` in the stores cannot fail for it.
- **Public API (breaking)**: `PeerKey::valid_until` changes type; `generate_key` and `KeysHandler` keep their
  signatures; `KeyExpiry` and its error are new `pub` items. `MAX_KEY_EXPIRY` stays `pub`.
- **Sub-second part**: `PartialEq` and `expiry_time` already ignore fractions. See Q4.

## Open Design Questions for the Maintainer

The design decisions are the maintainer's. Implementation does not start until they are answered and he says go.

- **Q1.** Option A (newtype, recommended), B (private fields and constructor), or C (loader only)?
- **Q2.** Name and home of the type, if A: `KeyExpiry` in `authentication::key`, or another name?
- **Q3.** A stored row above the maximum: (a) reject it as `MalformedDatabaseRecord` (consistent with a negative
  value, but one such row stops startup and `reload_keys`), (b) skip the row with a `warn!` that omits the key, so
  the tracker starts without it, (c) clamp it to the maximum, or (d) reject, and add a startup-safe path (repair
  note in the 4.0.0 upgrade guide). Recommendation: (a) when no such row can exist in a real database (the bug of
  #3055 stored them only for a client that sent an expiry above year 262142); confirm that before deciding, and
  document it in the upgrade notes. Say if you prefer (b).
- **Q4.** Should `KeyExpiry` keep the sub-second part (as `PeerKey` does today, with equality at whole seconds) or
  truncate to whole seconds on construction (matches what the stores keep)? Recommendation: truncate, and compare the
  seconds.
- **Q5.** Is the unvalidated `Deserialize` of `Key` (F3) in scope? Recommendation: yes for `Key` only if it is a
  one-line `try_from = "String"` change; otherwise a separate issue.
- **Q6.** Parent EPIC: none (recommendation).

## Scope

### In Scope

- The chosen design for `PeerKey` and every construction site in the workspace (production and tests).
- `peer_key_from_row` and the three stores' load paths, per Q3.
- Removal of the `# Panics` section of `PeerKey::expiry_time` and of the "built directly" caveat in
  `MAX_KEY_EXPIRY`'s docs.
- Docs and 4.0.0 breaking-change notes.

### Out of Scope

- The MySQL `valid_until` column width (#3093).
- A migration that rewrites existing rows.
- Validation of `Key` beyond Q5.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known. The decisions are recorded here.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md): analysis and reproduction are done
([evidence](manual-verification-evidence.md) V1, V2); the regression tests are written and run red first (T1), then
the fix (T2), then the green run and a like-for-like recheck (T3).

## Regression Test Strategy

| Boundary                                  | Test (sketch)                                                                                              |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Expiry type or constructor (unit)         | the maximum is accepted; one second above is rejected; `expiry_time()` of the maximum does not panic        |
| `peer_key_from_row` (unit)                | a stored value above the maximum gives the Q3 outcome; the maximum loads; a negative value still fails      |
| Serde (unit)                              | a payload above the maximum fails to deserialize; a valid `PeerKey` round-trips with the unchanged format   |
| Driver suite (SQLite, PostgreSQL)         | a row above the maximum written with raw SQL gives the Q3 outcome on `load_keys` and `get_key_from_keys`    |
| Startup (`src/app.rs`, integration)       | only if Q3 is (a) or (d): the failure is the documented one, with an error naming the maximum and no key     |

Written first and seen red where they can compile against the current API (the loader and driver tests); the
type-level tests need the new API and are proven by mutate-then-restore (remove the check).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status      | Task                                                         | Notes / Expected Output                                                  |
| --- | ----------- | ------------------------------------------------------------ | ------------------------------------------------------------------------ |
| T0  | DONE        | Analyze and reproduce                                        | [Evidence](manual-verification-evidence.md) V1 to V3.                    |
| T1  | BLOCKED     | Maintainer answers Q1 to Q6                                  | Implementation starts only after this and a go.                          |
| T2  | TODO        | Loader and driver regression tests, run red                  | Red output recorded in the evidence.                                     |
| T3  | TODO        | The type, the constructor and serde; move `expiry_from_now` onto it | Unit tests per the strategy; mutate-then-restore.                  |
| T4  | TODO        | Migrate every construction and read site (production, then tests) | Workspace compiles; no `# Panics` left.                             |
| T5  | TODO        | Loader decision (Q3), docs, 4.0.0 breaking-change notes      | Behavior documented where operators read it.                             |
| T6  | TODO        | Green run, `linter all`, like-for-like recheck               | Evidence V4: a stored row above the maximum on a real tracker.           |
| T7  | TODO        | Review loop, completion review                               | Checks green, reviews addressed.                                         |

## Commit Points

| Task  | Coherent change set                                  | Commit policy                                        |
| ----- | ---------------------------------------------------- | ---------------------------------------------------- |
| T2    | Failing loader and driver tests plus red evidence    | Commit after focused validation and required review. |
| T3    | The type, constructor, serde and their unit tests    | Commit after focused validation and required review. |
| T4    | Migration of all construction and read sites         | Commit after focused validation and required review. |
| T5-T6 | Loader behavior, docs, notes and green evidence      | Commit after focused validation and required review. |

Tests follow the `write-unit-test` skill, with the test-design review recorded in `test-design-review.md` here.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Design questions Q1 to Q6 answered by the maintainer
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 18:07 UTC - Claude Code (Claude Sonnet 5.5) - Verified the claims against `develop` `7db78c6a5`, reproduced the panic and the unvalidated `Deserialize`, found that a stored row above the maximum would abort startup if rejected, drafted the spec with options and open questions - [evidence](manual-verification-evidence.md)

## Acceptance Criteria

- [ ] AC1: A `PeerKey` with an expiry above `MAX_KEY_EXPIRY` cannot be built by any public API (constructor, serde
      or store loading); `expiry_time()` and `Display` cannot panic and have no `# Panics` section.
- [ ] AC2: A stored row above the maximum follows the documented Q3 outcome on all three stores, with no panic and
      no key in the message.
- [ ] AC3: Deserializing a `PeerKey` above the maximum fails; the serialized form of a valid `PeerKey` is unchanged.
- [ ] AC4: The REST API behavior is unchanged (same responses for the requests of #3055).
- [ ] AC5: The breaking change is in the 4.0.0 notes.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`; `cargo test -p torrust-tracker-core -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server`;
  the SQLite driver suite and, with `--features db-compatibility-tests`, PostgreSQL and MySQL; pre-commit and
  pre-push checks.

### Manual Verification Scenarios

| ID  | Scenario                                              | Human-oriented command/steps                                                        | Expected Result                              | Status | Evidence                                     |
| --- | ----------------------------------------------------- | ----------------------------------------------------------------------------------- | -------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Before: the panic and the unvalidated `Deserialize`   | Temporary test, `cargo test -p torrust-tracker-core --lib`                          | Two panics, one accepted payload             | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | After: a row above the maximum on a real tracker      | Write the row with `sqlite3`, start the tracker, call `GET`/`reload` as Q3 defines  | The Q3 outcome, no panic                     | TODO   | `manual-verification-evidence.md` section V4 |

M2 runs after the last production change, including changes made for review findings.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | TODO   |          |
| AC2   | TODO   |          |
| AC3   | TODO   |          |
| AC4   | TODO   |          |
| AC5   | TODO   |          |

## Risks and Trade-offs

- **A database with a row above the maximum would stop the tracker from starting** if Q3 is (a). Mitigation: decide
  Q3 knowingly, document it, and give an error that names the maximum.
- **A wide public break** (field type or private fields) in a published crate. Mitigation: before 4.0.0; listed in
  the breaking-change notes; Option A keeps field access and the wire format.
- **Many test literals change.** Mitigation: a small test helper, kept in the crate's test support.
- The maximum depends on `chrono`; the pinning test of #3055 already guards it.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- After implementation, compare the result with this specification and create `implementation-retrospective.md`
  when there are material discoveries; otherwise add a progress-log entry that says why none was needed.

## References

- Related issues: #3055, #3051, #3093
- Related ADRs: none
