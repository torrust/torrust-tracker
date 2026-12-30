---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3331-review/PR-REVIEW.md. -->

# PR #3331 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3331.

<!-- Copied verbatim into each audit record after placeholder replacement. -->

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

<!-- Copied verbatim into each audit record. -->

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Round 1, on the head `docs(issues): [#1166] record the ADR in the specification and the drafts`: da2ce7 review 6466529890 (approved, nine inline threads, nine findings: eight Minor and one Nit, all fixed). F3 waited for the answers of the maintainer. The review 6465960263 of `claude[bot]` is an automatic notice with no request in it, and CodeRabbit posted only a rate-limit notice, so neither has a row.

Round 2, on the head `docs(pr-reviews): [#1166] add the review record of round 1 of PR 3331`: da2ce7 review 6468085792 (a comment, four inline threads, four findings: one Minor, one Suggestion and two Nits, all fixed). The body says that an approval follows once the record has the reply links of round 1.

Round 3, on the head `docs(pr-reviews): [#1166] add round 2 and the processing log to the review record of PR 3331`: Greptile review 6476351776 (one inline thread, one finding, fixed).

Round 4, on the head `docs(pr-reviews): [#1166] record the reply of review round 3 of PR 3331`: CodeRabbit review 6476586570 (four inline threads and three findings in its body, seven Minor findings, all fixed).

Round 5, on the head `docs(pr-reviews): [#1166] record the replies of review round 4 of PR 3331`: da2ce7 review 6477031882 (approved, five inline threads, five findings: one Minor, one Suggestion and three Nits, all fixed). The maintainer asked in the session to fix them in this pull request. The comment 7988201037 of da2ce7 is about existing code and not about this pull request, so it has no row; where it goes is for the maintainer to decide.

Round 6, on the head `docs(pr-reviews): [#1166] record the replies of review round 5 of PR 3331`: CodeRabbit review 6483156443 (one Minor finding in its body, fixed) and da2ce7 review 6484623104 (approved, four inline threads, four findings: one Minor and three Nits, all fixed). The maintainer chose in the session on 2026-12-23 to fix them before the merge. The comment 8003652687 of da2ce7 is about existing code and not about this pull request, so it has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3331-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3331-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3331-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3331-f4 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3331-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3331-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3331-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3331-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3331-f9 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3331-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3331-f11 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3331-f12 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3331-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3331-f14 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3331-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3331-f16 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3331-f17 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3331-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3331-f19 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3331-f20 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3331-f21 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F22 | review-finding:pr-3331-f22 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3331-f23 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3331-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3331-f25 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3331-f26 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3331-f27 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3331-f28 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3331-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3331-f30 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3331-f31 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The ban counters stop in 4.0.0

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337031
- Concern: Rule 3 gives the ban counters as a reason to lower the connection-id error, but issue #3295 removes the UDP IP ban in 4.0.0 and leaves its counters at `0`.
- Solution: Valid; read in the specification of #3295. Rule 3 names `udp_tracker_server_errors_total` and `udp_tracker_server_connection_id_errors_total`, with what each counts, and row U6 says that #3295 removes the line.
- Current-tree verification: `grep -n 'connection_id_errors_total' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds rule 3.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023352133

### F2 - No level for the access lines of an authenticated request that fails inside the tracker

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337047
- Concern: Rule 5 sends the case to rule 6, which speaks only of the `ERROR` line.
- Solution: Valid. The access lines stay at `INFO` and only the repeated `ERROR` lines go. Rule 5, row A4, the draft EPIC and the draft SI-5 say so. It changes a condition the maintainer had agreed to, so he was asked, and he confirmed it on 2026-12-22 (Decision History of the specification).
- Current-tree verification: `grep -n 'When the tracker failed they stay' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds rule 5.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023352517

### F3 - The answers to the open proposals need a record

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337062
- Concern: The two points the ADR proposes need the answer of the maintainer in the Decision History, with date and place, and the payload question needs an owner if it stays open.
- Solution: Valid. The maintainer answered both in the session of issue #1166. The Decision History has a row for each, and one for the access lines of finding F2. The payload question is closed: the line stays at `DEBUG`.
- Current-tree verification: `grep -c 'on three points of the ADR' docs/issues/open/1166-review-tracing-levels/ISSUE.md` prints 3.
- Resolution reference: docs(adrs): [#1166] record the maintainer's three answers about the ADR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023352889

### F4 - Row U10 describes the code before a later change

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337072
- Concern: An interrupted or reset receive is now a dropped datagram at `DEBUG`.
- Solution: Valid; read in `launcher.rs`. Row U10 says it and links the package ADR `20261215114822`.
- Current-tree verification: `grep -n '20261215114822' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds row U10.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023353206

### F5 - The `WARN` lines of the key stores are missing

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337084
- Concern: The three key stores write a `WARN` when a delete does not remove exactly one row and when an insert affects no rows. No row covers them.
- Solution: Valid; read in the three `auth_key_store.rs`, not run. New row A5 in the inventory and in the ADR, and in the scope of the draft SI-5: deleting a key that does not exist is the mistake of the caller and writes no `ERROR`; the other cases are failures of the tracker.
- Current-tree verification: `grep -n '^| A5 ' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md docs/issues/open/1166-review-tracing-levels/ISSUE.md` finds both rows.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023353587

### F6 - The `ERROR` line of row C3 has no request id

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337095
- Concern: Rule 6 asks for the request id, but the line in `handlers.rs:65` of the health check API has only the service binding and the error.
- Solution: Valid. Row C3 says that the line gains the request id, and the draft SI-4 has it in its scope and in the new AC8.
- Current-tree verification: `grep -n 'gains the request id' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` finds the scope item.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023353951

### F7 - Not every refusal tells the client the reason

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337102
- Concern: A scrape of a torrent that is not whitelisted, and a discarded or banned packet, tell the client nothing. The level filter of the example also misses lines at `WARN`, `ERROR` and `INFO`.
- Solution: Valid. `docs/logging.md` and the Consequences of the ADR name the silent cases, and the example no longer filters by level.
- Current-tree verification: `grep -n 'refusals are silent' docs/logging.md docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds both.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023354282

### F8 - The metrics do not count most refusals

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337111
- Concern: The section says that the number of refused requests is in the metrics.
- Solution: Valid. The section says that only UDP has a counter today, that it also counts the failures of the tracker, and that the others are planned for after 4.0.0.
- Current-tree verification: `grep -n 'only UDP has a counter today' docs/logging.md` finds it.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023354694

### F9 - The author ticked the acceptance criteria

- PR number: 3331
- Source review ID: 6466529890
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5022337117
- Concern: A reviewer ticks them, not the author. The evidence of AC2 also names rules 1 to 8, and rule 7 has no reason.
- Solution: Valid. da2ce7 checked the six criteria in this review and found them met, so the evidence rows name that review as the verifier and the ticks stay. The evidence of AC2 is corrected, and rule 7 has its reason.
- Current-tree verification: `grep -c 'Verified by da2ce7' docs/issues/open/1166-review-tracing-levels/ISSUE.md` prints 6.
- Resolution reference: docs(adrs): [#1166] fix eight findings of review round 1 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023355058

### F10 - `debug` does not show a discarded packet

- PR number: 3331
- Source review ID: 6468085792
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023615873
- Concern: `docs/logging.md` says to use `debug` to see the reason of every silent refusal, but a discarded packet is at `TRACE`. The HTTP scrape without a valid key on a private tracker is missing there and in the ADR.
- Solution: Valid; read in `launcher.rs` and in the draft SI-4. The section says that the discarded packet shows only at `trace` and that the scrape without a valid key has no line yet; the ADR names that scrape.
- Current-tree verification: `grep -n 'Two cases need more' docs/logging.md` finds the paragraph.
- Resolution reference: docs: [#1166] fix the findings of review round 2 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030219203

### F11 - The number of deleted rows does not reach the REST API server

- PR number: 3331
- Source review ID: 6468085792
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023615880
- Concern: The adapter turns every failed delete into a text, so the server cannot tell an unknown key from a failure of the tracker.
- Solution: Accepted; read in the adapter and in `AuthKeyError`. The draft SI-5 names both files.
- Current-tree verification: `grep -n 'rest-api-runtime-adapter/src/v1/adapters/auth_key.rs' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` finds the scope item.
- Resolution reference: docs: [#1166] fix the findings of review round 2 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030219545

### F12 - An older clause still makes the access lines depend on who failed

- PR number: 3331
- Source review ID: 6468085792
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023615893
- Concern: Line 56 of the draft SI-5 keeps the condition that the third answer of the maintainer removed.
- Solution: Valid. The clause has the text the reviewer suggested.
- Current-tree verification: `grep -n 'neither on the status nor on who failed' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 2 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030219933

### F13 - The record has no processing log

- PR number: 3331
- Source review ID: 6468085792
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5023615907
- Concern: The sections "Processing Log" and "Completion Rules" of the template are missing.
- Solution: Valid. Both are added. The log was started late, and its first entry says so.
- Current-tree verification: `grep -c '^## Completion Rules' docs/pr-reviews/pr-3331-review/PR-REVIEW.md` prints 1.
- Resolution reference: docs(pr-reviews): [#1166] add round 2 and the processing log to the review record of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030220250

### F14 - One poll logs several errors

- PR number: 3331
- Source review ID: 6476351776
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030250905
- Concern: Rule 6 promises one `ERROR` line for each failed request, but one health check request runs several probe jobs and each one that panics or is cancelled writes its own line.
- Solution: Valid; read in `probe_services`. The behavior stays, because each line names a different service, and rule 6 and row C3 of the ADR now state the exception. The draft SI-4 and its AC8 say one record for each failed job.
- Current-tree verification: `grep -n 'One exception: a health check request' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds it in rule 6.
- Resolution reference: docs(adrs): [#1166] state one ERROR line for each failed probe job
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030314282

### F15 - A probe job that panics also writes the `panic` record

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030443541
- Concern: The panic hook of the process writes an `ERROR` record next to the line of the handler, so there are two records and not one.
- Solution: Valid; `docs/logging.md` describes the `panic` record. Rule 6 of the ADR says that it is a separate record that this ADR does not change.
- Current-tree verification: `grep -n 'is not the line of the request' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030526151

### F16 - A delete that removes no row does not prove that the key is unknown

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030443558
- Concern: The database and the memory can disagree, so the number of rows alone could hide an inconsistency of the tracker.
- Solution: Valid; the order of the two writes was read in `handler.rs`, and the interleaving was not reproduced. The draft SI-5 says that a key is unknown only when it is in neither store. What the memory keeps after a failed delete is outside this pull request.
- Current-tree verification: `grep -n 'in neither the database nor the memory of the tracker' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` finds the rule.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030526508

### F17 - The table of levels lacks the health check exception

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030443567
- Concern: `docs/logging.md` promises one `ERROR` line per failed request, without the exception of rule 6.
- Solution: Valid. The `ERROR` row of the table has the exception.
- Current-tree verification: `grep -n 'One exception: a health check poll' docs/logging.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030526854

### F18 - The search command fails on a text log

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030443577
- Concern: `jq` rejects the records of a text `trace_style`.
- Solution: Valid. The text says that the command needs `json`, the default, and that `grep` alone serves for a text style.
- Current-tree verification: `grep -n 'with a text style, use the' docs/logging.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030527174

### F19 - AC8 does not cover a cancelled probe job

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#pullrequestreview-6476586570
- Concern: The scope and the ADR ask for the request id for a cancelled job too, but AC8 names only a panic.
- Solution: Valid. AC8 names both cases and asks for a test of each.
- Current-tree verification: `grep -n 'AC8: Each probe job that panicked or was cancelled' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-7987508257

### F20 - The request id of row C3 has no task and no commit point

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#pullrequestreview-6476586570
- Concern: The implementation plan and the commit points of the draft SI-4 do not have the new work.
- Solution: Valid. Task T7 and its commit point are added.
- Current-tree verification: `grep -c '^| T7 ' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` prints 2.
- Resolution reference: docs: [#1166] fix the findings of review round 4 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-7987508257

### F21 - `P2` is a badge and not a finding ID

- PR number: 3331
- Source review ID: 6476586570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#pullrequestreview-6476586570
- Concern: The entry of F14 records the priority badge of Greptile as the ID of the finding.
- Solution: Valid. The field is `N/A`.
- Current-tree verification: `grep -c '^- Reviewer finding ID: P2' docs/pr-reviews/pr-3331-review/PR-REVIEW.md` prints 0.
- Resolution reference: docs(pr-reviews): [#1166] add round 4 to the review record of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-7987508257

### F22 - A UDP tracker that does not answer its probe writes no warning

- PR number: 3331
- Source review ID: 6477031882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030802897
- Concern: Row C4 and rule 8 say that a probe that cannot reach its service writes a `WARN`, but the UDP probe writes none when no reply comes within two seconds, and the inventory names only the HTTP and REST lines.
- Solution: Valid; read in the code. Row C4 of the inventory has the two UDP lines and the silent timeout. The ADR gives the timeout the same `WARN`, and the draft SI-4 has it in scope with a task (T8) and a criterion (AC9). It applies rule 8 to a case that has no line today, and the maintainer confirms it with the draft.
- Current-tree verification: `grep -c 'AC9' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` prints 4.
- Resolution reference: docs: [#1166] fix the findings of review round 5 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5035468500

### F23 - The probe jobs follow rule 6, so they need no exception

- PR number: 3331
- Source review ID: 6477031882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030802910
- Concern: Rule 6 counts per failure, so one line for each failed job is the rule applied. An exception would need an answer from the maintainer.
- Solution: Valid. The ADR, the `ERROR` row of `docs/logging.md` and the draft SI-4 say that the count is per failure, and none of them calls it an exception.
- Current-tree verification: `grep -n 'The count is per failure' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 5 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5035468916

### F24 - `grep` alone is not enough for the `pretty` style

- PR number: 3331
- Source review ID: 6477031882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030802924
- Concern: `pretty` writes one event over several lines, so `grep` prints only a part of it.
- Solution: Valid. The text names `full` and `compact` for the `grep` alone, and lines of context or another style for `pretty`.
- Current-tree verification: `grep -n 'grep -C 3' docs/logging.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 5 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5035469325

### F25 - T7 comes after the recheck that has to follow it

- PR number: 3331
- Source review ID: 6477031882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030802934
- Concern: TG repeats the scenarios on the build of the last production change, and T7 changes production code after it.
- Solution: Valid. T7, and the new T8, come before TG in the plan and in the commit points.
- Current-tree verification: `grep -nE '^. (T7|T8|TG|T6) ' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` lists them in the order T7, T8, TG, T6, twice.
- Resolution reference: docs: [#1166] fix the findings of review round 5 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5035469750

### F26 - The update stamp is older than the last log entries

- PR number: 3331
- Source review ID: 6477031882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5030802945
- Concern: `last-updated-utc` of the #1166 specification was not changed with the last log entries.
- Solution: Valid. The stamp has the time of the last entry of the log.
- Current-tree verification: `grep -n 'last-updated-utc' docs/issues/open/1166-review-tracing-levels/ISSUE.md` shows the time of the log entry of round 5.
- Resolution reference: docs: [#1166] fix the findings of review round 5 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5035470143

### F27 - A UDP reply that cannot be read is not a connect response either

- PR number: 3331
- Source review ID: 6483156443
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#pullrequestreview-6483156443
- Concern: The draft SI-4 says that a reply that is not a connect response writes no line, but one that cannot be read writes a `WARN` today, and that one stays.
- Solution: Valid; read in the code. The draft says that only a valid reply has no line, and that a reply the probe cannot read keeps its `WARN`.
- Current-tree verification: `grep -n 'A reply that the probe cannot read keeps' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 6 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-8008646610

### F28 - The new warning is settled in the ADR and open in the draft

- PR number: 3331
- Source review ID: 6484623104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5036729014
- Concern: Row C4 of the ADR gives a silent UDP tracker a `WARN`, but the draft SI-4 says that the maintainer still has to confirm it, and rule 8 only says that the warning stays.
- Solution: Valid. The maintainer confirmed the `WARN` in the session on 2026-12-23. The decision is in the Decision History of the specification, rule 8 of the ADR names the case, and the draft SI-4 no longer calls it open.
- Current-tree verification: `grep -n 'It also covers a UDP tracker' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` finds rule 8.
- Resolution reference: docs: [#1166] fix the findings of review round 6 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5038547776

### F29 - The code list of the ADR leaves out the UDP probe

- PR number: 3331
- Source review ID: 6484623104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5036729028
- Concern: Row C4 changes `packages/tracker-client/src/udp/client.rs`, which neither the affected code nor the scope of the ADR names.
- Solution: Valid. Both name it.
- Current-tree verification: `grep -c 'tracker-client' docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` prints 2.
- Resolution reference: docs: [#1166] fix the findings of review round 6 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5038548097

### F30 - One expected result still counts per request

- PR number: 3331
- Source review ID: 6484623104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5036729039
- Concern: Scenario M2 of the draft SI-6 expects one `ERROR` record per failed request, but a health check poll can have several failed probe jobs.
- Solution: Valid. The scenario counts per failure and leaves out the `panic` record.
- Current-tree verification: `grep -n 'record per failure, with the request id' docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 6 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5038548460

### F31 - Row C4 is listed as a level change

- PR number: 3331
- Source review ID: 6484623104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5036729048
- Concern: The scope of the draft EPIC lists C4 with the changes of level, but the row keeps its level and gains a line.
- Solution: Valid. The scope has a sentence for row C4, and the goal names the new line.
- Current-tree verification: `grep -n 'Row C4 keeps its' docs/issues/drafts/request-log-levels/EPIC.md` finds it.
- Resolution reference: docs: [#1166] fix the findings of review round 6 of PR 3331
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3331#discussion_r5038548740

## Processing Log

- 2026-12-22 20:42 UTC - Started this log late, in round 2. The record itself was created on 2026-12-22 at 20:13 UTC, before the first reply of round 1.
- 2026-12-22 20:42 UTC - Round 1: the last of the nine replies was posted at 2026-12-22 20:18 UTC and the nine threads were resolved after it; the validator passed with nine rows.
- 2026-12-22 20:42 UTC - Round 2: added the four findings of review 6468085792, all fixed.
- 2026-12-23 09:09 UTC - Round 2: pushed the fixes, posted the four replies and resolved the four threads.
- 2026-12-23 09:13 UTC - Round 3: added the finding of Greptile review 6476351776, fixed.
- 2026-12-23 09:32 UTC - Round 4: added the seven findings of CodeRabbit review 6476586570, all fixed. Corrected the reviewer finding ID of F14 from the priority badge to `N/A`.
- 2026-12-23 16:26 UTC - Round 5: added the five findings of da2ce7 review 6477031882, all fixed.
- 2026-12-23 20:55 UTC - Round 6: added the finding of CodeRabbit review 6483156443 and the four of da2ce7 review 6484623104, all fixed. A verification command describes the tree of its own round: round 5 replaced the wording that the commands of F14, F17 and F18 search for, and F23 and F24 cover the new wording.

<!-- Copied verbatim into each audit record. -->

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
