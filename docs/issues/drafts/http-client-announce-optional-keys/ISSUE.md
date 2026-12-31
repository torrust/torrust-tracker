---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/http-client-announce-optional-keys/ISSUE.md
branch: "chore/http-client-announce-optional-keys-spec"
related-pr: 3443
last-updated-utc: "2026-12-31 10:25"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/issues/open/3192-1347-add-tests-http-protocol/ISSUE.md
    - packages/http-protocol/src/v1/responses/announce/deserialization.rs
    - console/tracker-client/src/console/clients/unified/http.rs
    - console/tracker-client/src/console/clients/checker/checks/http.rs
    - console/tracker-client/tests/output_contract.rs
    - packages/http-protocol/src/v1/responses/announce/encoding.rs
    - docs/issues/drafts/http-client-announce-optional-keys/manual-verification-evidence.md
    - docs/issues/drafts/http-client-announce-optional-keys/fake-tracker.py
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - HTTP tracker client: accept announce responses without the optional keys

## Goal

The HTTP announce command accepts every successful announce response that BEP 3 and BEP 7 allow, compact or not. The
tracker checker accepts every non-compact one, the only form that it requests and decodes. A response without
`complete`, `incomplete` or `min interval` is decoded, and the announce command shows which values the tracker did not
send instead of refusing the response or inventing a value.

## Background

Found while writing the tests of the `http-protocol` package (issue #3192), where it is finding F9. The row of F9 is on
the branch of slice S3 of that issue, `3192-1347-add-tests-http-protocol-responses`, which is only in the author's
local checkout until its pull request opens, so this specification is the record of the finding. The
maintainer decided on 2026-12-30, in that issue's implementation session, that it gets its own issue.

What happens:

1. A user runs `tracker_client http announce` or `tracker_client check` against an HTTP tracker.
2. The tracker answers with a valid response that has `interval` and `peers`, but not `complete`, `incomplete` or
   `min interval`.
3. The announce command decodes the response into `DeserializedNormal`, or else into `DeserializedCompact`; the checker
   only into `DeserializedNormal` (`packages/http-protocol/src/v1/responses/announce/deserialization.rs`). Both declare those three keys as plain
   `u32` fields, so `serde` refuses the whole response with `Missing Field`.
4. The announce command prints `unrecognized_response` and exits with code 1. The checker reports a failed announce
   for a tracker that works.

Contract violated: [BEP 3](https://www.bittorrent.org/beps/bep_0003.html) says that a successful response must have
two keys, `interval` and `peers`. The example response of [BEP 7](https://www.bittorrent.org/beps/bep_0007.html) has
only `interval`, `peers` and `peers6`, and the client refuses it.

Impact: the clients cannot be used with a tracker that leaves out an optional key, and the checker gives a false
alarm for it. The Torrust tracker always sends every key, so it is not affected, and neither is any BitTorrent client
that uses it. How many public trackers leave out these keys was not measured.

Reproduced with both commands on 2026-12-30: [`manual-verification-evidence.md`](manual-verification-evidence.md),
V1 and V2.

Classification: **bug**, priority **p3** (client tools only, no data loss, and the error is visible).

## Design Decisions

Proposed; the maintainer decides when reviewing this specification.

| ID | Question | Recommendation | Other options |
| --- | --- | --- | --- |
| Q1 | How do the types represent a key that the tracker did not send? | `Option<u32>` for `complete`, `incomplete` and `min_interval` in `DeserializedNormal`, `DeserializedCompact` and `DeserializedCompactParsed`, and in `CompactAnnounceOutput`, the type that the announce command prints for a compact response. A caller can tell "not sent" from "zero". It changes public fields of a `0.x` package. | Default to `0`: no API change, but "0 seeders" would be a false statement. |
| Q2 | What does the announce command print for a missing key? | Leave the key out of the JSON, as in the response. The output for a response with every key does not change. `Option` alone prints `null`, so `DeserializedNormal` and `CompactAnnounceOutput` need `skip_serializing_if` on the three fields. | Print `null`. |
| Q3 | Is a response with `peers6` but without `peers` accepted? | No. BEP 3 requires `peers`, and BEP 7 adds `peers6` next to it. The ADR on malformed values accepts a deviation only with evidence that it is needed, and there is none. | Default `peers` to empty. |
| Q4 | What merges first: this fix, or the tests of slice S3 of #3192 for the same file, `deserialization.rs`? | The tests, as an exception to the rule in the next column. According to the author, they are written and approved file by file, change no production code and use only responses with every key; this fix has no GitHub issue yet. A reader cannot check this yet: the branch, `3192-1347-add-tests-http-protocol-responses`, is only in the author's local checkout until its pull request opens. The fix then puts `Some(..)` around the three values. | The fix. This is the default order: engineering policy 10 of `AGENTS.md`, and step 3 of "Findings During Implementation" in the #3192 specification ("Bugs and security findings go first"). Slice S3 then waits until the fix merges. |

## Scope

### In Scope

- Make the three keys optional in the client-side announce types and in `CompactAnnounceOutput` (Q1), with unit tests.
- Print the announce response without the missing keys (Q2), for the normal and the compact form, with
  tests of the real command.
- Update the code that reads or builds these types: the announce command with its unit tests, and the tests of
  `axum-http-server`. The checker discards the decoded value, so it needs no edit, only a test.

### Out of Scope

- The server side: the tracker keeps sending every key.
- A response without `interval` or `peers` (Q3), which stays refused.
- A peer dictionary without `peer id`, which stays refused: BEP 3 lists `peer id`, `ip` and `port` for every peer.
- Other optional keys of a response (`tracker id`, `warning message`), which are ignored today, and how the commands
  show a `failure reason`.
- Compact responses in the checker. It asks for a non-compact response and decodes only that form, as decided in issue
  #3207 (its Q5). It still refuses the example response of BEP 7 after this change.
- The scrape response types. They have their own parser, and BEP 48 is their specification, so they need their own
  analysis. The specification of issue #672 names a public tracker that leaves out `downloaded`.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (implement the public specification strictly; this response follows it).
- ADRs to create: None known.

## Design and Ownership Review

Not applicable: no child processes, asynchronous I/O, readiness, resource cleanup or shared fixtures change.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. **Analysis (done).** The causal seam is the `serde` declaration of the two response types.
2. **Reproduction (done, Reproduced).** V1 and V2, with the real `tracker_client` binary.
3. **Regression-test boundary.** Unit tests of the response types, see below.
4. **Red evidence.** The new tests fail on the unfixed code; recorded in V3.
5. **Fix.** The smallest change that applies the answers to Q1, Q2 and Q3.
6. **Green and recheck.** Rerun the tests, then repeat V1 and V2 after the last production change (V4).

## Regression Test Strategy

Unit tests in `deserialization.rs`, because the defect is a pure function of the response bytes:

- the minimal BEP 3 response (only `interval` and `peers`) is read as `DeserializedNormal`, with the three values
  absent;
- the example response of BEP 7 is read as `DeserializedCompact` and parsed, with the three values absent and both
  peers present;
- for each of the three keys, a response without only that key is read, with the other two values kept;
- a response without `interval`, and one without `peers`, are still refused.

To see the first two fail before the fix, they first assert only that the response is read (`is_ok`), because the
absent values cannot be written against the old types; the full assertion comes with the fix. The change of the
printed JSON (Q2) is tested in `console/tracker-client/tests/output_contract.rs`, whose `serve_once` already runs the
real binary against one fixed reply: new cases for the minimal response, the example response of BEP 7 and a
non-compact response with every key. The compact response with every key has its test there.
One more case there runs `check` against the minimal response and asserts the result of its announce check (AC5): the
checker announces before it scrapes, so the one reply of `serve_once` is enough.

The server keeps its guard. `assert_is_announce_response`, `is_a_compact_announce_response` and
`tests/protocol/announce_port_parity.rs` only check that a reply decodes, so after this change they no longer notice a
server that drops one of the three keys. The tests of `packages/http-protocol/src/v1/responses/announce/encoding.rs`,
which compare the whole response, still do.

### Test Development

T2, T3 and T4 follow the [write-unit-test](../../../../.claude/skills/write-unit-test/SKILL.md) skill, also for the
cases that use `serve_once`: write the smallest test for one behavior, run it, review it, and only then write the next
one. The review is the prose-first Arrange-Act-Assert comparison: write each section of the test in prose, change the
test until the code says the same, and remove the prose that repeats it. The comparison of every new or changed test is
recorded in V3 before its task is marked `DONE`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T0 | DONE | Analyse and reproduce | V1 and V2, outcome Reproduced. |
| T1 | TODO | The maintainer answers Q1 to Q4 | Recorded in Design Decisions. |
| T2 | TODO | Regression tests, seen red | Failing output and the prose-first review of each test in V3. The failing tests are not committed. Depends on T1, and on the merge of slice S3 of #3192 if Q4 is answered as proposed. |
| T3 | TODO | Fix the types and their callers | Tests of T2 with their full assertions, green; their review in V3 updated. Depends on T2. |
| T4 | TODO | Print the response without the missing keys | New cases in `tests/output_contract.rs` of `console/tracker-client`, for the announce command and for `check`, one at a time, with their prose-first review in V3; README checked. Depends on T3. |
| T5 | TODO | Final recheck | V4, after the last production change. Depends on T4. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T3 | The types, their tests and the callers, so that the workspace compiles | Commit after focused validation and required review. |
| T4 | The printed output and its tests | Commit after focused validation and required review. |
| T5 | Evidence (V3 and V4) | Commit after the recheck. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-client-announce-optional-keys/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded in the issue-local `agent-replies/`
- [ ] Issue closed and spec moved to `docs/issues/closed/`

### Progress Log

- 2026-12-30 14:28 UTC - Claude Code (Opus 5.6) - Draft written from finding F9 of issue #3192. Reproduced with the announce command and the checker on `torrust/develop` `7b94e011a` (V1, V2). Waiting for the maintainer's review and answers to Q1 to Q3.
- 2026-12-30 14:34 UTC - Claude Code (Opus 5.6) - Opened the draft spec PR #3443.
- 2026-12-31 09:31 UTC - Claude Code (Opus 5.6) - Correction to the first entry: finding F9 is not in the #3192 specification on `develop` yet; its row is on the unmerged branch of slice S3. This specification is the record of the finding.

## Acceptance Criteria

- [ ] AC1: The minimal BEP 3 response and the BEP 7 example response are decoded, with the missing values absent.
- [ ] AC2: A response without only one of the three keys is decoded, and the other values are kept.
- [ ] AC3: A response without `interval` or without `peers` is still refused.
- [ ] AC4: The announce command prints both responses of AC1 and exits with code 0; the output for a response with
      every key does not change.
- [ ] AC5: The announce check of the checker passes for the minimal non-compact response.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior changes

## Verification Plan

### Automatic Checks

- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-client -p torrust-tracker-axum-http-server` (stable Rust)
- `cargo +nightly fmt --all -- --check` (nightly Rust toolchain)
- `linter all`
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Reproduction: announce command | `tracker_client http announce` against the three replies of the evidence file | The two valid replies without the optional keys are refused | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Reproduction: checker | `tracker_client check` against the control and the minimal reply | The announce check fails for the minimal reply only | DONE | `manual-verification-evidence.md` section V2 |
| M3 | Final recheck of M1 | The same commands on the fixed build | All three replies are printed, exit code 0 | TODO | `manual-verification-evidence.md` section V4 |
| M4 | Final recheck of M2 | The same commands on the fixed build | The announce check passes for both | TODO | `manual-verification-evidence.md` section V4 |

### Disposable Verification Scripts

[`fake-tracker.py`](fake-tracker.py) answers every request with one fixed reply. The Torrust tracker cannot send a
response without these keys, so the recorded runs needed a stand-in; it serves the final recheck (M3, M4) too. The
maintained tests do not use it: they cover the announce command with `serve_once`, in Rust. It is Python because it is a
few lines of the standard library for manual runs, and a Rust binary would need its own crate. The implementer of this
issue owns it: it stays in this folder with the evidence, moves with it to `closed/`, and is not maintained.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | Unit tests; V3 |
| AC2 | TODO | Unit tests; V3 |
| AC3 | TODO | Unit tests; V3 |
| AC4 | TODO | V4; `console/tracker-client/tests/output_contract.rs` |
| AC5 | TODO | V4; `console/tracker-client/tests/output_contract.rs` |

## Risks and Trade-offs

- `Option` fields break callers of the `0.x` package that read these values. The callers in this workspace change in
  the same commit.
- Slice S3 of issue #3192 adds tests to the same file. The maintainer decides the order (Q4).

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3192 (finding F9, on the local branch of its slice S3), #3207 (compact peer decoding), #672 (unrecognized responses)
- BEP 3 (<https://www.bittorrent.org/beps/bep_0003.html>) and BEP 7 (<https://www.bittorrent.org/beps/bep_0007.html>)
