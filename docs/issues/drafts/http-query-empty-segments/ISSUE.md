---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/http-query-empty-segments/ISSUE.md
branch: "http-query-empty-segments-spec"
related-pr: null
last-updated-utc: "2026-12-15 19:53"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - research-external-evidence
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/research-external-evidence/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - packages/http-protocol/src/v1/query.rs
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-protocol/src/v1/requests/scrape.rs
    - packages/axum-http-server/src/v1/extractors/announce_request.rs
    - packages/axum-http-server/src/v1/extractors/scrape_request.rs
    - docs/issues/drafts/http-query-empty-segments/manual-verification-evidence.md
    - docs/issues/drafts/http-query-empty-segments/external-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - HTTP tracker: an empty segment in the query (`a=1&`, `&&`, `?&`) refuses the whole request with an empty message

## Goal

Read an HTTP announce or scrape whose query string has an empty segment between `&` separators (a
trailing `&`, a leading `&`, a doubled `&&`, or an empty query after a lone `?`) as the same request
without the empty segment, as the URL Standard's form parser does. Today the whole request is
refused with `malformed query param` followed by nothing. Make the message for the segments that
stay refused say what is wrong, and settle in the ADR what "malformed" means for the syntax of the
query, so the same question does not come up again. The maintainer decided this on 2026-12-15 (see
[Decision](#decision)).

## Background

This is finding F7 of the `http-protocol` package test issue #3192 (EPIC #1347). It was found with a
throwaway test on 2026-12-14 at `develop` `3cdbe509a`. On 2026-12-14 the maintainer decided that it
gets its own draft spec, written in a separate session, and that #3192 leaves the behavior untested
until the decision here is made.

### What the tracker does (`develop` at `3cdbe509a`, reproduced 2026-12-14)

`Query::from_str` (`packages/http-protocol/src/v1/query.rs`) trims the raw query, strips any
leading `?`, splits it on `&` and parses every piece as a `NameValuePair`.
`NameValuePair::from_str` splits the piece on `=` and refuses it unless that gives exactly two
parts. An empty piece gives one part, so it is refused with `ParseQueryError::InvalidParam`, whose
text is `malformed query param {raw_param}`, and `raw_param` is the empty string. The whole query
fails before the announce or scrape parser runs.

Both HTTP extractors (`packages/axum-http-server/src/v1/extractors/announce_request.rs` and
`scrape_request.rs`) take `parts.uri.query()`. It is `None` when the URL has no `?`, which gives
the clear `missing query params ... the URL has no query string`, and `Some("")` for a lone `?`,
which reaches `Query::from_str` and fails like any other empty segment.

No unit or contract test pins any of this: nothing in `query.rs`, `announce.rs`, `scrape.rs` or the
`axum-http-server` tests sends an empty segment. The behavior is a side effect of the pair parser,
not a decision.

Run against a local tracker (commands, replies and log lines in
[manual-verification-evidence.md](manual-verification-evidence.md), V1):

| Request | Reply (`failure reason`) |
| ------- | ------------------------ |
| announce, `...&compact=1&` (trailing `&`) | `Invalid request: malformed query param` and an empty echo (the text ends with a space) |
| announce, `?&info_hash=...` (leading `&`) | the same |
| announce, `...&&peer_id=...` (doubled `&`) | the same |
| announce, `...&compact=1&&` | the same |
| announce, `GET /announce?` (lone `?`, sent raw) | the same |
| announce, `?&` | the same |
| announce, no `?` at all | `Invalid announce request: missing query params for announce request: the URL has no query string` |
| scrape, trailing `&`, leading `&`, `&&`, lone `?` | `Invalid request: malformed query param` and an empty echo (the text ends with a space) |
| announce and scrape baselines (no empty segment) | accepted |

The tracker logs the request (with its full `uri`) and a `200 OK` response at `INFO`, and nothing
that says the request was refused or why.

Two neighbors, recorded because the same parser produces them and they are out of scope here: a
segment that is only `=` is accepted (a param with an empty name, which no extractor reads), and a
segment with no `=` (`foo`) is refused with `malformed query param foo`. `Query::from_str` also
strips every leading `?` (`trim_start_matches`), so aria2's `announce??info_hash=...` (below) is
already read correctly.

UDP: BEP 15 has a fixed binary layout and no query string, so there is nothing to compare and no
parity test (rule 7 of the ADR applies only to a value both wire formats can express).

### Evidence from clients, other trackers and the standards

Full tables, with commits, files and lines, are in [external-evidence.md](external-evidence.md).
In short:

- **Clients.** Each of the six open-source clients read appends its parameters to the announce URL
  from the torrent without looking at the URL's last character. libtorrent (arvidn, the library of
  qBittorrent and Deluge), Transmission, rakshasa libtorrent and the webtorrent client append `&`
  when the URL contains a `?`, so an announce URL that ends with `?` produces `announce?&info_hash=`
  (a leading empty segment). All six produce `&&` when the URL ends with `&`
  (`?passkey=abc&` gives `passkey=abc&&info_hash=`). aria2 produces `announce??info_hash=` for a
  trailing `?`, which this tracker already reads. No client ends its own query with `&`. How often
  a torrent's announce URL ends with `?` or `&` is unknown: no report was found either way.
- **Trackers.** opentracker, chihaya, bittorrent-tracker (webtorrent) and qBittorrent skip an empty
  segment; Ocelot accepts it as an empty param. aquatic refuses a leading `&` and `&&` (accepts a
  trailing `&`) and sends no failure reason on that path; XBT does not refuse, but glues the `&` to
  the next key and silently loses that parameter. None refuses with a message that names the
  problem.
- **Standards and libraries.** The WHATWG URL Standard's
  `application/x-www-form-urlencoded` parser skips an empty sequence ("If bytes is the empty byte
  sequence, then continue"). Rust's `form_urlencoded::parse`, Go's `url.ParseQuery`, Node's
  `querystring` and `URLSearchParams`, and Python's `parse_qsl` by default all skip it; only
  Python's opt-in `strict_parsing` refuses it. RFC 3986 defines no parameter separator, and BEP 3
  does not say how the keys are joined.

## Decision

The maintainer answered the four questions of this spec on 2026-12-15, one at a time, in the
session that wrote it. The analysis that led to the answers follows them.

| Question | Answer |
| -------- | ------ |
| Q1. What happens to an empty segment? | **B**: skip it. |
| Q2. Is it specification-allowed or a tolerance? | **Specification-allowed**: an inventory row in the ADR, no row in the register of tolerances, no metric. |
| Q2b. Where is the reason recorded, so the question does not return? (raised by the maintainer) | **In the ADR**: it clarifies what "malformed" means for the syntax of the HTTP query ([below](#what-the-adr-must-clarify)), besides the inventory row and the rustdoc of `Query`. |
| Q3. What does a lone `?` get? | **No special case**: `missing param info_hash`. |
| Q4. Does the remaining `InvalidParam` message change here? | **Yes, in this issue**: the message states the rule. |

### What the ADR must clarify

The ADR calls a value malformed when "its protocol specification does not allow" it. BEP 3 is silent
on how the query is divided into parameters, and the ADR does not say which document decides then.
That gap is why it was unclear whether an empty segment is malformed. The amendment says, in these
or similar words:

> When the BEPs are silent about how the query of an HTTP request is divided into `name=value`
> pairs, the `application/x-www-form-urlencoded` parser of the URL Standard decides whether the
> query is malformed. The tracker may still refuse something that parser accepts; that is the
> tracker's own policy, and this ADR records it with its reason.

The second sentence is needed because that parser accepts almost everything. The inventory must
show these cases, so that the first sentence is not read as a promise to accept them:

| Query | URL Standard parser | Tracker after this issue |
| ----- | ------------------- | ------------------------ |
| `a=1&&b=2` | skips the empty segment | the same (Q1) |
| `port=1&port=2` | gives both pairs | refused for an announce param: policy, already in the inventory (#3234) |
| `foo` | `foo` with an empty value | refused: policy, to be recorded |
| `a=b=c` | `a` with the value `b=c` | refused: policy, to be recorded |

The clarification covers only the division into pairs, not the decoding of a value. The URL Standard
parser keeps a broken percent escape as literal text, while the tracker refuses it under RFC 3986
(#3198); that does not change.

### Analysis and options

The ADR
[Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(issue #2842): rule 1 rejects a value the protocol does not allow, with the protocol's normal error
response; rule 3 tolerates a malformed value only with recorded evidence (a named open-source
client's source counts, and libtorrent and Transmission weigh most); rule 4 records a tolerance in
its register. The
[failure-detail ADR](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
asks that the client be told what it can act on.

Whether an empty segment is "malformed" depends on which specification the query follows. BEP 3
names the keys and nothing else. The query of a tracker GET is, in practice, the
`application/x-www-form-urlencoded` format, and the WHATWG parser of that format allows an empty
sequence and skips it. Read that way, an empty segment is not malformed and needs no tolerance; read
as "anything BEP 3 does not show is malformed", it is malformed, and rule 3 asks for client
evidence, which the source of libtorrent and Transmission provides.

| Option | Behavior | Under the #2842 ADR |
| ------ | -------- | ------------------- |
| A. Keep refusing, with a message that names the problem | Every empty segment, and a lone `?`, still refuses the request. The `failure reason` says the query has an empty param and how to fix it, for example `empty query param: the query has a leading, trailing or doubled '&'` (the exact text is decided in the implementation); a new `ParseQueryError` variant, not `InvalidParam`. | Rule 1 applied to the strict reading. No register row. Ignores the client evidence: a torrent whose announce URL ends with `?` or `&` stays unusable with libtorrent and Transmission. |
| B. Skip empty segments, as the URL Standard does | `Query::from_str` skips an empty piece before the pair parse. `a=1&`, `&a=1`, `a=1&&b=2` read as `a=1`, `a=1`, `a=1&b=2`. A lone `?` is an empty query: the announce then fails with `missing param info_hash` (see Q3). A segment with no `=`, or with more than one, is still refused. | Specification-allowed under the form-urlencoded reading: no tolerance, an inventory row in the ADR (like `event=`, issue #3187). Under the strict reading it is a tolerance with rule 3 evidence (libtorrent, Transmission) and needs a register row (Q2). |
| C. Skip only where a client produces one | Skip a leading empty segment and a doubled `&&`, refuse a trailing `&`. | More rules than either A or B for no known benefit: a trailing `&` breaks nothing, every library skips it, and a refusal there protects nothing. Listed for completeness. |

Under every option, `InvalidParam` keeps existing for a segment with no `=` or with two, and its
message becomes one that names the rule (`malformed query param {segment}: expected one name=value
pair`, or similar). Today `malformed query param foo` does not say what is wrong with `foo`. The
existing test `it_should_describe_an_unparsable_param_by_its_raw_text_and_no_source_path` pins
today's text and changes with it.

**Chosen: B**, as recommended. Reasons, in order of weight:

1. The most widely used open-source clients produce empty segments from an announce URL that ends
   with `?` or `&`, and do not trim it. That is the client evidence rule 3 asks for, from the
   clients rule 3 weighs most, read in their source. Under A those users cannot announce to this
   tracker at all, and the URL looks correct to them.
2. The format the query is written in allows an empty sequence and says to skip it. Skipping is
   what the WHATWG parser, the Rust `form_urlencoded` crate and every general-purpose parser checked
   do, and what most other trackers do. There is no value in an empty segment to ignore: nothing
   the client sent is lost, so rule 1's concern (a value silently dropped) does not arise.
3. Skipping has no pollution risk of the kind #3234 closed: an empty segment has no name, so it
   cannot make two readers disagree about a parameter.
4. It removes the empty `failure reason` for these requests entirely, and the remaining
   `InvalidParam` gets a message that states the rule.

The case for A, so that it is on record: it changes no accepted request; it is the strict reading
of the ADR; no report of a real announce URL ending with `?` or `&` was found; and a refusal with a
clear message tells an operator or a user to fix the URL, while a skip hides it forever. The answer
to that is the evidence of point 1 and the fact that a skip loses nothing.

### Interaction with work in flight

| Work | Subject | Interaction |
| ---- | ------- | ----------- |
| #3192 | `http-protocol` tests | The `query.rs` tests for empty segments are added by this issue. The #3192 tests should not add checks on the exact `InvalidParam` text, which changes here (Q4). |
| #3234 (merged) | repeated scalar param | None: an empty segment has no name, so it is never a repeat. `port=1&&port=2` is still a repeat of `port`. |
| #3198 (merged) | malformed percent escapes | None: it is about values, after the split. |
| `inbound-rejection-counter` draft (PR #3148) | rejection counter | None: an empty segment is neither a rejection nor a tolerance. |
| #3187 | empty `event=` | None: `event=` is a param with a name. |

## Scope

### In Scope

- `Query::from_str` skips empty pieces; the rustdoc of `Query` says so and why.
- The message of `ParseQueryError::InvalidParam` states the rule (Q4).
- Tests at `Query`, at the announce and scrape parsers, and at the HTTP contract level.
- The ADR amendment: the clarification of "malformed" for the division of the query into pairs
  (Q2b), the inventory row for empty segments (Q2), and the two policy refusals (`foo`, `a=b=c`).

### Out of Scope

- A segment that is only `=` (empty name): accepted today, harmless, and the WHATWG parser accepts
  it too. Not changed.
- A segment with no `=` (`foo`): stays refused (only its message changes). The WHATWG parser reads
  it as `foo` with an empty value; aligning with that is a separate decision.
- The leading `?` handling (`trim_start_matches('?')`) and the whitespace `trim()`: unchanged.
- Other separators (`;`, which chihaya and Go recognize): not separators here, unchanged.
- The rejection counter itself (PR #3148).
- UDP: no query string.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (rules 1, 3, 4 and 8; amended by this issue, see
  [What the ADR must clarify](#what-the-adr-must-clarify)) and
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (the failure reason says what the client can fix).
- ADRs to create: none. The maintainer chose to amend the existing ADR (Q2b).

## Design and Ownership Review

Not applicable (no I/O, no resources). Where the change lives:

- **Query syntax belongs to `Query::from_str`** in `http-protocol` (ADR rule 8: syntax in the
  delivery layer), not to the axum extractors: both the announce and the scrape use it, and so may
  external users of the package.
- **Public behavior change.** `torrust-tracker-http-protocol` is an independently versioned
  package. `"a=1&".parse::<Query>()` changes from `Err` to `Ok`; no signature changes. The
  rustdoc of `Query` and the pull request description are the notice; the version bump belongs to
  the package release.
- **`Display` round trip.** A query parsed from `a=1&` displays as `a=1`. `Display` does not
  promise to reproduce the input (its code-review note says so already).

## Bug-Fix Process

Classified as a bug: a request a widely used client can send is refused, and the refusal's
`failure reason` is empty, so neither the user nor the operator can tell why. Sequence, following [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: done. `NameValuePair::from_str` refuses an empty piece, and `Query::from_str` does not
  skip it.
- Reproduction against a real artifact: done on 2026-12-14,
  [manual-verification-evidence.md](manual-verification-evidence.md), V1.
- Regression-test boundary: see the next section.
- Red: add the tests first and see them fail for the stated reason.
- Fix: the smallest change in `Query::from_str`, and the `InvalidParam` message.
- Green and final like-for-like recheck: rerun the tests, then repeat V1 on the final build and
  record it as V2.

## Regression Test Strategy

Every case below has its own named unit test, or, where marked, its own contract test. No case is
covered only inside a table-driven loop. Test names say the case, for example
`it_should_skip_an_empty_segment_left_by_a_trailing_ampersand`. Each test follows the prose-first
Arrange-Act-Assert review of `write-unit-test`.

### Unit tests of `Query` (`query.rs`)

| ID | Case | Expected |
| -- | ---- | ---------------- |
| Q-1 | Trailing `&` (`a=1&`) | the same params as `a=1` |
| Q-2 | Leading `&` (`&a=1`) | the same params as `a=1` |
| Q-3 | `?` then `&` (`?&a=1`, the libtorrent shape) | the same params as `a=1` |
| Q-4 | Doubled `&` in the middle (`a=1&&b=2`, the passkey shape) | `a` and `b` |
| Q-5 | Empty query (`""`) and lone `?` (`"?"`) | `Ok`, no params |
| Q-6 | Only separators (`&`, `&&&`) | `Ok`, no params |
| Q-7 | A repeat across an empty segment (`a=1&&a=2`) | `get_param("a")` is the repeat error (unchanged rule of #3234) |
| Q-8 | A segment with no `=` (`a=1&foo`) | refused, `InvalidParam`; the message states the rule (Q4) |
| Q-9 | A segment with two `=` (`a=b=c`) | refused, `InvalidParam`; the message states the rule (Q4) |
| Q-10 | A non-empty segment that only looks empty (`a=1&%20`) | refused: only a zero-length piece is skipped |
| Q-11 | `Display` of a query parsed from `a=1&` | `a=1` |

### Unit tests of the announce and scrape parsers

| ID | Case | Expected |
| -- | ---- | ---------------- |
| P-1 | Announce query with a trailing `&` | the same `Announce` as without it |
| P-2 | Announce query in the libtorrent shape for a URL ending with `?` (`&info_hash=...`) | the same `Announce` |
| P-3 | Announce query in the passkey shape (`passkey=abc&&info_hash=...`) | the same `Announce`; `passkey` is not read |
| P-4 | Announce of an empty query | `missing param info_hash` (Q3) |
| S-1 | Scrape with `info_hash=H1&&info_hash=H2&` | both hashes |
| S-2 | Scrape of an empty query | its missing-`info_hash` error (Q3) |

### Contract tests (`axum-http-server`)

| ID | Case | Expected |
| -- | ---- | ---------------- |
| C-1 | Announce URL with a trailing `&` | accepted, peer registered |
| C-2 | Announce URL `/announce?&info_hash=...` | accepted |
| C-3 | Announce URL with `&&` in the middle | accepted |
| C-4 | Scrape URL with a trailing `&` | the hash is reported |
| C-5 | `GET /announce?` | `failure reason` `missing param info_hash` (Q3) |
| C-6 | Announce with a `foo` segment | `failure reason` that states the rule (Q4) |

The wire is what a client sees; the parser tests do not replace these. C-5 needs a request the test
client sends with the `?` kept (the V1 run found that `curl` drops it).

## Implementation Plan

Strategy: one small progressive change, tests first, after the spec PR merges. No spike and no parallel work.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output | Depends on | Verified by |
| --- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1  | DONE | Maintainer decision (Q1 to Q4, and Q2b) | A row in the Decision History. | None | The row exists |
| T2  | TODO | Tests, red | Every case of the matrix, each its own test; the changed-behavior tests fail for the stated reason, the others pass. | T1 | `cargo test -p torrust-tracker-http-protocol` |
| T3  | TODO | Production change | Skip empty pieces in `Query::from_str`; the new `InvalidParam` message. | T2 | `cargo test -p torrust-tracker-http-protocol` |
| T4  | TODO | Contract tests | C-1 to C-6 green against a running HTTP tracker. | T3 | `cargo test -p torrust-tracker-axum-http-server` |
| T5  | TODO | Documentation | Rustdoc of `Query` (what is skipped and why, with the WHATWG reference) and of `ParseQueryError`; a link from the rustdoc to the ADR; the ADR amendment (clarification, inventory row, policy refusals, dated entry in its Amendments). | T1 | `cargo doc` for the package; `linter all` |
| T6  | TODO | Final recheck | Repeat V1 on the final build, record it as V2. | T3, T4 | `manual-verification-evidence.md` V2 |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Decision History row | Commit with the spec update. |
| T2, T3 | Tests and the production change | Commit after focused validation and the test design review. |
| T4 | Contract tests (the final test increment) | Stop for maintainer review after the test design review and before this commit, final verification or the pull request. |
| T5 | Rustdoc and the ADR amendment | Commit after `linter all`. |
| T6 | Evidence | Commit with the progress-log entry. |

Use the `write-unit-test` skill, complete the prose-first Arrange-Act-Assert review after each
passing test increment, and sign every commit with GPG.

## Decision History

| When (UTC) | Where | Decision | Why |
| ---------- | ----- | -------- | --- |
| Before 2026-12-14 | `Query::from_str`, `NameValuePair::from_str` | An empty segment refuses the query | Not recorded; a side effect of the pair parser. No test pins it. |
| 2026-12-14 | #3192 findings register, F7 | Recorded, not decided; handed off to its own draft spec; #3192 leaves it untested until decided. | Maintainer decision, via the #3192 session. |
| 2026-12-14 | This spec | Proposed: B; Q2 inventory row; Q3 no special case; Q4 in this issue. | See "Analysis and options". |
| 2026-12-15 | Maintainer, in the session that wrote this spec | Q1: B, skip empty segments. | Agrees with the recommendation; the URL is not malformed from the URL point of view. |
| 2026-12-15 | Maintainer, same session | Q2: specification-allowed, an inventory row, no tolerance. | The same reason. |
| 2026-12-15 | Maintainer, same session | Q2b: the ADR clarifies what "malformed" means for the query syntax. | The question came up because the ADR is ambiguous here; without a recorded answer it would come up again. |
| 2026-12-15 | Maintainer, same session | Q3: no special case for a lone `?`. | Agrees with the recommendation. |
| 2026-12-15 | Maintainer, same session | Q4: the `InvalidParam` message changes in this issue. | Agrees with the recommendation. |

What would change the decision later: evidence that a skip hides a problem an operator needs to see
(then A with its clear message); a client that sends something other than an empty segment in the
same place.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-query-empty-segments/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-14 20:16 UTC - Claude Code (Opus 5.5) - Drafted the spec for finding F7 of #3192. Reproduced it on `develop` at `3cdbe509a` with a local tracker, announce and scrape (`manual-verification-evidence.md`, V1). Read six clients, seven trackers and the URL standards and libraries (`external-evidence.md`, by a research subagent). Waiting for the maintainer's decision.
- 2026-12-15 19:53 UTC - Claude Code (Opus 5.5) - Recorded the maintainer's answers to Q1 to Q4 and the added Q2b (2026-12-15, in this session), and rewrote the goal, scope, plan, test matrix and acceptance criteria for option B. Limited the ADR clarification to the division of the query into pairs, because the URL Standard parser keeps a broken percent escape that #3198 refuses.

## Acceptance Criteria

- [x] AC1: The Decision History has rows with the maintainer's answers to Q1 to Q4 (and Q2b) and the reasons.
- [ ] AC2: Every case of the Regression Test Strategy matrix (Q-1 to Q-11, P-1 to P-4, S-1, S-2, C-1 to C-6) has its own named test.
- [ ] AC3: No `failure reason` the HTTP tracker sends for a query syntax error ends with an empty echo; each says what is wrong.
- [ ] AC4: An announce and a scrape with a trailing, leading or doubled `&` are answered as the same request without it, on a running tracker (V2).
- [ ] AC5: The ADR inventory has a row for empty query segments that links this issue; the ADR says what decides whether the division of the query into pairs is malformed when the BEPs are silent (Q2b), and records the refusals of `foo` and `a=b=c` as policy with their reasons.
- [ ] AC6: The rustdoc of `Query` states what happens to an empty segment and why, and links the ADR.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-axum-http-server`
- Pre-push checks

Record the toolchain for every validation command result.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M0  | Baseline before any change | The probes of V1 against a local tracker | Every empty-segment request refused with `malformed query param` and an empty echo | DONE | `manual-verification-evidence.md` V1 |
| M1  | Final recheck on the final build | The same probes, the lone `?` sent raw | Each answered as the request without the empty segment; the lone `?` gets `missing param info_hash`; `foo` gets the new message | TODO | `manual-verification-evidence.md` V2 |

### Disposable Verification Scripts

None planned. The V1 probes are in the evidence file.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Decision History, rows of 2026-12-15 |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |

## Risks and Trade-offs

- **A mistyped URL is no longer reported.** A trailing `&` an operator typed by accident is
  silently fine. Mitigation: nothing is lost by the skip, so there is nothing to report.
- **The client evidence is from source, not traffic.** No capture and no report shows how often such
  URLs occur. The decision rests on what the clients would send, not on how often.
- **Public behavior of `torrust-tracker-http-protocol` changes** (`FromStr` of `Query`
  accepts more). No signature change; noted in the rustdoc and the pull request.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3192 (finding F7), #1347 (EPIC), #2842 (the ADR), #3234 (repeated params),
  #3187 (empty `event=`), #3198 (percent escapes)
- Related PRs: #3148 (rejection counter spec)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
- [WHATWG URL Standard, application/x-www-form-urlencoded parsing](https://url.spec.whatwg.org/#urlencoded-parsing),
  [RFC 3986 section 3.4](https://www.rfc-editor.org/rfc/rfc3986#section-3.4),
  [BEP 3](https://www.bittorrent.org/beps/bep_0003.html)
