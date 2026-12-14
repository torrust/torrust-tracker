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
related-pr: null
last-updated-utc: "2026-12-14 09:40"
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
   This holds for the locked version only; a test pins it (T3) so an upgrade cannot change it silently.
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
  string fails without a large allocation (T3).

### Out of Scope

- Changing the tracker (server) side; it does not read these responses.
- The BitTorrent protocol decoders in `*-protocol` packages: they receive already-bounded input.
- A recursion-depth limit for nested bencode (not part of da2ce7's note; not investigated here).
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
- Reproduction: a local fake tracker (the `serve_once` harness in `console/tracker-client/tests/output_contract.rs`)
  that streams a body larger than the limit; before the fix the client reads it all and exits on the decode error.
- Regression-test boundary: see below.
- Red run, fix, green run and like-for-like recheck are recorded in `manual-verification-evidence.md`.

## Regression Test Strategy

The smallest deterministic boundary is a unit test of the bounded-read helper against a local server (or a stub
body) that sends more than the limit: it must fail with the typed error and must not read past the limit. A
command-level test in `output_contract.rs` then pins the output contract of Q3. The decoder behavior (finding 4) is
pinned by a unit test on a short body with a very long declared length.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | TODO | Reproduce and record | Real-artifact reproduction with a fake tracker; read the UDP receive buffers and record that they are bounded (or add them to scope). Output: V1 in the evidence file. |
| T2 | TODO | Bounded read helper, red then green | The helper (Q2) with its unit test seen red before the fix. |
| T3 | TODO | Pin the decoder behavior | Unit test: a short body declaring a very long byte string fails with an end-of-stream error. |
| T4 | TODO | Apply to the in-scope callers | `read_body` (announce, scrape) and the Q4 callers; the failure shape of Q3; command-level test; README note if the output contract changes. |
| T5 | TODO | Verify and close | Like-for-like recheck, AC review, completion review. |

T4 depends on T2 and on the answers to Q1 to Q4. T3 is independent.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Evidence of the reproduction | Commit after the evidence is recorded. |
| T2 | Helper and its unit test | Commit after focused validation and required review. |
| T3 | Decoder characterization test | Commit after focused validation and required review. |
| T4 | Callers and command-level tests | Commit after focused validation and required review. |
| T5 | Completion evidence and AC updates | Commit after the review. |

For tests, follow the `write-unit-test` skill and record the design review of each increment before its commit.
Every commit is GPG-signed and follows Conventional Commits.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/bounded-http-response-read/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer (Q1 to Q5 answered)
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

## Acceptance Criteria

- [ ] AC1: An HTTP response larger than the limit makes the in-scope client paths fail with an error that names the
      limit; the read stops at the limit and stdout has no partial output.
- [ ] AC2: A response at or under the limit is processed exactly as before.
- [ ] AC3: A short body that declares a very long byte string fails without a large allocation (pinned by a test).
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
| M1 | Oversized announce response | Serve a body larger than the limit from a local fake tracker; run `tracker_client http announce` against it | Before the fix: the whole body is read. After: failure naming the limit, empty stdout | TODO | `manual-verification-evidence.md` section V1 |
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
- The decoder finding holds for `serde_bencode` 0.2.4 only. Mitigation: T3 pins it.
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
