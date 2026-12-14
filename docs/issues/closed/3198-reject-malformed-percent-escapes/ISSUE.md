---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3198
spec-path: docs/issues/closed/3198-reject-malformed-percent-escapes/ISSUE.md
branch: "3198-reject-malformed-percent-escapes-spec"
related-pr: 3235
last-updated-utc: "2026-12-14 13:57"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - packages/http-protocol/src/percent_encoding.rs
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-protocol/src/v1/requests/scrape.rs
---

<!-- skill-link: create-issue -->

# Issue #3198 - Reject malformed percent escapes in the HTTP `info_hash` and `peer_id` parameters

## Goal

An HTTP announce or scrape whose `info_hash` or `peer_id` holds a malformed percent escape is refused
with a `failure reason` that names the parameter, as the `ip` parameter already does, instead of
being accepted under a different value.

## Background

Origin: finding F1 of the http-protocol package tests specification (EPIC #1347, PR #3161). The
maintainer decided on 2026-12-08 to file it first, as its own bug, spec-first.

### The bug in plain terms

1. A client sends `info_hash=%zzaaaaaaaaaaaaaaaaa`. The `%` is not followed by two hexadecimal digits,
   so it is not a valid escape (RFC 3986, section 2.1).
2. `percent_decode_info_hash` and `percent_decode_peer_id`
   ([`packages/http-protocol/src/percent_encoding.rs`](../../../../packages/http-protocol/src/percent_encoding.rs))
   call `percent_encoding::percent_decode_str`, which by design passes a malformed escape through as
   the literal bytes `%`, `z`, `z`. The decoded value is 20 bytes long, so the length check passes.
3. The tracker answers a normal success and files the peer under the info-hash whose bytes are
   `25 7a 7a` and 17 x `61`. A `peer_id` ending in a bare `%` is accepted with a last byte of `0x25`.

Contract violated: ADR rule 1 ("a value a client sends that its protocol specification does not
allow is rejected with the protocol's normal error response ... not silently ignored") and rule 6
(the wire parser implements the public specification strictly; BEP 3 says the values are
URL-encoded, and URL encoding defines what an escape is). The `ip` parameter in the same query
already refuses a malformed escape (`MalformedIpEncoding`), so the HTTP parser disagrees with
itself.

Impact: a client with an unescaped `%` (a client bug, for example one that does not encode a raw
byte) is put in a swarm it did not name, and gets no signal. It cannot find its own mistake, other
swarms are polluted with peers who never meant them, and nothing is counted or logged. No
amplification or crash was found. It is a correctness and integrity bug of the wire parser, not a
confidentiality one. It is nevertheless the closest finding of the tests EPIC to a security issue,
because the tracker silently changes a client-chosen identifier.

### Reproduction

Reproduced on the real tracker binary at `develop` `eb9439295` (2026-12-08). See
[`manual-verification-evidence.md`](manual-verification-evidence.md), V1: a malformed
`info_hash` announce answers `200` and a scrape of the correctly escaped form of the decoded bytes
shows `complete = 1`; a `peer_id` ending in `%` is accepted; the `ip` control is refused;
the scrape path accepts the malformed hash too. Outcome: **Reproduced**.

### Code read

- `percent_decode_info_hash` and `percent_decode_peer_id` are the only decoders of the two values.
  Callers: `extract_info_hash` and `extract_peer_id` (`announce.rs`), `extract_info_hashes`
  (`scrape.rs`), and one test helper in `console/tracker-client/tests`.
- The scrape path decodes only the first `MAX_SCRAPE_INFO_HASHES` values, as the scrape-cap ADR says.
  A malformed hash inside the cap refuses the whole request, as a wrong-length hash does today. One
  beyond the cap is dropped before decoding, as today.
- `Query` (`v1/query.rs`) does not decode: it keeps raw values, splits on `&` and `=`, and rejects
  a parameter with more than one `=`. It does not touch escapes, and the other parameters (`port`,
  `left`, `numwant`, `event`, `compact`) are parsed from the raw text with no decoding, so a `%`
  in them is an ordinary invalid value. `Query` needs no change.
- The `ip` parameter has its own strict scan (`percent_decode_ip_parameter`), a second copy of the
  escape rule.
- A `+` is not decoded to a space by either decoder. That is a different question (form encoding
  against URL encoding) and is not part of this issue; `BitTorrent` clients encode a space as `%20`.

## Scope

### In Scope

1. One shared strict percent decoder in `http-protocol` that refuses a `%` not followed by two
   hexadecimal digits, with a typed error.
2. `percent_decode_info_hash` and `percent_decode_peer_id` use it, so the announce `info_hash` and
   `peer_id` and the scrape `info_hash` are refused.
3. The client-readable `failure reason` for each, and its unit, contract and `curl` tests.
4. Moving `percent_decode_ip_parameter` onto the same decoder (see D2) so the rule exists once.

### Out of Scope

- A tolerance for malformed escapes. The ADR requires evidence of a client that needs it (rule 3);
  none is recorded. If one is shown, it is a separate issue and an ADR register row.
- The rejection counter ([inbound-rejection-counter](../../drafts/inbound-rejection-counter/ISSUE.md)).
- `+` as space, and any decoding of the other parameters.
- The client-side `percent_encode_byte_array`, which is correct.
- The info-hash length and peer-id length rules, which are unchanged.

## Design

### Decision points

The maintainer accepted every recommendation below on 2026-12-09 (see
[Open Questions for the Maintainer](#open-questions-for-the-maintainer)). The column keeps its name;
each row is now the decision.

| ID | Question | Recommendation |
| -- | -------- | -------------- |
| D1 | Shape of the typed error | A new `MalformedPercentEncoding` error returned by the shared decoder; each decoder returns it as a distinct variant next to the existing length error (new `InfoHashDecodeError` for the info-hash, a new variant of the `non_exhaustive` `PeerIdConversionError` for the peer id); `Parse{Announce,Scrape}Query` errors get a variant per cause that carries the parameter name and the raw value (like `InvalidInfoHashParam`). The message must not say "must percent-decode to exactly 20 bytes" for this cause, because that text is wrong here |
| D2 | `ip` decoder | Reuse the shared scan, keep `MalformedIpEncoding` and its message unchanged. Removes the second copy of the rule. A pure refactor with its own existing tests; skip only if the maintainer wants the smallest diff |
| D3 | Public API | `percent_decode_info_hash` changes its error type, which is a breaking change of a public function of `torrust-tracker-http-protocol` (version `0.1.0`, `publish.workspace`). The only outside caller is a test helper in this workspace. Accept the break now, before 4.0.0, rather than keep a lossy error |
| D4 | Echo of the raw value | Echo it with `echo(param_value)` (at most 64 characters, escaped): it is the client's own value and a bad-request class reply, which is what the client error text ADR allows (class table and rule 5). The `ip` message does not echo and stays as it is |
| D5 | ADR | See below: no amendment is needed |

### Failure reason

For the announce `info_hash`, proposed text:

```text
Invalid announce request: invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digits
```

The same form for `peer_id`, and `Invalid scrape request: ...` for scrape. It names the
parameter, the expected form and the client's own value within the limits of the client error text
ADR, which classes this as a bad request. The HTTP status stays `200` with a bencoded
`failure reason`, as every other refusal of the HTTP tracker.

### Does it need an ADR amendment?

No new decision is taken. Rule 1 and rule 6 already say what to do; this issue brings the decoders in
line with them. The "Existing leniencies" inventory does not list this case (it was found later),
and the register of tolerances stays empty because no evidence exists. Recommendation: no amendment.
The issue is the record. Open to the maintainer: add and then strike an inventory row only if he wants
the inventory to be complete.

### Does the rejection counter work interact?

Only as a consumer. The counter spec (PR #3148) wants a bounded `field` and `reason` per rejection,
never a `Display` string, and already lists `info_hash`, `peer_id` and `invalid_encoding`. The new
error variants carry the parameter name as a constant and a cause, which maps one to one onto
that pair, so nothing here blocks or is blocked by it. This fix adds no event and no metric (the
deferred error-events contract applies).

It is not a gate. ADR rule 5 asks for a count of every rejected malformed value, and the counter issue owns
it for all rejections at once: the existing ones (`ip`, wrong-length hashes, every other `failure reason`)
are uncounted today in the same way. Holding this fix until a p3 feature lands would keep a silent
mis-filing open for no gain, and the fix makes the rejection exist, so the counter has something to count.
No ADR amendment is proposed for this. The counter issue should list `info_hash` and `peer_id` with
`invalid_encoding` once this is merged.

### Parity (ADR rule 7)

Percent encoding is HTTP-only: UDP carries the 20 bytes raw, so a malformed escape cannot be
expressed on UDP and rule 7 needs no parity row. This section is the record of that decision; no test
mentions it.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (rules 1, 6, 8, 9), `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (bad-request class, rule 5), `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
- ADRs to create: None known (see "Does it need an ADR amendment?").
- Rule 8: escape syntax is validated in the wire parser, which is where it is. Rule 9: the rule lives in
  one decoder function whose error type forces callers to handle it, so it cannot be bypassed by a
  caller that forgets a separate validation call.

## Design and Ownership Review

Not applicable. Pure synchronous parsing, no I/O, no resources.

## Bug-Fix Process

Follows [`.claude/skills/fix-bug/SKILL.md`](../../../../.claude/skills/fix-bug/SKILL.md):

1. Analysis: done above; hypothesis is that `percent_decode_str` is lenient by design and is called with
   no check of the escape syntax.
2. Real-artifact reproduction: done while drafting (outcome **Reproduced**), V1 in
   [`manual-verification-evidence.md`](manual-verification-evidence.md).
3. Regression-test boundary: see the next section.
4. Red run before the fix: T2, recorded in the evidence file.
5. Fix: T3, a separate `fix` commit.
6. Green run and like-for-like recheck of V1 on the fixed build (V2): T4. The recheck runs after the
   last production change, including changes made to answer review findings, and names the commit it ran on.

## Regression Test Strategy

- Boundary: unit tests in `packages/http-protocol/src/percent_encoding.rs` at the causal seam (the
  decoders), table-driven, with cases `%zz`, `%z1`, `%1z`, `%4` before the end, a trailing `%`, a lone
  `%` in the middle, and a valid mix, for the info-hash and the peer id.
- Query-level unit tests in `announce.rs` and `scrape.rs` that the new errors surface with the
  parameter name, and that the failure reason text is as in the Design (these protect the
  client-facing contract). A scrape test with a malformed hash inside and one beyond the cap.
- One contract test in `packages/axum-http-server` (existing announce and scrape contract suites)
  that sends the malformed value over a real listener and expects a `failure reason`. Rationale:
  the wire path from the raw query to the reply crosses axum, and the reproduction was observed there.
- Not chosen: end-to-end only. The unit test is smaller and fails for the defect.
- Test-development loop (create-issue): each increment uses the `write-unit-test` skill and, once it passes
  its focused validation, gets a recorded prose-first Arrange-Act-Assert design review (the test shows the one
  causal difference, the fixture owns only incidental mechanics, the production Act and the independently
  specified expected result stay visible) before its commit. The maintainer reviews the final increment
  before the fix starts. For T2 the focused validation is the recorded red run: the increment's test must fail
  on the old decoders at the expected assertion (the decoder returns `Ok`), for the defect and not for a
  compile or fixture error. The fix is not needed for a T2 commit; the red-before-fix order of the Bug-Fix
  Process and the maintainer stop before T3 stay.
- Red before the fix: T2 commits tests only and records the failing run (the decoders return `Ok`).
- Evidence: red and green output and the V2 recheck in
  [`manual-verification-evidence.md`](manual-verification-evidence.md).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Implementation starts only after this
specification is merged. The maintainer answered D1 to D5 on 2026-12-09.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T0 | DONE   | Reproduce on the real tracker | V1 recorded in `manual-verification-evidence.md`, outcome Reproduced |
| T1 | DONE   | Spec PR reviewed and merged; issue created; spec moved to `docs/issues/open/` | D1 to D5 answered 2026-12-09; #3181 merged; issue #3198 created; spec moved |
| T2 | DONE   | Regression tests, seen red, in small increments | One increment per test group (decoder cases, query-level reasons, contract test). For each: smallest behavior-focused test with the `write-unit-test` skill, a prose-first Arrange-Act-Assert design review recorded in the task evidence, a commit, then the next. Failing output recorded. Stop for maintainer review after the last increment, before final verification and the fix |
| T3 | DONE   | Fix: shared strict decoder, typed errors, failure reasons, `ip` decoder moved (D2) | A separate `fix` commit; no test edited in it except to adapt the error type |
| T4 | DONE   | Green run and V2 recheck | Tests pass; V1 repeated on the fixed build with the refusal text |
| T5 | DONE   | Documentation and review | Rustdoc of the decoders (`# Errors`), the test-package table row if any, `linter all`, the Implementation Completion Review |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T2 | Failing regression tests, one commit per reviewed increment | `test(http-protocol): [#3198] pin rejection of malformed percent escapes`, signed, red run recorded; commit each increment after its design review, and only after the maintainer review stop proceed to T3 |
| T3 | Decoder, errors, reasons | `fix(http-protocol): [#3198] reject malformed percent escapes in info_hash and peer_id`, signed |
| T4 | Evidence | `docs(issues): [#3198] record the green run and the recheck` |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/reject-malformed-percent-escapes/ISSUE.md`, merged in PR #3181
- [x] Spec reviewed and approved by user/maintainer (ACK on PR #3181 at `2d9d60aee`; open questions answered 2026-12-09)
- [x] GitHub issue created and issue number added to this spec (#3198)
- [x] Spec-only PR merged into `develop` before implementation (#3181)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-08 19:20 UTC - Claude Code (Sonnet 5.5) - Draft written; bug reproduced on the real tracker at `eb9439295` - [`manual-verification-evidence.md`](manual-verification-evidence.md)
- 2026-12-08 19:30 UTC - Claude Code (Sonnet 5.5) - Review round 1 (CodeRabbit, 4 minor findings): test-development loop added to T2, completion-review outcomes defined, scrape recheck requires the zero-count entry, rejection counter stated as not a gate
- 2026-12-08 19:45 UTC - Claude Code (Sonnet 5.5) - Review round 2 (CodeRabbit, 2 minor findings): focused validation for the red T2 increments defined as the recorded red run
- 2026-12-09 16:51 UTC - Claude Code (Opus 5.5) - Maintainer answered the open questions: D1 to D5 as recommended, standalone issue (not a child of EPIC #1347)
- 2026-12-09 17:21 UTC - Claude Code (Sonnet 5.5) - PR #3181 merged; issue #3198 created (the bot cannot set the Type field, so the maintainer sets Type Bug); spec moved to `docs/issues/open/3198-reject-malformed-percent-escapes/`
- 2026-12-09 19:50 UTC - Claude Code (Sonnet 5.5) - T2 done in three increments (decoder, announce and scrape query level, axum contract), each seen red with its design review recorded in `manual-verification-evidence.md`; waiting for the maintainer review before the fix (T3)
- 2026-12-11 17:37 UTC - Claude Code (Sonnet 5.5) - Fix `fix(http-protocol): [#3198] reject malformed percent escapes in info_hash and peer_id` (T3): one shared `check_percent_escapes`, `InfoHashDecodeError`, `PeerIdConversionError::MalformedPercentEncoding`, query variants that echo the value; the `ip` decoder uses the shared check. Green run and V2 recheck recorded (T4): steps 1, 3, 5 refused, step 2 zero-count entry, step 4 unchanged
- 2026-12-11 17:37 UTC - Claude Code (Sonnet 5.5) - Implementation completion review: no `implementation-retrospective.md` is needed. The implementation followed the plan; the only deviations are small and recorded here: the red tests of T2 assert `is_err()` (the typed error did not exist yet) and the fix commit adapts them to the typed errors, and two green guards (lower and upper case hexadecimal escapes decode alike, a well-formed escape at the very end is accepted) were added with the fix. No design change, no reusable lesson beyond what `write-unit-test` already says
- 2026-12-11 20:42 UTC - Claude Code (Sonnet 5.5) - Review round 3 (CodeRabbit, 1 minor finding): the acceptance criteria were ticked by the author; they are unticked again, because only the reviewer ticks them (`commit-changes`, `implement-task`). The reviewer-validation checkpoint stays open
- 2026-12-14 11:45 UTC - Claude Code (Sonnet 5.5) - PR #3235 merged (merged 2026-12-12 05:59 UTC) and issue #3198 closed; spec archived to `docs/issues/closed/`, `status: done`. The acceptance criteria and the reviewer-validation checkpoint stay unticked: only the reviewer ticks them, and the maintainer merged without ticking them
- 2026-12-14 13:57 UTC - Claude Code (Sonnet 5.5) - On the maintainer's instruction in chat (option 1: "the maintainer ticks the acceptance criteria"), the acceptance criteria and the reviewer-validation checkpoint are ticked in this archive PR. The maintainer validated them against the recorded evidence; this entry is the record, the agent did not verify them itself

## Acceptance Criteria

- [x] AC1: An announce with a malformed escape in `info_hash` or in `peer_id` is answered with a `failure reason` that names the parameter; no peer is stored.
- [x] AC2: A scrape with a malformed escape in an `info_hash` within the cap is answered with a `failure reason`.
- [x] AC3: Well-formed values, including every lower-case and upper-case hexadecimal escape and raw unreserved bytes, decode as before (existing tests unchanged).
- [x] AC4: The escape rule exists in one place; the `ip` parameter keeps its message and behavior (D2).
- [x] AC5: The failure reason follows the client error text ADR (bad request class, echo within 64 characters, escaped).
- [x] AC6: The regression tests were seen red before the fix and green after it, and V1 was rechecked like for like (V2).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol` and `cargo test -p torrust-tracker-axum-http-server`
- `./contrib/dev-tools/git/hooks/pre-push.sh` if present for this change set

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Before the fix, a malformed escape is accepted | The five `curl` steps of V1 against the tracker built from `develop` | Accepted, wrong swarm | DONE | `manual-verification-evidence.md` section V1 |
| M2 | After the fix, the same steps | The same steps on the fixed build | A `failure reason` for steps 1, 3 and 5; step 2 answers an entry with `complete` `0` for that info-hash; step 4 unchanged | DONE | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 to AC6 | DONE | Tests (green run), V2 in `manual-verification-evidence.md` |

## Risks and Trade-offs

- A real client that sends a malformed escape stops working. Mitigation: ADR rule 3 (no evidence found
  that one exists; every raw byte an ordinary client sends is escaped as `%XX`); the rejection counter
  work will give the data later; a tolerance can be registered through an ADR amendment.
- Breaking change of the public decoder error type (D3). Mitigation: only one in-workspace caller
  outside the package.
- Wording: a `failure reason` text is a client contract; the unit test pins it.
- The new rejection is not counted until the counter issue lands (see the interaction section); the
  operator cannot yet see how many clients are affected. Accepted, as for every other rejection today.

## Open Questions for the Maintainer

All questions were answered by the maintainer on 2026-12-09; each answer is the recommendation.

1. D1: the error shape (distinct variants, a new `InfoHashDecodeError`) as recommended?
   **Answer:** yes, new distinct errors.
2. D2: also move the `ip` decoder onto the shared rule?
   **Answer:** yes, one shared escape check used by `ip`, `info_hash` and `peer_id`, done in this
   issue; the `ip` behavior and message stay unchanged.
3. D3: accept the breaking change of the public decoder error type?
   **Answer:** yes, accept the break.
4. D4: echo the client's value in the reason, with the 64-character limit?
   **Answer:** yes, echo it with `echo()`.
5. D5: no ADR amendment and no inventory row?
   **Answer:** no amendment and no inventory row; the issue and this spec are the record.
6. Is this a standalone issue or a child of EPIC #1347?
   **Answer:** standalone. EPIC #1347 is only about code coverage, so the spec keeps `epic: null` and
   the folder in `docs/issues/open/` gets no EPIC prefix.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- At completion, compare the result with this specification. Create an issue-local
  `implementation-retrospective.md` (from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`) when there are
  reusable lessons, material design changes or meaningful deviations from the plan (for example a different
  error shape than D1, or a tolerance found necessary). Otherwise add a progress-log entry that says why none
  was needed.

## References

- Related issues: #1347 (EPIC, origin), #2842 (the ADR)
- Related PRs: #3161 (finding F1), #3148 (rejection counter specification)
- Related ADRs: see Architectural Decisions
- [RFC 3986, section 2.1](https://datatracker.ietf.org/doc/html/rfc3986#section-2.1),
  [BEP 3](https://www.bittorrent.org/beps/bep_0003.html)
