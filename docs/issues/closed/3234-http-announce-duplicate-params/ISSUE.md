---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p3
epic: null
github-issue: 3234
spec-path: docs/issues/closed/3234-http-announce-duplicate-params/ISSUE.md
branch: "3234-http-announce-duplicate-params-spec"
related-pr: 3259
last-updated-utc: "2026-12-14 13:55"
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
    - packages/http-protocol/src/v1/query.rs
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-protocol/src/v1/requests/scrape.rs
    - packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs
    - docs/issues/closed/3234-http-announce-duplicate-params/manual-verification-evidence.md
    - docs/issues/closed/3234-http-announce-duplicate-params/external-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3234 - Reject an HTTP announce that repeats a scalar parameter

## Goal

Decide, with recorded evidence, whether an HTTP announce that repeats a scalar parameter
(`port=1&port=2`) is refused with a client-readable `failure reason`, or keeps using the first
value on purpose. BEP 3 is silent on repeated keys, so this is a policy choice that follows the
intent of the #2842 ADR (do not silently drop what the client sent), not a literal application of
its rules. Then make the
code, the tests and the documentation say the same thing.

## Background

The ADR
[Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(issue #2842), rule 1: a value a client sends that its protocol does not allow "is not clamped,
defaulted, or silently ignored". Rule 3: a tolerance of a malformed value needs recorded evidence.
Rule 7: UDP and HTTP agree on a value both wire formats can express. BEP 3 does not say whether a
query key may repeat, so a repeated key is not a value the specification forbids: rules 1 and 3 do
not apply to it literally. The decision below is a policy choice that follows the intent of rule 1
(do not silently drop what the client sent), justified by the pollution argument and the
counter reasoning, not by a specification text.

This is part of finding F5 of the `http-protocol` package test spec (PR #3161, EPIC #1347), which
probed `port=1&port=2` on 2026-12-03. The maintainer decided on 2026-12-08 that the
duplicate-parameter part of F5 is handled here, in its own issue. A leading `+` and leading zeros
in integers are accepted as they are and are out of scope.

### What the tracker does (`develop` at `eb9439295`, reproduced 2026-12-08)

`Query` (`packages/http-protocol/src/v1/query.rs`) keeps every value of a key in a `MultiMap`.
`Query::get_param` returns the first one. The announce extractors in
`packages/http-protocol/src/v1/requests/announce.rs` (`extract_info_hash`, `extract_peer_id`,
`extract_port`, `extract_number_of_bytes_from_param` for `uploaded`, `downloaded` and `left`,
`extract_ip`, `extract_event`, `extract_compact`, `extract_numwant`) all call it. The scrape parser
calls `get_param_vec` for `info_hash` on purpose: a scrape asks for several swarms by repeating the
key (BEP 48), capped by `MAX_SCRAPE_INFO_HASHES`.

First-wins is written down, not accidental: the rustdoc of `Query::get_param` says "It returns only
the first param value even if it has multiple values" (a doctest), and the unit test
`should_ignore_duplicate_param_values_when_asked_to_return_only_one_value` pins it. Those are
statements about a generic query type. Nothing says it was chosen for the announce.

Run against a local tracker (commands and replies in
[manual-verification-evidence.md](manual-verification-evidence.md), V1):

| Request (repeated key) | Reply |
| ---------------------- | ----- |
| `port=1111&port=2222` | accepted; the peer is listed with port 1111 |
| `left=0&left=100` | accepted; the peer counts as a seeder (`left` 0) |
| `event=started&event=stopped` | accepted; the peer stays registered (`started`) |
| `numwant=1&numwant=50` | accepted; one peer is returned (`numwant` 1) |
| `info_hash=H1&info_hash=H2` | accepted; the peer is registered under H1 only |

No reply carries a `failure reason`, and the tracker logs nothing. A client that sent the second
value by mistake is never told.

UDP: BEP 15 is a fixed binary layout; a field cannot appear twice, so there is nothing to align
(rule 7 applies to a value both wire formats can express). No parity test is needed; the reason
is recorded in the acceptance verification.

### Evidence from other implementations and from clients

Full tables, with commits, files and lines, are in [external-evidence.md](external-evidence.md).
In short:

- **Trackers (announce, scalar key repeated).** Last value wins: chihaya (documented in its
  parser), aquatic, XBT, Ocelot, qBittorrent. First value wins: only a Python 3 port of
  BitTornado. opentracker mixes: `port`, `numwant`, `peer_id` last wins, while `left=0` and the
  `stopped` and `completed` events are sticky flags (`event=stopped&event=started` stays stopped).
  bittorrent-tracker (webtorrent) gets an array from Node's `querystring` and then refuses
  `info_hash`, `peer_id`, `port` and `event`, but silently treats `left` as infinite and falls back
  to the default `numwant`. So the tracker's rule (first wins) is the least common one, and the
  trackers that read the same request differ from each other.
- **A repeated announce `info_hash`.** Refused by opentracker (HTTP 400), chihaya and
  bittorrent-tracker; last wins in aquatic, XBT, Ocelot and qBittorrent. No tracker read treats it
  as a list on an announce.
- **Specification.** BEPs 3, 7, 23, 41 and 48 say nothing about a repeated query key, except BEP 48
  for a scrape `info_hash`. RFC 3986 does not define key semantics for the query. So the
  specification neither allows nor forbids it.
- **Clients.** libtorrent, Transmission, rakshasa libtorrent, aria2, anacrolix/torrent and the
  webtorrent client each build every parameter once. Each appends its parameters after any query
  already present in the announce URL with no de-duplication, so a tracker URL that itself carries
  `port=` or `event=` would produce a repeat. libtorrent refuses such a URL when the opt-in
  `ssrf_mitigation` setting is on. No client was found that sends a scalar parameter twice in its
  own query, and no report of a real client sending one was found.

Not verified: no request was captured from a running client; closed-source clients were not read;
the original BitTornado and mainline trackers were not read (a port was); the issue trackers of the
other projects were searched with a web search, not with their own search; wiki.theory.org,
RFC 3986 and WHATWG were not fetched. What operators see in production is unknown: a refused
announce is not counted today (PR #3148, now merged, adds the counter).

## Decision to make

| Option | Behavior | Under the #2842 ADR |
| ------ | -------- | ------------------- |
| A. Reject a repeated scalar parameter | An announce in which any scalar parameter the tracker reads appears more than once gets a `failure reason` that names the parameter. The value is not looked at. Scrape keeps reading every `info_hash`. | Follows the intent of rule 1 (the second value is not silently ignored), though no specification text forbids a repeat. No register row needed: nothing is tolerated. |
| B. Keep first-wins on purpose | No behavior change. Document it for the announce, add the missing tests, and add an inventory row to the ADR saying "a repeated scalar parameter: first value used, not an error". | A deliberate silent ignore, against the intent of rule 1. If a repeat is read as a malformed value, rule 3 would require client evidence for the tolerance, and there is none; the specification does not settle that reading. |
| C. Reject only when the values differ | `port=1&port=1` is accepted, `port=1&port=2` is refused. | Tolerates an exact repeat. If a repeat is read as malformed, rule 3 would need client evidence for that tolerance. None exists. More code for no known user. |

Last-wins is not an option: it is the majority among other trackers, but it would change which
value the tracker stores, to match tools nobody asked it to match, and it ignores a value just as
silently.

**Recommendation: A.** Reasons, in order of weight:

1. Rule 1's intent is that a client's value is not silently ignored. BEP 3 neither allows nor
   forbids a repeated key, so this is a policy choice, not a rule violation. Nothing in the
   specification, in the client evidence or in the code history says the announce needs first-wins. The doc comment is about a
   generic `Query`.
2. A repeated key means two readers can disagree about the same request. Whatever sits in front of
   the tracker (a reverse proxy, a filter, an access-log analyzer) may read the last value while
   the tracker reads the first. For `info_hash`, `ip` and `event` that is a place for the two to
   see different requests (HTTP parameter pollution). Refusing the request removes the question.
   Eight other implementations show the disagreement is real: five last-wins, one first-wins, one
   mixed, one error.
3. Cost is low and no one is known to pay it. No client was found that repeats a scalar key in
   its own query. The one way a client can produce a repeat is a tracker URL that already carries
   the key, because clients append their parameters without de-duplication; libtorrent has an
   opt-in check against exactly that. That is the real compatibility risk, stated below.
4. Option A also fits the rejection counter specified in PR #3148 (a spec only, not implemented
   yet): a refusal would be countable once the counter exists, a silent first-wins is not, so the
   evidence that rule 3 asks for could be collected then.

The case for B, so that it is on record: it changes nothing for anyone; `Query` is documented as
first-wins; one tracker (the BitTornado port) does the same; and a tracker URL that carries one of
the keys, if one exists in the wild, keeps working today (the first value is the URL's own) and
would stop working under A. That would be a real regression. A recorded client report, or the
counter, could show it; the evidence gathered found none.

This recommendation rests on the intent of the ADR's rule 1 and on the pollution argument. It does not rest on any
claim about what clients do beyond "none was found".

### Interaction with the other ADR follow-ups in flight

| Spec PR | Subject | Interaction |
| ------- | ------- | ----------- |
| #3142 | announce `ip` | `ip` is one of the scalar parameters, and `extract_ip` is rewritten there. This issue adds the repeat check in front of the value parse (`ip=1.2.3.4&ip=x` is a repeat error, not a value error). Whichever merges second rebases. |
| #3143 | scrape info-hash cap | None. Scrape keeps `get_param_vec`; this issue changes no scrape behavior. A repeated `info_hash` in a scrape is the feature, and remains so. |
| #3144 | `port=0` | Value rule after the repeat check. `port=0&port=1` is refused as a repeat, not as zero. |
| #3146 | `numwant` | Same: the repeat check comes first. |
| #3148 | rejection counter | A new error variant needs a bounded field and reason. The field is the parameter name (a closed set: the parameters this issue lists); the reason is a new value, `repeated`. Whoever lands second adds it to the other's closed enum. |
| #3167 | empty `event` | `event=&event=started` is a repeat error whatever the event parse does with the empty value. No conflict. |

## Scope

### In Scope

- The maintainer's decision among A, B and C, recorded in the Decision History.
- Under A: the repeat check for `info_hash`, `peer_id`, `port`, `uploaded`, `downloaded`, `left`,
  `ip`, `event`, `compact` and `numwant` on the announce; a new `ParseAnnounceQueryError` variant
  whose message names the parameter and no value; the `Query` API change (below).
- Tests at the parser, at `Query` and at the HTTP contract level, under either option.
- The rustdoc of `Query` and of the announce request, and the ADR inventory (a new row, under A or B).

### Out of Scope

- A leading `+` and leading zeros in integers (the maintainer decided they stay).
- A repeated parameter the tracker does not read (`foo=1&foo=2`, `key=`, `no_peer_id=`): there is
  nothing to ignore, so there is nothing to refuse.
- A repeated `info_hash` in a scrape, and duplicate or over-cap info-hashes there (PR #3143).
- A repeat across different letter case (`Port` and `port`): keys are case-sensitive today.
- Empty segments (`a=1&&b=2`) and a key with no `=` or several: already refused as a malformed
  query.
- The rejection counter itself (PR #3148). This issue adds no metric.
- The `+` and percent-escape decoding findings (F1 and the rest of F5).

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (the rule; its inventory gets one row here), and
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (the failure reason names the parameter and echoes no value).
- ADRs to create: None known. The inventory row follows the rule for patching ADRs that spec PR
  #3165 defines; if it is not merged at implementation time, the row follows the form of the ADR's
  existing amendment notes.

## Design and Ownership Review

Not applicable (no I/O, no resources). The design questions are about where the check lives:

- **Where.** `Query` stays generic and keeps every value, because scrape needs them. The announce
  is the layer that knows which keys are scalar, so the check belongs to the announce parse, per
  ADR rule 8 (syntax in the delivery layer). Recommended: a `Query` accessor that returns the
  single value or an error when there is more than one (for example `get_unique_param`), and the
  announce extractors use only it. `get_param` has no other user in the workspace, but the
  package is to be published and external projects may use it, so it stays public and becomes
  fallible (maintainer decision, Q3): it returns an error when the key repeats, so that no public
  method silently returns one of several values. The rustdoc and its first-wins doctest and unit
  test change. This breaks the signature of a public method of `torrust-tracker-http-protocol`,
  an independently versioned package (`0.1.0` in its `Cargo.toml`; `3.0.0-develop` is the tracker
  binary's version). The notice to consumers is the rustdoc of `get_param` (T5) and the pull
  request description; the package keeps no changelog and the release process creates no GitHub
  release for a package. The version bump belongs to the package release, not to this issue.
- **Not a domain concern.** The repeat is a property of the wire syntax. It never reaches
  `http-core`. The error maps to the same `failure reason` path as every other
  `ParseAnnounceQueryError`.
- **One place for the rule.** The ten parameters must not each re-implement it. Two things hold
  it, and neither is a hand-kept list that only a test knows:
  - One authoritative set in `announce.rs` (for example `SCALAR_PARAMS`), built from the existing
    name constants (`INFO_HASH`, `PEER_ID`, ...). The parser checks every name in it for a repeat
    in one step, before any extractor runs and in the set's order; the completeness test iterates
    the same constant. Adding a name to the set gives it the check and the test at once.
  - `get_param` itself fails on a repeated key, so an extractor that reads a key missing from
    the set still gets the error when it propagates it.
  What no test catches: a new extractor that reads a key outside the set and discards the error,
  or that uses `get_param_vec`. That is left to review; the rustdoc of the set says so.

## Bug-Fix Process

Classified as a bug: the tracker silently ignores a value the client sent, against the intent of
rule 1 of the ADR (a policy reading: the specification is silent on repeated keys). Under option B there is no defect and the work reduces to tests and
documentation. Sequence, following [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: done. `Query::get_param` returns the first of several values and every announce
  extractor uses it.
- Reproduction against a real artifact: done on 2026-12-08,
  [manual-verification-evidence.md](manual-verification-evidence.md), V1.
- Regression-test boundary: see the next section.
- Red: add the tests first and see the repeat tests fail (A).
- Fix: the smallest change that refuses a repeat for each of the ten parameters.
- Green and final like-for-like recheck: rerun the tests, then repeat V1 after the last production
  change and record it as V2.

## Regression Test Strategy

Rule: every edge case below has its own named unit test (or, where marked, its own contract test).
No case is covered only inside a table-driven loop or only as a side effect of another test. A
loop may exist in addition, as a completeness guard. Test names say the case, for example
`it_should_refuse_an_announce_with_a_repeated_port_even_when_the_values_are_identical`. Each test
follows the prose-first Arrange-Act-Assert review of `write-unit-test`.

Option A is decided; the matrix is for A. Cases that answer a maintainer question are marked with
the question.

### Unit tests of `Query` (`query.rs`)

| ID | Case | Expected |
| -- | ---- | -------- |
| Q-1 | Key appears once | `Ok(Some(value))` |
| Q-2 | Key absent | `Ok(None)` |
| Q-3 | Key appears twice with different values | repeat error naming the key |
| Q-4 | Key appears twice with identical values (Q2) | repeat error |
| Q-5 | Key appears three times | repeat error |
| Q-6 | Repeats not adjacent (`a=1&b=2&a=3`) | repeat error for `a`; `b` still `Ok(Some)` |
| Q-7 | Both values empty (`port=&port=`) | repeat error |
| Q-8 | One empty, one not (`port=&port=1`) | repeat error |
| Q-9 | Keys differing only in case (`Port=1&port=2`) | not a repeat: each key is separate (pins the current case-sensitive grouping) |
| Q-10 | A key that is percent-encoded (`po%72t=1&port=2`) | pinned to whatever name decoding `Query` does today; the test states which and the implementation records it. If names are decoded before grouping this is a repeat |
| Q-11 | `get_param_vec` for a repeated key | still returns every value, in order (scrape depends on it) |
| Q-12 | The error carries the key and no value | `Display` of the error contains the key and not the sentinel value used in the test |
| Q-13 | Public API (Q3): `get_param` is fallible | a doctest shows `Err` for a repeated key; the first-wins doctest and the test `should_ignore_duplicate_param_values_when_asked_to_return_only_one_value` are gone |

### Unit tests of the announce parser (`announce.rs`)

One test for each of the ten parameters, each repeated with different values and again with
identical values (so 20 tests), each asserting the new variant names that parameter and no value:
`info_hash` (Q4), `peer_id`, `port`, `uploaded`, `downloaded`, `left`, `ip`, `event`, `compact`,
`numwant`. Plus:

| ID | Case | Expected |
| -- | ---- | -------- |
| P-1 | Repeat is refused before the value is parsed: `port=x&port=1` | repeat error, not an invalid-port error |
| P-2 | First value valid, second invalid: `port=1&port=x` | repeat error |
| P-3 | Both repeated and invalid: `port=x&port=y` | repeat error |
| P-4 | Two different parameters each repeated (`port=1&port=2&left=1&left=2`) | one deterministic error naming the first of the two in the order of the authoritative set, so a reordering is a visible change |
| P-5 | A repeated parameter and another unrelated validation failure (a missing `peer_id`) | the repeat error: the repeat check runs before any extractor |
| P-6 | A repeat of `info_hash` where one value is valid and one is not 20 bytes (Q4) | repeat error |
| P-7 | An unknown parameter repeated (`foo=1&foo=2`) | accepted: the out-of-scope line made executable |
| P-8 | A known parameter once, an unknown one repeated | accepted |
| P-9 | Every known parameter once (the baseline) | accepted |
| P-10 | Completeness guard | a loop over the authoritative set, the same constant the parser checks, repeats each name and expects the error naming it. It covers exactly that set; it does not detect a key an extractor reads outside the set (see Design, "One place for the rule") |
| P-11 | The authoritative set has the ten names | a test asserts the set equals the ten names this issue lists, so adding or removing one is a deliberate edit of the test |

### Scrape (`scrape.rs`)

| ID | Case | Expected |
| -- | ---- | -------- |
| S-1 | Repeated `info_hash` with different hashes | every hash returned (the BEP 48 form) |
| S-2 | Repeated `info_hash` with identical hashes | unchanged from `develop`: pinned by a test that states the current behavior |
| S-3 | An unknown parameter repeated in a scrape | accepted |
| S-4 | The cap of #3143 | unchanged: this change adds no test of its own for it and does not alter it |

### Contract tests (`axum-http-server`, `receiving_an_announce_request.rs`)

| ID | Case | Expected |
| -- | ---- | -------- |
| C-1 | `port=1&port=2` | bencoded `failure reason` naming `port`, no value |
| C-2 | `port=1&port=1` (Q2) | same refusal |
| C-3 | `info_hash` repeated (Q4) | same refusal, naming `info_hash`; the peer is not registered under either hash |
| C-4 | One `port` | accepted (the baseline) |
| C-5 | A scrape with two `info_hash` values | both reported |
| C-6 | An unknown repeated parameter | accepted |

The wire is what a client sees; the parser tests do not replace these.

No parity test with UDP: BEP 15 has no repeated field (see Background).

## Implementation Plan

Strategy: one small progressive change, tests first, after the maintainer decides and the spec PR
merges. No spike and no parallel work.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output | Depends on | Verified by |
| --- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1  | DONE | Maintainer decision A, B or C (Q1 to Q4 answered) | A row in the Decision History with the option and the reasons; answers to Q1 to Q4. | None | The row exists |
| T2  | DONE | Scaffolding, then tests, red | First the API scaffolding with no behavior change: `get_param` returns a `Result` that is always `Ok` (still the first value), the new error type and `ParseAnnounceQueryError` variant exist, the authoritative set exists, callers compile; the existing tests stay green. Then every test of the matrix above, each as its own test. The repeat tests compile and fail on behavior (they get `Ok` with the first value); the baseline and unchanged-behavior tests pass. | T1 | `cargo test -p torrust-tracker-http-protocol` compiles; the repeat tests fail for the stated reason |
| T3  | DONE | `Query` accessor and announce change (A) | `get_param` returns the error on a repeated key, the parser checks the authoritative set before any extractor, all ten extractors (announce `info_hash` included) propagate the error. | T2 | `cargo test -p torrust-tracker-http-protocol` |
| T4  | DONE | Contract test | Green against a running HTTP tracker. | T3 | `cargo test -p torrust-tracker-axum-http-server` |
| T5  | DONE | Documentation | Rustdoc of `Query` (no first-wins doctest under A; `get_param` documents that it now fails on a repeated key, as the notice of the breaking change), of the announce request and of the new variant; the pull request description names the breaking change. | T1 | `cargo doc` for the package builds; review |
| T6  | DONE | ADR inventory row | One row: "Announce: a repeated scalar parameter", the verdict per protocol, this issue linked. | T1 | `linter all`; maintainer review |
| T7  | DONE | Final recheck | Repeat V1 on the final build and record it as V2. | T3, T4 | New section in `manual-verification-evidence.md` |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Decision History row | Commit with the spec update. |
| T2, T3 | Tests and the production change | Commit after focused validation and the test design review. |
| T4 | Contract test (the final test increment) | Stop for maintainer review after the test design review and before this commit, final verification or the pull request. |
| T5 | Rustdoc | Commit after `linter all`. |
| T6 | ADR inventory row | Commit after `linter all`. |
| T7 | Evidence | Commit with the progress-log entry. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review after each passing test increment, and sign every commit with GPG. Stop
for maintainer review after the final increment, before final verification or a pull request.

## Decision History

| When (UTC) | Where | Decision | Why |
| ---------- | ----- | -------- | --- |
| Before 2026-12-08 | `Query::get_param`, its doctest and unit test | First value of a repeated key | Not recorded; the rustdoc describes the behavior of the generic type and gives no reason. |
| 2026-11-11 | The #2842 ADR | Rule 1: not silently ignored. Inventory has no row for a repeated parameter. | The inventory did not look at the query syntax. |
| 2026-12-03 | Spec of PR #3161, finding F5 | Recorded, not decided. | Found by probing `port=1&port=2`. |
| 2026-12-08 | Maintainer, via the session that started this one | The duplicate part of F5 becomes this issue. Leading `+` and zeros stay accepted. | Scope split. |
| 2026-12-08 | This spec | Proposed: A. | See "Decision to make". |
| 2026-12-09 | Maintainer, in the session that holds this spec ("Choose A") | Option A: reject any repeated scalar announce parameter with a `failure reason` naming the parameter. Identical repeats are refused too (Q2). `Query::get_param` becomes fallible and stays public (Q3). The check covers announce `info_hash` (Q4). | Reasons as in "Decision to make". Q3: the package will be published and external projects may use it, so the method is not removed. |

What would change the decision later: a report of a real client or a real tracker URL that repeats
a scalar key (then option C or B, with a register row); the rejection counter showing repeated
keys in real traffic.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-announce-duplicate-params/ISSUE.md` (moved to `docs/issues/open/3234-http-announce-duplicate-params/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR #3182, merged 2026-12-09)
- [x] GitHub issue created and issue number added to this spec (#3234)
- [x] Spec-only PR merged into `develop` before implementation (PR #3182: the draft and its decision; the move to `open/` is this change)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-08 19:04 UTC - Claude Code (Sonnet 5.5) - Drafted the spec. Reproduced the finding on `develop` at `eb9439295` with a local tracker (`manual-verification-evidence.md`, V1). Read the parsers of eight other trackers and six clients (`external-evidence.md`, by a research subagent). Read the sibling specs #3148 and #3167 and, for the others, their subjects as the finding register and the task brief give them (not their text); the interaction table is to be rechecked against each before implementation. Waiting for the maintainer's decision.
- 2026-12-09 17:56 UTC - Claude Code (Sonnet 5.5) - Maintainer chose option A (Q1). Recorded in the Decision History; Q2 to Q4 stay open with their recommendations as working assumptions. Reworded the #3148 mentions that still said it was in flight (it has merged).
- 2026-12-09 18:29 UTC - Claude Code (Sonnet 5.5) - Maintainer answered Q2 (refuse identical repeats), Q3 (`get_param` fallible, stays public) and Q4 (cover announce `info_hash`). Recorded in the Decision History and the design; all four questions closed.
- 2026-12-09 18:50 UTC - Claude Code (Sonnet 5.5) - Maintainer asked that every edge case, the ones behind Q2 to Q4 included, has its own unit test. Rewrote the Regression Test Strategy as a case matrix (Q-1 to Q-13, 20 per-parameter tests, P-1 to P-10, S-1 to S-4, C-1 to C-6); AC2, AC3 and T2 follow it. Cases Q-9, Q-10 and S-2 pin behavior of `develop` that was not re-checked while writing the spec; the tests record what it is.
- 2026-12-09 19:30 UTC - Claude Code (Fable 5.2) - Review round 4 (CodeRabbit): the design names one authoritative parameter set that the parser and the completeness test share, and says what the test does not catch; P-4 and P-5 are no longer left open; P-11 added; T2 starts with API scaffolding so the red tests compile and fail on behavior.
- 2026-12-11 17:44 UTC - Claude Code (Sonnet 5.5) - The maintainer said to proceed after PR #3182 merged. Created issue #3234 as `josecelano-bot`; it has no Type yet because the bot cannot set one (the maintainer sets Bug). Moved the spec from `drafts/` to `open/3234-...`, filled the frontmatter, retitled it for the decision (the draft title asked the question) and updated the checkpoints and paths. No code yet.
- 2026-12-11 18:26 UTC - Claude Code (Sonnet 5.5) - Review of PR #3237 (da2ce7, nit): T1 set to `DONE` and AC1 ticked with its evidence, because the Decision History row of 2026-12-09 records option A and Q1 to Q4 are answered.
- 2026-12-14 11:15 UTC - Claude Code (Sonnet 5.5) - Implemented after the maintainer approved the tests: scaffolding, the refusal with all matrix tests, the contract tests, the crate docs, the ADR row and amendment, and V2 on a real tracker (all five probes refused or unchanged as expected). Rebased onto `develop` first: it had moved by 248 commits, and two tests added by the numwant spec (first value of a repeated `numwant`) pinned the rule this issue removes, so they became refusal tests. Q-10 pinned that `Query` compares names as written, without percent-decoding. M1 found that the log shows the request `uri` and a `200 OK` response, not the failure reason.
- 2026-12-14 11:17 UTC - Claude Code (Sonnet 5.5) - `linter all` exits 0 and `cargo machete` is clean on the branch; the pull request is next.
- 2026-12-14 13:55 UTC - Claude Code (Sonnet 5.5) - PR #3259 merged as `a28fcedd8` with the maintainer's ACK on its head `4403cc39a`; issue #3234 closed; spec archived to `docs/issues/closed/`. Not ticked: the issue-local retrospective, the reviewer-validated boxes and the reviewer reply files (no material discovery needed a retrospective, and the only reviews were the maintainer's ACK and a CodeRabbit limit notice).

## Acceptance Criteria

- [x] AC1: The Decision History has a row with the maintainer's choice (A, B or C) and the reasons.
- [x] AC2: Every case of the Regression Test Strategy matrix (Q-1 to Q-13, the 20 per-parameter tests, P-1 to P-11, S-1 to S-4, C-1 to C-6) has its own named test; each of the ten parameters is covered with different and with identical values; the refusal names the parameter and no value.
- [x] AC3: The contract tests C-1 to C-6 pass, including the refusal of identical repeats (Q2) and of a repeated `info_hash` (Q4).
- [x] AC4: A scrape with a repeated `info_hash` still reports every hash (unchanged).
- [x] AC5: An announce that repeats an unread parameter is accepted (unchanged).
- [x] AC6: Under A, no public `Query` method returns one of several values silently; the first-wins rustdoc, doctest and unit test are gone or rewritten. Under B, the rustdoc says it is deliberate and why.
- [x] AC7: The ADR inventory has a row for the repeated scalar parameter that links this issue.
- [x] `linter all` exits with code `0` (stable toolchain run of the `linter` binary on 2026-12-14, exit 0; `cargo machete` reports no unused dependency)
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-axum-http-server`
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M0  | Baseline before any change | The probe script of V1 against a local tracker | A repeated scalar parameter accepted, first value used | DONE | `manual-verification-evidence.md` section V1 |
| M1  | Final recheck on the final build | The same script | A: each repeated-parameter request gets a `failure reason` naming the parameter, the scrape with two hashes still works, the single-parameter announce is accepted; record what the `request` and `response` log lines show for a refused announce. B: the replies of V1 | DONE | `manual-verification-evidence.md` section V2 |

Record the toolchain for every validation command result.

### Disposable Verification Scripts

None planned. The V1 script is in the evidence file as a table of requests.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Decision History row of 2026-12-09 (option A; Q2 to Q4 answered) |
| AC2   | DONE                   | Query: 14 tests in `query.rs::tests::url_query::a_scalar_param` (Q-1 to Q-12 and the from-pairs case; Q-13 is the doctest of `get_param`). Announce: `announce.rs::tests::announce_request::when_a_scalar_param_is_repeated`, 20 rstest cases (10 params, different and identical values) plus 13 tests (P-1 to P-7, P-9, P-10 and P-11; P-8 is the same test as P-7, which appends the unknown repeated param to a query that carries every known param once). 192 tests pass in `torrust-tracker-http-protocol`. |
| AC3   | DONE                   | `receiving_an_announce_request.rs::when_a_scalar_param_is_repeated`: 5 tests (C-1 to C-4 and C-6). C-5 (a scrape with two hashes) is the existing `should_accept_multiple_infohashes` in `receiving_an_scrape_request.rs`, not a new test. 88 tests pass in `torrust-tracker-axum-http-server`. |
| AC4   | DONE                   | `scrape.rs::...::and_info_hash_is_repeated` (S-1 to S-3) and V2 request 5 (both hashes reported). S-4 (the cap of #3143) is covered by its existing tests, which pass unchanged. |
| AC5   | DONE                   | `it_should_accept_an_unknown_param_that_appears_twice` (unit and contract) pass. |
| AC6   | DONE                   | `get_param` returns `Result<Option<String>, RepeatedParamError>`; its first-wins doctest and the test `should_ignore_duplicate_param_values_when_asked_to_return_only_one_value` are removed; the doctest now shows the `Err`. The two numwant tests of the numwant spec that pinned first-wins were replaced by refusal tests. |
| AC7   | DONE                   | A row of the inventory and an amendment entry of the ADR of issue #2842, linking issue #3234. |

UDP parity (rule 7) is not applicable: BEP 15 has a fixed layout and no field can repeat.

## Risks and Trade-offs

- **A tracker URL that already carries one of the ten keys** would work today (first value) and fail
  under A. Clients append their own parameters after the URL's query with no de-duplication, so
  such a URL repeats the key. No such URL or report was found. Mitigation: the failure reason names
  the parameter so an operator can find it. The rejection counter of #3148 is a merged spec only: it
  has no implementation and no issue yet, and this issue adds no metric. Until it exists, an
  operator can find a repeated key in the tracker's INFO `request` lines, which carry the full
  `uri` (observed in V1); the `response` line shows only the status, so whether a refusal is
  visible there is checked in M1. If this change lands first, the counter is not a mitigation.
- **The recommendation is a policy choice** under an ADR rule, backed by a pollution argument and a
  disagreement among other trackers, not by evidence about clients. The case for B is recorded.
- **A public method of `torrust-tracker-http-protocol` changes** (`Query::get_param`). It has no
  other user in the workspace. Mitigation: the method stays, with a fallible signature, the notice is its rustdoc and the pull request description (T5; Q3).
- **The sibling specs touch the same extractors.** Mitigation: the table above, and a rebase by
  whoever merges second.
- **The probe covered one tracker build.** The unit tests, not the probe, are the lasting
  protection.

## Open Questions for the Maintainer

All four questions are answered (see the Decision History):

1. A, B or C? A.
2. Identical repeats (`port=1&port=1`) are refused too.
3. `Query::get_param` becomes fallible and stays public; it is not removed.
4. The check covers announce `info_hash`.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #2842 (the rule), #1347 (EPIC where F5 was found)
- Related PRs: #3161 (http-protocol test spec, finding F5), #3142 (announce `ip`), #3143 (scrape
  cap), #3144 (`port=0`), #3146 (`numwant`), #3148 (rejection counter), #3165 (how ADRs are
  amended), #3167 (empty `event`)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [BEP 3](https://www.bittorrent.org/beps/bep_0003.html),
  [BEP 15](https://www.bittorrent.org/beps/bep_0015.html),
  [BEP 48](https://www.bittorrent.org/beps/bep_0048.html)
