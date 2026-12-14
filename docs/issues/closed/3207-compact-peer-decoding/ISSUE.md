---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p3
epic: null
github-issue: 3207
spec-path: docs/issues/closed/3207-compact-peer-decoding/ISSUE.md
branch: "3207-compact-peer-decoding"
related-pr: 3238
last-updated-utc: "2026-12-11 21:10"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/issues/open/3192-1347-add-tests-http-protocol/ISSUE.md
    - packages/http-protocol/src/v1/responses/announce/encoding.rs
    - packages/http-protocol/src/v1/responses/announce/deserialization.rs
    - console/tracker-client/src/console/clients/unified/http.rs
---

<!-- skill-link: create-issue -->

# Issue #3207 - Decode compact announce responses without panicking or losing IPv6 peers

## Goal

A client library that decodes a compact announce response (BEP 23, BEP 7) never panics on a short
peer entry, reports a malformed `peers` or `peers6` string as a typed error, and returns every
IPv4 and IPv6 peer the tracker sent.

## Background

This is a follow-up of the [`http-protocol` package tests
spec](../../open/3192-1347-add-tests-http-protocol/ISSUE.md) (issue #3192, EPIC #1347, first drafted in [PR #3161](https://github.com/torrust/torrust-tracker/pull/3161)), which recorded two findings, F2 and
F3, in its Findings Register. The maintainer decided on 2026-12-08 that they become one low-priority
issue, filed after the F1 bug (a separate session). The tests issue tests the response encoders and
deserializers in its slice S3 and leaves these two behaviors untested until this issue decides them.

Both defects are client-side, in `packages/http-protocol/src/v1/responses/announce/`. The tracker
server does not call this code on network input.

**F2: `CompactPeer::new_from_bytes` (`encoding.rs`) panics or guesses.** It is a public `const fn`
that takes `&[u8]`. If the slice has exactly 18 bytes it decodes IPv6; every other length is decoded
as IPv4 by indexing `bytes[0..6]`. So a slice shorter than 6 bytes panics with `index out of bounds`
(lengths 0 and 5 observed), and a slice of 7 to 17 or 19 or more bytes silently decodes the first 6
bytes and ignores the rest. The one caller in the workspace (`DeserializedCompactParsed::from`)
chunks by 6 first, so no input reaches the panic today. The panic is a latent defect of a public API:
the next caller that passes a slice of unchecked length, such as an I2P-sized entry from the
[I2P design discussion](../../../discussions/2491-i2p-peer-support/20261008-i2p-peer-support-design/review-pass-1.md),
gets a panic or a wrong peer.

**F3: `DeserializedCompactParsed::from(DeserializedCompact)` (`deserialization.rs`) drops data.** It
splits `peers` with `as_chunks::<6>()` and throws the remainder away (`let (peer_chunks, _) = ...`),
and it never reads `peers6`, although `DeserializedCompact` deserializes that field (BEP 7). A client
that decodes a compact response through this type loses every IPv6 peer without an error, and loses
the trailing bytes of a `peers` string whose length is not a multiple of 6.

The step-by-step observation of both is in
[`manual-verification-evidence.md`](manual-verification-evidence.md), section V1:

1. F2: call `CompactPeer::new_from_bytes(&[1; 5])` (or an empty slice): the call panics. With 7, 17
   or 19 bytes it returns an IPv4 peer built from the first 6 bytes.
2. F3: build a `DeserializedCompact` with one IPv4 peer, 3 stray bytes after it, and one IPv6 peer in
   `peers6`; convert it with `DeserializedCompactParsed::from`: the result has the IPv4 peer only.

Contract violated: [BEP 23](https://www.bittorrent.org/beps/bep_0023.html) (`peers` is a string of
6-byte entries), [BEP 7](https://www.bittorrent.org/beps/bep_0007.html) (`peers6` is a string of
18-byte entries), and the repository's
[ADR on malformed protocol values](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md):
rule 6 (implement the public specification strictly; refuse at the first project-owned type), rule 8
(`*-protocol` packages strictly implement the BEPs) and rule 9 (protect invariants with constructors
or types, not by trusting callers).

Impact: F3 is silent data loss in a public client-side API; F2 is a latent panic. Nothing wrong is
observable in the tracker today. The consumers found by code reading are:

- `packages/axum-http-server/tests/server/asserts.rs` (`assert_compact_announce_response`) is the
  only caller of `DeserializedCompactParsed::from`. Because of F3 its contract tests cannot assert
  IPv6 peers in a compact response.
- `console/tracker-client` (`unified/http.rs`, `announce_command`) deserializes `DeserializedCompact`
  and prints it as JSON, with `peers` and `peers6` as raw byte arrays. It never calls the parsed
  conversion, so it does not lose peers, but it does not show addresses either.
- The checker (`console/tracker-client/.../checker/checks/http.rs`) only decodes `DeserializedNormal`.
- `packages/tracker-client` does not use these types.

Classification: **bug** (F3 loses data, F2 is a latent panic in a public API), priority **p3**
(client-side, nothing reaches it from the network in the tracker).

## Design Decisions

The maintainer answered the five questions on 2026-12-09. Nothing is implemented until this spec PR
merges.

| ID  | Question | Decision | Options not taken |
| --- | -------- | -------- | ----------------- |
| Q1  | How does `CompactPeer` stop panicking (F2)? | Replace `new_from_bytes` with two constructors on fixed-size arrays, `from_ipv4_bytes(&[u8; 6])` and `from_ipv6_bytes(&[u8; 18])`, so a wrong length does not compile (ADR rule 9). The decoder gets the arrays from `as_chunks`. `new_from_bytes` is removed (breaking change to a public `0.x` API; see Risks). | `Result` with a typed error on a slice; both arrays and `TryFrom<&[u8]>` (add it only if a caller holding a slice appears). |
| Q2  | Does the client decode `peers6` (BEP 7)? | Yes. | Leaving IPv6 raw-only and documenting it. |
| Q3  | Shape of the parsed result. | One `peers: CompactPeerList` that holds `CompactPeer::V4` and `CompactPeer::V6` entries: the IPv4 peers in wire order, then the IPv6 peers in wire order. | A separate `peers6: CompactPeerList` field. |
| Q4  | What happens to a trailing partial entry (`peers` length not a multiple of 6, `peers6` not a multiple of 18)? | Reject it. The conversion becomes `TryFrom<DeserializedCompact> for DeserializedCompactParsed` with a typed error that names the field, its length and the entry size (no `anyhow`, no panic). ADR rules 1 and 6; no client-side evidence asks for tolerance (rule 3). | Dropping the remainder, as today. |
| Q5  | What do the checker and the clients show? | The `tracker-client` HTTP announce command prints decoded peers for a compact response, in this issue. The checker does not change (it only decodes non-compact responses). The test helper in `axum-http-server` is updated for the new `TryFrom` and gains IPv6 assertions. | No change to the CLI; a separate follow-up issue. |

### Q5 detail: `tracker-client` output for a compact response

Proposed by the agent from the decision above; the maintainer confirms it by approving this spec.

Today `tracker_client http announce ... --compact 1` prints the raw `DeserializedCompact`:
`"peers"` and `"peers6"` are JSON arrays of byte values. After this issue it prints:

```json
{
  "complete": 1,
  "incomplete": 0,
  "interval": 120,
  "min interval": 120,
  "peers": ["126.0.0.1:8080", "[2001:db8::1]:8081"]
}
```

- `peers` is a list of socket-address strings, IPv4 first and then IPv6 (the Q3 order), with IPv6 in
  bracket form. The UDP announce command of the same tool already prints peers as `ip:port` strings.
- There is no `peers6` key: the list is the merged one.
- The other keys keep their names and values, so the only change to the output contract is the type
  of `peers` (and the removal of `peers6`) for compact responses. The non-compact output does not
  change.
- A compact response with a trailing partial entry (Q4) makes the command fail: it writes a
  diagnostic record to stderr with the typed error text and exits non-zero, like the existing
  `unrecognized_response` path. It does not print a shortened list.
- The serializable type lives in `console/tracker-client` (a DTO next to the command, as the UDP
  responses have); the protocol package does not gain a JSON shape.

## Scope

### In Scope

- Replace `CompactPeer::new_from_bytes` per Q1 (F2), in `encoding.rs`.
- Decode `peers6` and refuse a trailing partial entry per Q2 to Q4 (F3), in `deserialization.rs`,
  with a typed error enum.
- Update the one caller (`assert_compact_announce_response` in `axum-http-server` tests) and add an
  IPv6 compact contract assertion there if the existing test setup allows it without new fixtures.
- Print decoded peers in the `tracker-client` HTTP announce command for compact responses (Q5), with
  its unit tests and the `console/tracker-client/README.md` example.
- A minimal read accessor on `CompactPeerList` (its field is private), which the CLI needs to list
  the peers.
- Unit tests for both behaviors in the `http-protocol` package (regression tests, see below), and
  documentation of the new public items.

### Out of Scope

- The F1 bug and the other findings (F4 to F6) of the tests spec; the tests issue itself (#3192).
- Decoding of 32-byte I2P entries in a compact response (see the I2P discussion linked above).
- Changing the encoder side (`Compact` to bencode), which already writes `peers` and `peers6`.
- The checker (`tracker_checker`): it requests and decodes non-compact responses only.
- The non-compact output of `tracker-client` and its UDP commands.
- Any server-side behavior: no network input reaches this code in the tracker.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (rules 1, 6, 8, 9); `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md`.
- ADRs to create: None known. A client-side tolerance would be one row in the first ADR's register;
  none is proposed.

## Design and Ownership Review

Not applicable: no child processes, asynchronous I/O, network readiness, resource cleanup or test
fixtures are involved.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. **Analysis (done).** Causal seams: `CompactPeer::new_from_bytes` (`encoding.rs`) trusts the slice
   length; `DeserializedCompactParsed::from` (`deserialization.rs`) ignores `peers6` and the remainder.
   Hypothesis: both come from the type consolidation of #1965, which added `peers6` to
   `DeserializedCompact` without reading it and reused the server-side enum for decoding.
2. **Reproduction (done, Reproduced).** A throwaway test against the public API on `develop` at
   `eb9439295` shows the panic (lengths 0 and 5) and the lost IPv6 peer; recorded in
   [`manual-verification-evidence.md`](manual-verification-evidence.md) V1. The tracker binary cannot
   show it (no network input reaches this code), so a test at the public API is the real artifact.
3. **Regression-test boundary.** Unit tests, see below.
4. **Red evidence.** Before the fix, the one test the old API can express, seen failing; after the
   fix, two mutate-then-restore runs (see the Regression Test Strategy). All recorded in V2.
5. **Fix.** Smallest change that applies Q1 to Q4.
6. **Green and recheck.** Rerun the tests, then repeat V1 like-for-like after the last production
   change, including changes made to answer review findings (V3).

## Regression Test Strategy

Unit tests at the causal seams, in the files under test, because both defects are pure functions of
their input bytes and need no server:

- `encoding.rs`: the constructors from Q1. Cases: a valid IPv4 entry and a valid IPv6 entry decode to
  the expected address and port; a slice of another length cannot be
  passed, which the signature guarantees (no run-time test).
- `deserialization.rs`: `peers` with two IPv4 entries and `peers6` with one IPv6 entry decode to all
  three peers in the order chosen in Q3; a trailing partial entry in `peers` (length 7) and in
  `peers6` (length 19) returns the typed error that names the field; empty `peers` and `peers6`
  decode to an empty list; a response with no `peers6` key still decodes (the field defaults to
  empty).

A higher-level test is not needed for the defect: the unit tests fail for it and pass for the fix,
and the `axum-http-server` contract test is only a consumer. The CLI change of Q5 is new behavior,
not the regression: it gets its own unit tests in `console/tracker-client` (the DTO conversion to
address strings for IPv4 and IPv6, and the error for a partial entry).

Red proof, in two parts, because most of the new tests cannot compile against the old API (the Q1
constructors and the Q4 `TryFrom` and its error type do not exist yet):

- **Before the fix (T2).** Only what the old API can express: one test that converts a
  `DeserializedCompact` holding an IPv4 entry in `peers` and an IPv6 entry in `peers6` with the
  existing `DeserializedCompactParsed::from` and expects both peers. It fails on the old code (the
  IPv6 peer is missing). Its code and its failing output are recorded in V2; the test is committed
  in T4, not while it fails. The F2 panic has no maintained test
  before the fix, because the fix removes the function; its pre-fix evidence is the V1 probe.
- **After the fix (T6).** The mutate-then-restore method from `write-unit-test`, on the fixed code:
  remove the `peers6` decoding and observe the IPv6 test fail; remove the remainder check and observe
  the two partial-entry tests fail; restore the production file each time without staging the
  mutation. The failing outputs are recorded in V2 next to the pre-fix run.

The green run and the final recheck go to V3 in `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T0  | DONE   | Analyse and reproduce F2 and F3 | `manual-verification-evidence.md` V1, outcome Reproduced. |
| T1  | DONE   | Maintainer answers Q1 to Q5 | Answered 2026-12-09; recorded in Design Decisions. |
| T2  | DONE   | Write the pre-fix regression test and record the red run | The one test the old API can express (IPv4 and IPv6 entries through `DeserializedCompactParsed::from`, both peers expected), run against the old code; its code, verbatim, and its failing output in V2. The failing test itself is not committed here: it enters the tree in T4, where it passes. Depends on T1. |
| T3  | DONE   | Fix F2 in `encoding.rs` | `from_ipv4_bytes(&[u8; 6])` and `from_ipv6_bytes(&[u8; 18])` added with their unit tests, `new_from_bytes` removed (Q1), and its one caller in `deserialization.rs` moved to `from_ipv4_bytes` so the workspace compiles at this commit (the conversion is still `From` and still ignores `peers6` until T4); doc comments updated. Depends on T2. |
| T4  | DONE   | Fix F3 in `deserialization.rs` and update the caller | `TryFrom` with a typed error, `peers6` decoded, the remaining unit tests of the Regression Test Strategy added and the T2 test added to the tree, moved to `try_from`; read accessor on `CompactPeerList`; `assert_compact_announce_response` updated. Depends on T3. |
| T5  | DONE   | Print decoded peers in `tracker-client` (Q5) | DTO with `peers` as address strings, error path for a partial entry, unit tests, README example updated. Depends on T4. |
| T6  | DONE   | Mutation check, green run, final like-for-like recheck and CLI scenario | The two mutate-then-restore red runs of the Regression Test Strategy recorded in V2; tests green; V1 repeated after the last production change, naming the commit subject (V3); M3 run against a local tracker (V4). Depends on T5. |
| T7  | DONE | Documentation and close-out | Rustdoc of the new items; spec moved per `create-issue`; tell the tests issue (#3192) that F2 and F3 are decided so its S3 tests can cover the new behavior. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T2   | The red evidence only (V2: the test code and its failing output). The test is not in this commit | Package tests pass (no test added). Commit after required review. |
| T3   | `CompactPeer` constructors (F2), their tests and the updated caller in `deserialization.rs` | Package tests pass; the T2 test is still not in the tree. Commit after focused validation and required review. |
| T4   | `TryFrom` and `peers6` decoding (F3), their tests including the T2 test moved to `try_from`, plus the updated test helper | Package tests pass, the T2 test among them. Commit after focused validation and required review. |
| T5   | `tracker-client` compact output (Q5), its tests and README | Commit after focused validation and required review. |
| T6   | Mutation-check and final evidence (V2, V3, V4) | Commit after the recheck. |

No commit contains a failing or ignored test: `cargo test -p torrust-tracker-http-protocol` passes at
every commit, and the red runs exist only as recorded output in the evidence file.

Every commit is signed (GPG) with a Conventional Commit message scoped to the package it changes
(`http-protocol`, `tracker-client`).

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/compact-peer-decoding/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (PR #3183, ACK on `d3e5b5328`, merged 2026-12-09)
- [x] GitHub issue created and issue number added to this spec (#3207)
- [x] Spec moved to `docs/issues/open/` and merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-08 19:15 UTC - Claude Code (Sonnet 5.5) - Draft written; F2 and F3 reproduced at `eb9439295`; five design questions open for the maintainer - [evidence](manual-verification-evidence.md)
- 2026-12-09 18:00 UTC - Claude Code (Fable 5.2) - Maintainer answered Q1 to Q5 (fixed-size arrays; decode `peers6`; one merged list; reject a partial entry; `tracker-client` prints decoded peers in this issue); spec updated, CLI output detail proposed - Design Decisions
- 2026-12-09 18:16 UTC - Claude Code (Fable 5.2) - Review round 1 (CodeRabbit, five minor findings): red proof split into a pre-fix run and two mutation runs, T3 aligned with Q1, two commands corrected, M2 split into two inputs - [audit](../../../pr-reviews/pr-3183-review/PR-REVIEW.md)
- 2026-12-09 18:42 UTC - Claude Code (Fable 5.2) - Review round 2 (CodeRabbit, two minor findings): T3 also moves the `new_from_bytes` caller so its commit compiles; M3 requires a distinct peer in the result - [audit](../../../pr-reviews/pr-3183-review/PR-REVIEW.md)
- 2026-12-09 18:53 UTC - Claude Code (Fable 5.2) - Review round 3 (a CodeRabbit assertion missed in round 1): the M3 commands redirect stdout - [audit](../../../pr-reviews/pr-3183-review/PR-REVIEW.md)
- 2026-12-09 18:57 UTC - Claude Code (Fable 5.2) - Review round 4 (CodeRabbit, one finding): M3 creates `.tmp` first - [audit](../../../pr-reviews/pr-3183-review/PR-REVIEW.md)
- 2026-12-09 19:17 UTC - Claude Code (Fable 5.2) - Review round 5 (CodeRabbit, one finding): the commit points state the test state of T2, T3 and T4; no commit holds a failing test - [audit](../../../pr-reviews/pr-3183-review/PR-REVIEW.md)
- 2026-12-09 19:36 UTC - Claude Code (Fable 5.2) - PR #3183 merged; issue #3207 created on the maintainer's word; spec moved from `drafts/` to `open/3207-compact-peer-decoding/` - [issue](https://github.com/torrust/torrust-tracker/issues/3207)
- 2026-12-11 17:50 UTC - Claude Code (Sonnet 5.5) - Implemented T2 to T6: constructors (F2), `TryFrom` with `peers6` and partial-entry error (F3), `tracker-client` compact output (Q5); red runs, green run and CLI scenario recorded in `manual-verification-evidence.md`
- 2026-12-11 18:45 UTC - Claude Code (Sonnet 5.5) - PR #3238 review round 1 (da2ce7, seven findings): added tests, the README breaking-change bullet, the third mutation run, the probe code, and unticked the acceptance criteria pending task review - [audit](../../../pr-reviews/pr-3238-review/PR-REVIEW.md)
- 2026-12-11 20:37 UTC - Claude Code (Sonnet 5.5) - PR #3238 merged (`e0395e1d9`, 2026-12-11 20:35 UTC) with `Closes #3207`; issue closed; spec archived from `open/` to `closed/`. The acceptance-criteria checkboxes stay unticked: their task review is not recorded, as da2ce7 noted in [review 6305104200](https://github.com/torrust/torrust-tracker/pull/3238#pullrequestreview-6305104200) (his approval of the final head, recorded in the PR #3238 audit record); the tests issue #3192 now points its F2 and F3 rows at #3207 and PR #3238

## Acceptance Criteria

- [ ] AC1 (F2): `CompactPeer::new_from_bytes` no longer exists; a peer is built from bytes only through
      `from_ipv4_bytes(&[u8; 6])` or `from_ipv6_bytes(&[u8; 18])`, and no public function of
      `CompactPeer` panics.
- [ ] AC2 (F3): decoding a `DeserializedCompact` that has `peers` and `peers6` returns every IPv4 and
      IPv6 peer, in the order decided in Q3.
- [ ] AC3 (F3): a `peers` length that is not a multiple of 6, or a `peers6` length that is not a
      multiple of 18, is reported with a typed error naming the field (per Q4), not dropped.
- [ ] AC4: the regression tests of the Regression Test Strategy exist and pass; the pre-fix test was
      seen red before the fix, and the IPv6 and partial-entry tests were seen red under the two
      mutations.
- [ ] AC5: `assert_compact_announce_response` compiles against the new API and the `axum-http-server`
      compact contract tests still pass.
- [ ] AC6 (Q5): `tracker_client http announce` with a compact response prints `peers` as a list of
      socket-address strings (IPv4 then IPv6) and no `peers6` key; with a trailing partial entry it
      writes a diagnostic to stderr and exits non-zero. The non-compact output is unchanged.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated (rustdoc of the new public items; `console/tracker-client/README.md`
      compact example)

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol`
- `cargo test -p torrust-tracker-axum-http-server` (compact announce contract tests)
- `cargo test -p torrust-tracker-client` (the console package)
- `cargo machete`; pre-push checks when applicable

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce F2 and F3 before the fix | Throwaway test at the public API, run with `cargo test -p torrust-tracker-http-protocol --test probe_tmp -- --nocapture` | Panic at lengths 0 and 5; IPv6 peer and stray bytes lost | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Like-for-like recheck after the last production change | Same test adapted to the new API, run with two inputs: (1) valid entries, one IPv4 in `peers` and one IPv6 in `peers6`; (2) the V1 input, with 3 stray bytes after the IPv4 entry | (1) no panic, both peers returned; (2) no panic, the typed error that names `peers`, its length and the entry size (Q4) | DONE | `manual-verification-evidence.md` section V3 |
| M3 | `tracker-client` prints decoded compact peers | Run the tracker locally. Create the output folder with `mkdir -p .tmp` (it is git-ignored and may not exist). Announce a first peer on its own port: `cargo run -p torrust-tracker-client --bin tracker_client -- http announce http://127.0.0.1:7070 <info-hash> --port 8081 > .tmp/announce-first.json`. Then announce with the default port (17548) and ask for a compact response: the same command with `--compact 1`, no `--port`, and stdout redirected to `.tmp/announce-compact.json`. Stdout must be redirected: the client refuses to run when stdout is a terminal. The ports must differ, because the tracker leaves the requesting address out of the list. Copy both JSON results into the evidence file | `.tmp/announce-compact.json` holds JSON whose `peers` list contains the first peer as an address string ending in `:8081`, and no `peers6` key. An empty `peers` list is a failed scenario, not a pass | DONE | `manual-verification-evidence.md` section V4 |

Notes: the probe is a temporary test, not a maintained one; the maintained tests are the unit tests
above. Every recorded command names its toolchain (stable Rust unless stated).

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | TODO   | Merged in PR #3238, awaiting task review: `CompactPeer` tests in `encoding.rs`; evidence V3 |
| AC2   | TODO   | Merged in PR #3238, awaiting task review: `deserialization.rs` tests; evidence V2a, V3 |
| AC3   | TODO   | Merged in PR #3238, awaiting task review: `it_should_reject_*` tests; evidence V2b, V3 |
| AC4   | TODO   | Merged in PR #3238, awaiting task review: evidence V2a (pre-fix red) and V2b (three mutations red) |
| AC5   | TODO   | Merged in PR #3238, awaiting task review: axum-http-server contract tests; evidence V3 |
| AC6   | TODO   | Merged in PR #3238, awaiting task review: `output_contract.rs` tests; evidence V4 |

## Risks and Trade-offs

- **Breaking a public API.** Removing or changing `new_from_bytes` and `From<DeserializedCompact>`
  breaks external users of the `0.x` crate. The workspace has one caller; the crate is not yet
  published as a standalone library (#1669), so the cost is low now and grows later. Mitigation: do
  it before publication and note it in the crate's changelog or release notes if one exists.
- **Rejecting a partial entry** makes a client fail where it used to return a shorter list. The
  spec-correct answer and the typed error make the cause visible; no client evidence asks for
  tolerance (ADR rule 3).
- **`CompactPeerList` has a private field and no accessor**, so code outside the crate can only
  compare lists. The CLI needs to read the peers, so T4 adds a minimal read accessor (new public API,
  documented).
- **CLI output contract change (Q5).** A script that reads the raw byte arrays of `peers` or `peers6`
  from the compact output breaks. The tool is a development aid and the new output is the readable
  one; the README example and the PR description state the change.
- **Overlap with the tests issue (#3192).** Its S3 slice tests the same files. This issue lands
  first for these two behaviors; S3 must not pin the old behavior (its spec already says so).

## Implementation Completion Review

- Retrospective: not needed. The implementation found nothing beyond the spec: the three review rounds only added tests and evidence, recorded in the PR #3238 audit record.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`
  in this directory; otherwise add a progress-log entry explaining why none is needed.

## References

- Related issues: #3192 (the tests issue that recorded F2 and F3); #3198 (the F1 bug)
- Related PRs: [#3238](https://github.com/torrust/torrust-tracker/pull/3238) (the implementation), [#3161](https://github.com/torrust/torrust-tracker/pull/3161) (tests spec with the Findings Register)
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- BEPs: [BEP 7](https://www.bittorrent.org/beps/bep_0007.html), [BEP 23](https://www.bittorrent.org/beps/bep_0023.html)
