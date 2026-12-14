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

- Post-merge workflow approval: <N/A_OR_DISPOSITION_DATE_UTC_WHERE_GIVEN_AND_THE_MAINTAINERS_WORDS>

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3276-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3276-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3276-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3276-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3276-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3276-f6 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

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
- Current-tree verification: `grep -n '^| M1 ' docs/issues/drafts/request-log-levels-si-7-http-request-metrics/ISSUE.md` shows the new expected result.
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
- Current-tree verification: `grep -n '^| M2 ' docs/issues/drafts/request-log-levels-si-8-close-out/ISSUE.md` shows the scenario.
- Resolution reference: docs(issues): [#1166] fix the six findings of review round 1 of PR 3276
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3276#discussion_r4918082855
