---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3253 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3253.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3253-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3253-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3253-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3253-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3253-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3253-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3253-f7 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3253-f8 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Copilot's logins lose the per-PR condition

- PR number: 3253
- Source review ID: 6328171397
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911084581
- Concern: The background lists Copilot's logins only on pull requests where the maintainer requested a Copilot review, but the proposal treated them like the other listed logins, so an unsolicited Copilot review would be processed.
- Solution: Proposal item 1 now says Copilot's logins are not in the default list and are added only for a pull request where a maintainer requested Copilot; a Copilot review nobody requested is handled as unlisted. T3, T6, AC2, the new AC7 and M4 carry the condition.
- Current-tree verification: Read decision 3, T2, T7, AC2, AC6 and M6 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 1 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911172344

### F2 - The validator checks old records against the current list

- PR number: 3253
- Source review ID: 6328171397
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911084597
- Concern: Checking `Unprocessed Reviews` rows against the current list makes a once-valid record fail after the maintainer adds the login; the spec did not say which list a record is checked against.
- Solution: Proposal item 2 now has each record copy the list it applied, and the validator checks rows against that copy, never the current list. T4 adds a test for a record whose unlisted login was added later; AC3 says such a record stays valid.
- Current-tree verification: Read decision 7, T5, AC7 and AC8 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 1 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911172792

### F3 - A late unlisted review can be lost when the poller ignores it

- PR number: 3253
- Source review ID: 6328171397
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911084605
- Concern: Under Q4's no-event option, an unlisted review that arrives after the exit condition may never reach the report or the audit record, because the post-exit loop reruns the poller only on `timeout`.
- Solution: Q4 now states that the no-event option requires listing every review and comment each time the poller returns, whatever the result, and before each hand-over report. T6 carries it; the new AC8 and M5 check that a late unlisted review reaches the record and the report. The skill itself is not changed in this spec-only pull request.
- Current-tree verification: Read decision 4, T4, AC5 and M2 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 1 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911173201

### F4 - An added login's earlier reviews wait for a later event

- PR number: 3253
- Source review ID: 6329202432
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911886022
- Concern: When the contributor adds a login, the spec did not say how that login's reviews from before the cursor are handled; the poller does not wake for them.
- Solution: Decision 3 now says the agent lists the added login's existing reviews and comments and processes them at once, then restarts the poller with the login; its `Unprocessed Reviews` row is removed with a Processing Log entry. T7 carries it; AC11 and M7 check it.
- Current-tree verification: Read decision 3, T7, AC11 and M7 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 2 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911957136

### F5 - Unlisted comments older than the head commit are never reported

- PR number: 3253
- Source review ID: 6329202432
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911886038
- Concern: The poller counts only comments after the head commit, and the session-start listing covers reviews only, so an unlisted conversation comment posted earlier reaches nobody; the existing flow has the same window for listed accounts.
- Solution: Decision 4 now has the poller build the unlisted accounts from every review and comment of the pull request, whatever the cursor and the head commit (T4, AC12, M1). For listed accounts, T7 extends the step 1 listing to inline and conversation comments.
- Current-tree verification: Read decision 4, T4, T7, AC12 and M1 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 2 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911957561

### F6 - The audit change date is not defined

- PR number: 3253
- Source review ID: 6329202432
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911886052
- Concern: Decision 8 said the date is fixed in T4, but T4 is the poller task; no row set the date T5 needs.
- Solution: Decision 8 now defines it: one constant in `validate-audit-record.py`, set in T5 and written in the T1 ADR, not earlier than the day the implementation pull request merges, confirmed by the maintainer before the ACK. T5 refers to it.
- Current-tree verification: Read decision 8 and T5 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 2 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911958001

### F7 - The exit condition still requires every review to be processed

- PR number: 3253
- Source review ID: 6329202432
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911886069
- Concern: Step 4 of the review loop requires every review's findings to be processed, which conflicts with leaving an unlisted review unprocessed; T7 did not name step 4 and the T9 search did not match its wording.
- Solution: T7 now changes the exit condition to count listed accounts only; T8 changes the Reviews check of Merge Readiness in `merge-pull-request` the same way; the T9 search adds `every review received` and `from every author`; AC10 and M6 check it. The skills change in the implementation, not in this spec-only pull request.
- Current-tree verification: Read T7, T8, T9, AC10 and M6 of `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`; `grep -n 'review received' .claude/skills/wait-for-pr-review/SKILL.md .claude/skills/merge-pull-request/SKILL.md` shows the two sentences the tasks name.
- Resolution reference: docs(issues): address review round 2 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911958423

### F8 - The verification fields of F1 to F3 point at the old path and sections

- PR number: 3253
- Source review ID: 6329202432
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911886077
- Concern: The draft moved to the `2003-` folder and its Proposal and Q4 became decisions, so the Current-tree verification fields of F1 to F3 named a path and sections that no longer exist.
- Solution: The three fields now name the renamed path and the current text: decision 3 with T2, T7, AC2, AC6, M6 (F1); decision 7 with T5, AC7, AC8 (F2); decision 4 with T4, AC5, M2 (F3). The Solution entries are unchanged.
- Current-tree verification: Read the Current-tree verification fields of F1 to F3 in this record and the sections they name in `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md`.
- Resolution reference: docs(issues): address review round 2 of the reviewer allowlist draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3253#discussion_r4911958773

## Processing Log

- 2026-12-14 09:56 UTC - Started audit before the first reply. Review 6328091038 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer is told (the same exclusion this pull request's draft specifies, and the conflict it describes). The CodeRabbit issue comment 7694385869 is its walkthrough and holds no finding. Round 1: CodeRabbit review 6328171397, findings F1 to F3, all fixed in the draft spec.
- 2026-12-14 10:00 UTC - Pushed the round 1 fixes (`c4ca80138`), replied to F1 to F3 and recorded the reply URLs; the threads are resolved after the validator runs.
- 2026-12-14 10:45 UTC - The maintainer answered the draft's open questions; the spec now records them as Decisions, and its folder is renamed to `docs/issues/drafts/2003-reviewer-allowlist-for-pr-review/` (parent EPIC #2003). The F1 to F3 entries above name the path and the text as they were in round 1: the Copilot condition is now decision 3, the list each record applied is the `Reviewer List` of decision 7, and the late unlisted review is covered by decision 4 (the poller's result) instead of a manual listing. No finding is reopened.
- 2026-12-14 10:59 UTC - Round 2: CodeRabbit review 6329202432 on `32e081bd2`, findings F4 to F8, all fixed. F8: the Current-tree verification fields of F1 to F3 were updated in place to the renamed path and the decisions that replaced the round 1 sections; their earlier text named `docs/issues/drafts/reviewer-allowlist-for-pr-review/ISSUE.md`, "proposal item 1", "proposal item 2" and "Q4".
- 2026-12-14 11:03 UTC - Pushed the round 2 fixes (`8cf6c71de`), replied to F4 to F8 and recorded the reply URLs; the threads are resolved after the validator runs.
- 2026-12-14 12:08 UTC - The maintainer asked for the GitHub issue before the merge: issue #3263 was created and the spec moved to `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/`. The Current-tree verification fields of F1 to F8 were updated in place to that path; they named `docs/issues/drafts/2003-reviewer-allowlist-for-pr-review/ISSUE.md` before. No finding is reopened.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
