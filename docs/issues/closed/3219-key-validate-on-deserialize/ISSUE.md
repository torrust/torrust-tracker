---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p3
epic: null
github-issue: 3219
spec-path: docs/issues/closed/3219-key-validate-on-deserialize/ISSUE.md
branch: "3219-key-validate-on-deserialize"
related-pr: 3227
last-updated-utc: "2026-12-11 20:07"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/closed/3095-peerkey-expiry-by-construction/ISSUE.md
    - docs/issues/closed/2902-1347-add-tests-tracker-core/ISSUE.md
    - packages/tracker-core/src/authentication/key/peer_key.rs
    - packages/tracker-core/src/authentication/key/key_expiry.rs
---

<!-- skill-link: create-issue -->

# Issue #3219 - Make `Key` validate its value when it is deserialized

## Goal

Make it impossible to build a `Key` that is not a 32-character ASCII-alphanumeric string, also through
`serde`. After the change, `Key::new`, `Key::from_str` and `Deserialize` accept exactly the same inputs, so the
`Key` type holds its invariant by construction, as `KeyExpiry` does for the expiry (#3095).

## Background

`Key` is the 32-character peer key of a private tracker. The constructor `Key::new` (and `FromStr`) checks the
length and the character set. The type derives `Deserialize` over its private inner `String`
(`packages/tracker-core/src/authentication/key/peer_key.rs`), so `serde_json::from_str::<Key>("\"x\"")` succeeds
and returns a key that `Key::new` would reject. `PeerKey` derives `Deserialize` too, and its `key` field is a `Key`,
so the same bypass reaches a whole `PeerKey`.

The gap is finding F3 of the closed spec
[2902](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md): it was checked on 2026-11-25 and recorded without
a change because nothing deserializes a `Key` from untrusted input. The maintainer decision Q5 of
[3095](../../closed/3095-peerkey-expiry-by-construction/ISSUE.md) keeps it out of #3095 and asks for its own issue.

**State of the code at the time of writing (to re-check when the work starts):**

- Production code reads a key from outside through `Key::from_str`/`parse` only: the HTTP announce and scrape
  extractor (`axum-http-server/.../extractors/authentication_key.rs`), the database drivers
  (`databases/driver/mod.rs`, `MalformedDatabaseRecord`) and the REST delete use case
  (`rest-api-runtime-adapter/.../auth_key.rs`).
- The REST types keep the key as a plain `String` (`AddKeyForm::opt_key`, `AuthKey::key`), and the key is parsed
  later in the core handler. They do not deserialize a `Key`.
- The only code that deserializes a `PeerKey` or `Key` is the unit tests of `peer_key.rs`.
- `tracker-client` has its own unrelated `Key(String)` (`http/client/mod.rs`), which is not this type.

So the issue is a **latent hazard**, not a bug: any future `Json<Key>`, `Json<PeerKey>`, a config field or a store that
adds a `Deserialize` use would skip the validation without any compile error. The fix is defense in depth, which is
why the type is the right place for it.

## Scope

### In Scope

- `Key` in `tracker-core` (`authentication/key/peer_key.rs`): validate on deserialization with the same rules and the
  same error type as `Key::new`.
- The tests of that behavior (unit tests in the same file), including `PeerKey`.
- The `Key` rustdoc: state that every construction path validates.

### Out of Scope

- Changing `AddKeyForm::opt_key` or `AuthKey::key` from `String` to `Key`. That moves the validation point of the
  REST API and changes its error replies, and it would put a domain type in the REST contract; the maintainer
  decided against it (see Q3 in `Decisions`).
- The `Key` type of `tracker-client`.
- The expiry of a key (done in #3095), the key length or the allowed character set.
- Any change of the serialized form: a `Key` still serializes as a plain JSON string.

## Options

| Option | Change                                                                                      | Notes                                                                                                   |
| ------ | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| A      | `impl TryFrom<String> for Key` and `#[serde(try_from = "String")]` on the derive            | The precedent named in Q5 of #3095. Small. Does not redact the value for a non-string input: a JSON number such as `1234567890123456789` fails while serde reads the `String`, and serde's type error prints the number. |
| B      | A hand-written `Deserialize` that calls `deserialize_any` with a `Visitor` accepting `&str` and `String`, and overriding every other scalar `visit_*` (integers, floats, bool) with a fixed error that holds no value | No extra allocation for borrowed input. It must use `deserialize_any`, not `deserialize_str`: with `deserialize_str`, serde_json raises its own type error, with the number, before the visitor runs. `deserialize_any` needs a self-describing format (JSON, TOML and the config formats; not bincode), which is the only kind a `Key` is read from. More code and a second place that repeats the validation (it calls `Key::new`). The only option that guarantees no secret in any error. |
| C      | No code change; document the hazard                                                          | Status quo. The bypass stays one `derive` away from any new use.                                        |

**Recommendation: B.** A is shorter, but the secrecy rule (AC4) fails for a non-string input: a client that sends the
secret as an unquoted JSON number gets a serde error that prints it, before `TryFrom` runs. In B `deserialize_any` hands every input to the visitor, which accepts
a string, validates it with `Key::new`, and answers every other scalar with a fixed message (`a key must be a
string`) that holds no value. The cost is a few dozen lines and an explicit test per scalar kind. Option A is not
acceptable as the implementation: the `handle-secrets` skill requires that an error never keep or print a secret, even a
malformed one, and A cannot meet it for a non-string input. It stays in the table only to record why it was rejected;
any implemented option must meet AC4.

## Open Questions

Asked to the maintainer one at a time, in this order. Each has a recommendation.

**Status (2026-12-11):** all four questions are decided by the maintainer; see `Decisions` below. The questions stay
here as asked.

- **Q1. Which option?** Decided: B. Recommendation: B (see Options). A is ruled out by the secrecy rule (it leaks a numeric secret in its error); the choice is B or C.
- **Q2. Which message does a rejected key give?** For a string input, serde reports the `ParseKeyError` text
  (`expected 32 characters, got 5`, or the allowed-characters rule) inside its own message, which can add the
  position (`at line 1 column 7`). Recommendation: keep `ParseKeyError` as it is; it never holds the key, so a
  deserialization error cannot leak the secret. A test pins that the error text does not contain the rejected value: it rejects a distinctive 32-character value with one invalid character (not a short string such as `x`, which would match letters of the fixed error text) and asserts the whole value is absent from the error. The same test feeds the secret as a JSON number (`1234567890123456789`), a float and a boolean, and asserts the error holds none of them.
- **Q3. Should the REST types hold a `Key` instead of a `String`?** Recommendation: no, not in this issue. It
  changes which layer rejects a bad key and the reply body for the REST API, so it needs its own spec if wanted.
- **Q4. Issue type.** Recommendation: `task` (a latent hazard, not reachable), but the type accepts an invalid
  value, which the `create-issue` skill treats as incorrect behavior, so the `fix-bug` sections below apply in a
  light form. If the
  maintainer finds a reachable path, it becomes a bug and the `Bug-Fix Process` sections apply.

### Decisions

Maintainer decisions of 2026-12-11. Provenance: none of them was made on GitHub, so there is no comment URL to cite.
Q1 came in the maintainer's brief that started the implementation session; Q2, Q3 and Q4 were asked one at a time in
that session and answered there by the maintainer. This section is their record, and the maintainer's `ACK` of a head
of the spec-only pull request that carries it (PR 3221) is the confirmation on the forge.

- **Q1: option B.**
- **Q2: keep `ParseKeyError` as it is, and put nothing else in the error.** The maintainer's rule, in priority order:
  (1) an error reveals nothing that the source code does not already reveal; (2) it tells a legitimate user enough to
  know what happened; (3) it stays easy to maintain if the key format changes. The two messages meet it: they state
  only the public rule (the length and the allowed characters) and the length of the caller's own input, never a
  character or a position of the value; a non-string input gets the fixed message. The visitor calls `Key::new` and
  reuses its error, so a format change touches one place.
- **Q3: no. The REST types keep the key as a `String`, and no follow-up issue is filed.** This is a layering
  decision, not a deferral: syntactic validation belongs to the delivery layer and semantic validation to the domain
  layer. The key format is a rule of the tracker that may change, so it is semantic and stays in `tracker-core`; the
  REST API, the delivery layer this question is about, checks only that the field is a string. (The HTTP tracker's
  extractor in `axum-http-server` does parse the key of the announce URL into a `Key` and answers a bad length or
  character itself; the rule it applies still lives in `tracker-core`.) A domain type in the REST contract would couple the
  contract to the domain. Types with a format fixed outside the domain (an email address, for example) are the case
  where the delivery layer validates.
- **Q4: `task`**, with the bug-fix sections in the light form. The GitHub issue type is set by the maintainer.

## Architectural Decisions

- Related ADRs: none known.
- ADRs to create: none expected. The choice between B and C is local to one type.

## Design and Ownership Review

Not applicable: no process, asynchronous I/O, resource cleanup or reusable fixture is involved.

## Bug-Fix Process

Light form (see Q4), following [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: `Key` derives `Deserialize` over its private `String`, so deserialization skips `Key::new`.
- Reproduction: **Reproduced** on 2026-12-09 with a temporary unit test, recorded in
  [`manual-verification-evidence.md`](manual-verification-evidence.md) (V2): an invalid key and a `PeerKey` holding one
  both deserialize today, and a JSON number secret shows the gap of option A.
- Regression-test boundary: the unit tests of `peer_key.rs` (T2), red first.
- Fix, green evidence and final recheck: T3, then M2 again as a rejection check (both V2 inputs must return `Err`; the no-value check uses the distinctive value of Q2, not `x`, which is a letter of the error text), and the
  original V2 reproduction test once more, in the same temporary way: its assertion of the bug (`key.is_ok() && peer_key.is_ok()`)
  is expected to **fail** after the fix, which shows that the bug is gone. Evidence goes in `manual-verification-evidence.md`.

## Regression Test Strategy

The smallest deterministic boundary is the unit test in `peer_key.rs` that calls `serde_json::from_str::<Key>`: it fails
on the derive and passes on the fix. The red and green output and the final recheck go in the issue-local
`manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                                           | Notes / Expected Output                                                                                                                                                  |
| --- | ------ | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | DONE   | Re-check the state of the code (the list in Background) against `develop`      | Written in the progress log. If a reachable deserialization path appeared, stop and ask the maintainer (Q4).                                                             |
| T2  | DONE   | Failing unit tests first (not for option C)                                                     | `serde_json::from_str::<Key>` rejects: too short, too long, a non-alphanumeric character, a 32-character string with a multi-byte character; accepts a valid key; round-trips; `PeerKey` rejects an invalid `key`; the error does not contain the rejected value (a distinctive value, as in Q2, so a coincidental match of the fixed error text is not mistaken for a leak). Red on the current derive: every rejection test, the `PeerKey` test and the no-value test. Green already on the derive, kept as guards for T3: the valid-key and round-trip tests. |
| T3  | DONE   | Implement option B: a hand-written `Deserialize` with a `Visitor` (not for option C)           | The T2 tests pass. `Key::new`, `from_str` and `Deserialize` share one validation. The serialized form is unchanged (a test pins it).                                    |
| T4  | DONE   | Update the rustdoc of `Key` and the module                                     | Option B: the doc says every construction path validates. Option C: the doc says `Deserialize` does not validate and why. The \"Secrecy\" section stays correct.                                                                                     |
| T5  | DONE   | Close-out: mark F3 resolved in the spec of #2902 only if it records resolutions | A note linking this issue; otherwise no change.                                                                                                                          |

## Commit Points

| Task | Coherent change set                                         | Commit policy                                        |
| ---- | ----------------------------------------------------------- | ---------------------------------------------------- |
| T2   | The new tests; the rejection, `PeerKey` and no-value tests shown red against the derive | Commit after focused validation and required review. |
| T3   | The chosen deserialization path, tests green                | Commit after focused validation and required review. |
| T4   | The rustdoc update                                          | Commit after focused validation and required review. |

Record a justified no-change decision (T5) in the progress log without creating an empty commit. Use the
`write-unit-test` skill for T2, with the prose-first Arrange-Act-Assert design review after each passing test
increment. Use a Conventional Commit message with the narrow scope, signed with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md` (now in `docs/issues/closed/`)
- [x] Draft spec reviewed and merged (PR 3211); the maintainer chose option B
- [x] GitHub issue created (#3219) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR 3221)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-09 19:55 UTC - Claude Code (Sonnet 5.5) - Drafted the spec from F3 of #2902 and Q5 of #3095; the code was
  read on `develop` at `dddfbd91e`: no production code deserializes a `Key` (latent hazard).
- 2026-12-11 12:40 UTC - Claude Code (Sonnet 5.5) - Created issue #3219 as the contributor account and moved the spec
  from `drafts/` to `open/3219-key-validate-on-deserialize/` (frontmatter and paths updated). The maintainer chose option
  B; Q2 to Q4 adopt their recommendations pending confirmation in this PR's review.
- 2026-12-11 13:38 UTC - Claude Code (Fable 5.2) - Recorded the maintainer's decisions for Q2, Q3 and Q4 (asked one at a
  time in the session): see `Decisions` under `Open Questions`.
- 2026-12-11 16:14 UTC - Claude Code (Sonnet 5.5) - Implemented option B after PR 3221 was merged. T1: the code state of the Background still holds on `develop` (no deserialization of `Key` or `PeerKey` outside the unit tests of `peer_key.rs`). T2: 15 tests, 12 red on the derive (evidence V3). T3: hand-written `Deserialize` with a visitor through `deserialize_any` (evidence V4). T4: rustdoc of the module and of `Key` (new "Validation" section). T5: no change; the F3 row of #2902 records a decision (record only, not reachable), not a resolution, and that spec is closed. M1 and M2 recorded in `manual-verification-evidence.md`. No retrospective: no lesson and no deviation from the plan. The acceptance criteria stay unticked for the reviewer.
- 2026-12-11 16:55 UTC - Claude Code (Sonnet 5.5) - Review round 1 of PR 3227 (`da2ce7`): `visit_bytes` added so a key handed over as bytes still reads back, tests added for the 128-bit and bytes paths (evidence V5), the Secrecy paragraph scoped, the completion-review checkpoint ticked. The final recheck was run again on the new code (same output).
- 2026-12-11 19:13 UTC - Claude Code (Sonnet 5.5) - PR 3227 was merged and issue #3219 is closed. Archived the spec to `docs/issues/closed/` (status `done`, `spec-path`, `related-pr`). The acceptance criteria are ticked on the evidence above and on the approval of `da2ce7` (review 6302721901, reviewed at the code head, and the later approvals of the same PR); that review, not this entry, is the reviewer's validation.
- 2026-12-11 20:07 UTC - Claude Code (Sonnet 5.5) - Correction of the entry above after review 6305273038 and 6305658843 of PR 3244: the acceptance criteria are ticked on the evidence in the Acceptance Verification table and on the approval of `da2ce7` that saw the final code ([review 6303227298](https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6303227298)); that approval is a review by `da2ce7`, not the maintainer's confirmation of the criteria, whose record is the merge of PR 3227. An earlier review of the same PR, 6302721901, had found AC1 to AC3 holding and AC4 for JSON at its head ([review 6302721901](https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6302721901)), before the bytes tests were added. The archive itself was made at the time of the entry above.

## Acceptance Criteria

- [x] AC1 (option B; for option C see below): `serde_json::from_str::<Key>` rejects every input `Key::new` rejects, with the same error rules, and
  accepts every input `Key::new` accepts.
- [ ] AC1-C (not applicable: option B was implemented; option C only, replaces AC1 to AC4 and T2 to T3): the hazard is documented in the `Key` rustdoc and in the
  F3 record, and the maintainer confirms no code change.
- [x] AC2: `serde_json::from_str::<PeerKey>` rejects a value whose `key` is invalid.
- [x] AC3: The serialized form of `Key` and `PeerKey` is unchanged.
- [x] AC4: A deserialization error never contains the rejected key, whether the input is a string, a number or another scalar. It holds for every implemented option; option A cannot meet it (see Options).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core` (the existing key tests; for option B also the new unit tests)
- The pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                         | Human-oriented command/steps                                                                                          | Expected Result                                                                            | Status | Evidence                                     |
| --- | ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------ | -------------------------------------------- |
| M1  | A private tracker still accepts a valid key      | Start a private tracker, add a key through `POST /api/v1/keys`, announce with it                                      | The announce succeeds; nothing changed for the user.                                       | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | A scratch program shows the bypass closed (option B only; not run for option C) | Before and after the change, run a throwaway Rust test that deserializes an invalid value as a `Key` and as a `PeerKey` (not committed) | Before: `Ok` for both. After: `Err` for both, naming the length or the rule. The check that the error holds no rejected value runs on a third input, the distinctive 32-character value of Q2 with one invalid character: the V2 input `x` is a letter of `expected`, so it cannot be searched for. | DONE (initial reproduction V2, rejection check and original test in the Final recheck) | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence           |
| ----- | ---------------------- | ------------------ |
| AC1   | DONE                   | The `key_deserialization` tests (rejection cases agree with `Key::new` in text; valid key accepted), 12 red on the derive in evidence V3 and green in V4; the bytes tests (V5). The approval of `da2ce7` that saw the final code, bytes tests included: [review 6303227298](https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6303227298). |
| AC2   | DONE                   | `it_should_reject_a_peer_key_whose_key_is_invalid`; evidence V2 and the final recheck (M2). |
| AC3   | DONE                   | `it_should_keep_the_serialized_form_of_a_key_as_a_plain_string` and the existing `PeerKey` serialization test. |
| AC4   | DONE                   | `it_should_not_put_the_rejected_string_in_the_error`, the scalar tests and the 128-bit tests; final recheck check 1 (M2). Review 6302721901 (https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6302721901), at an earlier head, found AC1 to AC3 holding and AC4 for JSON, as its body says; [review 6303227298](https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6303227298) approved the final code. |

## Risks and Trade-offs

- **A stored or sent `Key` that is invalid starts to fail to deserialize.** No code deserializes a `Key` today, and
  the database drivers already reject a malformed record through `FromStr`, so no existing data is affected.
  T1 re-checks this before the change.
- **The duplicated meaning of `Key` in `tracker-client`** is untouched and may confuse a reader; it is listed as out
  of scope.

## Implementation Completion Review

- Retrospective: not needed. No reusable lesson and no deviation from the plan; see the progress-log entry of the implementation.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`.
- If none is needed, add a concise progress-log entry explaining why.

## References

- Finding F3 of [2902](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md)
- Q5 of [3095](../../closed/3095-peerkey-expiry-by-construction/ISSUE.md)
- `packages/tracker-core/src/authentication/key/peer_key.rs`
