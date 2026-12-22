---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3324 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3324.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

F1 comes from the body of review 6464205682 by `coderabbitai[bot]`. That review has no inline thread. F2 to F4 come from the inline threads of review 6464660364 by `da2ce7`, an approval at the head it reviewed. Its body has one more suggestion, for after the merge: point the issue bodies to the specifications in `open/`. It asks for no change in this pull request. F5 comes from the inline thread of review 6465288664 by `coderabbitai[bot]`, and F6 and F7 from its body.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3324-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3324-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3324-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3324-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3324-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3324-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F7 | review-finding:pr-3324-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The author ticked an acceptance criterion of the EPIC

- PR number: 3324
- Source review ID: 6464205682
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6464205682
- Concern: The criterion "All required subissues are created and linked." was ticked by the author of the change, but only a reviewer ticks a criterion after verifying it.
- Solution: Unticked the criterion and recorded the correction in the progress log. The workflow checkpoints stay ticked, because they are not acceptance criteria.
- Current-tree verification: Read the rule in `.claude/skills/commit-changes/SKILL.md`. Searched the three specifications for ticked boxes from the heading `## Acceptance Criteria` to the end of each file: none.
- Resolution reference: docs(issues): leave the EPIC 3321 criterion for a reviewer to tick
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7959162430

### F2 - Two outcomes of the SI-1 experiment leave AC2 without an answer

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857899
- Concern: E7 and E8 read only the Always bypass mode, so a sufficient pull-request-only bypass would be reported as wider than needed. AC2 has no branch for a block that is not reproduced in E2.
- Solution: E7 and E8 use the narrowest mode that worked in E5 or E6. AC2 also accepts that the block was not reproduced, with the difference named.
- Current-tree verification: Read the scenario table and AC2 in the SI-1 specification after the change.
- Resolution reference: docs(issues): cover two more outcomes of the SI-1 experiment
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020947975

### F3 - The SI-2 note leaves out the wait for Q4

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857915
- Concern: The subissues table says that everything except the merge step can start at once, but steps 7 to 10 wait for the answer to Q4.
- Solution: The note said that steps 1 to 6 can start at once and that steps 7 to 10 wait for Q4. The later commit "docs(issues): record the maintainer's answer to Q4 of SI-2" changed the note again, because the maintainer answered Q4 on 2026-12-22.
- Current-tree verification: At the time of the fix, compared the note with the task table of the SI-2 specification: T3 depended on T1, which was open until Q4 was answered. In the current tree T1 is `DONE`, and the note reads "Only its merge step depends on SI-1. Q4 is answered, so every other step can start at once".
- Resolution reference: docs(issues): say in EPIC 3321 which SI-2 steps wait for Q4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020948412

### F4 - The log entries do not say where the instruction was given

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857923
- Concern: Policy 9 of the root `AGENTS.md` asks for the date and the place of an instruction given in a session. The entries in SI-1 and SI-2 give only the date.
- Solution: Appended an entry to each file that names the authoring session. The earlier entries are unchanged.
- Current-tree verification: Read the last progress-log entry of both specifications.
- Resolution reference: docs(issues): record where the SI-1 and SI-2 instruction was given
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020948864

### F5 - E7 and E8 are undefined when neither E5 nor E6 works

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021377430
- Concern: E7 and E8 use the narrowest mode that worked in E5 or E6. If both fail, no mode qualifies and the two scenarios have no configuration.
- Solution: If neither shows the button, E7 is skipped and the evidence records that no tested bypass works. E8 is read without a bypass, one rule removed at a time, for option D.
- Current-tree verification: Read the paragraph after the scenario table in the SI-1 specification.
- Resolution reference: docs(issues): define E7 and E8 of SI-1 when no bypass mode works
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021477262

### F6 - The interim Q4 rule cannot be found from the canonical document

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465288664
- Concern: `SECURITY.md` leads only to `docs/security/vulnerability-remediation.md`, which still states the old rule and does not point to decision Q4.
- Solution: Not changed here, because this pull request contains only specifications. The commit "docs(issues): plan a pointer to decision Q4 in T2 of SI-2" adds the note to task T2 of issue #3323. Until then a reader of the document follows the stricter rule.
- Current-tree verification: Read the T2 row of the SI-2 specification, and confirmed with `git diff --stat torrust/develop...HEAD` that the pull request changes only files under `docs/issues/` and `docs/pr-reviews/`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582

### F7 - The verification of F3 describes the tree before Q4 was answered

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465288664
- Concern: After the maintainer answered Q4, the EPIC note no longer says that steps 7 to 10 wait, but the entry of F3 still says so.
- Solution: The entry of F3 keeps what was verified at the time of its fix and adds the current state.
- Current-tree verification: Read the entry of F3 in this record and the SI-2 row of the EPIC's subissues table.
- Resolution reference: docs(pr-reviews): describe the current tree in finding F3 of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582

## Processing Log

- 2026-12-22 16:36 UTC - Fixed F1 in a signed commit.
- 2026-12-22 16:39 UTC - Pushed the fix.
- 2026-12-22 16:39 UTC - Replied to review 6464205682 in the pull request conversation.
- 2026-12-22 16:39 UTC - Late start: created this record from the template sections after the reply to F1 was posted, not before it.
- 2026-12-22 17:05 UTC - Fixed F2 to F4 in three signed commits.
- 2026-12-22 17:08 UTC - Pushed the fixes.
- 2026-12-22 17:08 UTC - Replied to F2 to F4 on their threads.
- 2026-12-22 17:08 UTC - Resolved the three threads.
- 2026-12-22 17:43 UTC - Fixed F5 and F7 and planned the follow-up of F6, in three signed commits.
- 2026-12-22 17:46 UTC - Pushed them.
- 2026-12-22 17:46 UTC - Replied to F5 on its thread, and to F6 and F7 in the pull request conversation.
- 2026-12-22 17:46 UTC - Resolved the thread of F5.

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
