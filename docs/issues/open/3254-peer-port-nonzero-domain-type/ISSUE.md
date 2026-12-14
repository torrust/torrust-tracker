---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 3254
spec-path: docs/issues/open/3254-peer-port-nonzero-domain-type/ISSUE.md
branch: "3254-peer-port-nonzero-domain-type-spec"
related-pr: null
last-updated-utc: "2026-12-14 10:09"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md
    - docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md
    - docs/issues/open/1669-overhaul-packages/EPIC.md
---

<!-- skill-link: create-issue -->

# Issue #3254 - A peer port is never 0: a domain port type, and a plain 16-bit UDP wire port

## Goal

The type system says that a peer's announced port is never 0, so no code can build a peer with port 0,
and the UDP wire type `Port` holds any 16-bit value, as BEP 15 allows, with a constructor that takes a
plain `u16`.

## Background

Issue [#3169](../../closed/3169-announce-port-zero-udp-http-parity/ISSUE.md) makes UDP and HTTP agree:
both refuse an announce with `port = 0`, at the first conversion into a project-owned type, as rule 6
of the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
requires. While reviewing that fix, the maintainer agreed that the wire port and the domain port should
be two types, in a separate issue:

| Date (UTC) | Decision | Given by |
| ---------- | -------- | -------- |
| 2026-12-11 (time not recorded) | 1. The wire port and the domain port become two types: the wire type carries what BEP 15 allows, a domain type makes port 0 impossible. | Maintainer, session chat of the #3169 implementation session |
| 2026-12-11 (time not recorded) | 2. This goes in its own issue, spec first, and not in the #3169 pull request, because of its scope (no spec yet, wide reach, public API changes), not because of its effort. | Maintainer, same session chat |

No GitHub comment holds these decisions; this table is their record. They reached the session that
drafted this specification in its brief, which did not carry the time of the answers.

The maintainer answered the design options and open questions of this draft in the chat of the
session that drafted it (the session that owns PR #3231), on 2026-12-11. No GitHub comment holds
these answers either:

| Date and time (UTC) | Decision | Given by |
| ------------------- | -------- | -------- |
| 2026-12-11 18:59 | 3. D2: option **C**, a peer address type built on a non-zero port type. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 4. D3: option **A**, the types live in `torrust-tracker-primitives`. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 5. D4: the conversion is a `TryFrom` **in the domain crate**. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 6. Q1: a peer with port 0 found at implementation time is **refused**. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 7. Q2: breaking changes are **acceptable now**: a major tracker release is coming, and some packages were never published. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 8. Q3: HTTP keeps a **plain `u16`**, mirroring the specification as closely as possible. | Maintainer, session chat (PR #3231) |
| 2026-12-11 18:59 | 9. Q4: **one issue** with a series of steps, not an EPIC. | Maintainer, session chat (PR #3231) |

The time is the clock time when the answers were recorded, taken with `date -u`.

This issue is a follow-up that builds on #3169: the two `if port == 0` checks that #3169 adds become
the fallible conversion into the new domain type. It must not block #3169.

### The problem today

Verified on `torrust/develop` at `84799a430` (fetched 2026-12-11), and on the local branch `3169-announce-port-zero-udp-http-parity` for the #3169 changes, which merged afterwards (PR #3236, `6d001485d`).

The names from that branch (the errors `FromRequestError::ZeroPort` and `HttpAnnounceError::PortZero`,
the test file `tests/protocol/announce_port_parity.rs`, and the post-fix "Recheck After the Fix" in its
manual-verification evidence) were taken from the #3169 branch before it merged. They are now on
`develop` (at `6d001485d`: `packages/udp-core/src/peer_builder.rs`, `packages/http-core/src/services/announce.rs`,
`tests/protocol/announce_port_parity.rs`) and in the archived #3169 spec, but this spec's text was not re-read
against them. Task T0 re-checks them against `develop`.

**1. The UDP wire type carries a domain rule.** `packages/udp-protocol/src/common.rs`:

```rust
#[repr(transparent)]
pub struct Port(pub U16);

impl Port {
    #[must_use]
    pub fn new(v: NonZeroU16) -> Self {
        Self(U16::new(v.into()))
    }
}
```

The field is public and holds any 16-bit value, including 0 (the parser builds it from the bytes), but
the constructor takes a `NonZeroU16`. That is a domain rule ("a peer port is not 0") in a type that
mirrors BEP 15, which carries `port` as a plain `uint16_t`. ADR rule 6 says a type that mirrors a BEP
keeps the BEP's shape. The constructor also forces every caller to write
`Port::new(NonZeroU16::new(..).unwrap())`. The 11 call sites on `develop`:

| File | Line | Kind |
| ---- | ---- | ---- |
| `console/tracker-client/src/console/clients/udp/checker.rs` | 145 | tracker client (production code) |
| `packages/udp-core/src/container.rs` | 281 | test |
| `packages/udp-core/src/peer_builder.rs` | 120, 146 | test |
| `packages/udp-core/src/services/announce.rs` | 410 | test |
| `packages/udp-core/benches/helpers/announce.rs` | 93 | bench |
| `packages/udp-server/src/event.rs` | 217 | test |
| `packages/udp-server/src/handlers/announce.rs` | 238 | test |
| `packages/udp-protocol/src/request.rs` | 270 | `quickcheck::Arbitrary` (it can never generate port 0) |
| `tests/common/udp_requests.rs` | 158, 307 | root integration test helpers |

A twelfth one is in an archived issue folder
(`docs/issues/closed/1348-1347-add-tests-udp-core/manual-verification/invalid-connection-id/src/main.rs`),
which is a historical record and is not changed. Its crate is outside the workspace and depends on
`packages/udp-protocol` by path, so after D1 it no longer builds. That is expected, not a regression.

**2. The domain has no port type.** The peer in `torrust-tracker-primitives`
(`packages/primitives/src/peer.rs`, `PeerAnnouncement` is a type alias of `Peer`) stores:

```rust
pub struct Peer {
    pub peer_id: PeerId,
    /// The IP and port this peer is listening on
    pub peer_addr: SocketAddr,
    // ...
}
```

A `SocketAddr` can hold port 0. Issue #3169 adds an `if port == 0` check in the two conversions that
build a peer from an announce request:

| Protocol | Conversion | Error added by #3169 |
| -------- | ---------- | -------------------- |
| UDP | `peer_builder::from_request` in `packages/udp-core/src/peer_builder.rs` | `FromRequestError::ZeroPort` |
| HTTP | `AnnounceService::peer_from_request` in `packages/http-core/src/services/announce.rs` (becomes fallible) | `HttpAnnounceError::PortZero` |

The type does not carry the rule, so any other code that builds a `Peer` (a test helper, a benchmark,
a future import, a new protocol) can still create one with port 0, and the two checks repeat the same
rule, which ADR rule 9 asks to avoid ("protect invariants with constructors or newtypes, not
standalone validation functions").

`peer_addr` is read or written in these crates (files that mention it, `develop`): `primitives`,
`tracker-core` (7 files), `swarm-coordination-registry` (3, plus an example), `udp-core` (3),
`udp-server` (4), `http-core` (5), `http-protocol` (2), `axum-http-server` (2), `rest-api-protocol`,
`rest-api-runtime-adapter`, `axum-rest-api-server` and `torrent-repository-benchmarking` (3).

**3. Persistence.** The peer list is not persisted: the `tracker-core` database stores torrent
statistics and keys, and its module documentation says the peer list is regenerated from re-announces.
`Peer` derives `Serialize` but not `Deserialize`. So no stored peer with port 0 needs a migration on
`develop`; open question Q1 keeps this to be confirmed at implementation time.

### What the HTTP wire type does

`packages/http-protocol/src/v1/requests/announce.rs` holds `pub port: u16` and parses it with
`u16::from_str` in `extract_port`. A plain `u16` already mirrors BEP 3, so the HTTP wire side has no
domain rule to remove. Whether it should get a named wire type is open question Q3.

## Proposed Design

This section gives the options and, for each, the maintainer's decision (see the decision table in
Background).

### D1. The UDP wire port: `Port::new(u16)`

`Port::new` takes a `u16` and becomes a `const fn` (today it is a plain `pub fn`), like the other wire newtypes in the same file
(`ConnectionId::new(i64)`, `NumberOfBytes::new(i64)`). The 11 call sites drop `NonZeroU16`. The
`quickcheck::Arbitrary` implementation can then generate port 0, which a wire type must accept. This
is a breaking change to the public API of `torrust-tracker-udp-protocol`.

No alternative is proposed: keeping `NonZeroU16` keeps the rule in the wrong layer. The plan keeps D1
as step T1 (decision 9).

### D2. The domain type that makes port 0 impossible

| Option | Shape | For | Against |
| ------ | ----- | --- | ------- |
| A. Port newtype | `pub struct PeerPort(NonZeroU16)` (name to decide), and `Peer` keeps an IP and a `PeerPort` | Small type, one rule, reusable wherever a port appears | `Peer` stops holding a `SocketAddr`; every reader of `peer_addr` changes, or `Peer` exposes a `peer_addr()` method that builds it |
| B. Peer address newtype | `pub struct PeerAddr { ip: IpAddr, port: PeerPort }` (or wrapping a `SocketAddr` checked at construction), and `Peer.peer_addr: PeerAddr` | One field changes type; the IP and the port stay together as today; `PeerAddr` can give a `SocketAddr` for the response encoders | A wrapper of a `SocketAddr` must keep its field private, or the rule can be bypassed |
| C. Both | Option B built on option A's port type | Each type holds one rule; the port type stays available | Two new types |

**Decision (3): C**, a `PeerAddr` built from an IP and a non-zero port type, because it keeps today's
shape (one address field) and the port rule lives in one type that the conversions use. The type names
are the implementer's choice.

In all options the type keeps its field private and offers a fallible constructor, so the only way to
get one is through the rule (ADR rule 9). Domain types carry no special case for malformed input (ADR
rule 6): the type refuses 0; it does not normalize it.

### D3. Where the type lives

| Option | Place | Note |
| ------ | ----- | ---- |
| A. `torrust-tracker-primitives` | next to `Peer` in `packages/primitives/src/peer.rs` or a new `port` module | `Peer` is there; both protocols' cores already depend on it |
| B. `tracker-core` | the domain core | `Peer` is in `primitives`, so the field type must be visible there; this option does not work without moving `Peer` |

**Decision (4): A**, `torrust-tracker-primitives`.

### D4. One fallible conversion for both wire ports

Both wire ports go through one `TryFrom<u16>` in the domain crate, and the #3169 checks become calls
to it:

- UDP: `peer_builder::from_request` in `udp-core` takes the `u16` out of the wire `Port`
  (`port.0.get()`) and calls the domain crate's `PeerPort::try_from(u16)`. `FromRequestError::ZeroPort` stays the error the UDP client sees, or
  wraps the conversion error.
- HTTP: the `u16` from the HTTP request goes through the same `PeerPort::try_from(u16)`, used by
  `AnnounceService::peer_from_request`. `HttpAnnounceError::PortZero` stays the error the HTTP client
  sees, or wraps the conversion error.

**Decision (5):** the `TryFrom<u16>` lives in the domain crate (`torrust-tracker-primitives`), and both
protocols call it. The domain crate does not depend on `udp-protocol`
([Keep protocol and domain types decoupled](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md)),
so it converts from the plain `u16`, not from the UDP wire type. The client-visible error messages
from #3169 must not change.

## Open Questions

All answered by the maintainer (decisions 6 to 9 in Background).

- **Q1. Peers that already exist with port 0.** On `develop` the peer list is not persisted and `Peer`
  has no `Deserialize`, so nothing stored should hold port 0. Confirm at implementation time that no
  import path, snapshot, fixture or benchmark data builds peers with port 0, and decide what happens to
  one if found. **Decision (6): refuse it.** The fallible constructor has no exception path; fixture or
  benchmark data with port 0 is changed to a non-zero port.
- **Q2. Public API changes.** `torrust-tracker-udp-protocol` changes `Port::new`'s signature (D1), and
  `torrust-tracker-primitives` changes the type of the public field `Peer.peer_addr` (D2). Both crates
  are part of the package extraction and publication plan in
  [#1669](../../open/1669-overhaul-packages/EPIC.md). Decide how this fits the release plan (a breaking
  version of each crate, and the order with any first publication). **Decision (7):** breaking changes
  are acceptable now; a major tracker release is coming and some packages were never published.
- **Q3. The HTTP wire type.** HTTP carries `port: u16`, which already mirrors BEP 3. Should it get a
  named wire type for symmetry with UDP, or stay a plain `u16`? **Decision (8): plain `u16`**, mirroring
  the specification as closely as possible.
- **Q4. Reach and split.** The change touches the core, the swarm registry, both protocols, the REST API
  resource mapping, benchmarks and tests. Should it be one issue, a sequence of steps (for example D1
  first, which is small and independent, then the domain type), or an EPIC with subissues? **Decision
  (9): one issue with a series of steps** (T1 to T5).

## Scope

### In Scope

- `Port::new(u16)` on the UDP wire type, and the 11 call sites updated (D1).
- A domain type that makes a peer port of 0 impossible, used by `Peer` (D2, D3).
- One fallible conversion, a `TryFrom<u16>` in the domain crate that both protocols call, replacing the
  two #3169 checks (D4), with the client-visible errors unchanged.
- Every code that builds a `Peer` (production, tests, benchmarks, examples) updated to the new type.

### Out of Scope

- The #3169 fix itself (verdict, parity test, removal of the UDP parser check). This issue builds on
  it.
- Other wire fields (`left`, `downloaded`, `uploaded`, `num_want`, `ip`), each with its own issue.
- UDP source port 0 (#1450).
- A new HTTP wire port type: HTTP keeps a plain `u16` (decision 8).
- Output changes: peers in UDP and HTTP responses keep their current byte and bencode format; the REST
  API torrent resource keeps its `peer_addr` string (built with `value.peer_addr.to_string()` in
  `packages/rest-api-runtime-adapter/src/v1/conversion.rs`); and `Peer`'s JSON serialization keeps
  `"peer_addr": "<ip>:<port>"` (pinned by `it_should_serialize_every_field_in_its_json_form` in
  `packages/primitives/src/peer.rs`). A new address type must give the same `Display` and `Serialize`
  output as `SocketAddr`, including brackets around IPv6 addresses.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
    (rules 6, 8 and 9)
  - `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md`
- ADRs to create: none. The work applies the existing rules; decision 3 (option C) is a newtype with a
  checking constructor, as ADR rule 9 already asks, and sets no new pattern.

## Design and Ownership Review

Not applicable: no child processes, asynchronous readiness or reusable fixtures. The design choices
are D1 to D4 above.

## Bug-Fix Process

Not applicable. The behavior is already correct after #3169; this is a type-level refactor that moves
the rule into a type.

## Regression Test Strategy

Not applicable (not a bug). The #3169 parity test (`tests/protocol/announce_port_parity.rs`, merged
with issue #3169) must keep passing unchanged: it is the behavioral guard of this refactor.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

One issue, implemented as a series of steps (decision 9).

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T0  | TODO   | Re-check the provisional names against the merged #3169 | #3169 merged on 2026-12-11 (PR #3236). This work starts from its conversions (`peer_builder::from_request` and `peer_from_request`); re-check the provisional names on `develop` and update this spec before any code |
| T1  | TODO   | `Port::new(u16)` on the UDP wire type (D1) | Signature changed; 11 call sites drop `NonZeroU16`; `Arbitrary` can generate 0; a unit test shows `Port::new(0)` is valid on the wire |
| T2  | TODO   | Add the domain port type (D2, D3) | Private field, fallible constructor, unit tests for 0 (refused), 1 and 65535 (accepted) |
| T3  | TODO   | Use it in `Peer` | `Peer.peer_addr` (or its replacement) uses the new type; all crates that read or write it compile; UDP and HTTP responses, the REST `peer_addr` and `Peer`'s JSON unchanged; a REST adapter test pins literal IPv4 and IPv6 `peer_addr` strings (AC7) |
| T4  | TODO   | Replace the #3169 checks with the conversion (D4) | `from_request` and `peer_from_request` call the single conversion; client-visible errors unchanged; #3169 parity test green |
| T5  | TODO   | Update the ADR inventory row for `port` | The row says the rule lives in the domain type |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | `udp-protocol` `Port::new(u16)` and its callers | Commit after focused validation and required review. |
| T2   | New domain type and its unit tests | Commit after focused validation and required review. |
| T3   | `Peer` uses the new type, callers updated | Commit after focused validation and required review. |
| T4   | Conversions use the type, #3169 checks removed | Commit after focused validation and required review. |
| T5   | ADR inventory row | Commit after focused validation and required review. |

Record a justified no-change decision in the task's evidence without creating an empty commit. For
test-producing work, use the `write-unit-test` skill and complete an explicit design review after each
passing test increment, before maintainer review and commit, using the prose-first
Arrange-Act-Assert comparison described in the issue template. Use a Conventional Commit message with
the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (D2 to D4 and Q1 to Q4 answered on 2026-12-11; draft merged in PR #3231)
- [x] GitHub issue created and issue number added to this spec (#3254)
- [x] Spec-only PR merged into `develop` before implementation (PR #3231, the draft)
- [x] #3169 merged (PR #3236, 2026-12-11)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-11 17:22 UTC - Claude Code (Claude Opus 5.5) - Drafted the spec from the maintainer's
  decision during the #3169 review; code claims checked on `torrust/develop` and on the local #3169
  implementation branch - this file
- 2026-12-11 17:37 UTC - Claude Code (Claude Opus 5.5) - PR #3231 review round 1: scenario M1 now
  uses a packet tool with a connection id, because the tracker client refuses port 0 - this file
- 2026-12-11 18:24 UTC - Claude Code (Claude Opus 5.5) - PR #3231 review round 2 (da2ce7): decisions get a
  dated table, names from the #3169 branch are marked provisional, the REST `peer_addr` and `Peer`'s
  JSON are kept unchanged (AC7), AC1 and AC3 made checkable, `const fn` wording fixed, and the
  closed-issue crate noted - this file
- 2026-12-11 19:00 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's answers to D2 to D4 and Q1 to
  Q4 (decisions 3 to 9) - this file
- 2026-12-11 19:57 UTC - Claude Code (Claude Opus 5.5) - PR #3231 review round 3 (da2ce7): D4 and In Scope
  now name one `TryFrom<u16>` for both wire ports, AC7 keeps the expected values and allows the peer
  construction to change, and three sentences follow the decisions - this file
- 2026-12-11 20:10 UTC - Claude Code (Claude Opus 5.5) - PR #3231 review round 4 (CodeRabbit): AC7 and T3 add
  a REST adapter test with literal IPv4 and IPv6 `peer_addr` strings - this file
- 2026-12-11 22:32 UTC - Claude Code (Claude Sonnet 5.5) - PR #3250 review (CodeRabbit): #3169 merged (PR #3236), so T0 is TODO instead of BLOCKED, the risk line and the checkpoint say so, and the provisional names are still to be re-checked by T0 against `develop`.
- 2026-12-11 23:04 UTC - Claude Code (Claude Sonnet 5.5) - PR #3250 review (da2ce7, approved, one minor finding): the background paragraph, the regression-test note and the M1 row no longer call the #3169 names provisional or unmerged; they say the names are on `develop` and that T0 re-checks this spec against them.
- 2026-12-12 00:03 UTC - Claude Code (Claude Sonnet 5.5) - Correction to the entry above: review 6308026937 had four findings, not one, and one of the other three (the sentence on the provisional names, line 77) was about this file; the entry describes that one. The other three were about the scrape-cap spec, the audit record and the PR description. Per PR #3250 review 6308658645.
- 2026-12-14 10:09 UTC - Claude Code (Claude Opus 5.5) - Maintainer asked to create the issue: created #3254 and moved the spec from `docs/issues/drafts/` to `docs/issues/open/3254-peer-port-nonzero-domain-type/`; the issue Type (Task) needs a maintainer, the bot account cannot set it.

## Acceptance Criteria

- [ ] AC1: `torrust_tracker_udp_protocol::common::Port::new` takes a `u16` parameter, and the tracker
  client checker (`console/tracker-client/src/console/clients/udp/checker.rs`) still replaces a
  missing or 0 port with its local port.
- [ ] AC2: A domain type makes a peer port of 0 unrepresentable: its field is private and its only
  constructors refuse 0 (unit test).
- [ ] AC3: `Peer` stores its port through that type, and a `compile_fail` doctest shows that a `Peer`
  cannot be built with a port 0 value without the fallible constructor.
- [ ] AC4: UDP and HTTP each convert their wire port into the domain type through one fallible
  conversion; the `if port == 0` checks added by #3169 are gone.
- [ ] AC5: The #3169 parity test passes unchanged, and the client-visible error messages for port 0 are
  the same as after #3169.
- [ ] AC6: The ADR inventory row for `port` points to the domain type.
- [ ] AC7: The existing tests of the REST API torrent resource's `peer_addr` and of `Peer`'s JSON
  serialization (`it_should_serialize_every_field_in_its_json_form`) keep their expected values
  unchanged; only the construction of the peer in them changes. Because the REST torrent resource
  test builds its expected peer with the same `from_domain_peer` it checks, a new REST adapter test
  asserts literal `peer_addr` strings for an IPv4 peer (`"126.0.0.1:8080"`) and an IPv6 peer (with
  brackets, for example `"[2001:db8::1]:8080"`), written in the test and not computed by
  `from_domain_peer`; it is added in T3 and passes before and after the type change.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test --workspace` (stable Rust toolchain), including the #3169 parity test
- `cargo +nightly fmt --all -- --check` (nightly Rust toolchain)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | UDP announce with port 0 on a running tracker | Run the tracker locally. With a packet tool (the tracker client cannot be used: `parse_non_zero_port` in `console/tracker-client/src/console/clients/unified/udp.rs` refuses port 0 before sending), send a BEP 15 connect request, take the connection id from the reply, then send an announce with that connection id and `port = 0`. The check runs after authentication since #3169, so a valid connection id is needed. #3169's evidence ("Recheck After the Fix", V2) does this with Python's standard library (`struct`, `socket`) | BEP 15 error packet whose message names `port`, same text as after #3169 | TODO | `manual-verification-evidence.md` section V1 |
| M2  | HTTP announce with port 0 on a running tracker | `curl` an announce URL with `port=0` | Bencoded `failure reason` naming the port, same text as after #3169 | TODO | `manual-verification-evidence.md` section V2 |
| M3  | Normal announces still work | Announce with ports 1 and 65535 over both protocols, then a second peer announces | The second peer receives the first with the announced port | TODO | `manual-verification-evidence.md` section V3 |

Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when
executing these scenarios, and name the toolchain for every recorded command result.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | {test/log/PR link} |
| AC2   | TODO                   | {test/log/PR link} |
| AC3   | TODO                   | {test/log/PR link} |
| AC4   | TODO                   | {test/log/PR link} |
| AC5   | TODO                   | {test/log/PR link} |
| AC6   | TODO                   | {test/log/PR link} |
| AC7   | TODO                   | {test/log/PR link} |

## Risks and Trade-offs

- **Wide reach.** `peer_addr` is used in about 12 crates. Mitigation: decision 3 (option C) keeps one
  field and can offer a `SocketAddr` accessor, so most readers change one call; the work is one issue
  in steps (decision 9).
- **Public API breaks** in `udp-protocol` and `primitives`. Accepted (decision 7): a major tracker
  release is coming and some packages were never published.
- **Merge conflicts with #3169.** #3169 merged on 2026-12-11. Mitigation: T0 re-checks the provisional names on `develop` before any code starts.
- **Performance.** `Peer` is stored per swarm entry and copied often. A `NonZeroU16` has the same size
  as a `u16`, and `Option<PeerPort>` gets the niche for free, so no size increase is expected; check
  with the swarm registry benchmarks if `Peer`'s layout changes.
- **Assumption:** the peer list is not persisted (true on `develop`, see Background), so no data
  migration is needed.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry saying why none was needed.

## References

- Related issues: #3169 (the fix this builds on), #1669 (package extraction), #1450 (UDP source port 0),
  #2850 (the fallible conversion pattern in `udp-core`)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md`
- BEP 15: <https://www.bittorrent.org/beps/bep_0015.html>
