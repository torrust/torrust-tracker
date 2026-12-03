---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md
branch: "{issue-number}-align-ip-adr-with-rejecting-code-spec"
related-pr: null
last-updated-utc: "2026-12-03 15:00"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
    - fix-bug
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/index.md
    - packages/axum-http-server/src/lib.rs
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs
    - docs/issues/drafts/align-ip-adr-with-rejecting-code/manual-verification-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Align the HTTP announce `ip` ADR with the code that rejects non-IP values

## Goal

The ADR for the HTTP announce `ip` parameter and the code say opposite things about a non-IP value.
Make them agree, and pin the agreed behavior with tests.

## Background

This is a finding from the inventory of inbound leniencies in the ADR of #2842
(`20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`). Its
task T4 asked for one follow-up issue per leniency; this is the one for the `ip` parameter. The
verification below was done on `torrust/develop` at the time of writing.

### What the ADR says

`20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` (issue #1985, merged
2026-07-16) decides, in its Decision section:

> Non-IP values (including DNS names) are silently ignored; the tracker falls back to the
> connection IP.

Its last paragraph leaves the door open: "A future issue may choose to return an explicit parse
error for non-IP values (e.g. DNS names) instead of silently ignoring them. Clients MUST NOT send
hostnames in the `ip` field when communicating with Torrust Tracker."

### What the code does

Commit `3820989e6` (`feat(http): validate announce query IP overrides`, 2026-08-19, the work of
the `use_ip_from_query_string` option) took that door. The ADR was not updated.

| Request `ip` value                    | Parsed as                         | Result today                                              |
| ------------------------------------- | --------------------------------- | --------------------------------------------------------- |
| absent                                | `PeerIp::Absent`                  | resolved client address (see below)                       |
| `ip=` (empty)                         | `PeerIp::Empty`                   | resolved client address (see below); the only non-literal form that is not rejected |
| IPv4 or IPv6 literal                  | `PeerIp::Literal`                 | used if `use_ip_from_query_string` is on; `PeerIpOverrideDisabled` error if off |
| DNS name (`localhost`, `example.com`) | `PeerIp::DnsName`                 | rejected, `PeerIpDnsNameUnsupported`, with any policy     |
| other non-empty (`999.999.999.999`)   | `PeerIp::Invalid`                 | rejected, `PeerIpInvalid`, with any policy                |
| bad percent encoding (`%ZZ`)          | `ParseAnnounceQueryError`         | rejected before the service is reached                    |

The **resolved client address** of the absent and empty rows is not always the IP of the TCP
connection. `select_peer_ip_with_policy` starts from the client address the HTTP server resolved,
and `external_ip_for_loopback_connection` may replace it:

1. Without a reverse proxy (`network.on_reverse_proxy = false`), it is the IP of the connection.
2. Behind a reverse proxy (`network.on_reverse_proxy = true`), it is the right-most address of the
   `X-Forwarded-For` header (`ClientIpSources` in
   `packages/http-protocol/src/v1/services/peer_ip_resolver.rs`).
3. If the address from step 1 or 2 is a loopback address and `network.external_ip` is set, the
   tracker uses `network.external_ip` instead.

Step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` describes the same order ("the normal
address-resolution path"). The loopback replacement applies only to the absent and empty rows; a
literal accepted under `use_ip_from_query_string` is used as sent.

Evidence:

- Classification: `PeerIp::from_raw` and `is_dns_name` in
  `packages/http-protocol/src/v1/requests/announce.rs`.
- Policy: `AnnounceService::select_peer_ip_with_policy` in
  `packages/http-core/src/services/announce.rs` (the two `Err` arms); failure-reason texts
  "DNS names are not supported for the announce ip parameter" and "The announce ip parameter must
  be an IPv4 or IPv6 literal".
- Unit tests: `it_should_reject_a_dns_name_peer_ip_under_any_override_policy` and
  `it_should_reject_an_invalid_peer_ip_under_any_override_policy` (same file).
- Contract test:
  `it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters` in
  `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`.
- The ADR of #2842 already records the gap in its inventory table: "The difference between that
  ADR and the code needs its own follow-up; no metric".

So the finding is confirmed, with two details the original report did not have: an empty `ip=` is
still tolerated (and falls back to the resolved client address), and a valid literal is itself rejected when
`use_ip_from_query_string` is off. The old ADR is silent on the second one because the option did
not exist when it was written.

### The rule that applies

The ADR of #2842 says to reject a malformed inbound value unless real clients need the tolerance.
The code already follows it. The old ADR's own evidence points the same way: opentracker and
chihaya accept only IP literals, and "no known client sends a hostname in this field", so there is
no known client to protect with a silent fallback.

## Decision

| Option                                                         | Effect                                                                                                         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| **A. Amend the old ADR to match the code (chosen)**            | Non-IP, non-empty values are rejected with a distinct failure reason. No code change. ADR, tests and docs agree. |
| B. Restore the tolerance                                       | Ignore non-IP values again. Needs evidence of a real client that sends a hostname or garbage in `ip`; a code change, and the #2842 rule would need an exception. |

The maintainer chose **A** on 2026-12-03 (review round 1 of PR #3142). No client evidence for B is
known, and B would reverse a behavior that has been in `develop` since 2026-08-19. The behavior to
document, with no code change:

- A DNS name, another non-empty value that is not an IP literal, and malformed percent encoding are
  rejected, each with its own failure reason.
- An absent `ip` and an empty `ip=` fall back to the resolved client address (the three cases in
  Background).
- A valid IPv4 or IPv6 literal is used when `use_ip_from_query_string` is on and rejected
  (`PeerIpOverrideDisabled`) when it is off. Rejecting it with the option off was a deliberate
  decision of #1987 and stays.

The empty `ip=` fallback is kept. It needs no row in the register of tolerances of the #2842 ADR:
that ADR's own inventory row already classifies the `ip` field as "Not a leniency on HTTP today",
because an empty value carries no address and is handled as the absent optional parameter, not as
a malformed value normalized to something else. The inventory row is updated to say that the empty
fallback is kept for this reason (T2).

### In-place amendment or a new ADR

The argument against editing in place: two ADRs considered editing the original in place and
rejected it, because an ADR records a decision at a date; the original got a short pointer to the
new ADR instead (`20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`
and `20261124120307_let_programs_follow_the_protocol_of_the_host_that_calls_them.md`, section
Considered Alternatives). The precedents of in-place notes are weaker than they look: the errors
ADR got a dated note that points to a new ADR ("Amended on 2026-11-25 by" a link), and the secrecy
ADR's in-place amendment (2026-11-24, issue #2999) only added to its decision. Here the failure
mode of the decision changes, from ignoring a non-IP value to rejecting it.

The maintainer's choice (2026-12-03, for this issue): **patch the old ADR in place**. Why it fits
here: the core decision of the old ADR (accept only IP literals, never resolve DNS names) stands;
only the failure mode for a non-IP value changed, and the old ADR's closing paragraph already
anticipated that change ("A future issue may choose to return an explicit parse error"). Its
Alternatives and Evidence stay valid.

Dependency: a separate session (no issue yet) is writing an ADR on how ADRs are patched and
superseded. It will require a patch log inside each patched ADR (what was patched, when, why).
This issue's amendment follows that rule once it exists, so the amendment carries a patch-log
entry, in the form that ADR sets. This spec does not define the form; see T2.

## Scope

### In Scope

- Amend `20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` in place: a dated
  amendment note (issue number of this issue), the Decision and Consequences text corrected to
  "rejected with a client-visible failure reason; an absent or empty `ip` falls back to the
  resolved client address" (with its three cases), the interplay with `use_ip_from_query_string`
  stated, and a link to the #2842 ADR as the rule.
- Fix `Context`, which says non-IP values are "silently dropped", by stating it in the past tense
  as the pre-amendment behavior.
- Row A of Considered Alternatives keeps its original text as the record of the 2026-07-16
  choice, and gets a short addition after "silently ignore non-IP values": "(amended: rejected
  since `3820989e6`; see the amendment note)". The closing paragraph ("A future issue may choose
  to return an explicit parse error ...") is rewritten in the past tense: commit `3820989e6` made
  that choice and the amendment records it. Its last sentence ("Clients MUST NOT send hostnames
  in the `ip` field ...") stays.
- Fix the stale statements of the current behavior outside the ADR:
  - the crate docs of `packages/axum-http-server/src/lib.rs`, which say the `ip` parameter "is
    ignored by the tracker";
  - the row of the `ip` ADR in `docs/adrs/index.md`, which says "DNS names are silently
    ignored";
  - any other doc-comment or user-facing doc (configuration docs for `use_ip_from_query_string`,
    HTTP tracker docs) that a search for both `silently` and `ignored` finds about the `ip`
    parameter.
- The archived specs of #1985 and #1987 stay unchanged: they record the old behavior as history.
- Check that the tests above pin every row of the table, including `ip=` (empty) falling back to
  the connection IP and a literal with the option off; add the missing ones.
- Update the inventory row in the #2842 ADR that says the difference needs a follow-up, to point at
  this issue's outcome and to say why the kept empty `ip=` fallback is not a tolerance (a one-row
  change, in the amendment commit).

### Out of Scope

- The sibling leniencies of the #2842 inventory: announce `port=0`, `num_want`, the scrape
  info-hash cap and the cross-cutting rejection counter (each has its own issue).
- Resolving DNS names (Option B of the old ADR) or any change to the peer list model.
- Changing the behavior of `use_ip_from_query_string` or the reverse-proxy handling
  (`X-Forwarded-For`); issue #163 reviews the proxy side.
- Rejecting an empty `ip=`. The maintainer decided to keep the fallback (see Decision).
- Ignoring instead of rejecting a valid literal with `use_ip_from_query_string` off. That would be
  a code change; open question 5 says when it is considered, in a separate issue.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md`
  (amended here); `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (the rule).
- ADRs to create: None. The old ADR is amended in place.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

The defect is a stale decision record, not a behavior of the tracker. Per the
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill: the hypothesis (code changed in
`3820989e6`, ADR not) is confirmed above by reading the code and the tests.

Reproduction outcome: **Reproduced** (2026-12-03, before review). A tracker built from this
branch's base, with one HTTP tracker on the default policy and one with
`use_ip_from_query_string = true`, rejected `ip=localhost` with "DNS names are not supported for
the announce ip parameter" under both policies, and `ip=example.com`, sent only to the default
policy, with the same reason, where the ADR says a non-IP value is silently ignored. Every other row of the Background table was observed as well. Commands,
configuration and responses: `manual-verification-evidence.md`, V1.

There is no production fix with Option A; the regression boundary is the existing unit and
contract tests plus any added in T3; M1 is the final recheck after the amendment.

## Regression Test Strategy

The causal seam is `AnnounceService::select_peer_ip_with_policy` (unit tests, already present for
`DnsName` and `Invalid`) and the HTTP contract test for the failure reasons. T3 adds a unit test
for `PeerIp::Empty` under both policies and one for a literal with the override off if either is
missing. The boundary stays at unit level; the contract test already covers the wire.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                              | Notes / Expected Output                                                                  |
| --- | ------ | ------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| T1  | DONE   | Maintainer confirms Option A                      | Confirmed on 2026-12-03 with the empty `ip=` fallback kept; see Decision and the progress log. |
| T2  | TODO   | Amend the old ADR and the #2842 inventory row     | Amendment note with a patch-log entry, corrected Decision/Context/Consequences; links resolve; `linter all` passes. Depends on the ADR on patching ADRs (see "In-place amendment or a new ADR"); if it is not accepted when T2 starts, ask the maintainer before writing the patch log. |
| T3  | TODO   | Pin every row of the table with tests             | Tests for empty `ip=` and for a literal with the override off exist or are added. Each added test follows the test-development loop below; stop for maintainer review after the last increment, before final verification and commit. If both tests exist, record that and add none. |
| T4  | TODO   | Fix "silently ignored" wording in docs and comments | `packages/axum-http-server/src/lib.rs` crate docs and the `ip` row of `docs/adrs/index.md` fixed; `grep -rniE "silently\|ignored"` over `docs/`, `packages/` and `src/` finds no stale statement of the current `ip` behavior. |
| T5  | TODO   | Manual verification                               | M1a and M1b below recorded in `manual-verification-evidence.md` (the reproduction V1 is already there). |

## Commit Points

| Task | Coherent change set                                  | Commit policy                                        |
| ---- | ---------------------------------------------------- | ---------------------------------------------------- |
| T2   | The ADR amendment and the one-line inventory update  | Commit after `linter all`.                           |
| T3   | The added tests, if any                              | Commit after focused validation and required review. |
| T4   | Doc and comment wording fixes                        | Commit after `linter all`.                           |

Test-development loop for T3: use the `write-unit-test` skill and add one test at a time, the
smallest behavior-focused increment. After each test passes focused validation, do the prose-first
Arrange-Act-Assert design review before the next test: write temporary prose for each section,
refactor until the code expresses it, remove the redundant prose, and confirm that the test exposes
the one causal initial-state difference (the `ip` value or the policy), that its fixture owns only
incidental mechanics, and that the production Act and the independently specified expected result
stay visible. Judge helpers by meaningful named actions and abstraction level, not caller count.
Record each review in the T3 evidence. After the last increment, stop for maintainer review before
final verification and commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md`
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

- 2026-12-02 17:48 UTC - Claude Code (Claude Sonnet 5.5) - Verified the finding against `torrust/develop` and drafted this spec - see Background.
- 2026-12-03 14:30 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3142 (da2ce7, review 6166103041) and the maintainer's decisions: Option A confirmed with the empty `ip=` fallback kept (T1 done, open questions 1 to 3 answered, open question 5 added); the resolved client address described; the argument against an in-place amendment recorded next to the maintainer's choice and the patch-log dependency; stale-wording scope and AC2 narrowed; the reproduction run (outcome Reproduced) recorded in `manual-verification-evidence.md`; M1 split by configuration; package name and branch placeholder fixed. This PR keeps its branch `ip-param-adr-spec`.
- 2026-12-03 14:48 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3142 (CodeRabbit, review 6172063583): the M1 notes and the evidence file state that V1 did not send an absent `ip` or `ip=%ZZ` with the override on, so M1b has no V1 baseline for them.
- 2026-12-03 14:48 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3142 (CodeRabbit, review 6172063583): T3 and the Commit Points section require the progressive test-development loop of `create-issue` (prose-first Arrange-Act-Assert review per test, maintainer review stop after the last increment).
- 2026-12-03 15:00 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of PR #3142 (CodeRabbit, review 6172294333): the Bug-Fix Process section and the V1 coverage note say that V1 sent `ip=example.com` only to the default policy; `ip=localhost` is the DNS name it rejected under both.

## Acceptance Criteria

- [ ] AC1: The `ip` ADR states the behavior of the Decision section: a DNS name, another non-empty
  value that is not an IP literal, and malformed percent encoding are rejected, each with its own
  failure reason; an absent or empty `ip` falls back to the resolved client address (the connection
  IP, the right-most `X-Forwarded-For` address behind a reverse proxy, or `network.external_ip` for
  a loopback address when it is set); a valid literal is used with `use_ip_from_query_string` on
  and rejected (`PeerIpOverrideDisabled`) with it off. The amendment is dated and names this issue.
- [ ] AC2: No ADR, doc or code comment states, as the current behavior, that a non-IP `ip` value
  is ignored. Historical statements stay: row A of the old ADR's Considered Alternatives (with the
  amendment marker of the Scope section), its closing paragraph rewritten in the past tense, and
  the archived specs of #1985 and #1987.
- [ ] AC3: Tests pin every row of the behavior table in Background (including empty `ip=`).
- [ ] AC4: The inventory row in the #2842 ADR no longer says the difference is unresolved, and says
  why the kept empty `ip=` fallback is not a tolerance (no register row).
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-core -p torrust-tracker-http-protocol` and the
  `torrust-tracker-axum-http-server` contract tests for the announce `ip` cases (package names as
  in each package's `Cargo.toml`)

### Manual Verification Scenarios

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                         | Expected Result                                                                           | Status | Evidence                                     |
| --- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1a | Announce with each kind of `ip` value, default configuration (`use_ip_from_query_string = false`) | Run the tracker (`run-tracker-locally` skill) and `curl` an announce with `ip` absent, `ip=` empty, `ip=localhost`, `ip=999.999.999.999`, `ip=%ZZ`, `ip=192.0.2.1`; read the stored peer with the REST API | Absent and empty: accepted, peer stored with the resolved client address. `localhost`: "DNS names are not supported for the announce ip parameter". `999.999.999.999`: "The announce ip parameter must be an IPv4 or IPv6 literal". `%ZZ`: the malformed percent-encoding failure. `192.0.2.1`: "Client-supplied peer IPs are disabled". | TODO   | `manual-verification-evidence.md`, recheck section |
| M1b | The same announces with `use_ip_from_query_string = true` | As M1a, against an HTTP tracker with the option on | Absent, empty, `localhost`, `999.999.999.999` and `%ZZ`: as M1a. `192.0.2.1`: accepted, peer stored as `192.0.2.1`. | TODO   | `manual-verification-evidence.md`, recheck section |

Notes: the evidence file already holds the pre-review reproduction (V1), run against the unchanged
code. V1 sent every M1a announce to the default configuration, but only the empty `ip=`,
`ip=localhost`, `ip=999.999.999.999` and `ip=192.0.2.1` to the override-enabled one: an absent
`ip` and `ip=%ZZ` were not reproduced with `use_ip_from_query_string = true`, so M1b has no V1
baseline for those two cases. M1a and M1b are run after the amendment as the final recheck, in a
new section of the same file; for those two M1b cases it is their first run.

### Acceptance Verification

| AC ID | Status | Evidence           |
| ----- | ------ | ------------------ |
| AC1   | TODO   | {ADR diff link}    |
| AC2   | TODO   | {grep output}      |
| AC3   | TODO   | {test names}       |
| AC4   | TODO   | {ADR diff link}    |

## Risks and Trade-offs

- A client that sends a hostname or a garbage `ip` and worked when the value was ignored now gets
  a failure reply. This has been the behavior since 2026-08-19 and the old ADR's evidence says no
  known client does it; no change here makes it worse. The maintainer chose Option A; client
  evidence that appears later goes to open question 5.
- Amending in place rewrites the decision text of an accepted ADR, which two later ADRs rejected
  for their own amendments. Mitigation: the maintainer chose it for this issue knowing that; the
  amendment is dated, names this issue, carries a patch-log entry, and keeps the original
  Alternatives and Evidence.

## Open Questions for the Maintainer

1. Answered on 2026-12-03: Option A (amend the ADR to match the code); see Decision.
2. Answered on 2026-12-03: patch the old ADR in place, with the argument against it recorded in
   "In-place amendment or a new ADR".
3. Answered on 2026-12-03: keep the empty `ip=` fallback to the resolved client address; see
   Decision for why it needs no register row.
4. Parent: this is standalone. Does it belong under an existing EPIC? The #2842 ADR's own EPIC is
   not obvious from the repo; the bot cannot link sub-issues (404), so the maintainer links it.
5. If real clients are shown to send a valid `ip` literal to a tracker with the default
   configuration (`use_ip_from_query_string = false`), they get `PeerIpOverrideDisabled` today.
   With that evidence, the maintainer decides in a separate issue whether to ignore the literal
   (fall back to the resolved client address) instead of rejecting it. Not part of this issue.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.

## References

- Related issues: #1985 (the old ADR), #1987 (`use_ip_from_query_string`), #2842 (the rule), #163
  (peer IP behind a proxy)
- Related commit: `3820989e6`
- Related ADRs: `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md`,
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [BEP 3](https://www.bittorrent.org/beps/bep_0003.html)
