---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3276-review/PR-REVIEW.md. -->

# PR #3276 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3276.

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

Round 1, on the head `docs(issues): [#1166] record the merged spec and the drafts in the progress log`: CodeRabbit review 6336846352 (five inline threads, six findings: the thread on the SI-8 draft holds two). All six are fixed. Review 6336690255 of `claude[bot]` (2026-12-14 18:08 UTC) is not from a listed reviewer account; it was not processed and has no row. The maintainer is told.

Round 2, on the head `docs(pr-reviews): [#1166] record the replies of review round 1 of PR 3276`: CodeRabbit review 6337166553 (five inline threads, five findings, all fixed). Before that review, CodeRabbit answered the five replies of round 1 saying it could not see the fixes; it had read the head before the push, and a second reply on each thread named the commit. It then confirmed two of them on the current head.

Round 3, on the head `docs(issues): [#1166] split the counters out of the draft EPIC request-log-levels`: CodeRabbit review 6351569930 (five inline threads, five findings, all fixed). F14 asked to clarify a point with the maintainer; decision 5 already answers it, so the fix applies that decision and the reply says so.

Round 4, on the head `docs(issues): [#1166] record the answer to question 7 of the draft EPIC`: CodeRabbit review 6356187068 (one inline thread, one finding, fixed). Three CodeRabbit reviews between rounds 3 and 4 (6351679556, 6351684344, 6351700762) have no body and only acknowledge replies of round 3; they have no row. The maintainer answered Question 7 before this round, so the text that F15 asked for was replaced by the answer.

Round 5, on the head `docs(pr-reviews): [#1166] record the reply of review round 4 of PR 3276`: CodeRabbit review 6357969167 (one inline thread, one finding on the text added in round 4, fixed).

Note of 2026-12-15: after both rounds, the maintainer split the counters out of the draft EPIC (recorded in the specification of #1166, "Later decision (2026-12-15)"). Three draft folders were renamed: `request-log-levels-si-7-http-request-metrics` is now `http-request-metrics`, `request-log-levels-si-8-close-out` is now `request-log-levels-si-6-close-out`, and `request-log-levels-si-6-refusal-counters` is now `request-refusal-counters`. Where a row below says SI-7 or SI-8, it means those two drafts under their names at review time; the paths in the verification commands are the current ones.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3276-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3276-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3276-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3276-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3276-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3276-f6 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3276-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3276-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3276-f9 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3276-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3276-f11 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3276-f12 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3276-f13 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3276-f14 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3276-f15 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3276-f16 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3276-f17 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3276-f18 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - SI-1 removes the only record of an HTTP whitelist refusal

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959167
- Concern: Removing `err` from `authorize` also removes the only record of an HTTP whitelist refusal. The access line does not show the refusal, and the replacement in SI-4 depends on Open Question 7 of the EPIC, so with the answer "no" the refusal would be invisible even at `DEBUG`.
- Solution: Valid. SI-1 now requires a `DEBUG` record that names the refusal and the info hash (new scope item, new AC2, scenario M1 extended). Open Question 7 of the EPIC says the whitelist refusal is kept by SI-1 whatever its answer.
- Current-tree verification: `grep -n 'Keep the refusal visible' docs/issues/drafts/request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md` finds the scope item; `grep -n 'AC2'` on the same file shows the `DEBUG` criterion.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918081078

### F2 - SI-2 expects one DEBUG record per refused packet

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959182
- Concern: A refused packet that gets a reply also writes the `send response` and `sent ...` `DEBUG` records (`packages/udp-server/src/server/processor.rs:131` and `:171-175`), so AC2 and M2 cannot expect one `DEBUG` record per refused packet.
- Solution: Valid; the two lines were read in `processor.rs`. AC2 and M2 now count the refusal record only (the "response error" event), matched by its request id or transaction id, and say the reply records are not counted.
- Current-tree verification: `grep -n 'exactly one refusal record' docs/issues/drafts/request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md` finds AC2.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918081495

### F3 - SI-3 AC3 ignores the payload of a successful send

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959191
- Concern: With `TRACE` enabled, a successful send writes `?payload` in a `DEBUG` event (`processor.rs:171-175`). Removing the payload only from the failed-send line leaves AC3 unmet.
- Solution: Valid as worded. That payload is written only when the `TRACE` level is enabled, which is intended. AC3 is narrowed to the threshold (`debug` or above), and the successful-send payload is named in Out of Scope with the reason.
- Current-tree verification: `grep -n 'With the threshold at' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` finds AC3; `grep -n 'payload of a successful send'` finds the Out of Scope item.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918081885

### F4 - SI-7 M1 expects each counter to increase by one

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959200
- Concern: A health check poll also probes the HTTP tracker and the REST API, and reading the metrics is a REST API request. If those are counted, the counters increase by more than one.
- Solution: Valid. M1 now says the specification states the expected increase of each counter under the counting policy it chose, and names both sources of extra requests.
- Current-tree verification: `grep -n '^| M1 ' docs/issues/drafts/http-request-metrics/ISSUE.md` shows the new expected result.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918082317

### F5 - The commands of section V1 of the #1166 evidence are not repeatable

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959217
- Concern: Section V1 abbreviates the `info_hash` in the HTTP command and names the UDP script `send.py`, while the committed file is `m1-send-udp.py`.
- Solution: Valid. In `docs/issues/open/1166-review-tracing-levels/manual-verification-evidence.md` the commands are now complete: the full `info_hash`, the committed script path (with a note that it was a scratch file named `send.py` during the run), and the `curl` flags written out in steps 5 and 6. What was run is unchanged.
- Current-tree verification: `grep -c 'send.py`)' docs/issues/open/1166-review-tracing-levels/manual-verification-evidence.md` prints 1 (the note); `grep -c '(20 times)'` prints 0; `grep -c 'curl \.\.\.'` prints 0.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918082855

### F6 - SI-8 has no scenario that produces the ERROR record of its AC1

- PR number: 3276
- Source review ID: 6336846352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4917959217
- Concern: The V1 run of #1166 has no internal failure, so repeating it cannot produce the `ERROR` record that AC1 of SI-8 requires.
- Solution: Valid. SI-8 has a new scenario M2 (a forced internal failure per server, or the named test where it cannot be produced by hand) and a matching scope item.
- Current-tree verification: `grep -n '^| M2 ' docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md` shows the scenario.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918082855

### F7 - SI-1 does not cover the whitelist refusal of a scrape

- PR number: 3276
- Source review ID: 6337166553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918214512
- Concern: A scrape turns a refused info hash into zeroed data and succeeds (`packages/tracker-core/src/scrape_handler.rs:170-190`), so no error handler of the HTTP or the UDP server can log that refusal. The draft has to name a logging point before the conversion and cover both protocols.
- Solution: Valid, and it is also a case the inventory of #1166 missed: the `err` of `authorize` logs one `ERROR` line per refused info hash of a scrape. SI-1 now describes the case, requires the `DEBUG` record to be written in `tracker-core`, and has AC5 for a scrape on both protocols. The inventory of #1166 gains row U11 and the EPIC lists it.
- Current-tree verification: `grep -n 'AC5' docs/issues/drafts/request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md` shows the criterion; `grep -n '| U11 |' docs/issues/open/1166-review-tracing-levels/ISSUE.md` shows the row.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 2 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918343671

### F8 - SI-3 AC3 ignores the request payload logged at DEBUG

- PR number: 3276
- Source review ID: 6337166553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918214529
- Concern: At the `debug` threshold `packages/udp-server/src/handlers/mod.rs:92` logs the raw request with its payload, so removing the failed-send payload does not satisfy AC3.
- Solution: Valid; the line was read. AC3 is narrowed to the failed-send record, which is what the maintainer's decision 6 is about. The `Handling Packets` record is named in Out of Scope and left as a question for the ADR.
- Current-tree verification: `grep -n 'AC3' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` shows the new criterion; `grep -n 'Handling Packets'` finds the Out of Scope item.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 2 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918344421

### F9 - SI-8 M2 suggests a fault that does not reach the HTTP handlers

- PR number: 3276
- Source review ID: 6337166553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918214542
- Concern: With the V1 configuration, persistent completed statistics are off, so the HTTP announce and scrape handlers do not query the database and an unreachable database produces no failure.
- Solution: Valid. M2 no longer gives the unreachable database as the example; it asks the specification to name a fault per server and to show that it reaches the handler, and records why the database alone is not enough.
- Current-tree verification: `grep -n '^| M2 ' docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md` shows the new text.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 2 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918344871

### F10 - The UDP script path in the #1166 evidence is relative to the repository root

- PR number: 3276
- Source review ID: 6337166553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918214555
- Concern: The setup runs the tracker from an empty working folder, where the repository-relative script path does not exist.
- Solution: Valid. Step 1 of section V1 now says the command runs from the repository root, and that during the run the script was a scratch file in the tracker's working folder.
- Current-tree verification: `grep -n 'from the repository root' docs/issues/open/1166-review-tracing-levels/manual-verification-evidence.md` finds the step.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 2 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918345295

### F11 - The audit record kept the template placeholder for the post-merge approval

- PR number: 3276
- Source review ID: 6337166553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918214568
- Concern: The Ownership block still had the placeholder of the template for `Post-merge workflow approval`.
- Solution: Valid. It now says `N/A`: this is a pre-merge audit.
- Current-tree verification: `grep -n 'Post-merge workflow approval' docs/pr-reviews/pr-3276-review/PR-REVIEW.md` prints `N/A`; `grep -c '<N/A_OR'` on the same file prints 0.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 2 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918345715

### F12 - The close-out says every moved line has no metric, but row U7 has one

- PR number: 3276
- Source review ID: 6351569930
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929808938
- Concern: The close-out draft asked "Changes in 4.0.0" to say for every moved line that its metric does not exist yet. Row U7 moves to `DEBUG` and its counter `udp_tracker_server_requests_aborted_total` already exists.
- Solution: Valid. The close-out now asks for the existing metric where there is one (U7 named as the example) and for the owning follow-up only where none exists.
- Current-tree verification: `grep -n 'requests_aborted_total' docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md` finds the scope item.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 3 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929880971

### F13 - Close-out M1 and AC1 forbid the INFO records that SI-5 requires

- PR number: 3276
- Source review ID: 6351569930
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929808967
- Concern: Step 5 of V1 is a REST API request with a valid token and a malformed info hash. SI-5 (AC2) keeps its access records at `INFO`, so a close-out that expects no record for every refused request cannot pass.
- Solution: Valid. M1 and AC1 of the close-out name step 5 as the exception: its access records stay at `INFO` by decision 5, and it writes no `ERROR` record.
- Current-tree verification: `grep -n 'step 5' docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md` finds AC1 and M1.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 3 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929881401

### F14 - The EPIC goal and AC1 conflict with SI-5 for authenticated REST requests

- PR number: 3276
- Source review ID: 6351569930
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929808977
- Concern: The goal and AC1 of the EPIC say a refused request writes no record at the default threshold. SI-5 keeps `INFO` access records for an authenticated REST API request with any status below `500`. CodeRabbit asks to clarify with the maintainer.
- Solution: Valid. Decision 5 already settles it: the REST API keeps its access lines at `INFO` for a request that passed authentication, because they record admin actions. The goal and AC1 now name that exception. No new decision was needed; the maintainer can override this reading in his review of the PR.
- Current-tree verification: `grep -n 'passed authentication' docs/issues/drafts/request-log-levels/EPIC.md` finds the goal and AC1.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 3 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929881866

### F15 - The EPIC says the data of every moved line is at DEBUG, but an HTTP refusal reason is not

- PR number: 3276
- Source review ID: 6351569930
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929808985
- Concern: The reason of an HTTP tracker refusal (for example a missing announce parameter) is in no line today. SI-4 adds it to the `DEBUG` line only if Open Question 7 is answered yes, so "the data is at `DEBUG`" is not true for it until then.
- Solution: Valid. The follow-up section and the observability risk of the EPIC, and the risk of a long block in `request-refusal-counters`, now say that this reason reaches `DEBUG` only if Open Question 7 is answered yes.
- Current-tree verification: Read at the commit of the resolution reference. Question 7 was answered yes later on 2026-12-15, so the three places now say that SI-4 adds the reason (`grep -n 'SI-4 adds' docs/issues/drafts/request-log-levels/EPIC.md`).
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 3 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929882350

### F16 - AC6 of #1166 still asks for an EPIC sub-issue per missing metric

- PR number: 3276
- Source review ID: 6351569930
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929808991
- Concern: AC6 of the specification of #1166 required a sub-issue of the EPIC for each missing metric, which the decision of 2026-12-15 moved to follow-up drafts.
- Solution: Valid. AC6 now asks for a sub-issue per code change and a draft that owns each missing metric, naming the two follow-up drafts.
- Current-tree verification: `grep -n 'AC6' docs/issues/open/1166-review-tracing-levels/ISSUE.md` shows the new text.
- Resolution reference: docs(issues): [#1166] fix the five findings of review round 3 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4929882765

### F17 - SI-4 could drop the whitelist record that a scrape needs

- PR number: 3276
- Source review ID: 6356187068
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4933461454
- Concern: SI-4 left open whether the `DEBUG` record that SI-1 keeps for a whitelist refusal is still needed once the response line has the reason. A scrape answers zeroed data for an info hash that is not whitelisted, so its refusal never reaches the response line.
- Solution: Valid. SI-4 now says that the record of SI-1 stays, with the reason. The check found a second case with no line at any level, an HTTP scrape with a missing, unknown or expired key on a private tracker (`packages/http-core/src/services/scrape.rs:109`); it is added to the scope, task T5 and AC6 of SI-4.
- Current-tree verification: `grep -n 'zeroed data' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` shows the two scope entries and the two acceptance criteria.
- Resolution reference: docs(issues): [#1166] fix the finding of review round 4 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4934813638

### F18 - An expired key does not always give a zeroed scrape

- PR number: 3276
- Source review ID: 6357969167
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4934937571
- Concern: The text of round 4 said that a scrape with an expired key gets zeroed data. With `private_mode.check_keys_expiration` set to `false`, authentication accepts the expired key and the scrape is a normal one.
- Solution: Valid (`packages/tracker-core/src/authentication/service.rs:94-109`). The scope of SI-4 now says when an expired key is rejected, and AC6 speaks of a key that is rejected.
- Current-tree verification: `grep -n 'check_keys_expiration' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` shows the scope entry.
- Resolution reference: docs(issues): [#1166] fix the finding of review round 5 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4935050603
