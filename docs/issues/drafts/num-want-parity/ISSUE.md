---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/num-want-parity/ISSUE.md
branch: "{issue-number}-num-want-parity-spec"
related-pr: null
last-updated-utc: "2026-12-03 16:46"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - packages/tracker-core/src/announce_handler.rs
    - packages/udp-core/src/services/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/http-protocol/src/v1/requests/announce.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Make announce `num_want` / `numwant` mean the same over UDP and HTTP

## Goal

An announce that asks for a given number of peers gets the same answer over UDP and HTTP, and a
malformed `num_want` is refused like any other malformed inbound value, as the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
requires.

## Background

The ADR of issue #2842 lists every inbound leniency it found. Its task T4 asked for one follow-up
issue per leniency; this one covers the announce peer-count field (`num_want` on UDP, `numwant` on
HTTP). Sibling inventory rows (announce `port = 0`, the HTTP `ip` parameter, the scrape info-hash
cap, the cross-cutting rejection counter) have their own issues and are out of scope here.

The finding was reported by another session and verified against `torrust/develop`
(`7db78c6a5`) on 2026-12-02. It is accurate; the code is:

| Where | Behavior |
| ----- | -------- |
| UDP wire type `NumberOfPeers(I32)` (`packages/udp-protocol/src/common.rs`) | Any `i32` parses. |
| UDP service (`packages/udp-core/src/services/announce.rs`, `PeersWanted::from_client_request(i32::from(request.peers_wanted.0))`) | Calls the domain constructor with the raw wire value. |
| Domain (`packages/tracker-core/src/announce_handler.rs`, `PeersWanted::from_client_request`) | `value <= 0` becomes `AsManyAsPossible`, so `0`, `-1`, `-2` and `i32::MIN` all mean "as many as possible". A positive value becomes `Only`, capped later at `max_peers_per_announce`. |
| HTTP parser (`packages/http-protocol/src/v1/requests/announce.rs`, `extract_numwant`) | Parses `u32` only. `-1`, `1.1` and `a` are rejected with `invalid param value`. |
| HTTP service (`packages/http-core/src/services/announce.rs`, `AnnounceService::peers_wanted`) | Absent becomes `AsManyAsPossible`; `numwant = 0` becomes `PeersWanted::only(0)`, which yields **zero peers**. |

Consequences:

1. **Zero means different things.** `numwant=0` over HTTP returns no peers; `num_want = 0` over UDP
   returns up to 74. Real clients send `0` on a `stopped` announce, because the client
   leaves the swarm and does not need a list: libtorrent, Transmission and aria2 do (source lines in
   [the evidence](evidence/client-and-tracker-behavior.md)). A UDP tracker that answers with a full peer list there does
   needless work and sends needless bytes.
2. **UDP accepts negative values that mean nothing.** BEP 15 defines `-1` as "default". `-2` and
   `i32::MIN` have no meaning in BEP 15 or BEP 3, yet are silently treated as "default". Under ADR
   rule 1 a value the specification does not allow is rejected, not normalized.
3. **The tests pin the disagreement without naming it.** `announce_handler.rs` has
   `it_should_convert_the_peers_wanted_number_from_i32_via_from_client_request`, which asserts that
   `0` and `-1` both give the maximum, and `it_should_return_zero_when_wanting_only_zero`, which
   asserts that `only(0)` gives zero. Both are right in isolation and nothing connects them. The
   HTTP integration test `should_fail_when_the_numwant_param_is_invalid` covers `-1`, `1.1` and `a`;
   no test covers `numwant=0` end to end, and no UDP test covers a value below `-1`.
4. **The domain constructor is the wrong place for the rule.** ADR rule 6 says a value the
   specification allows but the domain does not is refused at the first project-owned type, and
   the domain carries no special cases for malformed input. `from_client_request(i32)` puts wire
   knowledge (`-1` is the default) and the tolerance (`<= 0`) inside `tracker-core`.
5. **Stale documentation.** `packages/udp-server/src/lib.rs` still says `num_want` "is being
   ignored by the tracker" (issue #262), but issue #569 is closed and the value is honored.

Prior art in the repository: issue #2838 / #2850 (negative `left`) applies the same design,
refusing in a fallible conversion in `udp-core`.

## Decisions to make

The maintainer decides these. Each has a recommendation and the reason.

### D1. What does zero mean?

**Decided (maintainer, 2026-12-03 16:46 UTC): option A, zero means zero peers on both protocols.** The evidence is in
[`evidence/client-and-tracker-behavior.md`](evidence/client-and-tracker-behavior.md): libtorrent, Transmission and aria2 send
`0` on purpose to mean "no peers", and none of the sources read sends `0` to mean "default".

- **Recommended:** zero asks for zero peers on both protocols. The announce is still processed
  (the peer is registered, or removed on `stopped`) and the response carries an empty peer list
  plus the swarm counts. This is what HTTP does today, and it is the literal meaning of "the number
  of peers the client wants" in BEP 15 and BEP 3.
- **Alternative:** zero means "default" on both protocols. Rejected as the recommendation: it
  changes the working HTTP behavior and makes a `stopped` announce return a list nobody reads.

This changes UDP behavior for a value real clients send, so it is the one visible change in the
issue (see Risks).

### D2. What happens to a value below `-1` over UDP?

- **Recommended:** reject it with a BEP 15 error packet, with no source path in the text (the
  failure-reason rule of #2915). `-1` stays the BEP 15 "default" and means `AsManyAsPossible`.
  No client is known to send another negative value; a tolerance needs evidence (ADR rule 3).
- **Alternative:** keep normalizing to "default". Needs a named client and version, or rejection
  metric data, and a register row in the ADR with a comment in the code.

### D3. What does the domain look like after the change?

- **Recommended:** the wire-to-domain conversion lives in `udp-core` and is fallible. It maps
  `-1` to the default, `0..=i32::MAX` to `Only`, and anything else to an error wrapped by
  `UdpAnnounceError`. `PeersWanted::from_client_request(i32)` is removed from `tracker-core`, so
  the domain accepts only what it can represent. This follows ADR rules 6, 8 and 9.
- **Alternative:** keep `from_client_request` and add the check inside it. Smaller diff, but wire
  knowledge stays in the domain and the error type cannot name the protocol.

### D4. HTTP `numwant=-1`

BEP 15 `-1` is a sentinel for "not specified"; over HTTP the parameter is simply omitted, and BEP 3
defines `numwant` as a count. The domain value after conversion is the same for both protocols
(default, or a count), so the verdicts agree on every value except the literal HTTP `-1`.

- **Recommended:** keep rejecting it. A tolerance needs evidence (ADR rule 3), and none is known.
- **Alternative:** accept it as "default" on HTTP and record a tolerance row in the ADR. Choose this
  only if T1 finds a real client that sends it.

### D5. Where does the parity test live?

ADR rule 7 asks for a test that sends the same values through both protocols up to the point where
the request is accepted or refused, including the wire-to-domain conversion. `tracker-core` cannot
see the protocol packages, so the test sits in a crate that depends on both `udp-core` and
`http-core`, most likely the root `tests/` crate. T2 confirms the location and records why.

## Scope

### In Scope

- Make zero mean zero peers over UDP (D1) and refuse UDP values below `-1` (D2), per the
  maintainer's answers.
- Move the UDP wire-to-domain conversion to `udp-core` as a fallible conversion and drop
  `PeersWanted::from_client_request` (D3).
- Parity tests over the shared value table (D5) and an HTTP end-to-end test for `numwant=0`.
- Fix the stale `num_want` notice in `packages/udp-server/src/lib.rs` and the doc comments on
  `PeersWanted` and `AnnouncePolicy::max_peers_per_announce`.
- Update the `num_want` row of the ADR inventory (a record of the result, not a rule change), and
  add a register row only if D2 or D4 ends in a tolerance.
- Gather evidence on real clients (T1).

### Out of Scope

- Announce `port = 0`, the HTTP `ip` parameter, the scrape info-hash cap and the cross-cutting
  rejection counter: separate issues from the same inventory. If an issue number exists when this
  spec is merged, link it under References; this spec adds the `num_want` event only to the counter
  once it exists, and does not build it.
- The tracker-side cap `max_peers_per_announce` and its default of 74: a policy, not a malformed
  value. A request above the cap is still capped, never rejected.
- Any change to the byte-count fields (`left`, `downloaded`, `uploaded`): issue #2850.
- Banning clients that send a rejected value (the UDP ban service keeps its own rules).

## Architectural Decisions

- Related ADRs: [inbound tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (rules 1, 3, 6, 7, 8, 9),
  [keep protocol and domain types decoupled](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md).
- ADRs to create: None known. A tolerance row, if D2 or D4 ends in one, is an amendment to the
  inbound tolerance ADR.

## Design and Ownership Review

Not applicable. The work involves no child processes, asynchronous readiness or reusable test
fixtures; it moves one pure conversion and adds tests.

## Bug-Fix Process

Classification: **bug**. The two protocols give different answers to the same announce (zero
peers versus up to 74), and UDP treats a meaningless value as valid. Follow
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. Analysis: the table in Background.
2. Reproduce on a real tracker: a UDP announce with `num_want = 0` against a swarm that holds
   several peers returns peers; the same announce over HTTP with `numwant=0` returns none. Record
   the commands and output in `manual-verification-evidence.md`.
3. Regression-test boundary: see the next section.
4. Red tests before the fix (T2), then the fix (T3), then green tests and the like-for-like recheck (T6).

## Regression Test Strategy

- **Unit, `udp-core`:** the fallible conversion over `i32::MIN`, `-2`, `-1`, `0`, `1`, `74`,
  `i32::MAX`. The expected result of each value is what D1 to D3 decide; the table is the
  specification of the expected result.
- **Parity, shared test crate (D5):** the same table through the UDP path and the HTTP path to the
  accept-or-refuse point, with the resulting `PeersWanted` compared. The rows the protocols cannot
  both express (UDP `-1` and HTTP `-1`) are listed with their intended verdict and the reason.
- **Integration, HTTP:** `numwant=0` returns an empty peer list with correct `complete` and
  `incomplete`.
- **Integration, UDP:** `num_want = 0` returns an empty peer list; `-2` returns an error packet.

The unit table is the smallest boundary that can fail for the defect. The integration tests exist
because the symptom is visible on the wire.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | IN_PROGRESS | Gather client evidence and confirm D1 to D5 | First pass done in `evidence/client-and-tracker-behavior.md` (clients and trackers, with file and line). Remaining: rtorrent's HTTP wire value (needs `rakshasa/libtorrent`) and any packet capture the maintainer wants. Done when the maintainer has approved each decision. |
| T2 | TODO | Add the red tests | The unit table, the parity test and the HTTP and UDP integration tests, failing for the right reason on today's code. Record the failing output. |
| T3 | TODO | UDP fallible conversion | Implement D1 to D3 in `udp-core`; remove `PeersWanted::from_client_request`; add the `UdpAnnounceError` variant; keep the error text free of source paths. |
| T4 | TODO | HTTP verification | No production change expected (D4 recommended). Confirm `numwant=0` behavior with the new test; adjust only if D4 chose a tolerance. |
| T5 | TODO | Documentation | Fix the `udp-server` notice and the `PeersWanted` and `AnnouncePolicy` doc comments; update the ADR inventory row; add a register row only if a tolerance was chosen. |
| T6 | TODO | Verification and close-out | Green tests, like-for-like recheck of the reproduction, `linter all`, acceptance review, completion review. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The client evidence document and the recorded decisions | Commit after the maintainer approves the decisions. |
| T2 | The red tests | Commit after the failing run is recorded. |
| T3 | The fallible conversion, the removed constructor and the error variant | Commit after the focused tests pass. |
| T4 | HTTP test changes, if any | Commit after the focused tests pass. |
| T5 | Documentation and ADR inventory row | Commit after `linter markdown` and `linter cspell`. |
| T6 | Verification evidence and completion records | Keep separate when it helps review. |

Use the `write-unit-test` skill for T2 and record the design review it requires. Sign every
commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/num-want-parity/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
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

- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5) - Verified the reported finding against `torrust/develop` at `7db78c6a5`; drafted this spec - `packages/tracker-core/src/announce_handler.rs`, `packages/http-core/src/services/announce.rs`
- 2026-12-03 16:46 UTC - Claude Code (Sonnet 5.5) - Read other clients and trackers at pinned commits and recorded the result with file and line; maintainer decided D1 (option A) - `evidence/client-and-tracker-behavior.md`

## Acceptance Criteria

Written for the recommended decisions; update them if the maintainer chooses otherwise.

- [ ] AC1: A UDP announce with `num_want = 0` returns an empty peer list and the correct swarm counts; an HTTP announce with `numwant=0` does the same.
- [ ] AC2: A UDP announce with `num_want = -1` returns the default number of peers, equal to an HTTP announce without `numwant`.
- [ ] AC3: A UDP announce with `num_want` below `-1` (including `i32::MIN`) gets a BEP 15 error packet, whose text holds no source path, and does not register the peer.
- [ ] AC4: A positive `num_want` or `numwant` above `max_peers_per_announce` is capped, never rejected, on both protocols.
- [ ] AC5: `PeersWanted::from_client_request` no longer exists; the UDP conversion is fallible and lives in `udp-core`.
- [ ] AC6: A parity test sends one value table through both protocols up to the accept-or-refuse point and compares the resulting `PeersWanted`; the cases only one protocol can express are listed with the reason.
- [ ] AC7: The `udp-server` notice about `num_want` being ignored is gone, and the `PeersWanted` doc comments match the behavior.
- [ ] AC8: The ADR inventory row for `num_want` records the result; a register row exists if and only if a tolerance was chosen.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-core`, `-p torrust-tracker-http-core`, `-p torrust-tracker-core`
  and the integration tests of `torrust-udp-tracker-server` and `torrust-axum-http-tracker-server`
  (confirm the package names with `cargo metadata --no-deps` when implementing)
- The parity test, wherever D5 puts it
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce the zero disagreement before the fix | Run the tracker (`run-tracker-locally`); announce three peers to one torrent; then announce a fourth with `num_want = 0` over UDP and `numwant=0` over HTTP | Before: UDP lists peers, HTTP lists none. After: both list none | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Default and negative values over UDP | Same swarm; UDP announces with `num_want` of `-1`, `-2` and `i32::MIN` | `-1` lists peers; `-2` and `i32::MIN` get an error packet | TODO | `manual-verification-evidence.md` section V2 |
| M3 | A real client on `stopped` | Start and stop a real client (for example Transmission or qBittorrent) against the local tracker over UDP | The `stopped` announce succeeds, the peer is removed, the response holds no peers | TODO | `manual-verification-evidence.md` section V3 |

Notes: manual verification is mandatory and is a real use of the tracker, not a rerun of the
automated tests. Record the toolchain or runtime for every command result. Create
`manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`. Run the
final recheck after the last production change, including changes made to answer review findings.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | {test/log/PR link} |
| AC2 | TODO | {test/log/PR link} |
| AC3 | TODO | {test/log/PR link} |
| AC4 | TODO | {test/log/PR link} |
| AC5 | TODO | {test/log/PR link} |
| AC6 | TODO | {test/log/PR link} |
| AC7 | TODO | {test/log/PR link} |
| AC8 | TODO | {test/log/PR link} |

## Risks and Trade-offs

- **UDP zero becomes visible behavior change.** A client that sends `0` and relies on getting a
  list gets none. Mitigation: T1 looks for such a client; BEP 15 and BEP 3 read `0` as zero peers;
  HTTP already behaves this way. If T1 finds one, D1 flips to the alternative or a tolerance is
  registered with its evidence.
- **Rejecting `< -1` could lock out a client we do not know.** Mitigation: the rejection is a
  normal error packet naming the field; the cross-cutting rejection counter (sibling issue) will
  measure it; a tolerance row can be added later with evidence.
- **Source reading, not captures.** The client evidence comes from reading source at pinned commits, not from packet
  captures; a client's behavior can depend on its configuration. rtorrent's wire value over HTTP and the
  qBittorrent and Deluge repositories were not read.
- **Test placement.** The parity test needs a crate that sees both protocol cores; a wrong choice
  adds a dependency edge. Mitigation: D5 and T2 decide it explicitly.
- **The cap is not malformed input.** Treating "above the cap" as an error would break every
  client that asks for 200. The spec keeps capping.

## Open Questions for the Maintainer

1. D1: decided, zero peers on both protocols.
2. D2: reject below `-1` on UDP (recommended) or tolerate, and if tolerate, on what evidence?
3. D3: move the conversion to `udp-core` and remove the domain constructor (recommended)?
4. D4: keep rejecting HTTP `numwant=-1` (recommended)?
5. D5: root `tests/` crate for the parity test?
6. Is this a standalone issue, or should it be linked to a parent EPIC? None is established in
   this spec; the maintainer links sub-issues.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`
  in this directory; otherwise record in the progress log why none was needed.

## References

- Related issues: #2842 (the ADR and its task T4), #2838 and #2850 (negative byte counts, same
  design), #569 (closed: `num_want` was ignored), #2915 (failure reasons hold no source path)
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- Evidence: [`evidence/client-and-tracker-behavior.md`](evidence/client-and-tracker-behavior.md)
- Specifications: [BEP 15](https://www.bittorrent.org/beps/bep_0015.html) (`num_want`, `-1` is
  default), [BEP 3](https://www.bittorrent.org/beps/bep_0003.html) (`numwant`)
