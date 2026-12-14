---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p3
epic: null
github-issue: 3187
spec-path: docs/issues/closed/3187-http-announce-empty-event/ISSUE.md
branch: "3187-http-announce-empty-event"
related-pr: 3233
last-updated-utc: "2026-12-14 09:40"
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
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/udp-protocol/src/request.rs
    - packages/udp-protocol/src/announce.rs
    - packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs
    - docs/issues/closed/3187-http-announce-empty-event/manual-verification-evidence.md
    - docs/issues/closed/3187-http-announce-empty-event/external-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3187 - HTTP announce: accept `event=` (empty value) as no event, as BEP 3 allows, and pin it with tests

## Goal

Decide, with recorded evidence, whether an HTTP announce with `event=` (the key present, the value
empty) is refused, as today, or handled as a regular announce, as one reading of BEP 3 allows.
Then make the code, the tests, the documentation and the #2842 ADR say the same thing.

## Background

The ADR
[Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(issue #2842) sets the rule: a value a client sends that its protocol specification does not
allow is rejected; a tolerance needs recorded evidence. Its inventory has one row for the event,
"Announce event outside the defined set: rejected on UDP, rejected on HTTP, consistent". The row
does not say what the defined set is on HTTP, and there the specification is not clear.

The finding came from the spec of a sibling issue (PR #3142, the announce `ip` parameter; its open
question 6), which read the parser and did not run it. It is confirmed here.

### What the specification says

BEP 3, on the `event` key (BEP 52 repeats the sentence word for word):

> This is an optional key which maps to `started`, `completed`, or `stopped` (or `empty`, which
> is the same as not being present). If not present, this is one of the announcements done at
> regular intervals.

The sentence has three readings:

1. **The word.** `empty` is a fourth keyword: `event=empty`. In the published BEP the word has
   the same literal markup as `started`, `completed` and `stopped`.
2. **The empty string.** The key may map to an empty value: `event=`. "Maps to ... empty" reads
   this way in plain English, and a keyword whose only meaning is "as if I were not here" would
   be an odd thing to define.
3. **Neither.** "Empty" only describes the key being absent.

No BEP and no other document read for this issue says which one is meant.

### What the tracker does (`develop` at `3ba958773`, reproduced 2026-12-03)

`impl FromStr for Event` in `packages/http-protocol/src/v1/requests/announce.rs` accepts
`started`, `stopped`, `completed` and the word `empty`, and returns `InvalidParam` for anything
else. `extract_event` calls it whenever the key is present, so the empty string is refused.
`Event::Empty` and an absent key both become `AnnounceEvent::None` in
`packages/http-core/src/services/announce.rs`.

Run against a local tracker (commands and replies in
[manual-verification-evidence.md](manual-verification-evidence.md), V1):

| Request | Reply |
| ------- | ----- |
| no `event` key | accepted (regular announce) |
| `event=` | refused: `Invalid announce request: invalid param value  for event` |
| `event=empty` | accepted (regular announce) |
| `event=started`, `completed`, `stopped` | accepted |
| `event=paused`, `event=Started` | refused: `invalid param value ... for event` |

So the tracker implements reading 1 only.

UDP, read from the code and not run: the BEP 15 event field is always present, 0 means none, and
a value outside `0..=3` is refused with "Invalid announce event"
(`Request::parse_bytes` in `packages/udp-protocol/src/request.rs`). UDP has no way to express
"present but empty", so there is nothing to align between the protocols (rule 7 of the ADR
applies to a value both wire formats can express).

### Tests that pin it today

- `it_should_fail_if_the_event_param_is_invalid` and
  `it_should_name_an_invalid_event_and_no_source_path_when_the_event_is_parsed_on_its_own`
  (parser, `announce.rs`): values `INVALID_EVENT_VALUE` and `x`.
- `should_fail_when_the_event_param_is_invalid` (contract test in
  `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`):
  values `0`, `-1`, `1.1`, `a`, `Started`, `Stopped`, `Completed`.
- A case in `packages/http-core/src/services/announce.rs` checks that `Event::Empty` converts to
  `AnnounceEvent::None`.

No test sends `event=` and no test parses `event=empty`. Both behaviors exist only by
construction, so whichever way this issue is decided, tests are missing.

### Evidence from other implementations

Full tables, with commits, files and lines, are in [external-evidence.md](external-evidence.md).
In short:

- **Trackers.** Of nine other trackers read, six accept `event=` and six accept `event=empty`
  (two different sets of six).
  opentracker, XBT Tracker and Ocelot accept any value. webtorrent `bittorrent-tracker` and the
  qBittorrent embedded tracker accept exactly the two forms. chihaya accepts the empty string and
  refuses the word. aquatic accepts the word and refuses the empty string. BitTorrent "mainline"
  5.2.2 and BitTornado refuse both.
- **Clients.** None of the nine clients read sends `event=` or `event=empty` over HTTP. All of
  them leave the key out of a regular announce: libtorrent (arvidn), Transmission, libtorrent
  (rakshasa, rTorrent), aria2, BiglyBT, anacrolix/torrent, the webtorrent client, BitTornado and
  mainline.
- **A recorded case of the ambiguity.** In 2020 anacrolix/torrent sent the word `empty` in
  WebTorrent announces and a tracker that expected the empty string closed the connection. The
  report says BEP 3 "isn't clear" on which is meant. That was on WebSocket, not HTTP.

Not verified: no request was captured from a running client (source reading only); closed-source
clients (µTorrent) were not checked; nothing is known about what operators see in production,
because the tracker has no rejection counter yet and logs nothing for a refused announce.

## Decision to make

**Decided on 2026-12-09 by the maintainer: option B.** He reads the BEP 3 sentence as readings 1
and 2 at the same time: the word `empty` and the empty string are both allowed. He pointed out
that the published BEP gives `empty` the same format as the other allowed values. The tracker
accepts both forms as "no event"; there is no row in the register of tolerances. The rest of this
section is kept as it was written before the decision.

| Option | Behavior | Under the #2842 rule |
| ------ | -------- | -------------------- |
| A. Keep rejecting `event=` | No behavior change against `develop`. Add the missing tests and say in the docs and in the ADR inventory that the HTTP set is `started`, `completed`, `stopped` and the word `empty`. | The tracker chooses reading 1 and treats the empty string as not allowed. |
| B. Accept `event=` as absent, as specification-allowed | `event=` is a regular announce, like an absent key and like `event=empty`. No row in the register of tolerances: the value is one the specification allows, not a tolerated malformed value. | The tracker accepts both readings of an unclear sentence. |
| C. Accept `event=` as a registered tolerance | Same behavior as B, with a row in the register (evidence, metric, "reconsider when"). | Needs evidence that real clients send `event=` (rule 3). There is none: no client read sends it. |

**Recommendation: B.** Reasons, in order of weight:

1. The first test of the #2842 rule is what the specification allows, not what clients send. BEP 3
   names "empty" and says it "is the same as not being present". The empty string is a fair
   reading of that sentence, independent implementers have read it that way (chihaya; the 2020
   anacrolix/torrent report), and the document does not settle it. Refusing `event=` means
   refusing a request that a careful reader of the specification could send.
2. C is not available. It needs client evidence and the evidence gathered says the opposite. If
   the maintainer rejects reading 2 as a reading of the specification, the answer is A, not C.
3. B costs one match arm and no domain change: the value becomes `None`, which the domain already
   has (rule 6). It adds no state and no parity problem with UDP.
4. Six of nine other trackers accept `event=`. This is not evidence under the ADR (other trackers
   are not clients); it only shows B is not unusual.

The case for A, so that it is on record: no client read sends `event=`, so B changes nothing
anyone is known to observe; the mainline tracker refuses it; the published BEP typesets `empty`
as a keyword; and the sibling `ip` spec (PR #3142) is about to make an empty `ip=` a rejection, on
the grounds that "empty means absent" is not a rule of this tracker. The difference from `ip` is
that BEP 3 says nothing about an empty `ip`, and does talk about an empty `event`. Under A the
tracker stays strict and uniform: every optional parameter with an empty value is refused.

This recommendation is an interpretation of an ambiguous sentence, not a fact. It does not rest
on any belief about what clients do.

### Effect on the #2842 ADR

Whatever is chosen, the inventory row "Announce event outside the defined set" is amended to name
the set per protocol: UDP `0..=3`; HTTP `started`, `completed`, `stopped`, the word `empty`, and
(under B or C) the empty string. It also records that BEP 3 is ambiguous here and links this
issue.

- A or B: no row in the register of tolerances.
- C: one row in the register, which cannot be written without evidence.

The amendment follows the rule for patching ADRs that a separate issue is defining (spec
PR #3165). If that rule is not merged when this issue is implemented, the amendment uses the form of
the ADR's existing "Amendment of 2026-12-02" note.

## Decision History

The record of what the tracker did with an empty event, why, and why it changed. The
implementation copies the rows that matter into the ADR amendment.

| When (UTC) | Where | Decision | Why | Why it replaced the one before |
| ---------- | ----- | -------- | --- | ------------------------------ |
| 2023-02-15 | Commit `74ed59221` (#184, Axum HTTP tracker, optional announce params) | `Event` has `started`, `stopped`, `completed`. Any other value of a present key, including the empty string and the word `empty`, is an invalid parameter. | Not recorded. On 2023-03-30 commit `11d87317b` (#266) added the rustdoc "If the event is not present or empty that means that the peer is just updating its status"; the parser did not implement "or empty". | First implementation. |
| 2025-02-27 | Commit `81675988c` (#1309, "align our HTTP Announce Events with the aquatic one") | Add `Event::Empty`, parsed from the word `empty`. The empty string is still refused. | The commit message: "To simplify conversions" with the aquatic UDP event type, and "To properly implement BEP 3. The new `empty` option is defined in the protocol and was missing in our implementation." | It took reading 1 of BEP 3, as aquatic's HTTP protocol crate does. Nothing shows that reading 2 was considered. No client evidence was recorded. The commit is in no release tag: at `v3.0.0`, the latest one, the parser matches `started`, `stopped` and `completed` only, so the released tracker refuses both `event=` and `event=empty`. |
| 2026-11-11 | The #2842 ADR | General rule: reject what the specification does not allow; tolerate only with evidence. Inventory row: event outside the defined set is rejected on both protocols, "Consistent". | UDP and HTTP disagreed about `left` by accident. | The row did not look at what "the defined set" is on HTTP. |
| 2026-12-03 | Spec of the `ip` issue (PR #3142), open question 6 | No decision. The finding is recorded: `event=` is refused while BEP 3 may allow it. | Found while reading the parser for the `ip` parameter. | Opened the question this issue answers. |
| 2026-12-03 | This spec | Proposed: B (accept `event=` as absent, specification-allowed). Not decided. | See "Decision to make". | Waits for the maintainer. |
| 2026-12-09 | The maintainer, in the session that wrote this spec, after PR #3167 had both ACKs | B: accept `event=` as no event, keep the word `empty`. Specification-allowed, no register row. | His reading of BEP 3: the sentence means reading 1 and reading 2 at the same time. The published BEP formats `empty` like the other allowed values. He asked what other trackers do before confirming: five of nine accept both forms, and two of those (webtorrent `bittorrent-tracker`, the qBittorrent embedded tracker) accept exactly the two forms. | The 2025 change took reading 1 only and refused the empty string. |

What would change the decision later, and where to record it:

- An authoritative clarification of BEP 3 (a change to the BEP, or a statement from its
  maintainers): follow it, and add a row here and in the ADR.
- The rejection counter of the #2842 ADR (rule 5, spec PR #3148) showing real `event=` requests
  while they are refused (option A): that is the evidence option C needs.
- The same counter showing `event=empty` is never sent does not by itself remove the keyword: it
  is allowed by reading 1.

## Scope

### In Scope

- The maintainer's decision among A, B and C, recorded in the Decision History.
- The parser change for B or C (`extract_event` or `FromStr for Event`).
- Tests for `event=` and `event=empty` at the parser and at the HTTP contract level.
- The rustdoc of `Event` and of `Announce::event`. Today the first says "not present or empty"
  without saying what empty means, and the second says "It can be `Started`, `Stopped` or
  `Completed`" and does not mention `empty`.
- The amendment of the #2842 ADR inventory row.

### Out of Scope

- `event=paused` (BEP 21) and UDP event 4. libtorrent and Transmission send `event=paused` for a
  partial seed and libtorrent sends 4 over UDP; this tracker refuses both. This is a separate
  finding with client-source evidence, recorded at the end of
  [external-evidence.md](external-evidence.md). It needs its own issue.
- Removing the word `empty` from the accepted set.
- Case-insensitive event names (chihaya lowercases; BEP 3 gives lowercase names).
- A key with no `=` (`&event`), which is a malformed query, not an event value.
- Empty values of other parameters (`ip=`: PR #3142; `numwant=`: PR #3146).
- The rejection counter itself (PR #3148). This issue adds no metric.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (the rule; its inventory row is amended here).
- ADRs to create: None known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Classified as a bug under option B: the tracker refuses a request the specification can be read
to allow. Under option A there is no defect in the code; the work is then tests and
documentation, and this section and the next reduce to the baseline already recorded. The
sequence follows the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Analysis: done. `extract_event` passes the empty string to `Event::from_str`, which has no arm
  for it.
- Reproduction against a real artifact: done on 2026-12-03,
  [manual-verification-evidence.md](manual-verification-evidence.md), V1.
- Regression-test boundary: see the next section.
- Red: add the tests first and see the `event=` test fail (B).
- Fix: the smallest change that maps an empty `event` value to "no event" (B).
- Green and final like-for-like recheck: rerun the tests, then repeat V1 after the last
  production change and record it as a new section of the evidence file.

## Regression Test Strategy

The causal seam is the parser: `Announce::try_from(Query)` in
`packages/http-protocol/src/v1/requests/announce.rs`. A unit test there is the smallest
deterministic test that fails for the defect: a query with `event=` must parse and give the same
event as `event=empty` (`Event::Empty`); the domain maps that and an absent key (`None`) to the same
`AnnounceEvent::None` in `peer_from_request`, which the contract test checks through the stored peer. One contract test in `axum-http-server` covers the
wire, because the failure reason is what a client sees.

Under A the same two places get tests that expect the rejection, and no red step exists.

## Implementation Plan

Strategy: one small progressive change, tests first. No spike is needed and nothing runs in
parallel.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output | Depends on | Verified by |
| --- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1  | DONE | Maintainer decision A, B or C | A row in the Decision History with the option and the reasons. Decided: B (2026-12-09). | None | The row exists and names the maintainer's reasons |
| T2  | DONE | Parser tests for the event set | Unit tests in `announce.rs`: `event=empty` parses to the "no event" outcome; `event=` parses to the same outcome (B, C) or fails with `InvalidParam` (A). | T1 | B, C: the `event=` test fails before T3 and passes after it. A: both pass at once |
| T3  | DONE | Parser change (B or C only) | An empty `event` value gives the same result as an absent key. C also adds the code comment that links to the ADR (rule 4). | T2 | `cargo test -p torrust-tracker-http-protocol` |
| T4  | DONE | Contract test | One test in `receiving_an_announce_request.rs` sends `event=` and `event=empty` to a running HTTP tracker and asserts the chosen replies. | T3 (B, C) or T2 (A) | `cargo test -p torrust-tracker-axum-http-server` |
| T5  | DONE | Documentation | The rustdoc of `Event` and `Announce::event` names the accepted values and says which reading of BEP 3 the tracker takes. | T1 | `cargo doc` for the package builds; review |
| T6  | DONE | Amend the #2842 ADR | Inventory row as in "Effect on the #2842 ADR"; register row only under C. | T1 | `linter all`; maintainer review |
| T7  | DONE | Final recheck | Repeat V1 on the final build and record it. | T3, T4 | New section in `manual-verification-evidence.md` |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Decision History row | Commit with the spec update. |
| T2, T3 | Parser tests and, under B or C, the parser change | Commit after focused validation and the test design review. |
| T4 | Contract test | Commit after focused validation and the test design review. |
| T5 | Rustdoc | Commit after `linter all`. |
| T6 | ADR amendment | Commit after `linter all`. |
| T7 | Evidence | Commit with the progress-log entry. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review after each passing test increment, and sign every commit with GPG. Stop
for maintainer review after the final increment, before final verification or a pull request.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-announce-empty-event/ISSUE.md` (moved to `docs/issues/closed/3187-http-announce-empty-event/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR #3167, ACK of the maintainer and of da2ce7 on `e099e8f10`)
- [x] GitHub issue created and issue number added to this spec (#3187)
- [x] Spec-only PR merged into `develop` before implementation (PR #3167, merge commit `86a5bff4e`)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 16:31 UTC - Claude Code (Claude Fable 5.2) - Drafted the spec. Verified the finding on `develop` at `3ba958773` by reading the parser and by running a local tracker (`manual-verification-evidence.md`, V1). Read the specifications, nine other trackers and nine clients (`external-evidence.md`). Searched the issues and the specs of this repository for a duplicate and found none; #1309 (closed) is where the word `empty` came from.
- 2026-12-03 17:01 UTC - Claude Code (Claude Fable 5.2) - Applied the four findings of da2ce7 review 6174467474 on PR #3167, each checked against the tree: six other trackers accept `event=empty`, not five (also in `external-evidence.md`); the rustdoc of `Announce::event` does not mention `empty`; the word `empty` is in no release tag (`v3.0.0` refuses both forms), recorded in the Decision History, option A and open question 4.
- 2026-12-09 13:56 UTC - Claude Code (Claude Fable 5.2) - PR #3167 merged (merge commit `86a5bff4e`). Created GitHub issue #3187 and moved the spec to `docs/issues/closed/3187-http-announce-empty-event/`. Recorded the maintainer's decision of 2026-12-09 (option B) in the Decision History, "Decision to make", T1, AC1 and the open questions. The bot account could not set the issue Type field; the maintainer has to set it to Bug.
- 2026-12-11 17:32 UTC - Claude Code (Claude Sonnet 5.5) - Implemented T2 to T7 on branch `3187-http-announce-empty-event`: parser tests first (red: `event=` refused), then the `""` arm in `impl FromStr for Event` (`event=` parses to `Event::Empty`, as the word does; the domain maps it to `AnnounceEvent::None`); contract test; rustdoc; ADR inventory row and an Amendments entry; V2 recorded. The contract test announces without `ip` because the default test config refuses client-supplied IPs. Acceptance rows are left for the reviewer. Completion review: no retrospective needed; the implementation followed the plan with no deviation.
- 2026-12-11 19:02 UTC - Claude Code (Claude Sonnet 5.5) - Correction of the 17:32 entry, after review 6304199935 of da2ce7 on PR #3233: its timestamp was a placeholder (`%s`), now filled with the time of the work. "No deviation" was wrong: the Commit Points table planned a commit per task and the branch had two commits (see Implementation Completion Review). The red and green runs are now recorded in `manual-verification-evidence.md` (section V3). Frontmatter `status`, `branch` and `related-pr` now describe the implementation stage.
- 2026-12-14 09:40 UTC - Claude Code (Claude Sonnet 5.5) - PR #3233 merged on 2026-12-14 09:23 UTC (merge commit `9d547e9321ed528b6dc96eee3e3fe48788aff81f`); issue #3187 is closed. Archived the spec to `docs/issues/closed/`, set `status: done`, ticked the checkpoints and set AC2 to AC6 to DONE on the evidence of da2ce7's approval of the final head (review 6308066336) and the two ACKs of `658ec3ce8`. Repaired the links of the #3205 spec.

## Acceptance Criteria

- [x] AC1: The Decision History has a row with the maintainer's choice (A, B or C) and the reasons.
- [ ] AC2: A parser unit test and an HTTP contract test each send `event=`, and each asserts the chosen outcome: a regular announce (B, C) or the `invalid param value` failure (A).
- [ ] AC3: A parser unit test and an HTTP contract test each send `event=empty` and assert a regular announce.
- [ ] AC4: Under B or C, an announce with `event=` gets the same reply as the same announce without the key, and the peer is stored with no event. Under A, behavior is unchanged.
- [ ] AC5: The rustdoc of `Event` and `Announce::event` lists the accepted values and states the reading of BEP 3 the tracker takes.
- [ ] AC6: The #2842 ADR inventory row names the event set per protocol and links this issue. Under C only, the register of tolerances has a complete row.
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

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M0  | Baseline before any change | The `curl` loop of V1 against a local tracker | `event=` refused, `event=empty` accepted | DONE | `manual-verification-evidence.md` section V1 |
| M1  | Final recheck on the final build | The same loop | B, C: `event=` gets the same reply as no key. A: the same replies as V1. `event=empty` accepted in every case | DONE | `manual-verification-evidence.md` section V2 |

Record the toolchain for every validation command result.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Decision History, row of 2026-12-09 |
| AC2   | DONE                   | Parser test `it_should_read_an_empty_event_value_and_the_word_empty_as_no_event`; contract test `should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key` (red without the fix, green with it) (validated: da2ce7 approved head `658ec3ce8` of PR #3233 and ACKed it, as did the maintainer) |
| AC3   | DONE                   | Same two tests (`event=empty` case) (validated: da2ce7 approved head `658ec3ce8` of PR #3233 and ACKed it, as did the maintainer) |
| AC4   | DONE                   | The contract test compares the replies byte for byte and asserts the stored peer has `AnnounceEvent::None`; manual V2 (validated: da2ce7 approved head `658ec3ce8` of PR #3233 and ACKed it, as did the maintainer) |
| AC5   | DONE                   | Rustdoc of `Event` and `Announce::event` in `announce.rs` (validated: da2ce7 approved head `658ec3ce8` of PR #3233 and ACKed it, as did the maintainer) |
| AC6   | DONE                   | Inventory row and Amendments entry of 2026-12-11 in the #2842 ADR; no register row (validated: da2ce7 approved head `658ec3ce8` of PR #3233 and ACKed it, as did the maintainer) |

## Risks and Trade-offs

- The recommendation rests on reading an ambiguous sentence. Mitigation: the three readings and
  the evidence for each are recorded, and the maintainer decides.
- B widens what the tracker accepts with no client known to need it. The cost is one parser arm;
  the risk is that it is later seen as a tolerance without evidence. Mitigation: the ADR
  inventory row says it is specification-allowed and why.
- A keeps refusing a request that six of nine other trackers accept, and nothing would show it:
  a refused announce is not logged or counted today. Mitigation: the rejection counter
  (PR #3148), once it exists.
- The client evidence is source reading of current versions. An old or closed-source client could
  behave differently. This is stated, not assumed away.
- Assumption: the sibling specs (PR #3142, #3146, #3148, #3165) merge in some form. This issue
  does not depend on any of them to be implemented.

## Open Questions for the Maintainer

State on 2026-12-09: question 1 is answered (B). Question 2 was not answered as a general rule; for
this field the maintainer read BEP 3 as allowing both forms. Question 3: the maintainer started a
separate session for the `event=paused` finding. Question 4: his reading includes reading 1, so
the word `empty` stays accepted. The questions are kept as they were asked.

1. A, B or C? The recommendation is B. Option C cannot be registered without client evidence.
2. Is "the specification is ambiguous and one fair reading allows the value" enough to call a
   value specification-allowed under rule 1 of the #2842 ADR, with no register row? If not, the
   answer to question 1 is A.
3. `event=paused` (BEP 21, a Draft) and UDP event 4 are refused, and libtorrent and Transmission
   send them for partial seeds. Should a separate issue be opened for it now? It looks more
   urgent than this one, because it has client evidence.
4. Should the word `empty` stay accepted? This spec keeps it (reading 1, and #1309 added it on
   purpose). No client read sends it and mainline refuses it. The word is accepted only on
   `develop`: `v3.0.0` refuses it, so keeping or removing it changes no released behavior.

## Implementation Completion Review

- Retrospective: `Not needed`. The implementation followed the plan; the one deviation is that the Commit Points table planned a commit per task and the branch first carried the parser tests, the parser arm, the contract test and the rustdoc in one commit and the ADR row, spec and evidence in another (the fixes of review round 1 are separate commits). No design change and no reusable lesson came out of it.

## References

- Related issues: #2842 (the rule), #1309 (added the word `empty`), #184 (first HTTP optional
  parameters), #1448 (demo logs with "Invalid announce event" on UDP)
- Related PRs: #3142 (announce `ip` spec, where the finding was recorded), #3146 (`num_want`),
  #3148 (rejection counter), #3165 (how ADRs are amended)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [BEP 3](https://www.bittorrent.org/beps/bep_0003.html),
  [BEP 15](https://www.bittorrent.org/beps/bep_0015.html),
  [BEP 21](https://www.bittorrent.org/beps/bep_0021.html),
  [BEP 52](https://www.bittorrent.org/beps/bep_0052.html)
