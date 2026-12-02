---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/announce-port-zero-udp-http-parity/ISSUE.md
branch: "port-zero-parity-spec"
related-pr: null
last-updated-utc: "2026-12-02 17:55"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/issues/open/2842-inbound-tolerance-adr/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Announce `port = 0`: UDP rejects it and HTTP accepts it

## Goal

The UDP and HTTP trackers give the same verdict for an announce with `port = 0`, and that verdict
is the one the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
requires: reject, unless there is recorded evidence that real clients need the tolerance.

## Background

This is one of the leniencies in the ADR's inventory ("Announce `port` = 0", marked "possible
disagreement", "to verify"). Task T4 of the
[#2842 specification](../../open/2842-inbound-tolerance-adr/ISSUE.md) asked for one follow-up issue per
leniency; none was filed for this one. The sibling findings (`num_want`, the HTTP `ip` parameter,
the scrape info-hash cap, the rejection counter) have their own issues.

### Verified on `develop` (`7db78c6a5`, 2026-12-02)

| Protocol | Behavior with `port = 0` | Code |
| -------- | ------------------------ | ---- |
| UDP | Rejected with a BEP 15 error packet, `"Port can't be 0"` | `packages/udp-protocol/src/request.rs` (`Request::parse_bytes`, `1 =>` branch, `request.port.0.get() == 0`). The check has been there since the aquatic sources were absorbed (`978327c5e`). |
| HTTP | Accepted. `port` is a plain `u16` parse, so `0` is a valid value | `packages/http-protocol/src/v1/requests/announce.rs`, `extract_port` (`u16::from_str`, no zero check) |

After the parse, both protocols build the peer address from the announced port
(`packages/udp-core/src/peer_builder.rs` and `packages/http-core/src/services/announce.rs`,
`SocketAddr::new(ip, port)`). On HTTP a peer announced with port 0 is therefore stored and returned
to other peers in announce responses as `ip:0`, an address no one can connect to.

On UDP the wire type `Port(U16)` holds any 16-bit value, including 0, so the rule is enforced by an
explicit check in the parser, not by the type.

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
  not connectable, so refusing it is a domain decision. The ADR already notes that the UDP check
  "deserves a review".
- ADR rule 7: both protocols must agree on a value both wire formats can express. Both can express 0.

### Evidence on real clients (to complete in T1)

Preliminary, to be verified from the sources, not yet evidence for a tolerance:

- A [libtorrent bug report](https://bugs.launchpad.net/bugs/1801164) (Deluge 1.3.15) says libtorrent
  sent the right port on an IPv4 announce and `port=0` on an IPv6 announce. That would be a client
  bug, not a case of a client that legitimately has no port.
- The I2P documentation says clients generally send a fake `port=6881` and that trackers should not
  rely on the value. This points away from 0.

The ADR requires a named client and version, an issue report, a packet capture or client source.
T1 collects it, or records that none was found.

## Scope

### In Scope

- Decide the verdict for `port = 0` per the ADR rule, and record it.
- Make UDP and HTTP agree on that verdict.
- Where the verdict is "reject", return the protocol's normal error (BEP 15 error packet on UDP,
  bencoded `failure reason` on HTTP), with a message that names the field.
- Add a parity test that fails today and passes after the change.
- Update the ADR inventory row for `port`.

### Out of Scope

- `num_want`, the HTTP `ip` parameter, the scrape info-hash cap, `left`/`downloaded`/`uploaded`
  (#2838, #2850): they have their own issues.
- The cross-cutting rejection counter. If it exists when this is implemented, the new rejection
  uses it; this issue does not build it.
- UDP source port 0 (#1450).
- Ports above 65535 or non-numeric ports on HTTP: already rejected by the `u16` parse.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- ADRs to create: None known. A decision to tolerate `port = 0` is an amendment to the ADR's
  register of tolerances (ADR rule 4), not a new ADR.

## Design and Ownership Review

Not applicable. The change is a parser-level validation on two existing paths, with no child
processes, asynchronous readiness or reusable fixtures.

Open design point (see the open questions): where the HTTP check lives. The ADR says the wire
parser accepts what the BEP type allows and the first project-owned type refuses what the domain
does not. For `port`, the UDP parser already refuses at the wire level. The simplest option that
keeps the protocols equal is to check in `extract_port` on HTTP, matching UDP. The alternative is to
move both checks to the first project-owned conversion (for example a non-zero port in the domain).

## Bug-Fix Process

Follow [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- analysis: the two parsers disagree, shown above;
- reproduction: announce with `port=0` to a running tracker over HTTP (accepted, peer listed as
  `ip:0`) and over UDP (error packet);
- regression boundary: unit tests at the two parsers plus one parity test (see below);
- red test before the fix, production fix, green test, final like-for-like recheck.

## Regression Test Strategy

- Unit test in `http-protocol`: `Announce::try_from` with `port=0` returns an error (red today).
- Existing UDP behavior stays covered; add a unit test in `udp-protocol` if none asserts the
  `"Port can't be 0"` rejection (the `grep` in the analysis found none).
- Parity test: one table of announce port values (`0`, `1`, `65535`) run through both parsers,
  asserting the same accept/reject verdict. It lives where both parsers are reachable (to be chosen
  in T2, for example the `udp-core`/`http-core` test layer or an existing cross-protocol test crate).
- If the maintainer decides to tolerate: the parity test asserts "accept" on both, and the
  normalization (see open questions) is tested instead.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                   | Notes / Expected Output |
| --- | ------ | -------------------------------------- | ----------------------- |
| T1  | TODO   | Collect evidence on clients sending `port = 0` | Short evidence note in the issue folder: named clients and versions, with sources, or "none found". Depends on nothing. |
| T2  | TODO   | Maintainer decision                    | Reject on both (recommended) or tolerate on both, recorded in the progress log. Depends on T1. |
| T3  | TODO   | Failing parity and HTTP regression tests | Tests exist and fail on `develop` for the HTTP side. Depends on T2. |
| T4  | TODO   | Make the protocols agree               | HTTP rejects `port = 0` with `failure reason` that names `port` (or, for the tolerance verdict, both protocols accept and normalize). Tests from T3 pass. Depends on T3. |
| T5  | TODO   | Update the ADR inventory row           | The `port` row of the inventory states the outcome and links this issue; a tolerance would also add a register row with its code comment. Depends on T4. |

## Commit Points

| Task | Coherent change set                                    | Commit policy                                        |
| ---- | ------------------------------------------------------ | ---------------------------------------------------- |
| T1   | Evidence note                                          | Commit after `linter all`.                           |
| T3   | Failing tests (red)                                    | Commit after focused validation and required review. |
| T4   | HTTP check (or tolerance) and the message              | Commit after focused validation and required review. |
| T5   | ADR inventory row (and register row if tolerating)     | Commit after `linter all`.                           |

T2 is a decision, recorded in the progress log, with no commit of its own.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/announce-port-zero-udp-http-parity/ISSUE.md`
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

- 2026-12-02 17:55 UTC - Claude Code (Claude Sonnet 5.5) - Verified the finding on `develop` and drafted this specification - `packages/udp-protocol/src/request.rs`, `packages/http-protocol/src/v1/requests/announce.rs`

## Acceptance Criteria

- [ ] AC1: The verdict for `port = 0` and its evidence are recorded in the progress log.
- [ ] AC2: UDP and HTTP give the same accept/reject verdict for `port = 0`.
- [ ] AC3: Where the verdict is "reject", the HTTP response is a bencoded `failure reason` that names the `port` parameter, and the UDP error packet stays.
- [ ] AC4: A parity test over the port values `0`, `1` and `65535` runs both parsers and asserts the same verdict.
- [ ] AC5: The ADR inventory row for `port` states the outcome and links this issue.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-udp-protocol` (and the crate that holds the parity test)
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Reproduce on `develop`: HTTP accepts `port=0` | Start the tracker, `curl` an HTTP announce with `port=0` and a valid info hash and peer id, then scrape or announce from a second peer | Before the fix: accepted, the peer is listed as `ip:0`. After: `failure reason` naming `port` | TODO | `manual-verification-evidence.md` section V1 |
| M2  | UDP still rejects | Send a UDP announce with `port = 0` (the `torrust-tracker-client` or a raw packet) | BEP 15 error packet `Port can't be 0` | TODO | `manual-verification-evidence.md` section V2 |

Manual verification is mandatory even when automated tests pass. Record the toolchain for each
validation command (for example `cargo +nightly fmt --all -- --check` as `nightly Rust toolchain`).

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | TODO   | Progress log entry |
| AC2   | TODO   | Parity test |
| AC3   | TODO   | HTTP test and M1 |
| AC4   | TODO   | Parity test |
| AC5   | TODO   | ADR diff |

## Risks and Trade-offs

- **Breaking change for a real client.** An HTTP client that sends `port=0` today is listed as
  `ip:0` and gets a normal response. After the change it gets a failure and may not retry as
  expected. Mitigation: T1 looks for evidence first; the ADR counts rejections once the rejection
  counter exists; a tolerance stays possible through the ADR register.
- **A client without a listen port (for example behind a restrictive setup or I2P) may send 0.**
  Rejecting forces a fake port. The ADR rule says this needs evidence, not conjecture. If found, the
  alternative is to accept and *not* list the peer in responses (a leecher that cannot be reached
  still needs the swarm) which is a normalization that the domain can accept.
- **Where to enforce it** (wire parser versus first project-owned type) is a design choice with the
  same observable result; picking the HTTP parser check keeps the two protocols symmetric and the
  change small.
- **Assumption:** the UDP check was a deliberate choice inherited from the aquatic sources, not
  a documented decision; no record of the reason was found.

## Open Questions for the Maintainer

1. Reject on both (recommended: the ADR default, a port-0 peer is unreachable and pollutes
   responses), or tolerate on both with evidence?
2. If rejecting: enforce in the HTTP parser (`extract_port`), or move both checks to the first
   project-owned type, per ADR rule 6?
3. If tolerating: normalize to what? (accept and do not return the peer in announce responses, or
   store it as is.)
4. Is this a bug (ADR rule 7 says the protocols must agree) or a task? The spec uses `bug`.
5. Should it be a sub-issue of an existing EPIC? None is established; `epic: null`.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry explaining why the work had no material discovery.

## References

- Related issues: #2842 (ADR and inventory), #1450 (UDP source port 0, closed), #2838 and #2850
  (the first application of the ADR rule)
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [libtorrent port=0 on IPv6 announce (Launchpad 1801164)](https://bugs.launchpad.net/bugs/1801164)
