---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p3
epic: null
github-issue: 3163
spec-path: docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md
branch: "3163-scrape-info-hash-cap-policy-spec"
related-pr: null
last-updated-utc: "2026-12-09 13:48"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md
    - docs/issues/closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md
    - packages/http-protocol/src/v1/requests/scrape.rs
    - packages/udp-protocol/src/request.rs
    - packages/udp-server/src/server/receiver.rs
---

<!-- skill-link: create-issue -->

# Issue #3163 - Decide the policy for a scrape above the info-hash cap: reject, or keep dropping as a registered tolerance

## Goal

Settle, with evidence, what the tracker does when a scrape request carries more info hashes than
the per-protocol cap, and make the outcome observable. The over-cap scrape is rejected on both
protocols (B), the silent truncation is registered as a deliberate tolerance with the evidence of
real clients and counted (A), or the protocols split: HTTP rejects and UDP keeps truncating (C).
The maintainer chooses among the three; see "Decision to make".

## Background

The ADR
[Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(issue #2842) lists "Scrape above the info-hash cap" in its inventory of existing leniencies:
extra hashes are dropped on both protocols, with no metric. Its task T4 asked for one follow-up
issue per leniency. This is the one for the scrape cap. The sibling leniencies and the
cross-cutting rejection counter have their own specs and are out of scope here. All four spec PRs
are merged, so the four specs are on `develop` (checked 2026-12-09):

| Sibling | Spec | Spec PR |
| ------- | ---- | ------- |
| HTTP announce `ip` parameter | `docs/issues/open/3175-align-ip-adr-with-rejecting-code/ISSUE.md` | #3142 (merged 2026-12-04); issue #3175 |
| Announce `port = 0` | `docs/issues/open/3169-announce-port-zero-udp-http-parity/ISSUE.md` | #3144 (merged 2026-12-03); issue #3169 |
| Announce `num_want` | `docs/issues/open/3173-num-want-parity/ISSUE.md` | #3146 (merged 2026-12-03); issue #3173 |
| Cross-cutting rejection counter and parity tests | `docs/issues/drafts/inbound-rejection-counter/ISSUE.md` | #3148 (merged 2026-12-08) |

The `ip`, `port = 0` and `num_want` specs were promoted to the open issues #3175, #3169 and #3173,
so their paths are under `docs/issues/open/`; the rejection-counter spec is still under
`docs/issues/drafts/`. Related: the draft EPIC, which is on `develop`,
[`generalize-error-events`](../../drafts/generalize-error-events/EPIC.md). `HttpScrapeError` in
`packages/http-core/src/services/scrape.rs` already says that a future rejected-request event
must use the reason types that EPIC defines, so a counter for this issue (T3) follows it too.

### Behavior on `develop` (verified 2026-12-02)

| Protocol | Cap | Where | Over-cap behavior |
| -------- | --- | ----- | ----------------- |
| HTTP | `MAX_SCRAPE_INFO_HASHES = 100` | `packages/http-protocol/src/v1/requests/scrape.rs`, `extract_info_hashes`: `.take(MAX_SCRAPE_INFO_HASHES)` | First 100 `info_hash` parameters kept; the rest are neither counted, decoded nor validated, so an invalid value past the 100th is ignored. The response is a normal success with up to 100 entries. |
| UDP | `MAX_SCRAPE_INFO_HASHES = 74`, computed from `MAX_PACKET_SIZE` | `packages/udp-protocol/src/request.rs`, `Request::parse_bytes`: `.take(max_scrape_info_hashes)` | First 74 kept. A trailing partial hash is rejected ("Invalid info hash list") only when the whole datagram fits the 1496-byte receive buffer; a partial 75th hash after 74 full ones is cut off by the kernel (see below) and the scrape succeeds with 74. |

The decision to truncate silently was recorded on 2026-10-05 in
[ADR 20261005124222](../../../adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md) and the
closed spec of
[#2417](../../closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md) (option A, "No log or
metric for truncation"). That decision predates the tolerance ADR, so it carries no evidence of
client behavior and no metric, which the tolerance ADR now requires for a kept leniency. Option B
(reject) was set aside there because it "breaks clients that send more than N today", without
evidence that any such client exists. The original Warp HTTP tracker rejected over-cap scrapes.

### Finding to account for: UDP over-cap is mostly invisible to the parser

The UDP server reads each datagram into a `MAX_PACKET_SIZE` (1496-byte) buffer
(`packages/udp-server/src/server/receiver.rs`). The 74-hash scrape is exactly 1496 bytes
(`16 + 74 * 20`). A datagram with more hashes is cut by the kernel at 1496 bytes, so the parser
receives exactly 74 hashes and no remainder. Consequences for this issue:

- The parser's own `take(74)` only fires for payloads parsed outside a socket.
- A counter placed in the parser cannot observe an over-cap UDP scrape from the wire.
- Rejecting an over-cap UDP scrape needs the receiver to tell a datagram that filled the buffer
  from one that fit (for example a buffer one byte larger than the cap), which is a change to the
  receive path and has a cost on the hot path.
- A buffer one byte larger is not neutral. With 1497 bytes, a 75-hash datagram (1516 bytes) is
  cut to 1497 bytes, so `Request::parse_bytes` sees 1481 bytes after the 16-byte header: 74 hashes
  and one leftover byte, which it refuses with "Invalid info hash list". That is option B's
  verdict. Under option A the receiver has to note that the buffer was filled and cut the payload
  back to 1496 bytes before parsing, or the change made for the counter breaks the truncation it
  is meant to keep. T3 decides this.
- BEP 15 itself says "up to about 74 torrents": 74 is a transport limit, not a policy. A client
  that follows the BEP never exceeds it, and the HTTP cap of 100 is a policy value with no BEP
  behind it (BEP 48 sets no maximum).

## Decision to make

| Option | Behavior | Notes |
| ------ | -------- | ----- |
| A. Keep, register, count | Keep truncating; add a row to the ADR's register of tolerances with evidence; add a counter incremented when a scrape is truncated | No client breaks. The counter makes the leniency observable and gives the "reconsider when" data. On UDP the counter needs the receive-path change above, or UDP is documented as not observable. |
| B. Reject over-cap | Bencoded `failure reason` on HTTP; an error response on UDP | Explicit, matches the ADR's default (reject malformed values). Breaks any client that sends more than the cap today. |
| C. Split | Reject on HTTP (where the cap is a pure policy value and the client can split requests), keep UDP truncation (a transport limit the kernel already enforces) | Protocols disagree on the verdict. Whether rule 7 of the tolerance ADR already allows that is an open question for the maintainer (see below and open question 5). |

Rule 7 of the tolerance ADR reads: "The protocols agree on the verdict for a value both wire
formats can express. [...] A range that only one wire format can express follows that protocol's
own specification: the protocols may differ at the wire level and are equal in the domain, as in
Cap scrape info hashes per protocol." The rule names this very cap as its example of a permitted
difference. More than 74 hashes do not fit the tracker's UDP packet budget, so a reading of the
rule is that a count above 74 is a range only HTTP can express and C needs no exception. The
other reading is that the example covers the different cap values, not a different verdict
(reject against truncate) for an over-cap request. This spec does not decide between the two.

**Proposed conclusion (to be confirmed by the maintainer): option A, "keep, with counter".**
Reasons:

1. Over-cap is not malformed input: every hash in the request is valid, and the extra ones are
   simply beyond what the tracker serves per request. The tolerance ADR targets malformed
   values.
2. The truncation and the absence of a log or metric (decision 1 of ADR 20261005124222) were
   recorded on 2026-10-05 with #2417, before the tolerance ADR of #2842. Reversing them needs
   data, not a principle; the counter produces that data.
3. Truncation is the only option that costs real clients nothing, and the cost of keeping it
   (a client sees fewer entries than it asked for) is bounded and detectable by the client
   (fewer entries than hashes sent).
4. If the counter later shows no real client exceeds the cap, switching to rejection is a small,
   safe change ("Reconsider when" column).

The evidence for option A must be gathered in T1 before it is registered; the proposed
conclusion is not itself evidence.

## Scope

### In Scope

- T1 research: what real clients do above the cap. Candidates to check from their source and
  documentation, not from memory: Transmission (multi-scrape batch size and its fallback when the
  tracker rejects), libtorrent and qBittorrent (one info hash per scrape), rTorrent, Deluge, and
  scraping tools such as `torrust-tracker-client`. Record what each sends, with links, in the
  spec evidence. Use the `research-external-evidence` skill.
- Decide A, B or C with the maintainer and record it (see "Architectural Decisions").
- Implement the decision:
  - A: register the tolerance in the ADR; add a counter (name and labels in line with the
    cross-cutting rejection-counter spec, PR #3148); document the behavior in the HTTP and UDP
    protocol docs and the REST/HTTP documentation that mentions the limit.
  - B or C: change the parsers or the receive path to reject, with tests; document the new
    behavior.
- Tests pinning the chosen behavior at both boundaries (HTTP 100/101, UDP 74/75).

### Out of Scope

- Changing the cap values (74, 100) or making them configurable.
- Rate limiting and total-load protection (EPIC #2411).
- The other inventory leniencies (announce `port = 0`, `num_want`, HTTP `ip`, `left`) and the
  cross-cutting rejection counter itself. This issue only adds, or reuses, a counter for its own
  event.
- The 1000-hash local probe and the cap's value: already settled in #2417.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
- ADRs to create: none expected. If the outcome is B or C, the scrape cap ADR is superseded or
  amended (decide with the `create-adr` skill when the maintainer chooses). If the outcome is A,
  the register in the tolerance ADR gets its first row and the scrape cap ADR's "no metric" line
  is updated.

## Design and Ownership Review

Not applicable, except for option A or B on UDP. Any change to the receive buffer (`Receiver` in
`packages/udp-server/src/server/receiver.rs`) is on the request hot path and must be checked
against the performance of the current loop (see the
[UDP main-loop simplification draft](../../drafts/simplify-udp-server-main-loop/ISSUE.md)) before it is
chosen. Because that change also alters asynchronous UDP reception (`Receiver` reads the socket
through `poll_recv_from`), the work must also define, as the `create-issue` skill asks for
asynchronous I/O:

- a responsibility and ownership map for the socket, the receive buffer and any test fixture;
- the lifetime invariants of the receive operation on the normal path and on the failure and
  drop (cancellation) paths;
- absolute deadlines for every awaited readiness operation in its server test; and
- a design-review checkpoint after the first passing vertical slice.

## Bug-Fix Process

Not applicable. The behavior matches its recorded ADR; the issue is a policy and observability
gap, not a defect.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output | Depends on | Verified by |
| -- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1 | TODO | Research real client behavior above the cap | Evidence file in the issue folder: per client, how many hashes per scrape, source links, and what it does on a failure or a short response. Decides whether A is justified. | None | Maintainer review of the evidence file |
| T2 | TODO | Maintainer decision A, B or C | Recorded in the progress log with the reasons. | T1 | Progress-log entry naming the option and the maintainer's reasons |
| T3 | TODO | Settle the counter shape and where the drop is reported | Name and labels agreed with the cross-cutting rejection-counter spec (PR #3148), or a dedicated truncation counter, emitted as an objective event (tolerance ADR rule 5). Where the HTTP drop is reported: `Scrape` holds only `info_hashes` and `extract_info_hashes` has already dropped the rest, so `http-core`, which sends the `TcpScrape` event, cannot tell 101 hashes from 100; the parser or the extractor has to pass the drop on, which changes the public `Scrape` type or the service call. For UDP: the receive-path change (including the trim back to 1496 bytes, see "Finding to account for") or the documented blind spot. | T2 (only for A or C; B needs no counter of its own) | Maintainer agreement recorded in the progress log; spec or ADR text updated |
| T4 | TODO | Implement the decision | A: counter on HTTP (and UDP if feasible) emitted as an objective event (rule 5), a code comment at the truncation that links to the tolerance ADR (rule 4), docs, register row. B or C: rejection on the chosen protocols, error responses, docs. | T2; for A also T3 | Focused tests of the changed packages and `linter all` |
| T5 | TODO | Tests at both boundaries | The literal-count tests already exist and assert truncation (see below). A: keep them; add a test that fails when a truncated scrape is not counted, one showing that exactly 100 (HTTP) or 74 (UDP) hashes are not counted, and a parity test that sends the same counts through both protocols up to the accept or truncate point (rule 7). B or C: rewrite the listed tests that assert truncation on the protocols that now reject. At least one UDP test sends a 75-hash datagram through the socket and `Receiver` and asserts the selected outcome, because a `handle_packet` test bypasses the receive buffer and cannot see its truncation: the existing UDP server contract test does this today (keep it under A and C, rewrite it under B), and under A it also checks whatever T3 settles for the UDP counter or the documented blind spot. `handle_packet` tests cover only the parser cap. | T4 | The new tests fail before T4's change and pass after it; the full test command below passes |
| T6 | TODO | Update the ADR register and the closed-spec cross-references | Tolerance ADR register row (A) or amended inventory row (B, C). | T4 | `linter all`; maintainer review of the ADR amendment |

Existing boundary tests (on `develop` at `7db78c6a5`), which pass today and would stay green if a
counter were never incremented:

- HTTP parser, `packages/http-protocol/src/v1/requests/scrape.rs`:
  `it_should_keep_all_100_info_hashes_when_the_request_has_exactly_100`,
  `it_should_keep_only_the_first_100_info_hashes_in_request_order_when_the_request_has_101`,
  `it_should_ignore_an_invalid_info_hash_after_the_first_100_without_validating_it` and
  `it_should_count_repeated_info_hashes_toward_the_limit_of_100` (both send 101 parameters and
  expect the first 100 back), and
  `it_should_still_fail_for_an_invalid_info_hash_within_the_first_100` (101 parameters, the
  invalid one first; expects `InvalidInfoHashParam`).
- HTTP server contract,
  `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_scrape_request.rs`:
  `should_return_only_the_first_100_files_when_the_request_has_101_infohashes`.
- UDP parser, `packages/udp-protocol/src/request.rs`:
  `it_should_fit_74_info_hashes_and_no_more_in_one_scrape_request_packet`,
  `it_should_keep_all_74_info_hashes_when_the_request_has_exactly_74`,
  `it_should_keep_only_the_first_74_info_hashes_in_request_order_when_the_request_has_75`.
- UDP handler, `packages/udp-server/src/handlers/mod.rs`:
  `it_should_scrape_only_the_first_74_info_hashes_of_a_payload_with_75`.
- UDP server contract, `packages/udp-server/tests/server/contract.rs`:
  `should_return_only_the_first_74_torrent_stats_when_the_request_has_75_info_hashes`.

Under B or C, every HTTP parser test above that sends 101 parameters changes, not only the two
that assert truncation in their names:

- `it_should_ignore_an_invalid_info_hash_after_the_first_100_without_validating_it`: what it
  asserts is decided by open question 6 (is a request with an invalid value past the cap refused
  for its count, or is the value still not read?).
- `it_should_count_repeated_info_hashes_toward_the_limit_of_100`: expects the over-cap error, since
  duplicates count toward the cap (decision 4 of the scrape cap ADR).
- `it_should_still_fail_for_an_invalid_info_hash_within_the_first_100`: the error it gets depends on
  whether the parser checks the count or the values first. Proposed, for the maintainer to confirm
  with open question 6: check the count first, before any value is decoded, so this test expects
  the over-cap error, and a new test with exactly 100 parameters, one of them invalid, keeps the
  `InvalidInfoHashParam` check.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Research evidence file | Commit after review of the evidence. |
| T3 | Counter name and labels (spec or ADR text only) | Commit after the maintainer agrees. |
| T4 | Behavior change or counter, with its docs | Commit after focused validation and required review. |
| T5 | Boundary tests per protocol | Commit after focused validation and the test design review. |
| T6 | ADR register and inventory update | Commit after `linter all`. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review, and sign every commit with GPG. Complete the test design review for
each test-producing increment before starting the next one. Stop for maintainer review after the
final increment, before final verification, commit, or pull request.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` (moved to `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR #3143, ACK of the maintainer and of da2ce7 on `09492a70c`)
- [x] GitHub issue created and issue number added to this spec (#3163)
- [x] Spec-only PR merged into `develop` before implementation (PR #3143, merge commit `3ba958773`)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the spec from the #2842 ADR inventory; verified the behavior against `torrust/develop` at `7db78c6a5`.
- 2026-12-03 12:25 UTC - Claude Code (Claude Opus 5.5) - Applied the findings of PR #3143 reviews 6156637540 (coderabbitai[bot]) and 6166115542 (da2ce7), checked against the tree: corrected the kernel-cut and one-byte-larger buffer statements; kept option C open with the text of tolerance ADR rule 7; linked the sibling spec PRs #3142, #3144, #3146 and #3148 (no GitHub issues yet) and the `generalize-error-events` draft; added dependencies, verification, the HTTP drop-report question, the ADR rules 4, 5 and 7, the existing boundary tests, the async I/O items and the test-loop checkpoints to the plan; aligned the checkpoints with the template; fixed the package names in the test command. The policy (A, B or C) and the GitHub issue stay with the maintainer.
- 2026-12-03 13:04 UTC - Claude Code (Claude Opus 5.5) - Applied round 2 of PR #3143 (coderabbitai[bot] review 6169874182, da2ce7 review 6170267010), checked against the tree: listed the three HTTP parser tests that send 101 parameters and tied the order of the count and value checks to open question 6 (with a proposal to confirm); T5 requires a socket-level UDP boundary test; Background states that the sibling draft paths are only on their open PR branches. The policy (A, B or C) and the GitHub issue stay with the maintainer.
- 2026-12-03 14:02 UTC - Claude Code (Claude Sonnet 5.5) - PR #3143 merged (`3ba958773`); created GitHub issue #3163 and moved the spec from `docs/issues/drafts/` to `docs/issues/open/3163-scrape-info-hash-cap-policy/`; updated `status` (planned), `github-issue`, `spec-path`, `branch` and the checkpoints. The Type field of #3163 could not be set by the bot account and is left to the maintainer. The policy (A, B or C) stays with the maintainer.
- 2026-12-09 13:48 UTC - Claude Code (Claude Opus 5.5) - From PR #3176 (issue #3175), on da2ce7 review 6247131556: the sibling table and the Background prose now state that all four sibling spec PRs are merged (#3142 on 2026-12-04, #3144 and #3146 on 2026-12-03, #3148 on 2026-12-08), that the `ip` spec is the open issue #3175 and that the other three specs are still under `docs/issues/drafts/` (checked 2026-12-09); the stale 2026-12-03 statements (open PRs, no issue, draft paths only on PR branches) are removed.

## Acceptance Criteria

- [ ] AC1: The over-cap scrape policy is decided by the maintainer and recorded with the evidence from T1.
- [ ] AC2: If kept (A): the tolerance is registered in the ADR (tolerated value, normalized-to value, evidence, metric, "reconsider when"), and a counter makes each truncated scrape observable on HTTP. The counter is emitted as an objective event (tolerance ADR rule 5), the truncating code carries a comment that links to the tolerance ADR (rule 4), and a parity test sends the same counts through both protocols (rule 7). For UDP the counter exists, or the spec and docs state why it cannot observe the wire case.
- [ ] AC3: If rejected (B or C): an over-cap scrape on the chosen protocols gets an error response and does not reach `tracker-core`; the other protocol's behavior is documented.
- [ ] AC4: Tests pin the chosen behavior at HTTP 100/101 and UDP 74/75 with literal counts. The existing truncation tests listed under "Implementation Plan" already pass on `develop`, so this criterion is met only by T5's additions: under A, a test that fails when a truncated scrape is not counted and one showing that 100 or 74 hashes are not counted; under B or C, the listed tests rewritten for rejection on the protocols that reject, including the three HTTP parser tests that send 101 parameters without saying so in their names.
- [ ] AC5: Documentation that states the scrape limit matches the final behavior.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-udp-protocol -p torrust-tracker-udp-server -p torrust-tracker-axum-http-server`
  (package names from the `packages/*/Cargo.toml` manifests). Add `-p torrust-tracker-http-core`
  or `-p torrust-tracker-udp-core` when T3 places the counter or the drop report in those
  packages.
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | HTTP scrape with 101 info hashes against a local tracker | `curl` with 101 `info_hash` parameters | A: 100 entries and the counter incremented by 1. B or C: bencoded failure reason | TODO | `manual-verification-evidence.md` section V1 |
| M2 | UDP scrape with 75 info hashes | `torrust-tracker-client` UDP scrape with 75 hashes, checking the transmitted count | A: 74 entries (counter per T3). B: error response. C: 74 entries (UDP keeps truncating) | TODO | `manual-verification-evidence.md` section V2 |

Record the toolchain or runtime for every validation command result.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |

## Risks and Trade-offs

- **Rejecting breaks unknown clients.** A client that sends more than 100 hashes over HTTP today
  works and would start failing. Mitigation: T1 evidence first, and the counter before any
  switch to rejection. Transmission is believed to batch scrapes below the cap and to shrink its
  batch when a tracker complains; that must be verified in T1, not assumed.
- **Tolerance on a valid value is a different case from the ADR's malformed values.** Registering
  it in the "tolerances" table may stretch the table's meaning; the maintainer decides whether the
  register is the right place or whether the scrape ADR's own "Consequences" is enough.
- **UDP cannot be counted or rejected cheaply.** The kernel truncation at `MAX_PACKET_SIZE` hides
  over-cap datagrams. A larger receive buffer to detect them touches the hot path; the benefit is
  one counter on a case that BEP-conforming clients never produce.
- **The two protocols may disagree** under option C. Rule 7 of the tolerance ADR names the scrape
  cap ADR as its example of a permitted wire-level difference; whether that example covers a
  different verdict, or only different cap values, is for the maintainer (open question 5).
- **Counter cardinality and ownership.** A per-protocol counter with no per-client labels is
  safe; labels must follow the cross-cutting rejection-counter spec (PR #3148) to avoid two
  conventions.
- **Not abuse protection.** Per ADR 20261005124222, a per-request cap bounds one request, not
  total load; this issue does not change that.

## Open Questions for the Maintainer

1. Is "keep, with counter" (A) acceptable as the starting position, subject to the T1 evidence?
2. Is an over-cap scrape a "malformed value" under the tolerance ADR, or a valid request outside
   a policy limit that the register does not need to cover?
3. Should the counter be this issue's own, or an instance of the cross-cutting rejection counter
   (and so wait for it)?
4. For UDP: accept the documented blind spot, or change the receive buffer to detect an
   over-cap datagram?
5. Does rule 7 of the tolerance ADR, whose example is "as in Cap scrape info hashes per
   protocol", already cover C (HTTP rejects above 100, UDP truncates above 74), or does C need an
   explicit exception?
6. Should the HTTP rule "values past the cap are not decoded or validated" stay, or should the
   parameters past the cap at least be counted? Under B or C this also fixes the order of the
   checks (count or values first) and so what
   `it_should_ignore_an_invalid_info_hash_after_the_first_100_without_validating_it` and
   `it_should_still_fail_for_an_invalid_info_hash_within_the_first_100` assert.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`; otherwise record in the progress log why none
  was needed.
- When an independent reviewer receives this folder-style specification, it writes its result as
  a JSON reply file in the `agent-replies/` folder of the specification, named
  `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`. A review made on a branch that does not have the
  reviewer agent yet is recorded in `agent-review-reports.md`, created from
  `docs/templates/AGENT-REVIEW-REPORTS.md`.

## References

- Parent record: issue #2842 (tolerance ADR) and its task T4
- Closed spec: [#2417](../../closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md)
- ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`
- BEP 15 (UDP, "up to about 74 torrents"), BEP 48 (HTTP scrape)
- EPIC #2411 (spam and abuse resistance)
