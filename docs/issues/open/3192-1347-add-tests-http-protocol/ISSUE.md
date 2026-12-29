---
schema-version: 1
doc-type: issue
issue-type: task
status: in-progress
priority: p2
epic: 1347
github-issue: 3192
spec-path: docs/issues/open/3192-1347-add-tests-http-protocol/ISSUE.md
branch: "3192-1347-add-tests-http-protocol-scrape-and-builders"
related-pr: 3397
last-updated-utc: "2026-12-28 17:51"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
    - fix-bug
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - docs/issues/open/1347-overhaul-packages-testing/EPIC.md
    - docs/issues/open/1347-overhaul-packages-testing/subissue-spec-guidelines.md
    - docs/issues/closed/2902-1347-add-tests-tracker-core/ISSUE.md
    - docs/issues/closed/2824-1347-add-tests-primitives/ISSUE.md
    - docs/issues/closed/1349-1347-add-tests-http-core/ISSUE.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/issues/open/3192-1347-add-tests-http-protocol/coverage-evidence.md
    - packages/http-protocol
---

<!-- skill-link: create-issue -->

# Issue #3192 - Add Tests to the HTTP-Protocol Package

Parent EPIC: #1347 - Overhaul: Packages Testing

## Goal

Increase the maintainable, package-local test coverage of `torrust-tracker-http-protocol` by going
over every Rust source file in `packages/http-protocol/src/`, starting with the code that parses
untrusted network input. For each file: review the existing tests against the `write-unit-test` skill,
analyse coverage, add unit tests for the package-owned behavior, and record the resulting per-file
coverage. Where a test would pin behavior that the
[ADR on malformed inbound values](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
contradicts, record a finding instead.

The coverage goal is to **aim to increase** the unit-only coverage from the 81.40% baseline. Critical
behavior (what a hostile or buggy client can make the parser do) takes priority over any percentage.

Deliver the work as a short sequence of small pull requests, each merged before the next slice starts.

## Background

`torrust-tracker-http-protocol` holds the wire types of the BitTorrent HTTP tracker protocol (BEP 3
and BEP 23): the query parser (`Query`), the announce and scrape request parsers
(`Announce::try_from(Query)`, `Scrape::try_from(Query)`), percent-decoding of info-hashes and peer ids,
the bencoded announce, scrape and error responses, the client-side request builders and response
deserializers, and the peer-IP resolver for reverse-proxy mode. It is pure code (no I/O, no async),
3,729 source lines in 23 files, 97 unit tests, 14 doctests (12 plain, 2 `compile_fail`) and no `tests/` directory. It is the
first function the tracker runs on every byte an unauthenticated client sends over HTTP.

The Phase 3 assessment of EPIC #1347 ranked it first among the remaining packages ("High: parses
untrusted network input (bencode, request parsing)"; recommended with property and fuzz candidates).
The EPIC figure of 79.0% (1,068 / 1,352) was not re-measured; this spec re-measures it on current
`torrust/develop`.

## Baseline Coverage

Measured 2026-12-03 at `torrust/develop` commit `939c3dd79` with `cargo-llvm-cov 0.9.1` and stable
Rust 1.100.0 from a clean workspace; totals include only `packages/http-protocol/src/` (in-file test
modules and `test_helpers` included).

| Scope | Tests | Lines | Regions | Functions |
| --- | ---: | ---: | ---: | ---: |
| Unit-only (`--all-features --lib`) | 97 unit | 1,221 / 1,500 (81.40%) | 1,342 / 1,647 (81.48%) | 178 / 228 (78.07%) |
| Aggregate (`--all-features`, all targets) | 97 unit | 1,221 / 1,500 (81.40%) | 1,342 / 1,647 (81.48%) | 178 / 228 (78.07%) |

The two rows are equal because the package has no integration target. The per-file inventory, the
uncovered groups and the technique assessment are in [coverage-evidence.md](coverage-evidence.md).
Summary: the query parser, percent-decoding and echo are at 100%; the two client-side response
deserializers (`announce/deserialization.rs`, `scrape/deserialization.rs`) are at 0% (100 lines);
`requests/scrape_builder.rs` is at 34.8%; `requests/announce.rs` has 74 uncovered lines (the
`failure reason` conversions, `Event::Empty`, `Compact::Accepted`, `Display for Announce`, the builder
setters); `responses/announce/encoding.rs` has 29 (IPv6 and the compact peer conversions). Indirect
coverage from other packages' tests is not accepted as evidence.

## Key Package Responsibilities

| Rank | Responsibility | Source modules | Why it matters |
| ---: | --- | --- | --- |
| 1 | Parsing of untrusted announce and scrape input | `query.rs`, `requests/announce.rs`, `requests/scrape.rs`, `percent_encoding.rs` | Every byte comes from an unauthenticated client. A panic, an unbounded allocation, a silent wrong parse (for example a wrong info-hash) or an accepted-but-malformed value changes which swarm a peer joins. The ADR makes strictness the default policy. |
| 2 | Client-side request building | `requests/announce.rs` (`AnnounceBuilder`, `Display`), `requests/scrape_builder.rs` | Used by `tracker-client` and the tracker checker; a wrong query string makes them test the wrong thing. Round trip with rank 1. |
| 3 | Response encoding and decoding | `responses/announce/*`, `responses/scrape/*`, `responses/error.rs` | What every client reads: bencoded peer lists (compact, IPv4 and IPv6), counts and the `failure reason` text. The client-side deserializers parse tracker responses, which are also untrusted input from the client's point of view. |
| 4 | Peer-IP resolution | `services/peer_ip_resolver.rs` | Chooses which address a peer is announced as, from the proxy header or the connection. |
| 5 | Wiring and text helpers | `echo.rs`, `auth.rs`, `lib.rs`, `mod.rs` files, `test_helpers.rs` | `echo` bounds what a reply repeats from the client; the rest is declarations. Already well covered. |

## Coverage Objectives

EPIC #1347 sets qualitative, risk-based objectives rather than a numeric target.

1. **Highest** - rank 1: for every request parameter, the accepted and rejected values, the missing,
   duplicated and empty cases, the percent-decoding edge cases, the ADR strictness policy, the scrape
   cap, and the invariant "no input makes a parser panic". Property tests (never panics; round trip)
   sit next to the examples.
2. **High** - rank 2 and 3: round trips between the builders and the parsers, between the encoders and
   the deserializers, the compact peer layout (6 and 18 bytes per peer), the client-visible error text.
3. **Medium** - rank 4: the resolver decision table (proxy mode on and off, header missing).
4. **Low** - rank 5, declaration-only code, `derive`-only lines and test support.

The objective is met when every highest-risk and high package-owned decision is protected by a unit test
or has a recorded owner-based reason, not when a percentage is reached. The package goes beyond the
baseline where that protects behavior; a figure below a round number is not a failure.

## Test-Technique Assessment

See the table in [coverage-evidence.md](coverage-evidence.md#test-technique-assessment-initial). Unit
tests are the only level (pure types). Decisions:

- **Property tests (selected, `quickcheck`).** Three seams carry universal statements: the parsers
  never panic on arbitrary text (this is what a fuzz target would check, at unit speed); percent-encode
  and decode round-trip any 20 bytes; the announce request round-trips through its `Display` and the
  parser over the representable states; the compact encoder round-trips and has a length law.
  `quickcheck` is already a dev-dependency of four workspace packages; it is added here following
  `add-rust-dependency` and `cargo machete --with-metadata`. A property is kept only if it protects a
  state that examples miss (the `primitives` issue kept one because it alone killed a mutant); that is
  recorded per seam in the file's decision record. The maintainer allows `proptest` for a seam where it makes the test clearly more expressive, readable, simpler or maintainable (Q1), with the reason in that record.
- **Fuzz targets (`cargo-fuzz`, rejected for this issue).** A libFuzzer target finds inputs that a
  100-case property does not, but it needs the nightly toolchain, a separate `fuzz/` crate outside the
  workspace gate, a corpus policy and a decision on whether CI runs it, none of which this package
  can decide alone. The never-panics properties are the in-tree substitute and every finding stays
  reproducible as an ordinary unit test. If the maintainer wants continuous fuzzing it is a separate
  issue, see Q2.
- **Example tests (`rstest`)** for discrete policies: five `PeerIp` states, three events, two
  compact values, the ADR strictness table.

## Scope

### In Scope

- The complete per-file inventory and baseline ([coverage-evidence.md](coverage-evidence.md)).
- Process every file through the per-file workflow below. Each file gets one concise decision record
  (about 40 lines) in `test-refactor-plans/`; no-change files may share one record.
- Focused, deterministic unit tests for package-owned decisions, including `quickcheck` properties for the
  selected seams. Review existing tests against `write-unit-test` and refactor those that have smells only
  when a record says so.
- The dev-dependencies a record justifies (`quickcheck`, `quickcheck_macros`), following `add-rust-dependency`.
- Documentation-comment corrections in the files under test (for example a comment that says the
  opposite of the behavior).
- Hand-off of production findings through the [findings procedure](#findings-during-implementation).
- A bounded mutation sample after the last test increment.
- Issue-local `lessons.md` for reusable lessons; promoting them elsewhere is a separate small PR.

### Out of Scope

- Production behavior changes in `packages/http-protocol/src/`, including every finding of the
  [Findings Register](#findings-register). Each goes through its own draft spec, spec PR and issue.
- Parity tests that send the same value through UDP and HTTP (ADR rule 7). `http-protocol` cannot depend
  on `udp-protocol`, and the rule asks for the wire-to-domain conversion too; they belong to the field-by-field
  follow-ups of the ADR (spec PRs for `port=0`, `numwant`, the scrape cap, the `ip` parameter and the
  rejection counter, see below) and to `http-core` and `udp-core`.
- Tests of other packages that use these types; the handlers in `http-core` and `axum-http-server`.
- Moving the client-side builders and deserializers to another package or behind a `testing` feature
  (question Q5; a design change, not a test).
- Coverage-percentage targets, and tests added only to move line totals.
- Cross-cutting process, skill or pattern-catalog edits. One approved exception: on 2026-12-15 the maintainer
  approved two process rules (`AGENTS.md`, and the `open-pull-request` and `process-pr-review` skills), which ride
  along in PR #3300 in their own commits; on 2026-12-22 he approved a clarifying sentence in the `AGENTS.md` rule.
  See the progress log.
- Continuous fuzzing (Q2).

## Architectural Decisions

- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (strict by default; tolerance only with recorded evidence; register of tolerances is empty),
  `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md` (`NumberOfBytes` and the response
  DTOs are duplicated on purpose), `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`,
  `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` and
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (the `failure reason` text and `echo`).
- No package-local ADRs. None to create. A finding that needs a policy decision may produce an ADR
  amendment in its own issue, not here.

## Design and Ownership Review

Questions each file's record must answer. Each was probed with a throwaway test or by code reading on
2026-12-03 and is recorded in the [Findings Register](#findings-register); a file's tests must not pin
behavior a finding reports as wrong without a recorded maintainer decision.

- **Who owns the strictness policy?** The ADR (rule 1 and 6): the wire parser accepts what the BEP type
  allows and rejects the rest with the protocol's normal error. The `http-protocol` tests assert that policy
  where the ADR states it (negative byte counts, unknown events, a non-IP `ip`); they never assert a
  leniency as desired.
- **What does the parser decide, and what does it forward?** The parser decides syntax: query shape,
  percent-decoding, integer ranges, the event and compact vocabularies, the scrape cap. Authorization,
  `numwant` limits and the domain meaning of `left` belong to `http-core` and `tracker-core`.
- **Which existing leniencies are already owned elsewhere?** The ADR inventory lists announce `port=0`,
  `numwant`, the scrape cap and the `ip` parameter, and each has its own spec (merged draft spec PRs
  #3144 with #3170, #3146, #3143 and #3142 with #3176; the rejection counter is #3148; the empty `event=`
  is PR #3167; the percent-escape bug is PR #3181). The maintainer confirmed on 2026-12-08 (Q7) that those
  specs keep ownership. This issue does not pin their current behavior; a slice that meets one of them
  records "owned by <spec>" and leaves it untested until that work merges.
- **Test-only code in a production crate.** `AnnounceBuilder::with_default_values` ("default test
  values"), `scrape_builder::Query` and the client deserializers are public API used by
  `tracker-client` (`scrape_builder::QueryBuilder` is used only by the `axum-http-server` tests). They are tested as the client API they are (Q5), not as test support.

## Findings During Implementation

A finding that needs a production change is handled this way (same procedure as #1348, #1349, #2824):

1. Stop the current increment at a clean point.
2. Write a draft bug spec under `docs/issues/drafts/<short-topic>/ISSUE.md` on its own branch cut from
   `develop` (never on a slice branch), with the `Bug-Fix Process` and `Regression Test Strategy`
   sections, and a git-ignored `.tmp/<issue>-<short-topic>/HANDOFF.md`.
3. Open its spec PR and tell the maintainer; he decides whether this work pauses. Bugs and security
   findings go first.
4. Record a progress-log entry and a `lessons.md` row naming the draft or issue.
5. Resume after a pause: rebase, re-measure the affected rows, re-check their records.

Non-bug findings (dead code, misleading docs) need only a `lessons.md` row.

### Findings Register

Probed 2026-12-03 at `939c3dd79`: F1, F2, F4 and F5 with a throwaway integration test (not committed), F3 and F6 by code reading. None is fixed in this issue.

| ID | Finding | Evidence | Owner | Status |
| --- | --- | --- | --- | --- |
| F1 | `percent_decode_info_hash` and `percent_decode_peer_id` use `percent_encoding::percent_decode_str`, which passes a malformed escape through as literal bytes: `%zz` followed by 17 `a` decodes to a 20-byte info-hash that starts `25 7a 7a`, and a peer id ending in a bare `%` is accepted. The `ip` parameter is strict (`MalformedIpEncoding`) and a malformed `%` there is rejected. A client that sends an unescaped `%` is silently given a different info-hash instead of an error. | Throwaway test: `percent_decode_info_hash("%zz" + "a" * 17)` is `Ok` with those bytes; `percent_decode_peer_id("a" * 19 + "%")` is `Ok`. | Maintainer decision (2026-12-08, Q3): its own bug issue, handled first in a separate session; draft bug spec PR #3181 (reproduced against the built tracker). Not fixed here. | HANDED OFF |
| F2 | `CompactPeer::new_from_bytes` (public `const fn`) panics on a slice shorter than 6 bytes and silently reads 7 to 17 or 19 or more bytes as IPv4. The only caller in the workspace chunks by 6 (`DeserializedCompactParsed::from`), so no network input reaches the panic today. | Throwaway test: length 0 and 5 panic (`index out of bounds`); 6, 7, 17, 18, 19 return. | Maintainer decision (2026-12-08, Q4): one low-priority issue with F3, tracked as issue #3207, implemented in PR #3238 (merged 2026-12-11); its spec is `docs/issues/closed/3207-compact-peer-decoding/ISSUE.md`. Low severity: client-side API, not reachable from network input in the tracker. | HANDED OFF |
| F3 | `DeserializedCompactParsed::from(DeserializedCompact)` ignores `peers6` and any trailing bytes of `peers` (`as_chunks::<6>` discards the remainder): a client library decoding a compact response silently loses every IPv6 peer. | Code reading, 2026-12-03 (the `peers6` field is deserialized and never read). | Same issue as F2 (maintainer decision, 2026-12-08, Q4): #3207, PR #3238 (merged 2026-12-11). | HANDED OFF |
| F4 | `event=` (present and empty) is rejected (`InvalidParam`), while the literal `event=empty` is accepted as `Event::Empty`. The `Event` doc comment says the event may be "not present or empty", and BEP 3 treats an empty event as the same as no event. The ADR inventory lists the event set as consistent and does not mention the empty value. | Throwaway test: `event=` gives `invalid param value  for event`; `event=empty` parses. | Owned by PR #3167 (draft spec, open): it reproduced the behavior, compared other trackers and clients and recommends accepting `event=` as absent. Maintainer decision (2026-12-08, Q3): moves out of this issue; the `Event` tests follow its outcome. | HANDED OFF |
| F5 | Other syntax leniencies, not in the ADR inventory: a duplicated parameter (for example `port=1&port=2`) silently uses the first value; an integer may carry a leading `+` and leading zeros (`port=+1`, as `u16::from_str` allows); `+` in an info-hash is the byte `0x2b`, not a space. | Throwaway test: `port=1&port=2` gives port 1; `port=+1` gives port 1. | Maintainer decision (2026-12-08, Q3): duplicate parameters become one small issue in a separate session (`f5-duplicate-params`; this session is not responsible for it); a leading `+`, leading zeros and `+` in an info-hash are accepted as is, revisited only if the rejection counter (PR #3148) shows they matter; S1 tests them as accepted. | HANDED OFF (duplicates); DECIDED (the rest) |
| F6 | The announce `Display` drops `PeerIp::DnsName` and `PeerIp::Invalid` without a trace, so the query string of such an `Announce` no longer carries the `ip` it was parsed from. By design for a client builder (the builder cannot produce them), but it limits the round-trip property to the other states. | Code reading. | No owner needed; recorded as the property's domain restriction. | NOTED |
| F7 | An empty query segment (a trailing `&`, a doubled `&&`, a leading `&`, or an empty query) refuses the whole announce or scrape with the text `malformed query param` and an empty echo, so the client is not told what is wrong. The URL Standard's `application/x-www-form-urlencoded` parser skips empty sequences. | Throwaway test, 2026-12-14, at `3cdbe509a`: `a=1&`, `&a=1`, `a=1&&b=2`, `""` and `?` are all refused that way. | Maintainer decision (2026-12-14, gate 1 of `v1-query.md`): its own draft spec, handed off to a separate session; draft spec PR #3288, merged 2026-12-15 with option B decided (skip empty segments); no issue exists yet. Not tested here. | HANDED OFF |
| F8 | `scrape_builder::QueryBuilder::default()` already holds a made-up info-hash (`9c38422213e30bff212b30c360d26f9a02136422`), and `add_info_hash` keeps it, so a caller who adds two info-hashes sends three. The contract test `should_accept_multiple_infohashes` of `axum-http-server` sends its first info-hash twice this way without noticing. Only tests use the builder. | Code reading, 2026-12-25. | Maintainer decision (2026-12-25, gate 1 of `v1-requests-scrape-builder.md`): changed in its own issue, together with the unused and repeated code of the same file; no issue exists yet. Not tested here. | RECORDED |

Already owned elsewhere (not findings of this issue). State read on 2026-12-08: announce `port=0` is
accepted by the HTTP parser (draft spec merged through PR #3144; PR #3170 moves it to `open/` for
issue #3169), `numwant=-1` is rejected (PR #3146, merged; issue #3173), extra scrape info-hashes are dropped
without a response error (PR #3143, merged), the announce `ip` ADR is out of date against the code
(PR #3142, merged; PR #3176 moves it to `open/` for issue #3175), the inbound rejection counter
(PR #3148, merged), the empty `event=` value (PR #3167, open) and the malformed percent escapes (PR #3181,
open). Their outcomes are re-checked at the start of each slice.

## Bug-Fix Process

The issue as a whole is coverage and test-design work, not a known defect. A defect found is handed off
through the findings procedure and fixed in its own issue under the
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill, with its own regression test, real-artifact
reproduction and final recheck in its own `manual-verification-evidence.md`. No slice of this issue changes
production behavior.

## Regression Test Strategy

For each increment choose the smallest deterministic test that protects the package-owned behavior and
record it in the file's decision record. A test of a suspected defect is never added in its current
(wrong) form without a recorded maintainer decision: leave the behavior uncovered with the finding as
owner until the fix merges, then test the fixed behavior in the fix. A `quickcheck` failure that
shrinks to a defect is a finding, not a test to weaken. A test that guards a rule with several clauses
(for example the ADR byte-count rule) is proven per clause with a mutation, per `write-unit-test`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`, `DEFERRED`.

| ID | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1 | DONE | Coverage evidence and complete module inventory | [coverage-evidence.md](coverage-evidence.md): baseline, per-file uncovered groups, property candidacy, initial hypothesis for the 23 files. Delivered with this spec (S0). |
| T2 | DONE | Shared plan guidance | `test-refactor-plans/README.md`: two-phase sequence, guardrails, toolchain-pinned commands. First test slice (S1). |
| T3 | IN_PROGRESS | Process every ledger row through the per-file workflow | Each row ends in exactly one of: test added, no-change with reason, deferred with owner. |
| T4 | TODO | Bounded mutation assessment | `mutation-evidence.md`: configuration, survivors, reason for each unviable mutant. Slice S4. |
| T5 | TODO | Reconcile evidence and progress state | Ledger, records, slice table, acceptance rows and both EPIC coverage tables agree; grep for `status: proposed` and stray `TODO` labels in finished records. Slice S5. |
| T6 | TODO | Final verification, acceptance review, retrospective | Automatic checks, manual verification, acceptance review, the independent task review of the completed issue (`review-task` skill, reply files in `agent-replies/`), `implementation-retrospective.md` (or a log entry saying none was needed). Slice S5. |

After the last test-producing increment, stop for maintainer review before T4-T6 and the final PR.

## Pull-Request Slices

Each slice is one PR, merged before the next slice branch is cut from `develop`. Slicing is a proposal
for the maintainer's approval (Q6), ordered by risk: untrusted-input parsing first.

| Slice | Content | Ledger rows | Branch | PR | Status |
| --- | --- | --- | --- | --- | --- |
| S0 | This specification and the T1 evidence. After the issue exists, its row is added to the EPIC's subissue table and to its Package Coverage Tracking tables (the move to `docs/issues/open/` is `create-issue` step 4) | - | `1347-add-tests-http-protocol-spec`, then `3192-1347-add-tests-http-protocol-spec` (the move to `open/`) | #3161 (merged), then #3193 (merged) | DONE |
| S1 | T2, then the announce parsing path: `requests/announce.rs` (the parse side, `PeerIp`, `Event`, `Compact`, `NumberOfBytes`, the `failure reason` conversions), `query.rs`, `percent_encoding.rs`, and the decided F5 values as accepted (a leading `+`, leading zeros, `+` in an info-hash). Property tests: parsers never panic; percent round trip. | 1-3 | `3192-1347-add-tests-http-protocol-announce-parsing` | [#3300](https://github.com/torrust/torrust-tracker/pull/3300) (merged) | DONE |
| S2 | The scrape parser and the client-side request builders: `requests/scrape.rs` (cap, errors), `requests/scrape_builder.rs` (0 tests), `AnnounceBuilder` and `Display for Announce`. Property: announce round trip. | 1, 4-5 | `3192-1347-add-tests-http-protocol-scrape-and-builders` | [#3397](https://github.com/torrust/torrust-tracker/pull/3397) | IN_PROGRESS |
| S3 | Responses: `responses/announce/encoding.rs`, `deserialization.rs` and `data.rs`, `responses/scrape/*`, `responses/error.rs`. Property: compact encode and decode round trip, length law. | 6-12 | `3192-1347-add-tests-http-protocol-responses` | [To be assigned] | TODO |
| S4 | `services/peer_ip_resolver.rs`, no-change decisions for the covered and wiring files, then T4 (mutation); updates the EPIC tables with the interim figures | 13-15 | `3192-1347-add-tests-http-protocol-resolver` | [To be assigned] | TODO |
| S5 | Final review: reconciliation (T5), final verification and manual scenarios (T6), acceptance review, retrospective, the independent task review (`review-task` skill, `task-reviewer` agent) of the completed issue before this PR; updates the EPIC tables; `Closes #3192`. The spec moves to `docs/issues/closed/` in a separate `cleanup-completed-issues` PR after the issue closes. | - | `3192-1347-add-tests-http-protocol-final` | [To be assigned] | TODO |

Rules: S0 to S4 use `Related to #3192`; only S5 uses `Closes #3192`. Do not stack branches; keep at most
one implementation PR open. Titles follow the repository convention, for example
`test(http-protocol): [#3192] cover the announce query parser`. Each PR updates the ledger, the slice
table, the slice measurement in `coverage-evidence.md` and the EPIC "Latest" values. The manual scenarios
(M1, M2) and the mutation run happen once, in S4 and S5. Re-measure the baseline at the start of every slice.

## Commit Points

| Task | Change set | Policy |
| --- | --- | --- |
| Spec (S0) | This specification and evidence | One signed `docs(issues)` commit after approval, plus follow-ups recording the PR number and review fixes. |
| T3 | One source file: its decision record, tests and recorded coverage | One signed commit per completed file after the completed-file review. Never mix two source files. |
| Slice close | Measurement, EPIC update, records | One documentation commit per slice. |
| Review round | `docs/pr-reviews/pr-<PR>-review/PR-REVIEW.md` and fixes | Audit commit separate from fix commits, as `process-pr-review` requires. |

Conventional Commit messages, for example `test(http-protocol): cover the announce event parameter`;
all commits GPG signed. Cite commits in issue-local evidence by their unique subject, never by SHA,
until merged. If work stops mid-task, record `interruption-note.md` (next action, validation state,
uncommitted-work location) and remove it on resume.

## Per-File Workflow

T3 applies to every row, one file at a time, in the ledger order within a slice.

Each file has one decision record `test-refactor-plans/<file>.md` of about 40 lines: current state
(unit-only coverage, existing tests, hypothesis); review of existing tests (`clean` or `refactor`
with smells); uncovered lines grouped by behavior, each classified **unit**, **collaborator-owned**,
**finding**, or **unselected** (with the answer to "hard to test, owned elsewhere, or merely
unselected?"); the property-test decision; the design review of every added or changed test;
and results (before/after, mutation proofs). No-change rows share one record.

Each test-producing increment follows the `write-unit-test` skill: write the smallest behavior-focused
test, pass focused validation, then perform the design review and record its result in the decision
record before the next increment, the maintainer review and the commit. The review confirms that the
test exposes the one causal initial-state difference, that its fixture owns only incidental
mechanics, and that the production Act and an independently specified expected result stay visible;
it is enforced with the prose-first Arrange-Act-Assert comparison, and it judges helpers by
meaningful named actions, not caller count.

Two maintainer gates per file: approve the decision record before changing tests, then review the
completed result. Intra-file steps proceed without stopping unless the record flags a risk. Validation
per file: focused `cargo test -p torrust-tracker-http-protocol`, `cargo +nightly fmt --all -- --check`,
`git diff --check`, and the pre-commit gate; then re-run unit-only coverage and record before and after.

## Source File Ledger

States: `PENDING`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Unit-only lines are the baseline measurement.

| Order | Source module | Rank | Slice | Unit-only lines | Initial hypothesis | State |
| ---: | --- | ---: | --- | ---: | --- | --- |
| 1 | `v1/requests/announce.rs` (the whole file: the parse side in S1, `AnnounceBuilder` and `Display` in S2) | 1 | S1, S2 | 459 / 533 | Test candidate (74 lines); property candidate; findings F4, F5 | DONE |
| 2 | `v1/query.rs` | 1 | S1 | 155 / 155 | Review breadth (empty segments, `=` in a value, duplicates); property candidate (never panics); finding F5 | DONE |
| 3 | `percent_encoding.rs` | 1 | S1 | 49 / 49 | Review breadth; property candidate (round trip); finding F1 | DONE |
| 4 | `v1/requests/scrape.rs` | 1 | S2 | 98 / 103 | Test candidate (error conversion); breadth of the cap; owner of the over-cap policy is PR #3143 | DONE |
| 5 | `v1/requests/scrape_builder.rs` | 2 | S2 | 24 / 69 | Test candidate; property candidate (round trip) | DONE |
| 6 | `v1/responses/announce/encoding.rs` | 3 | S3 | 132 / 161 | Test candidate (IPv6, compact); property candidate; finding F2 | PENDING |
| 7 | `v1/responses/announce/deserialization.rs` | 3 | S3 | 0 / 19 | Test candidate; finding F3 | PENDING |
| 8 | `v1/responses/announce/data.rs` | 3 | S3 | 7 / 13 | Test candidate (`AnnouncePolicy::default`) | PENDING |
| 9 | `v1/responses/scrape/encoding.rs` | 3 | S3 | 67 / 67 | No change; review test breadth | PENDING |
| 10 | `v1/responses/scrape/deserialization.rs` | 3 | S3 | 0 / 81 | Test candidate | PENDING |
| 11 | `v1/responses/scrape/data.rs` | 3 | S3 | 6 / 6 | No change | PENDING |
| 12 | `v1/responses/error.rs` | 3 | S3 | 67 / 72 | Test candidate (one conversion) | PENDING |
| 13 | `v1/services/peer_ip_resolver.rs` | 4 | S4 | 118 / 133 | Test candidate (accessors, `bool` conversions) | PENDING |
| 14 | `v1/echo.rs` and `test_helpers.rs` | 5 | S4 | 26 / 26 and 13 / 13 | No change; style review; optional property | PENDING |
| 15 | `lib.rs`, `v1/auth.rs` and the 6 `mod.rs` files | 5 | S4 | no executable entries | Wiring only; `auth.rs` is an error enum (messages are tested in `http-core`) | PENDING |

The 15 rows cover every `.rs` file under `packages/http-protocol/src/` (23 files), each once.

## Progress Tracking

### Workflow Checkpoints

- [x] Read EPIC #1347, the subissue guidelines, the `create-issue` workflow, the closed specs of #2824,
      #2902 and #1349, and the ADR on malformed inbound values.
- [x] Clean baseline coverage measured and the complete module inventory recorded (T1).
- [x] Specification and slicing reviewed and approved by the maintainer (PR #3161, ACK on `108497b6e`).
- [x] GitHub issue created (#3192). Linking it as a subissue of #1347 needs the maintainer (the bot account gets 404 from the sub-issues API).
- [x] Spec-only PR (S0) merged before implementation (PR #3161, merge commit `5a4e51ff0`).
- [ ] Every ledger row `DONE` with a decision record, merged through its slice.
- [ ] Maintainer review after the final test-producing increment.
- [ ] Automatic verification with toolchain-qualified evidence.
- [ ] Manual verification in `manual-verification-evidence.md`.
- [ ] Bounded mutation assessment in `mutation-evidence.md`.
- [ ] Independent task review of the completed issue before the final PR (`create-issue` requires it), with its reply files in `agent-replies/`.
- [ ] Acceptance criteria and implementation retrospective.
- [ ] Issue closed (by the S5 PR); spec moved to `docs/issues/closed/` (separate PR after the close).

### Progress Log

- 2026-12-03 13:30 UTC - Claude Code (Sonnet 5.5) - Draft written; baseline measured at `939c3dd79` (unit-only and aggregate 1,221 / 1,500 lines, 81.40%); six findings recorded (F1, F2, F4 and F5 probed with a throwaway test, not committed; F3 and F6 read from the code); waiting for the maintainer's answers to the open design questions.
- 2026-12-08 19:14 UTC - Claude Code (Sonnet 5.5) - The maintainer answered Q1 to Q7 (see the table). Follow-ups handed to their own sessions: F1 (bug spec PR #3181), F2 with F3 (`f2-compact-decode`), the duplicate parameters of F5 (`f5-duplicate-params`); F4 is owned by PR #3167. PR #3161 review round 1 (da2ce7, six findings, audit in `docs/pr-reviews/pr-3161-review/PR-REVIEW.md`) was fixed before these answers.

- 2026-12-09 16:11 UTC - Claude Code (Opus 5.5) - PR #3161 merged (`5a4e51ff0`) after review rounds 2 and 3 (CodeRabbit, F7 to F13, audit in `docs/pr-reviews/pr-3161-review/PR-REVIEW.md`) and the maintainer's ACK on `108497b6e`. Created GitHub issue #3192 and moved the spec from `docs/issues/drafts/1347-add-tests-http-protocol/` to `docs/issues/open/3192-1347-add-tests-http-protocol/`; updated `status` (planned), `github-issue`, `spec-path`, `branch`, the checkpoints, the slice table and the `<n>` placeholders. Added the EPIC row and the Remaining Package Needs note. The issue's Type (Task) and its sub-issue link under #1347 need the maintainer.
- 2026-12-09 18:47 UTC - Claude Code (Opus 5.5) - PR #3193 merged (`789a8c815`); S0 is done. Slice S1 started on `3192-1347-add-tests-http-protocol-announce-parsing`. Re-measured unit-only coverage at `789a8c815`: unchanged (1,221 / 1,500 lines). Re-checked the owner specs: #3181 merged (issue #3198), #3167 merged (issue #3187, decision B), #3182 and #3183 still open as draft spec PRs. Wrote T2 (`test-refactor-plans/README.md`) and the decision record for ledger row 1 (`v1-requests-announce.md`); it now waits for the maintainer (gate 1).
- 2026-12-14 11:47 UTC - Claude Code (Opus 5.5) - The maintainer approved the `v1-requests-announce.md` record (gate 1) with the seven renames. Rebased S1 on `torrust/develop` `8d788161f` (487 commits; #3187, #3198, #3173 and #3169 had merged). Applied the parse side: 20 tests added or tightened, every planned parse-side line covered, 11 mutants killed (two of them survive the old `is_err()` tests). Deviations, recorded in the record: `numwant` gets the F5 cases because #3173 is closed, and the never-panics property is not added to this file because #3198 left its parse path with no panic site; the property moves to the `query.rs` and `percent_encoding.rs` records. Waiting for the completed-file review (gate 2).
- 2026-12-14 19:12 UTC - Claude Code (Opus 5.5) - The maintainer approved the completed parse side of `v1/requests/announce.rs` (gate 2); committed as its per-file commit. Next: the `query.rs` record (ledger row 2).
- 2026-12-14 19:16 UTC - Claude Code (Opus 5.5) - Rebased S1 on `torrust/develop` `3cdbe509a` (#3234, repeated params, merged; 215 unit tests pass). Wrote the `v1-query.md` record (ledger row 2); it waits for gate 1 with two questions: a new finding F7 (an empty query segment such as a trailing `&` refuses the whole request with an empty echo) and whether to keep the never-panics property as the fuzz substitute when no mutant survives the examples.
- 2026-12-14 20:12 UTC - Claude Code (Opus 5.5) - The maintainer approved the `v1-query.md` record (gate 1) with both recommendations: F7 is handed off to its own draft spec (separate session `f7-empty-segments`), and the never-panics property is added as the fuzz substitute. Applied: the `is_err()` and `||` tests tightened, an empty-value test, the property (with `quickcheck` and `quickcheck_macros` as new dev-dependencies), 6 renames; 4 mutants run, one survives the old tests only. Waiting for the completed-file review (gate 2).
- 2026-12-15 07:31 UTC - Claude Code (Opus 5.5) - The maintainer approved the completed `v1/query.rs` result (gate 2); committed as its per-file commit. F7 stays with its draft spec PR #3288. Next: the `percent_encoding.rs` record (ledger row 3).
- 2026-12-15 07:41 UTC - Claude Code (Opus 5.5) - Wrote the `percent-encoding.md` record (ledger row 3); it waits for gate 1 with three questions: replace the planned `quickcheck` round trip by two exhaustive tests over all 256 byte values (the encoding is per byte and the round trip alone misses an encoder that leaves `&`, `#`, `=` or `+` raw); pin `+` as the byte `0x2b` in a peer id (a mutant that reads it as a space survives the whole package); pin the encoder's escape set. Measured on a discarded prototype: 16 mutants, three (`NotEnoughBytes` count, `TooManyBytes` count, `+` in a peer id) survive the whole package today.
- 2026-12-15 14:07 UTC - Claude Code (Opus 5.5) - The maintainer approved the `percent-encoding.md` record (gate 1) with all three recommendations. Applied: the two `is_err()` tests became length `rstest`s that assert the variant and the peer id's `actual` count, `+` is pinned as `0x2b` in both decoders, and two exhaustive tests cover every byte value (round trip; the encoder's escape set). No `quickcheck` property in this file, no dependency change. 16 mutants run: all killed but one equivalent; three that survived the whole package are now killed. Waiting for the completed-file review (gate 2).
- 2026-12-15 14:10 UTC - Claude Code (Opus 5.5) - The maintainer approved the completed `percent_encoding.rs` result (gate 2); committed as its per-file commit. Ledger rows 1 (parse side), 2 and 3 are done. Next: close slice S1 (measurement, EPIC and slice tables), push and open the S1 PR.
- 2026-12-15 17:16 UTC - Claude Code (Opus 5.5) - Closed slice S1. Rebased on `torrust/develop` and re-measured: unit-only (= aggregate) lines 88.14% (1,724 / 1,956), regions 88.92%, functions 85.48%, 224 unit tests (baseline 81.40%, 81.48%, 78.07%, 97 tests). `coverage-evidence.md` and both EPIC coverage tables carry the values. Next: push and open the S1 PR.
- 2026-12-15 17:22 UTC - Claude Code (Opus 5.5) - Opened the S1 PR #3300 (`test(http-protocol): [#3192] cover the announce query parser`) from the pushed branch, rebased on `torrust/develop`. The review loop follows.
- 2026-12-15 19:53 UTC - Claude Code (Opus 5.5) - PR #3300 review round 1: CodeRabbit found that the never-panics generator could not produce characters outside its fixed pieces (`review-finding:pr-3300-f1`). Checking it showed that it also almost never reached the parsers of the announce params. The generator now covers both, shown with planted panics in `v1-query.md`. Re-measured S1: lines 88.29% (1,749 / 1,981), regions 89.04%, functions 85.71%, 224 unit tests; these replace the 17:16 UTC figures in `coverage-evidence.md` and both EPIC tables.
- 2026-12-15 21:33 UTC - Claude Code (Opus 5.5) - The maintainer approved two process rules in this issue's implementation session on 2026-12-15 ("Yes, add them"), after the commit that records the PR number was held back to keep his `ACK` valid: `AGENTS.md` now says to choose the right option before the fast one, and the `open-pull-request` and `process-pr-review` skills say to push the PR number right after opening and never to hold back a commit to protect an `ACK`. They ride along in PR #3300, in their own commit.
- 2026-12-22 17:51 UTC - Claude Code (Opus 5.6) - PR #3300 review round 2: `da2ce7` approved the previous head on 2026-12-17 with 12 findings (audit in `docs/pr-reviews/pr-3300-review/PR-REVIEW.md`). Rebased on `torrust/develop` to resolve a conflict in the `open-pull-request` skill. Correction to the entries of 2026-12-15 07:41 and 14:07 UTC: at least four mutants of `percent_encoding.rs` survived the old tests of the whole package, not three (P2, the encoder that leaves `+` unescaped, was not counted). The info-hash length tests now assert too short or too long, and the malformed-query `failure reason` test no longer pins the text that finding F7 changes. Added `lessons.md`; refreshed the ownership list. Re-measured S1: lines 88.32% (1,755 / 1,987), regions 89.08%, functions 85.76%, 224 unit tests; these replace the 2026-12-15 19:53 UTC figures.
- 2026-12-22 20:02 UTC - Claude Code (Opus 5.6) - PR #3300 review round 3: `da2ce7` approved again with four findings (F14 to F17 in the audit). Addition to the previous entry: round 2 also added a sentence to the new `AGENTS.md` rule, on a suggestion of `da2ce7` and without the maintainer's approval, saying that recorded decisions which already weigh the pipeline cost still stand. The maintainer approved the clearer wording of `da2ce7` in this issue's implementation session on 2026-12-22 ("Yes, hold and push"): only decisions the maintainer has recorded count. The two replaced tests are marked in their records, and the ownership list names the two older tests that assert the `InvalidParam` text.
- 2026-12-22 20:55 UTC - Claude Code (Opus 5.6) - PR #3300 review round 5: `da2ce7` approved with three small findings (F19 to F21 in the audit). Addition to the previous entry, for the quoted approval: the question put to the maintainer was "Hold the merge of PR 3300 so I can push da2ce7's wording and the last fixes?", asked after both wordings of the sentence were shown to him in full. "Hold" is the merge, not a commit.
- 2026-12-23 10:45 UTC - Claude Code (Opus 5.6) - PR #3300 merged (`e0535df38`); S1 is done. Slice S2 started on `3192-1347-add-tests-http-protocol-scrape-and-builders`. Re-measured unit-only coverage at `e0535df38`: unchanged (1,755 / 1,987 lines, 224 unit tests). Re-checked the owners: nothing changed since 2026-12-22. Wrote the `v1-requests-scrape.md` record (ledger row 4); it waits for gate 1 with one question, the untested use of `echo` in the messages of `announce.rs`.
- 2026-12-25 12:51 UTC - Claude Code (Opus 5.6) - The maintainer approved the `v1-requests-scrape.md` record (gate 1), with the extra `echo` test for `announce.rs`. Rebased S2 on `torrust/develop` `bd8aebd13` (no change in the package). Applied the `scrape.rs` tests: 227 unit tests, `scrape.rs` 186 / 186 lines, and the four mutants that survived are killed. The file waits for the completed-file review (gate 2).
- 2026-12-25 12:54 UTC - Claude Code (Opus 5.6) - The maintainer approved the completed `scrape.rs` result (gate 2); committed as its per-file commit. Ledger row 4 is done. Next: the record of `scrape_builder.rs` (ledger row 5).
- 2026-12-25 12:56 UTC - Claude Code (Opus 5.6) - Wrote the `v1-requests-scrape-builder.md` record (ledger row 5). Six of ten mutants survive the existing tests. It waits for gate 1 with two questions: a new finding F8 (`QueryBuilder::default()` holds a made-up info-hash that `add_info_hash` keeps) and unused or repeated code.
- 2026-12-25 19:44 UTC - Claude Code (Opus 5.6) - The maintainer approved the `v1-requests-scrape-builder.md` record (gate 1, "Approve plan") with both recommendations: F8 goes to the findings register and `lessons.md` for its own issue, with the unused setter and the repeated conversion loop. Applied: seven tests, no production change; 234 unit tests pass, `scrape_builder.rs` 109 / 112 lines, nine of ten mutants killed (the tenth is the unused setter). It waits for gate 2.
- 2026-12-25 20:07 UTC - Claude Code (Opus 5.6) - The maintainer approved the completed `scrape_builder.rs` result (gate 2, "Approve scrape_builder"); committed as its per-file commit. Ledger row 5 is done. Next: the S2 part of the `announce.rs` record (ledger row 1).
- 2026-12-25 20:14 UTC - Claude Code (Opus 5.6) - Wrote the client-side section of the `v1-requests-announce.md` record (ledger row 1, S2 part). The existing tests kill one of 23 mutants; a throwaway draft of the planned tests kills all. It waits for gate 1 with one question (the default values of the builder).
- 2026-12-25 21:04 UTC - Claude Code (Opus 5.6) - The maintainer approved the client side of the `v1-requests-announce.md` record (gate 1, "Approve plan"); the default values of the builder are not pinned. Applied: 14 test cases, one of them the round-trip property, no production change; 248 unit tests pass, `announce.rs` 712 / 714 lines, all 23 mutants killed. It waits for gate 2.
- 2026-12-25 21:06 UTC - Claude Code (Opus 5.6) - The maintainer approved the completed client side of `announce.rs` (gate 2, "Approve announce.rs"); committed as its per-file commit. Ledger row 1 is done, and with it every file of S2. Next: close the slice and open its PR.
- 2026-12-25 21:07 UTC - Claude Code (Opus 5.6) - Closed slice S2: re-measured from a clean workspace, unit-only (= aggregate) lines 94.07% (2,000 / 2,126), regions 94.61%, functions 93.21%, 248 unit tests. The coverage evidence and both EPIC tables carry the values. Next: the S2 PR.
- 2026-12-28 17:51 UTC - Claude Code (Opus 5.6) - Rebased S2 on `torrust/develop` (no change in the package; 248 unit tests pass) and opened its PR #3397.

## Open Design Questions

Each has a recommendation; the maintainer decides.

| ID | Question | Maintainer decision (2026-12-08) |
| --- | --- | --- |
| Q1 | Is `quickcheck` (already used by four packages) the property-test crate for this package? | ANSWERED: yes, `quickcheck` by default for consistency. `proptest` may be used for a seam where it makes the test clearly more expressive, readable, simpler or maintainable, with the reason recorded in that file's decision record; a second dev-only test library is not a security or binary-size concern. |
| Q2 | Add continuous fuzzing (`cargo-fuzz` targets for `Query`, `Announce` and `Scrape` parsing)? | ANSWERED: no fuzzing in this issue. The never-panics properties stand in; any later fuzzing is a separate issue (best target: the HTTP request path end to end). |
| Q3 | F1, F4 and F5 are policy questions under the ADR: how are they handled, and may a test pin the current behavior meanwhile? | ANSWERED: F1 is its own bug issue, first, in a separate session (PR #3181). F4 is owned by PR #3167. F5: duplicate parameters become one small issue in a separate session that this session no longer owns; a leading `+` and leading zeros are accepted as is. Consequence for the tests: the decided F5 values (a leading `+`, leading zeros, `+` in an info-hash as the byte `0x2b`) are tested as accepted in S1, because a recorded decision now owns them; no test pins F1 to F4 or duplicate parameters until their owners decide. |
| Q4 | F2 and F3 (client-side compact peer decoding) in one low-priority follow-up? | ANSWERED: yes, one low-priority issue in a separate session (`f2-compact-decode`). |
| Q5 | The client-side builders and deserializers live in the protocol crate and are used by `tracker-client`. Test them as the public client API of this package? | ANSWERED: yes, test them as client API and keep them where they are. Whether the client half belongs in `http-protocol`, and whether the test-only items (`QueryBuilder`, `ResponseBuilder`, `Response::with_one_file`) get a `testing` feature, is a package-boundary question for the EPIC #1669 coordinator (note in the shared notes folder, `http-protocol-client-api-boundary-for-1669.md`). |
| Q6 | Is the six-slice plan (S0 to S5, ordered by risk) right? | ANSWERED: keep six slices. |
| Q7 | Do the specs that own `ip`, the scrape cap, `port=0`, `numwant`, the rejection counter, the empty `event=` and the percent escapes keep ownership, so this issue never pins them? | ANSWERED: yes, they keep ownership. |

## Acceptance Criteria

- [ ] AC1: Complete per-file inventory with unit-only coverage, property candidacy and hypothesis.
- [ ] AC2: Every row ends in test-added, no-change-with-reason, or deferred-with-owner, with its
      decision record and recorded coverage.
- [ ] AC3: Clean, reproducible unit-only and aggregate coverage evidence with toolchain-qualified results.
- [ ] AC4: Every highest-risk and high objective is protected by a unit test or has a recorded owner;
      no parser input in the property tests makes a parser panic.
- [ ] AC5: No-change and deferral decisions enumerate their uncovered lines with per-group reasons.
- [ ] AC6: Each added or changed test has a recorded prose-first AAA review.
- [ ] AC7: Bounded mutation assessment completed, with no score target or CI gate.
- [ ] AC8: Reconciliation confirms records, evidence, slice table and the EPIC tables agree.
- [ ] AC9: Every finding needing a production change has a draft spec, a log entry and a `lessons.md`
      row, and no test pins its reported behavior without a recorded maintainer decision.
- [ ] AC10: Merged through the planned slices; only the last PR closes the issue.
- [ ] AC11: `cargo +nightly fmt --all -- --check`, `linter all`, `cargo machete --with-metadata` and
      `cargo test -p torrust-tracker-http-protocol` pass.
- [ ] AC12: Manual verification executed and recorded.

## Verification Plan

### Automatic Checks

- `cargo llvm-cov clean --workspace`, then
  `cargo llvm-cov -p torrust-tracker-http-protocol --all-features --lib --json --output-path .tmp/http-protocol-coverage/unit.json`
  and the same without `--lib` for the aggregate (stable Rust)
- `cargo test -p torrust-tracker-http-protocol` (stable Rust; includes the doctests)
- `cargo +nightly fmt --all -- --check` (nightly rustfmt; the bare stable command is not valid evidence)
- `cargo machete --with-metadata`
- `linter all`
- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh --format=json`
- Pre-push checks before each slice PR.

Every evidence row names the toolchain that produced it. Raw JSON stays in git-ignored `.tmp/`.

### Manual Verification

Human-oriented interaction with the built tracker, run once at the end with an isolated configuration
(automated tests never satisfy it):

| ID | Scenario | Steps | Expected | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Malformed announces get a client-readable rejection | Start the tracker with a minimal configuration; send announces with a bad `port`, a short `info_hash`, a negative `left`, an unknown `event` and no query (for example with `curl`); read each bencoded `failure reason`. | Each reply is a bencoded `failure reason` with the current text, read from `ParseAnnounceQueryError` on 2026-12-09 (`<v>` is the echoed value; re-read the code when M1 runs, since #3181 may change the `info_hash` case): bad `port` `Invalid announce request: invalid param value <v> for port`; short `info_hash` `Invalid announce request: invalid param value <v> for info_hash: it must percent-decode to exactly 20 bytes`; negative `left` `Invalid announce request: invalid param value <v> for left`; unknown `event` `Invalid announce request: invalid param value <v> for event`; no query `Invalid announce request: missing query params for announce request: the URL has no query string`. No reply carries a source path or a panic, and the tracker keeps serving. | TODO | `manual-verification-evidence.md` |
| M2 | A well-formed announce and scrape still work | Announce one seeder and one leecher with `tracker_client`, then scrape and request a compact response. | Counts and the compact peer list match the announces. | TODO | `manual-verification-evidence.md` |

### Acceptance Verification

Reviewed against observed behavior after the last slice, before the issue is closed.

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | TODO | Inventory and T1 hypotheses in `coverage-evidence.md`. |
| AC2 | TODO | Ledger rows and the records in `test-refactor-plans/`. |
| AC3 | TODO | `coverage-evidence.md`, final measurement. |
| AC4 | TODO | Records for the rank 1 and 2 files and the property tests. |
| AC5 | TODO | No-change records. |
| AC6 | TODO | AAA tables in the records. |
| AC7 | TODO | `mutation-evidence.md`. |
| AC8 | TODO | T5 reconciliation. |
| AC9 | TODO | Findings Register with owners and `lessons.md`. |
| AC10 | TODO | The slice table. |
| AC11 | TODO | Automatic checks. |
| AC12 | TODO | `manual-verification-evidence.md`. |

## Risks and Trade-offs

- A test of a suspected defect would pin wrong behavior; mitigate with the findings procedure and by
  leaving F1 to F4 and duplicate parameters untested until their owners decide (handed off on
  2026-12-08); the F5 values decided as accepted are tested as accepted.
- `derive`-only and declaration lines count as uncovered but carry no decision; test documented
  behavior, not line totals.
- A property test can be slow or flaky; mitigate by a fixed case count and no I/O. `quickcheck` 1.1.0
  (the locked version) prints the shrunk failing arguments, not a seed, so a failure cannot be replayed
  from its output: the shrunk input is recorded in the decision record and added as a unit test.
- The specs that own the ADR inventory fields (#3142 and #3176, #3143, #3144 and #3170, #3146, #3148,
  #3167, #3181) may change parser behavior while this work proceeds; mitigate by re-measuring and re-checking those rows at the start of
  every slice.
- `quickcheck` is a new dev-dependency; mitigate by requiring a recorded justification per seam.
- `develop` moves under the work; mitigate by re-measuring at every slice start.

## Implementation Completion Review

After implementation, compare the result with this specification and create
`implementation-retrospective.md` if there were material discoveries or deviations; otherwise add a
progress-log entry saying none was needed.

## References

- Parent EPIC: https://github.com/torrust/torrust-tracker/issues/1347
- Template sub-issues: #2824, #2902, #1349 (`docs/issues/closed/`)
- Package: `packages/http-protocol/`
- ADR: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- BEP 3 (<https://www.bittorrent.org/beps/bep_0003.html>) and BEP 23 (<https://www.bittorrent.org/beps/bep_0023.html>)
