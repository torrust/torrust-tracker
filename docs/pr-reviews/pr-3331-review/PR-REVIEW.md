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
