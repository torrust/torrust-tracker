---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/bounded-http-response-read/ISSUE.md
branch: "bounded-http-response-read-spec"
related-pr: 3252
last-updated-utc: "2026-12-22 17:13"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Bound the HTTP response size the tracker client reads

## Goal

The tracker client programs never read more than a fixed number of bytes of an HTTP response from the tracker they query,
so a tracker (or anything answering in its place) cannot make the client allocate memory without a limit.

## Background

Source: da2ce7's hardening observation on PR 3238 (issue #3207, compact peer decoding),
[comment 7631029738](https://github.com/torrust/torrust-tracker/pull/3238#issuecomment-7631029738). The comment says
the maintainers decide whether it becomes an issue; the maintainer decided it does (2026-12-14, asked to file it). The behavior predates #3207.

### Verified against `torrust/develop` at `51397a838` (2026-12-14)

1. **The response body is read without a limit.** `read_body` in
   `console/tracker-client/src/console/clients/unified/http.rs` calls `response.bytes().await`. It serves both
   `announce_command` and `scrape_command`. The client built in `packages/tracker-client/src/http/client/mod.rs` sets
   only a request timeout (`reqwest::Client::builder().timeout(timeout)`), which bounds the time, not the size. A
   tracker that streams bytes until the timeout makes the client hold all of them.
2. **The same pattern exists in the checker.** `check_http_announce` and `check_http_scrape` in
   `console/tracker-client/src/console/clients/checker/checks/http.rs` also call `response.bytes().await`. On a decode
   error the whole body is kept in the error value (`data: response`).
3. **The REST API client has it too.** `packages/rest-api-client/src/v1/client.rs` calls `response.text().await` on
   two paths (lines 215 and 225 at this commit). That client talks to the user's own tracker API, so its exposure is
   different; whether it is in scope is Q4.
4. **The bencode decoder does not allocate from a declared length.** The question da2ce7 left unchecked is answered
   by the source of `serde_bencode` 0.2.4 (the locked version): `parse_bytes` reads `len` with
   `reader.take(len).read_to_end(&mut buf)` into an empty `Vec`, so the allocation follows the bytes actually
   present, not the declared length. A short body with a large declared length ends in `Error::EndOfStream` without a
   large allocation. The decoder's peak memory is therefore bounded by the body size, which is what this issue bounds.
   The lockfile has since moved to 0.2.5 (2026-12-22), whose `parse_bytes` is the same as in 0.2.4, so the finding
   holds for both. Other versions were not checked; T4 will add a test that pins it, so an upgrade cannot
   change it silently. A test that only
   checks the error would not pin it (a decoder that allocated from the declared length would still end in the same
   error), so the test must observe allocation sizes (T4).
5. **The tracker is not concerned.** The tracker encodes compact peers and decodes them only in tests; the exposure is
   the client programs (da2ce7: "Only the client is concerned").

Not checked: the UDP client paths (their receive buffers were not read for this spec). T1 includes reading them and
recording the result, so the spec does not claim they are fine.

### Why it is a bug

The client reads an attacker-influenced input without a bound, and the process memory grows with what the peer sends.
Severity is low (p3): the user chooses the tracker the client talks to, the request timeout bounds the duration, and the
client is a short-lived command. That is the reason for the priority, not for leaving it out of the spec.

## Scope

### In Scope

- A maximum number of bytes the client accepts in an HTTP response body, applied while reading (the read stops and
  fails when the limit is exceeded, instead of measuring after the whole body is in memory).
- The `tracker_client http announce` and `tracker_client http scrape` paths and the checker's HTTP announce and scrape
  probes.
- A defined failure when the limit is exceeded: an error that names the limit, with no partial output on stdout.
- Tests: the limit is enforced, a response under the limit is unchanged, and a short body that declares a long byte
  string fails without a large allocation, observed with a counting allocator (T4).

### Out of Scope

- Changing the tracker (server) side; it does not read these responses.
- The BitTorrent protocol decoders in `*-protocol` packages: they receive already-bounded input.
- A recursion-depth limit for nested bencode (not part of da2ce7's note; not investigated here).
  `serde_bencode` 0.2.5, now locked, rejects input nested deeper than 128 levels (`MAX_DEPTH`); 0.2.4 had no such
  limit. This issue still does not cover it.
- Non-success HTTP statuses on the tracker-client paths: `Client::announce` and `scrape` in
  `packages/tracker-client/src/http/client/mod.rs` return `UnsuccessfulResponse` before any caller reads the body, so no
  body is read there and AC1 does not apply to those paths. This exclusion names only those paths: the REST client's
  `.text()` calls do read non-success bodies, so Q4 can include them. (If the maintainer wants the tracker-client
  status-error path covered too, that is a new question, not part of this scope.)
- Anything not listed in Q4 until the maintainer decides it.

## Open Design Questions

The maintainer decides these before the spec is approved. The draft proposes nothing as decided.

| ID | Question | Options |
| -- | -------- | ------- |
| Q1 | What is the limit? | A fixed constant (for example 1 MiB); a constant per command (announce and scrape differ in size); a command-line option with a default. A scrape response for the default 74 info-hashes and an announce for a sane `numwant` are a few KiB. |
| Q2 | Where does the bounded read live? | One helper in `packages/tracker-client` (the HTTP client) used by the unified command, the checker and, if Q4 says so, the REST client; or one helper in `console/tracker-client` used by the two programs only. |
| Q3 | What does exceeding the limit look like? | A new `response_too_large` diagnostic record (as `invalid_compact_peers` was added for #3207) and exit `1`, versus the generic runtime failure record. Also: check `Content-Length` first to fail early, or only count bytes while reading (a response can omit or lie about the header, so the count is needed either way). |
| Q4 | Which other readers are in scope? | The checker probes (proposed in scope above); `rest-api-client`'s `.text()` calls (client of the user's own tracker); neither. |
| Q5 | Issue type | This spec says `bug`, p3. If the maintainer prefers `task` (hardening, no defect in observable behavior), the bug-only sections below are replaced by `Not applicable`. |
| Q6 | What happens to the failure path's body copy? | V1 found that an unrecognized body is copied into the stderr record as `{"raw_bytes": [numbers...]}`, 72 times its size in memory, and the process aborts. Options: cap the bytes echoed in the record (and say it is truncated); stop echoing raw bytes; keep it (the limit of Q1 then also bounds the multiplication). |

### Additional finding from the reproduction

V1 (`manual-verification-evidence.md`) went past the read: with a 1 GiB non-bencode body the client read all of it (1.07
GB resident) and then aborted asking for 72 times the body to build the `unrecognized_response` record, so the failure
path multiplies whatever the read let in. It is in this issue's scope because the limit and the echoed size decide
whether that multiplication is bounded (Q6).

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (a client may tolerate malformed input; this issue does not change tolerance, it bounds size).
- ADRs to create: `None known`. Q1 (a limit that is part of the client's contract) may justify one; decide at
  approval.

## Design and Ownership Review

For work involving asynchronous I/O the spec states:

- **Responsibility:** one function owns "read a response body up to a maximum of N bytes" and returns the bytes or a
  typed error carrying the limit. Callers decide how to report it.
- **Lifetime:** on exceeding the limit the partially read bytes are dropped and the response is dropped, which closes
  the connection; no body is retained in an error value (the checker's `data: response` field must not carry an
  oversized body).
- **Deadline:** the existing request `timeout` already covers the whole read; the bounded read adds a size bound, it
  does not replace the deadline.
- **Post-vertical-slice review:** after the helper works for `announce`, review it before extending to the other
  callers.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: the section "Verified against" above.
- Reproduction: done, recorded as V1 in `manual-verification-evidence.md` (a local server streaming 1 GiB; the client
  read it all and then aborted on the 72x failure-path allocation). The final recheck (V2) reuses the same server
  and command.
- Regression-test boundary: see below.
- Red run, fix, green run and like-for-like recheck are recorded in `manual-verification-evidence.md`.

## Regression Test Strategy

The smallest deterministic boundary is a unit test of the bounded-read helper against a local server (or a stub
body) that sends more than the limit: it must fail with the typed error, retain at most the limit's bytes and stop at the first byte beyond it, and a body of
exactly the limit must be accepted. A command-level test in `output_contract.rs` then pins the output contract of Q3. The decoder behavior (finding 4) is
pinned by a test that decodes a short body with a very long declared length under a counting global allocator and
asserts both the end-of-stream error and that the largest single allocation stays far below the declared length. It
lives in its own integration-test binary because `#[global_allocator]` is per binary.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | TODO | Read the UDP receive buffers | Read the UDP client receive paths and record whether they are bounded, or add them to scope. Output: a note in the evidence file. (The HTTP reproduction, V1, is already recorded.) |
| T2 | TODO | Red regression test | The helper's unit test (the response over the limit fails with the typed error, at most the limit's bytes are retained and the read stops at the first byte beyond it; a body of exactly the limit is accepted), written against the helper interface chosen for Q2 and seen red before any fix; the red output is recorded in the evidence file. |
| T3 | TODO | Fix: the bounded read helper | The helper (Q2) that makes the T2 test pass. |
| T4 | TODO | Pin the decoder behavior | A counting-allocator test: a short body declaring a very long byte string fails with an end-of-stream error without a large allocation. Independent of T2 and T3. |
| T5 | TODO | Fix: apply the helper to the in-scope callers | `read_body` (announce, scrape) and the Q4 callers; the failure shape of Q3 and the failure-path decision of Q6; command-level test; README note if the output contract changes. |
| T6 | TODO | Green run, recheck, close | Green test run; the like-for-like recheck of V1 (same server and command, recorded as V2); AC review; completion review. |

T5 depends on T3 and on the answers to Q1 to Q4 and Q6.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | UDP finding in the evidence file | Commit after the note is recorded. |
| T2 | The red regression test and its red output | Commit after the red run is recorded. |
| T3 | The helper | Commit after focused validation and required review. |
| T4 | Decoder characterization test | Commit after focused validation and required review. |
| T5 | Callers and command-level tests | Commit after focused validation and required review. |
| T6 | Recheck evidence and AC updates | Commit after the review. |

For tests, follow the `write-unit-test` skill and record the design review of each increment before its commit.
Every commit is GPG-signed and follows Conventional Commits.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/bounded-http-response-read/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer (Q1 to Q6 answered)
- [ ] GitHub issue created and issue number added to this spec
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

- 2026-12-14 09:40 UTC - Claude Code (Sonnet 5.5) - Drafted from da2ce7's comment; verified the claims against `51397a838` and answered the decoder question from the `serde_bencode` 0.2.4 source; Q1 to Q5 left open for the maintainer.
- 2026-12-14 11:08 UTC - Claude Code (Sonnet 5.5) - Review round 1 of PR 3252 (CodeRabbit, 5 findings): recorded the reproduction (V1; it also found the 72x failure-path allocation, now Q6), split T2 into red test, fix and green recheck, made the decoder test observe allocation, scoped AC1 to bodies the client reads and clarified that the limit applies to retained bytes - `docs/pr-reviews/pr-3252-review/PR-REVIEW.md`
- 2026-12-14 11:48 UTC - Claude Code (Sonnet 5.5) - Review round 2 of PR 3252 (CodeRabbit follow-up on the AC1 thread): the Regression Test Strategy and T2 no longer say the helper must not read past the limit, matching AC1 - `docs/pr-reviews/pr-3252-review/PR-REVIEW.md`
- 2026-12-14 12:48 UTC - Claude Code (Sonnet 5.5) - Review round 3 of PR 3252 (CodeRabbit, 4 findings): the non-success exclusion names only the tracker-client paths (Q4 can include the REST client), AC2 allows the diagnostic change Q6 may decide - `docs/pr-reviews/pr-3252-review/PR-REVIEW.md`
- 2026-12-22 16:35 UTC - Claude Code (Sonnet 5.6) - `serde_bencode` is now locked at 0.2.5 (PR 3319): compared the 0.2.4 and 0.2.5 sources, `parse_bytes` is unchanged, so the decoder finding holds. T4 is still TODO.
- 2026-12-22 17:13 UTC - Claude Code (Sonnet 5.6) - Review of PR 3325: described T4 as planned (edited 16:45 UTC) and recorded the nesting limit of 0.2.5 under Out of Scope - `docs/pr-reviews/pr-3325-review/PR-REVIEW.md`

## Acceptance Criteria

- [ ] AC1: When a response body the client reads is larger than the limit, the in-scope client paths fail with an error
      that names the limit. The client retains at most `limit` body bytes, may read further data to detect the overflow,
      and fails at the first byte beyond the limit. A body of exactly `limit` bytes is accepted (AC2). stdout has no
      partial output.
- [ ] AC2: A response at or under the limit is processed exactly as before, with one possible exception: the stderr
      record of an in-limit malformed response changes only as far as the maintainer's answer to Q6 allows (for example
      a truncated or omitted `raw_bytes`); if Q6 keeps the record, nothing changes.
- [ ] AC3: A short body that declares a very long byte string fails with an end-of-stream error, and no single
      allocation made while decoding it is close to the declared length (pinned by a test that records allocation
      sizes).
- [ ] AC4: No error value retains an oversized body.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes (README of `console/tracker-client` if the output
      contract changes)

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test` for `torrust-tracker-client` and any package the helper lands in
- Pre-push checks

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Oversized announce response | Serve a body larger than the limit from a local server (script in the evidence file); run `tracker_client http announce` against it | Before the fix (V1, DONE): the whole body is read and the process aborts. After (V2): failure naming the limit, empty stdout, exit `1` | IN_PROGRESS | `manual-verification-evidence.md` sections V1 (done), V2 (after the fix) |
| M2 | Normal announce unchanged | Announce against a local tracker | Same output as before | TODO | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |

## Risks and Trade-offs

- A limit that is too small rejects a legitimate large response (a scrape of many info-hashes). Mitigation: choose Q1
  from the largest legitimate response the tracker can produce, and make the error name the limit.
- The decoder finding was checked in `serde_bencode` 0.2.4 and 0.2.5 only. Mitigation: T4 will pin it with a counting allocator.
- A new diagnostic record changes the client's output contract. Mitigation: Q3 decides it; the README lists it as
  #3207 did.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- Source comment: <https://github.com/torrust/torrust-tracker/pull/3238#issuecomment-7631029738>
- Related issues: #3207
- Related PRs: #3238
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
