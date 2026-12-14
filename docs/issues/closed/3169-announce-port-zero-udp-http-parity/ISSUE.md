---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3169
spec-path: docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md
branch: "3169-announce-port-zero-udp-http-parity"
related-pr: 3236
last-updated-utc: "2026-12-11 22:22"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - "issue #2842"
    - docs/issues/closed/3169-announce-port-zero-udp-http-parity/manual-verification-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3169 - Announce `port = 0`: UDP rejects it and HTTP accepts it

## Goal

The UDP and HTTP trackers both refuse an announce with `port = 0`, at the first conversion into a
project-owned type, as the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
requires: no client is known to need the tolerance, so the value is rejected.

## Background

This is one of the leniencies in the ADR's inventory ("Announce `port` = 0", marked "possible
disagreement", "to verify"). The archived
[#2842 specification](../../closed/2842-inbound-tolerance-adr/ISSUE.md) lists task T4, one follow-up
issue per leniency, as not part of the delivered ADR, with the follow-ups filed separately. This is
the follow-up for `port = 0`.

### The bug in plain terms

1. A client sends an HTTP announce with `port=0`.
2. The HTTP parser reads `port` as any `u16`, so `0` passes.
3. The HTTP announce service builds the peer address `ip:0` and stores the peer.
4. Every other peer of that torrent receives `ip:0` in its announce responses: an address that no
   one can connect to.

The same announce over UDP is refused with an error packet. The two protocols therefore disagree on
a value both wire formats can express, which ADR rule 7 forbids. The impact today: HTTP swarms can
contain unreachable peers, and a client gets a different answer depending on the protocol it uses.

### Verified on `develop`

Reproduced on a real tracker built from `develop` at `939c3dd79`; see
[manual-verification-evidence.md](manual-verification-evidence.md) (outcome: Reproduced).

| Protocol | Behavior with `port = 0` | Code |
| -------- | ------------------------ | ---- |
| UDP | Refused with a BEP 15 error packet, `Invalid request: Port can't be 0` (the `Invalid request:` prefix comes from `client_message` in `packages/udp-server/src/error.rs`). The refusal happens in the wire parser, before the connection id is checked. | `packages/udp-protocol/src/request.rs` (`Request::parse_bytes`, `1 =>` branch, `request.port.0.get() == 0`). The check has been there since the aquatic sources were absorbed (`978327c5e`). |
| HTTP | Accepted. `port` is a plain `u16` parse, so `0` is a valid value; the peer is then returned to others as `ip:0` | `packages/http-protocol/src/v1/requests/announce.rs`, `extract_port` (`u16::from_str`, no zero check) |

The first project-owned conversions are:

- UDP: `peer_builder::from_request` in `packages/udp-core/src/peer_builder.rs`. It is already
  fallible (`FromRequestError::NegativeNumberOfBytes`, added for #2850) and runs in
  `handle_announce` after `authenticate`.
- HTTP: `peer_from_request` in `packages/http-core/src/services/announce.rs`. It is infallible
  today and runs in `handle_announce` after `authenticate`.

Both build the peer address with `SocketAddr::new(ip, port)`. On UDP the wire type `Port(U16)` holds
any 16-bit value, including 0.

Not to be confused with
[#1450](../../closed/1450-discard-udp-requests-from-clients-with-port-0/ISSUE.md), which discards UDP
datagrams whose **source** socket port is 0 (no reply is possible). This issue is about the
announced `port` field, which describes where the peer listens.

### What the standards say

- BEP 15 (UDP) carries `port` as an unsigned 16-bit field and does not say that zero is invalid.
- BEP 3 (HTTP) says the `port` parameter is the port number the peer is listening on, in base ten
  ASCII, and does not forbid zero.
- ADR rule 6: a type that mirrors a BEP keeps the BEP's shape, and a value the specification allows
  but the domain does not is refused at the first project-owned type. A peer address with port 0 is
  not connectable, so refusing it is a domain decision. The UDP parser check departs from this rule.
- ADR rule 7: both protocols must agree on a value both wire formats can express, and each field has
  a parity test that goes up to the point where the request is accepted or refused, including the
  wire-to-domain conversion.

### Evidence on real clients

No client is known to need `port = 0`; one report of a client sending it was found (below). Under ADR rule 3, "might break some client" is not evidence,
so the default (reject) applies. What was found:

- A [libtorrent bug report](https://bugs.launchpad.net/bugs/1801164) (Deluge 1.3.15) says libtorrent
  sent the right port on an IPv4 announce and `port=0` on an IPv6 announce. That is a client bug,
  not a client that legitimately has no port. It is not verified against the client source.
- The I2P documentation says clients generally send a fake `port=6881`. This points away from 0.

If real clients turn out to send `port = 0`, the rejection counter planned in the rejection-counter
specification (PR #3148) shows it, and a tolerance can be added through the ADR register. That
detection depends on the counter: if it is not implemented when this fix ships, the only signals are
the tracker's error logs and client bug reports, and no metric counts the refused announces until
the counter lands.

## Decisions

The maintainer (`josecelano`) gave these four decisions in the session chat of the agent session
that owns PR #3144, on 2026-12-03 between 13:27 and 13:30 UTC, in answer to the open questions of
the first draft. They were not given in a PR review, and no GitHub comment holds them. This section
is their record; the repository is the source of truth.

### Decision log

| Date and time (UTC) | Decision | Given by |
| ------------------- | -------- | -------- |
| 2026-12-03 13:27 | 1. Verdict: **reject** `port = 0` on both protocols. | Maintainer, session chat |
| 2026-12-03 13:28 | 2. Place: **the first project-owned conversion** on both protocols, per ADR rule 6. The UDP parser check is removed, so the wire parser accepts what BEP 15 allows. | Maintainer, session chat |
| 2026-12-03 13:29 | 3. Type: **bug**. | Maintainer, session chat |
| 2026-12-03 13:30 | 4. Parent: **none** (`epic: null`), like the sibling follow-ups. | Maintainer, session chat |

The times are those of the maintainer's answers in the session transcript.

Consequences of decision 2 on UDP, accepted with it:

- A request with both a bad connection id and `port = 0` is refused for the connection id, because
  `authenticate` runs before `from_request`. Today it is refused for the port.
- The error text changes from `Invalid request: Port can't be 0` to an `Invalid announce request:`
  message (the prefix of `UdpAnnounceError::InvalidAnnounceRequest` in
  `packages/udp-server/src/error.rs`).

## Scope

### In Scope

- Refuse `port = 0` in `peer_builder::from_request` (UDP) and in the HTTP announce conversion,
  which becomes fallible.
- Remove the `port == 0` check from the UDP wire parser.
- Return the protocol's normal error (BEP 15 error packet on UDP, bencoded `failure reason` on HTTP),
  with a message that names the `port` field.
- Add a parity test that fails today and passes after the change.
- Update the ADR inventory row for `port`.

### Out of Scope

- The sibling inventory findings, each in its own specification: the HTTP `ip` ADR alignment
  (PR #3142), the over-cap scrape info-hash policy (PR #3143, merged), `num_want` parity
  (PR #3146) and the rejection counter (PR #3148). None of them has a GitHub issue number yet.
- `left`, `downloaded`, `uploaded` (#2838, #2850).
- Building the rejection counter. If it exists when this is implemented, the new refusal uses it.
- UDP source port 0 (#1450).
- Ports above 65535 or non-numeric ports on HTTP: already refused by the `u16` parse.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- ADRs to create: None. The work applies the ADR's rules 6 and 7; the outcome is recorded in its
  inventory row.

## Design and Ownership Review

Not applicable. The change is a validation in two existing conversions plus the removal of a parser
check, with no child processes, asynchronous readiness or reusable fixtures.

Design notes for the implementer:

- UDP: add a `FromRequestError` variant for the zero port next to `NegativeNumberOfBytes`; it reaches
  the client through the existing `InvalidAnnounceRequest` mapping.
- HTTP: `peer_from_request` becomes fallible, and its error maps to a bencoded `failure reason`. The
  exact error type is the implementer's choice; it must name `port`.
- Domain types stay free of special cases (ADR rule 6): the refusal happens in the conversion, not in
  `primitives` or `tracker-core`.

## Bug-Fix Process

Follow [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- analysis: the background above;
- reproduction: done while drafting, outcome Reproduced
  ([manual-verification-evidence.md](manual-verification-evidence.md), V1 and V2);
- regression boundary: the parity test plus unit tests at the two conversions (see below);
- red test before the fix, production fix, green test, final like-for-like recheck.

## Regression Test Strategy

- Parity test in the root crate's `tests/` (the main-application integration tests, which run HTTP
  and UDP trackers together; see `tests/AGENTS.md`). `deny.toml` allows
  `torrust-tracker-http-protocol` and `torrust-tracker-udp-protocol` together only under the root
  crate and the client library; `udp-core` and `http-core` each reach one of them. The root crate
  already has both as dev-dependencies, and the client library is not a place for tracker tests. The
  test starts a tracker, sends an
  announce with port `0`, `1` and `65535` over each protocol, and asserts the same verdict: refused
  for `0`, accepted for the others. Going through a running tracker covers the parser and the
  wire-to-domain conversion, as ADR rule 7 asks. The exact file is chosen in T1.
- Unit test in `udp-core`: `peer_builder::from_request` with port 0 returns the new error.
- Unit test in `http-core`: the announce conversion with port 0 returns an error.
- Unit test in `udp-protocol`: `Request::parse_bytes` accepts an announce with port 0 (the parser
  follows BEP 15).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | DONE   | Failing parity test | The root `tests/` parity test exists; on `develop` it fails for HTTP (port 0 accepted). The red run is recorded in the evidence file. Depends on nothing. |
| T2  | DONE   | Refuse at the UDP conversion | New `FromRequestError` variant with a unit test; the parser check is removed and a `udp-protocol` unit test shows the parser accepts port 0. UDP still refuses port 0, now with an `Invalid announce request:` message. Depends on T1. |
| T3  | DONE   | Refuse at the HTTP conversion | `peer_from_request` is fallible and refuses port 0 with a `failure reason` that names `port`; unit test in `http-core`. The parity test passes. Depends on T1. |
| T4  | DONE   | Update the ADR inventory row | The `port` row of the inventory states that both protocols refuse at the first project-owned conversion and links this issue. Depends on T2 and T3. |
| T5  | DONE   | Recheck on a real tracker | V1 and V2 of the evidence file repeated after the fix (see the manual scenarios). Depends on T4. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | Failing parity test (red) and its evidence | Commit after focused validation and required review. |
| T2   | UDP conversion refusal, parser check removed, tests | Commit after focused validation and required review. |
| T3   | HTTP conversion refusal and tests | Commit after focused validation and required review. |
| T4   | ADR inventory row | Commit after `linter all`. |
| T5   | Recheck evidence | Commit after `linter all`. |

T1, T2 and T3 produce tests. For each of them, use the `write-unit-test` skill, make the smallest
behavior-focused increment, and after it passes focused validation record an explicit design review
before committing and before starting the next task: the prose-first Arrange-Act-Assert comparison
(write temporary prose for each section, refactor until the code expresses it, remove the redundant
prose), confirming that the test exposes the one causal difference (the port value), its fixture
owns only incidental mechanics, and the production Act and the independently specified expected
verdict stay visible. The review judges helper boundaries by meaningful named actions and
abstraction-level alignment, not by how many callers a helper has, and test authors use the test
refactoring-pattern catalog (`docs/testing/refactoring-patterns/`) when a pattern applies. Record the review in the task
evidence. The independent Task Reviewer does the final pre-PR review of the completed issue. After
T3, stop for maintainer review
before T4, final verification and the pull request.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/announce-port-zero-udp-http-parity/ISSUE.md` (moved to `docs/issues/open/3169-announce-port-zero-udp-http-parity/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR #3144, ACK of the maintainer and of da2ce7 on `cb2ec03c0`)
- [x] GitHub issue created, issue number added to this spec, and the folder moved to `docs/issues/open/3169-announce-port-zero-udp-http-parity/` with `spec-path`, `related-artifacts` and the evidence file's `issue-spec` updated (#3169)
- [x] Spec-only PR merged into `develop` before implementation (PR #3144, merge commit `a7fdeb6db`)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:55 UTC - Claude Code (Claude Sonnet 5.5) - Verified the finding on `develop` and drafted this specification - `packages/udp-protocol/src/request.rs`, `packages/http-protocol/src/v1/requests/announce.rs`
- 2026-12-03 13:45 UTC - Claude Code (Claude Opus 5.5) - Reproduced on a real tracker (outcome Reproduced); recorded the maintainer's decisions (reject on both, at the first project-owned conversion, bug, no parent); addressed the first review of PR #3144 - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-03 16:36 UTC - Claude Code (Claude Opus 5.5) - Addressed the second `da2ce7` review of PR #3144: the Decisions section now says where the decisions were given and what confirms them; the test-development paragraph adds the pattern catalog, the helper-boundary rule and the Task Reviewer
- 2026-12-03 16:38 UTC - Claude Code (Claude Opus 5.5) - On the maintainer's instruction (relayed by the EPIC #1347 coordinator session), rewrote the Decisions section: the decisions were given in the session chat between 13:27 and 13:30 UTC, not in a PR review, and are now a dated decision log; this replaces the sentence of the previous entry about the `ACK` confirming them
- 2026-12-03 17:18 UTC - Claude Code (Claude Opus 5.5) - Addressed the third `da2ce7` review of PR #3144: named the `num_want` parity specification (PR #3146) among the siblings, in Out of Scope and References
- 2026-12-03 18:02 UTC - Claude Code (Claude Opus 5.5) - PR #3144 merged (`a7fdeb6db`); created GitHub issue #3169 and moved the spec from `docs/issues/drafts/` to `docs/issues/open/3169-announce-port-zero-udp-http-parity/`; updated `status` (planned), `github-issue`, `spec-path`, `branch`, `related-artifacts`, the evidence file's `issue-spec` and the checkpoints. The Type field of #3169 could not be set by the bot account and is left to the maintainer.
- 2026-12-11 13:05 UTC - Claude Code (Claude Opus 5.5) - Started the implementation on branch `3169-announce-port-zero-udp-http-parity`. T1: added the root parity test `tests/protocol/announce_port_parity.rs` (target `protocol-announce-port-parity`, with `serde_bencode` as a root dev-dependency to read the HTTP `failure reason`); it is red on `develop` for HTTP port 0. Red run and design review in [manual-verification-evidence.md](manual-verification-evidence.md).
- 2026-12-11 13:06 UTC - Claude Code (Claude Opus 5.5) - T2: `peer_builder::from_request` refuses port 0 with the new `FromRequestError::ZeroPort`, and the `port == 0` check is removed from the UDP wire parser; unit tests in `udp-core` and `udp-protocol`, red runs and design review in the evidence file.
- 2026-12-11 13:13 UTC - Claude Code (Claude Opus 5.5) - T3: `peer_from_request` in `http-core` is fallible and refuses port 0 with `HttpAnnounceError::PortZero` (`failure reason` `The announce port must not be 0`); unit tests in `http-core`; the T1 parity test passes. Stopping for the maintainer's review before T4, as the plan says.
- 2026-12-11 17:21 UTC - Claude Code (Claude Fable 5.2) - The maintainer reviewed T1 to T3 in the session chat and said to continue with T4. He also agreed that the wire port and the domain port should be two types (a domain port that cannot be 0, and a plain 16-bit `Port::new` on the wire type); that goes in its own specification, not in this issue.
- 2026-12-11 17:21 UTC - Claude Code (Claude Fable 5.2) - T4: the ADR inventory row for `port` states the outcome and links this issue; an amendment entry records it.
- 2026-12-11 17:26 UTC - Claude Code (Claude Fable 5.2) - T5: V1 and V2 repeated on a tracker built from this branch. HTTP refuses `port=0` with `The announce port must not be 0` and no longer returns the peer; UDP refuses it with ``Invalid announce request: `port` must not be 0`` after a valid connect. Evidence in the "Recheck After the Fix" section.
- 2026-12-11 17:29 UTC - Claude Code (Claude Fable 5.2) - Correction: the T4 and T5 commits ticked AC1 to AC5 and the manual-verification box. The `implement-task` skill says the implementer does not tick acceptance criteria; the task reviewer does. They are unticked again here and left for the task review.
- 2026-12-11 17:29 UTC - Claude Code (Claude Fable 5.2) - Implementation completion review: no retrospective is needed. The work followed the plan (T1 to T5) with no design change and no deviation; the one design point raised in review, a domain port type that cannot be 0, was moved to its own specification by the maintainer.
- 2026-12-11 17:39 UTC - Task Reviewer (claude-fable-5-2) - Pre-PR task review of T1 to T5, round 1: REVIEW PASSED. AC1 to AC5 and the generic criteria verified and ticked; `linter all` exits 0 and the focused tests pass. The "Automatic verification completed" checkpoint stays open because the pre-push checks were not run in the review. Findings in `agent-replies/task-reviewer-t5-r1.json`.
- 2026-12-11 17:44 UTC - Claude Code (Claude Fable 5.2) - Task review findings addressed. Finding 1 (minor): a `udp-server` test, `it_should_name_the_port_when_an_announce_has_port_zero`, pins the text a UDP client receives; it passes at once because it describes the behavior T2 already added. Finding 3 (nit): the `# Errors` doc of `handle_announce` names the port-zero refusal. Finding 2 (nit, optional) is not applied: the parity helper keeps the two announces and their two assertions (HTTP and UDP) together for each of the three ports, as the T1 design review records. Finding 4 (nit): the branch is rebased onto the current `develop` before the pull request. Finding 5 (nit): the pre-push checks passed on this branch before the task review, and the pre-push hook runs them again on the rebased branch when it is pushed.
- 2026-12-11 18:39 UTC - Claude Code (Claude Fable 5.2) - PR #3236, review round 1 (`da2ce7`, four findings, all applied): the ADR row, its amendment and the Risks line now name the libtorrent report instead of saying no client is known to send port 0; the UDP `handle_announce` doc names the port-zero refusal; the review-findings entry above now counts two assertions per port; the parity test reuses the shared UDP handshake of `tests/common/udp_requests.rs`. Audit in `docs/pr-reviews/pr-3236-review/PR-REVIEW.md`.
- 2026-12-11 19:31 UTC - Claude Code (Claude Fable 5.2) - PR #3236, review round 2 (`da2ce7`, approved, two non-blocking findings, both applied): the three dated banners under the ADR's title become the one-line banner that the ADR maintenance rule (merged on `develop` after this branch's base) asks for, since the `Amendments` section already holds the three notes; the PR description says why the decision still stands; and the reply to the hardening observation no longer calls it an audit finding.
- 2026-12-11 21:17 UTC - Claude Code (Claude Fable 5.2) - Rebased the branch on `develop` after the `num_want` fix (issue #3173) merged and conflicted with it in `udp-core`, `http-core` and the inbound tolerance ADR. Every conflict was resolved by keeping both sides; the focused tests, the parity test and the pre-commit gate pass on the rebased branch.
- 2026-12-11 22:22 UTC - Claude Code (Claude Sonnet 5.5) - PR #3236 merged on 2026-12-11 at 22:20 UTC (merge commit `6d001485d`), which closed issue #3169; archived this spec to `docs/issues/closed/` with `status: done` and `related-pr: 3236`, and repointed the live links of the other specs that cite it.

## Acceptance Criteria

- [x] AC1: An HTTP announce with `port=0` is refused with a bencoded `failure reason` that names the `port` parameter, and the peer is not stored.
- [x] AC2: A UDP announce with `port = 0` is refused with a BEP 15 error packet whose message names the port, raised by `peer_builder::from_request`, not by the wire parser.
- [x] AC3: The UDP wire parser accepts an announce with port 0 (BEP 15 shape), shown by a `udp-protocol` unit test.
- [x] AC4: A parity test in the root `tests/` sends announces with port `0`, `1` and `65535` over both protocols to a running tracker, so it covers the wire-to-domain conversion, and asserts the same verdict on both: refused for `0`, accepted for the others.
- [x] AC5: The ADR inventory row for `port` states the outcome and links this issue.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-protocol -p torrust-tracker-udp-core -p torrust-tracker-http-core`
  and the root crate's test that holds the parity test (record the toolchain)
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | HTTP refuses `port=0` | Start the tracker. `curl` an HTTP announce with `port=0`, then a second announce for the same info hash with another peer id, `port=6881` and `compact=0` (the exact requests are in V1 of the evidence file) | Before the fix (recorded): the first is accepted and the second response lists the first peer with `port 0`. After: the first gets a `failure reason` naming `port`, and the second response does not list it | Before: DONE; after: DONE | `manual-verification-evidence.md` sections V1 and "Recheck After the Fix" |
| M2  | UDP refuses `port = 0` | A raw BEP 15 announce packet with `port = 0` (V2 of the evidence file). `torrust-tracker-client` cannot send it: it refuses `--port 0` itself. Before the fix no connect request is needed; after it, send a connect request first and use the returned connection id, because the refusal moves after `authenticate` | Before the fix (recorded): error packet `Invalid request: Port can't be 0`. After: an error packet whose `Invalid announce request:` message names the port | Before: DONE; after: DONE | `manual-verification-evidence.md` sections V2 and "Recheck After the Fix" |

Manual verification is mandatory even when automated tests pass. Record the toolchain for each
validation command (for example `cargo +nightly fmt --all -- --check` as `nightly Rust toolchain`).

### Disposable Verification Scripts

None. The UDP packet is a one-line Python command recorded verbatim in the evidence file, not a
script file.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | PASS   | `http-core` unit test, parity test, M1 |
| AC2   | PASS   | `udp-core` unit test, parity test, M2 |
| AC3   | PASS   | `udp-protocol` unit test |
| AC4   | PASS   | Parity test |
| AC5   | PASS   | ADR diff |

## Risks and Trade-offs

- **Breaking change for a real client.** An HTTP client that sends `port=0` today gets a normal
  response. After the change it gets a failure. One report of such a client was found: libtorrent
  through Deluge 1.3.15 sent `port=0` on IPv6 announces, a client bug in an old version (see the
  evidence above). Those announces now get a failure reason on HTTP; UDP already refused them. No
  client is known to need port 0;
  if one appears, the rejection counter shows it and a tolerance can be registered in the ADR.
- **UDP behavior changes too**, as recorded under the decisions: the error text changes, and a bad
  connection id is reported before the port. No client is expected to depend on the text.
- **HTTP conversion becomes fallible.** `peer_from_request` gains an error path; the announce
  handler must map it to a `failure reason` without changing the other errors.
- **Assumption:** the UDP parser check was inherited from the aquatic sources, not a documented
  decision; no record of the reason was found.

## Implementation Completion Review

- Retrospective: `Not needed` (see the progress log entry of 2026-12-11)
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry explaining why the work had no material discovery.

## References

- Related issues: #2842 (ADR and inventory), #1450 (UDP source port 0, closed), #2838 and #2850
  (the first application of the ADR rule)
- Related PRs: #3142, #3143, #3146, #3148 (sibling specifications from the same inventory)
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [libtorrent port=0 on IPv6 announce (Launchpad 1801164)](https://bugs.launchpad.net/bugs/1801164)
