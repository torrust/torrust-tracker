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

Round 1, on the head `docs(issues): [#1166] record the merged spec and the drafts in the progress log`: CodeRabbit review 6336846352 (five inline threads, six findings: the thread on the SI-8 draft holds two). All six are fixed. Review 6336690255 of `claude[bot]` (2026-12-14 18:08 UTC) is an automatic notice with no request in it, so it has no row (the reason given here was corrected in round 6, finding F30).

Round 2, on the head `docs(pr-reviews): [#1166] record the replies of review round 1 of PR 3276`: CodeRabbit review 6337166553 (five inline threads, five findings, all fixed). Before that review, CodeRabbit answered the five replies of round 1 saying it could not see the fixes; it had read the head before the push, and a second reply on each thread named the commit. It then confirmed two of them on the current head.

Round 3, on the head `docs(issues): [#1166] split the counters out of the draft EPIC request-log-levels`: CodeRabbit review 6351569930 (five inline threads, five findings, all fixed). F14 asked to clarify a point with the maintainer; decision 5 already answers it, so the fix applies that decision and the reply says so.

Round 4, on the head `docs(issues): [#1166] record the answer to question 7 of the draft EPIC`: CodeRabbit review 6356187068 (one inline thread, one finding, fixed). Three CodeRabbit reviews between rounds 3 and 4 (6351679556, 6351684344, 6351700762) have no body and only acknowledge replies of round 3; they have no row. The maintainer answered Question 7 before this round, so the text that F15 asked for was replaced by the answer.

Round 5, on the head `docs(pr-reviews): [#1166] record the reply of review round 4 of PR 3276`: CodeRabbit review 6357969167 (one inline thread, one finding on the text added in round 4, fixed).

Round 6, on the head `docs(pr-reviews): [#1166] record the reply of review round 5 of PR 3276`: da2ce7 review 6388628722 (approved, twelve inline threads, twelve findings: five Minor and seven Nit, all fixed). The review came after the maintainer had approved that head; on 2026-12-22, in the session of issue #1166, he asked to fix the findings in this pull request and not in a new one.

Round 7, on the head `docs(pr-reviews): [#1166] record the replies of review round 6 of PR 3276`: da2ce7 review 6464489869 (approved, eight inline threads, eight findings: three Minor, four Nit and one Suggestion, all fixed). The body of the review adds that the description did not mention rows U9 and H5; it was updated.

Round 8, on the head `docs(pr-reviews): [#1166] record the replies of review round 7 of PR 3276`: da2ce7 review 6464971861 (approved, five inline threads, five findings: four Nit and one Suggestion, all fixed). The maintainer had approved that head and, asked in the session of issue #1166 on 2026-12-22, chose to fix them in this pull request.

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
| F19 | review-finding:pr-3276-f19 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3276-f20 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3276-f21 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3276-f22 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3276-f23 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3276-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3276-f25 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3276-f26 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3276-f27 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3276-f28 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3276-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3276-f30 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3276-f31 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3276-f32 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3276-f33 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F34 | review-finding:pr-3276-f34 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F35 | review-finding:pr-3276-f35 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F36 | review-finding:pr-3276-f36 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F37 | review-finding:pr-3276-f37 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F38 | review-finding:pr-3276-f38 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F39 | review-finding:pr-3276-f39 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F40 | review-finding:pr-3276-f40 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F41 | review-finding:pr-3276-f41 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F42 | review-finding:pr-3276-f42 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F43 | review-finding:pr-3276-f43 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |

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
- Current-tree verification: `grep -n 'With the threshold at' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` finds AC3; `grep -n 'payload of a successful send'` finds the Out of Scope item. Note of 2026-12-22: F8 rewrote AC3, so the first command finds nothing after round 2 and F8 has the current one.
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

### F19 - The 408 of the timeout layer never gets a response line

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089385
- Concern: `TimeoutLayer` is outside `TraceLayer` in the HTTP tracker and the REST API, so when it fires `on_response` never runs and nothing in the log says that the request timed out. SI-4 and row H5 of the inventory assumed a `response` line with `408`.
- Solution: Valid; the layer order was read in both `routes.rs` files, not run. SI-4 has a scope item and AC7: one `DEBUG` record with `408` and the request id. SI-5 has the same with AC5, at `INFO` when the caller was authenticated (decision 5). The level is below `ERROR` because a timeout is a sign of load that repeats per request (decision 6), and AC2 of the EPIC says so. Note of 2026-12-22, after the reply: the maintainer pointed out that repeated timeouts can also mean a malfunction, so the drafts no longer call a timeout only a sign of load. The level does not change, and the follow-up draft `repeated-request-timeout-warning` (after 4.0.0) covers the repeated case. Row H5 and the `http-request-metrics` draft are corrected. The check also found that the request id is set inside the timeout layer, so the drafts say that the record has to get it.
- Current-tree verification: `grep -n 'AC7' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` and `grep -n 'AC5' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` show the criteria; `grep -n '^| H5 ' docs/issues/open/1166-review-tracing-levels/ISSUE.md` shows the corrected row.
- Resolution reference: docs(issues): [#1166] fix the five minor findings of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020385434

### F20 - The failed-send line has no client address and no request id to keep

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089403
- Concern: The event has only `bytes_count`, `error` and `payload`; the client address is a span field that the `json` style does not write, and the request id never reaches `send_response`. The span also records `response`, so the text styles print the reply with the line.
- Solution: Valid; read in `processor.rs` and `handlers/mod.rs`. SI-3 says that the line gains both fields and that the request id has to be passed from `handle_packet`. The span skips `response`, and AC3 covers the fields of the span too.
- Current-tree verification: `grep -n 'gains the client address' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` finds the scope item; `grep -n 'AC3:'` on the same file shows the criterion.
- Resolution reference: docs(issues): [#1166] fix the five minor findings of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020385908

### F21 - Two ERROR lines cannot carry the request id that AC2 of the EPIC asks for

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089409
- Concern: `response failed` has no `request_id` in the three HTTP services and SI-4 leaves open which line stays; row U9 has only the error and SI-2 left it unchanged.
- Solution: Valid. SI-4 (scope and AC3) and SI-5 (scope) say that the line that stays carries the request id. SI-2 now gives row U9 the client address and the request id, and its AC3 covers it.
- Current-tree verification: `grep -n 'The line that stays carries the request id' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` and `grep -n 'Row U9' docs/issues/drafts/request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md` find the scope items.
- Resolution reference: docs(issues): [#1166] fix the five minor findings of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020386442

### F22 - The exception for an authenticated REST API request has two readings

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089420
- Concern: The goal of the EPIC and AC2 of SI-5 limited the exception to a status below `500`; AC1 of the EPIC and the scope of SI-5 did not. API v1 answers `500` to two mistakes of an authenticated caller. The exit criteria of Phase 1 did not name the exception.
- Solution: Valid. The recommendation table of #1166 (rows A2 and A3) gives the `INFO` response line to these cases, so the wording is now "whatever its status, unless the tracker failed" in the goal and in AC2 of SI-5, the scope of SI-5 names the two cases, and the exit criteria name the exception.
- Current-tree verification: `grep -rn 'below .500' docs/issues/drafts/request-log-levels docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines` shows only the description of today's code in the background of SI-5.
- Resolution reference: docs(issues): [#1166] fix the five minor findings of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020386988

### F23 - The bug sections say Not applicable where the parent specification promises them

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089436
- Concern: The specification of #1166 says that the follow-ups that change the code carry the `fix-bug` sections. SI-1 to SI-5 said "Not applicable" in both.
- Solution: Valid. The five drafts link `fix-bug`, state the defect and what reproduces it, and name the regression test. Each plan has a task TR, the regression test seen red before the fix. SI-6 changes no code and keeps "Not applicable".
- Current-tree verification: `grep -c '^| TR ' docs/issues/drafts/request-log-levels-si-*/ISSUE.md` prints 2 for SI-1 to SI-5 and 0 for SI-6.
- Resolution reference: docs(issues): [#1166] fix the five minor findings of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020387614

### F24 - The section on request levels has two owners

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089450
- Concern: Task T5 of #1166 writes the section, and the scope of the EPIC listed it too. The level table of `docs/logging.md` is already on `develop`.
- Solution: Valid. The section is out of the scope of the EPIC and named as the work of #1166. The text on the order with EPIC #2387, here and in the specification of #1166, says that the table is on `develop`.
- Current-tree verification: `grep -n 'section on request levels' docs/issues/drafts/request-log-levels/EPIC.md` finds the Out of Scope item; `git grep -n '^### Levels' develop -- docs/logging.md` finds the table on an up-to-date `develop`.
- Resolution reference: docs(issues): [#1166] fix five nits of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020388112

### F25 - SI-2 and SI-3 touch the same package

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089459
- Concern: The EPIC gave "they touch different packages" as the reason why SI-2 to SI-5 can run in parallel, but SI-2 and SI-3 both change `packages/udp-server`.
- Solution: Valid. The reason is now that none needs the result of another, and the text names what they share.
- Current-tree verification: `grep -n 'none waits for another' docs/issues/drafts/request-log-levels/EPIC.md` finds the text (reworded in round 7, finding F33).
- Resolution reference: docs(issues): [#1166] fix five nits of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020388625

### F26 - Row U11 is missing from the rows SI-1 implements

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089466
- Concern: The EPIC gives SI-1 the rows U4, H2 and U11, and the draft named only the first two.
- Solution: Valid; added.
- Current-tree verification: `grep -n '^- Implements' docs/issues/drafts/request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md` shows the three rows.
- Resolution reference: docs(issues): [#1166] fix five nits of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020389107

### F27 - The verification table of SI-4 stops at AC4

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089476
- Concern: AC5 and AC6 had no row for their evidence.
- Solution: Valid. The table has rows for AC5, AC6 and the new AC7.
- Current-tree verification: `grep -n '^| AC' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` shows seven rows.
- Resolution reference: docs(issues): [#1166] fix five nits of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020389563

### F28 - A task for after 4.0.0 writes into Changes in 4.0.0

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089481
- Concern: T5 of `http-request-metrics` and of `request-refusal-counters` wrote into "Changes in 4.0.0", and both drafts are not planned for 4.0.0.
- Solution: Valid. Both tasks name the entry for the release that ships the metrics.
- Current-tree verification: `grep -n '^| T5 ' docs/issues/drafts/http-request-metrics/ISSUE.md docs/issues/drafts/request-refusal-counters/ISSUE.md` shows the two tasks.
- Resolution reference: docs(issues): [#1166] fix five nits of review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020390020

### F29 - A verification command of F3 no longer finds AC3

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089493
- Concern: The fix of F8 rewrote AC3, so the command recorded under F3 finds nothing.
- Solution: Valid. A dated note under F3 points to F8.
- Current-tree verification: Read the verification entry of F3 in this record.
- Resolution reference: docs(pr-reviews): [#1166] record review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020390482

### F30 - The reason for leaving out review 6336690255 is not a rule of the workflow

- PR number: 3276
- Source review ID: 6388628722
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4960089502
- Concern: The record gave the account of the author as the reason. The `process-pr-review` skill processes all authors.
- Solution: Valid. The reason is now that the review is an automatic notice with no request in it.
- Current-tree verification: Read the paragraph of round 1 in this record.
- Resolution reference: docs(pr-reviews): [#1166] record review round 6 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020391002

### F31 - The regression test of SI-2 cannot fail before the fix

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724686
- Concern: The line of an invalid action has no transaction id, so an absence assertion by transaction id is green from the start.
- Solution: Valid; read in the parser and in the captured records of #1166. The test uses an announce with an invalid event, and the invalid action is matched by the client address.
- Current-tree verification: `grep -n 'invalid event, matched' docs/issues/drafts/request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md` finds the strategy.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020805888

### F32 - An assertion by request id does not see response failed

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724704
- Concern: `response failed` has no `request_id`, and its span is off at the `WARN` threshold of the contract tests, so a fix that lowers only `response` would pass.
- Solution: Valid; read in `routes.rs` and `packages/test-helpers/src/logging.rs`, not run. SI-5 and SI-4 say that these tests capture every level and why.
- Current-tree verification: `grep -n 'setup_capturing_every_level' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` finds both.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020806339

### F33 - SI-5 needs the timeout design of SI-4 while the EPIC says that none needs another

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724715
- Concern: The dependency was not named, and a mark on the request or the response does not reach the `408`, because the timeout drops the future of the authentication layer.
- Solution: Valid. The first of SI-4 and SI-5 to land makes the design; the EPIC names both shared pieces. SI-5 says that the mark has to outlive the dropped future.
- Current-tree verification: `grep -n 'share a piece of design' docs/issues/drafts/request-log-levels/EPIC.md` and `grep -n 'outlives that future' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` find the text.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020806866

### F34 - No record at WARN decides the question that T1 of SI-3 leaves open

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724723
- Concern: With a state-change line the first aborted request writes a `WARN`, so the test would stay red. AC2 had the same effect.
- Solution: Valid. The test allows at most one `WARN` for several requests, and AC2 speaks of a line per failed send.
- Current-tree verification: `grep -n 'at most one record' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` finds the strategy.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020807394

### F35 - The plans have no task for the green run and the recheck

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724742
- Concern: The `fix-bug` skill asks for it, and SI-1 to SI-5 had it only in the Bug-Fix Process section.
- Solution: Valid. Each of the five plans has the task TG.
- Current-tree verification: `grep -c '^| TG ' docs/issues/drafts/request-log-levels-si-*/ISSUE.md` prints 2 for SI-1 to SI-5 and 0 for SI-6.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020807843

### F36 - The pre-commit hook does not run the regression test

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724758
- Concern: The drafts gave the commit gate as the reason to commit the test with its fix, but `pre-commit.sh` runs only the documentation tests.
- Solution: Valid. The reason is now that every commit passes its tests.
- Current-tree verification: `grep -c 'so that every commit passes its tests' docs/issues/drafts/request-log-levels-si-*/ISSUE.md` prints 1 for SI-1 to SI-5.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020808347

### F37 - Two stamps do not match the last log entry

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724771
- Concern: The stamp of SI-4 was older than its last entry; the last entry of the specification of #1166 did not mention a changed row.
- Solution: Valid. The stamp of SI-4 is current, and a new entry in the specification of #1166 names the row.
- Current-tree verification: `grep -n 'last-updated-utc' docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md` matches the time of its last log entry.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020808883

### F38 - The span of send_response also records the decoded request

- PR number: 3276
- Source review ID: 6464489869
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020724792
- Concern: `opt_req_kind` holds the whole decoded announce, so the text styles print it with the failed-send line.
- Solution: Accepted; read in `packages/udp-server/src/event.rs`. The span skips it or records only the kind, and AC3 covers it.
- Current-tree verification: `grep -n 'opt_req_kind' docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md` finds the scope item.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 7 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5020809357

### F39 - SI-5 does not say which tests run with every level captured

- PR number: 3276
- Source review ID: 6464971861
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021116948
- Concern: The 29 assertions are in the `integration` binary, which has the `WARN` subscriber, and a binary has only one, so they cannot capture every level.
- Solution: Valid; read in `packages/test-helpers/src/logging.rs` and `tests/database_failure.rs`. The two regression tests go in the binaries that capture every level, and the 29 assertions check only the lines with their own request id.
- Current-tree verification: `grep -n 'database_failure.rs' docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md` finds the strategy.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 8 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021224540

### F40 - The EPIC still says that SI-3 is independent of SI-2

- PR number: 3276
- Source review ID: 6464971861
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021116957
- Concern: The note in the table contradicted the delivery strategy, which names the design the two share.
- Solution: Valid. The notes of SI-3, SI-4 and SI-5 name what each shares.
- Current-tree verification: `grep -c 'Independent of SI-2' docs/issues/drafts/request-log-levels/EPIC.md` prints 0.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 8 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021224962

### F41 - Two risks say that every timeout is at DEBUG

- PR number: 3276
- Source review ID: 6464971861
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021116962
- Concern: The `408` of an authenticated REST API request is at `INFO` (AC5 of SI-5).
- Solution: Valid. The risk of the EPIC and that of `repeated-request-timeout-warning` name the `INFO` case.
- Current-tree verification: `grep -n 'among the access lines' docs/issues/drafts/request-log-levels/EPIC.md docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md` finds both.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 8 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021225373

### F42 - The warning names only the service

- PR number: 3276
- Source review ID: 6464971861
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021116970
- Concern: A tracker can have several HTTP listeners and the state is separate for each, so the line has to say which one.
- Solution: Valid. The scope, AC1 and AC3 speak of the listener and its `service_binding`.
- Current-tree verification: `grep -n 'service_binding' docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md` finds them.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 8 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021225777

### F43 - Nothing notices the end of the condition on an idle server

- PR number: 3276
- Source review ID: 6464971861
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021116981
- Concern: If only requests update the state, the `INFO` line may never be written. The draft also names no place for the state.
- Solution: Accepted. The scope asks for a timer or a task for each listener, the design review section applies and is part of T1, and `packages/axum-server` is named as the place that already holds shared request code.
- Current-tree verification: `grep -n 'timer or a task' docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md` finds the scope item.
- Resolution reference: docs(issues): [#1166] fix the findings of review round 8 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r5021226198
