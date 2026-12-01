---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3110 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3110.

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Findings F1 and F2 come from review 6133061860 by `coderabbitai[bot]` (two inline comments, each labelled Minor), on the head of the commit `docs(issues): [#2993] record the EPIC outcome and review its acceptance criteria`. The `claude[bot]` review (6132988174, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` status comment (7313888556) hold no actionable assertion and have no row.

Findings F3 to F7 come from review 6134477853 by `da2ce7` (five inline comments: one Minor, four Nit), on the head of the commit `docs(pr-reviews): [#2993] record the review round 1 of the pull request 3110`.

Findings F8 to F10 come from review 6134928476 by `da2ce7` (three inline comments: one Minor, two Nit), on the head of the commit `docs(pr-reviews): [#2993] record the review round 2 of the pull request 3110`.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3110-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3110-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3110-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3110-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3110-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3110-f6 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3110-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3110-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3110-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3110-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The manual-verification checkpoint and AC13 claim scenarios that were not run

- PR number: 3110
- Source review ID: 6133061860
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755482143
- Concern: SI-B scenarios M4b and M6b were not run, but the EPIC checkpoint "manual verification completed and recorded" was ticked, and the AC13 evidence cited "M1 to M5" without excluding M4b.
- Solution: The finding is valid. The checkpoint is unticked and names the two scenarios that did not run. The AC13 evidence lists the scenarios that ran (M1, M2, M3, M4a and M5) and says M4b was not run. AC6 already named both blocked scenarios; the PR body now says two checkpoints stay open. Sweep for the same mistake: the other acceptance rows that cite manual scenarios (AC6, AC11) were rechecked against the archived specifications; AC11 cites SI-A M3, which ran.
- Current-tree verification: `grep -n "manual verification completed" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows `- [ ]`, and `grep -n "^| AC13" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` names M4a and says M4b was not run.
- Resolution reference: docs(issues): [#2993] keep the manual-verification checkpoint open and state the sub-issue links
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755552202

### F2 - The sub-issue checkpoint says the GitHub links still wait for the maintainer

- PR number: 3110
- Source review ID: 6133061860
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755482157
- Concern: AC1 says #2999 and #3000 are linked as GitHub sub-issues, but the checkpoint "Subissues created and linked" still said the links wait for the maintainer.
- Solution: The finding is valid. The `sub_issues` endpoint of #2993 lists #2999 and #3000 (checked on 2026-12-01), so the checkpoint now says they are linked. The two progress-log entries of 2026-11-22 and 2026-11-23 that say the links wait are history and stay as written.
- Current-tree verification: `grep -n "Subissues created and linked" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the checked statement, and `gh-bot api repos/torrust/torrust-tracker/issues/2993/sub_issues --jq '.[].number'` prints 2999 and 3000.
- Resolution reference: docs(issues): [#2993] keep the manual-verification checkpoint open and state the sub-issue links
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755552716

### F3 - The EPIC still names #3055 as a v1 case answered with 500

- PR number: 3110
- Source review ID: 6134477853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756571070
- Concern: On the merged tree, `develop` carries pull request 3104 (merged 2026-12-01 14:10 UTC), which fixes #3055, so the EPIC lines that call #3055 an open v1 `500` case go stale on merge.
- Solution: The finding is valid: #3055 is closed and pull request 3104 is on `develop`. The "Left open" bullet and the References line now record #3055 as fixed by pull request 3104, with `400` for such a key.
- Current-tree verification: `grep -n "3055" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows both lines naming pull request 3104 as the fix.
- Resolution reference: docs(issues): [#2993] record the fix of #3055 and state the REST internal-failure text
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756651592

### F4 - A Processing Log stamp is later than the commit that carries it

- PR number: 3110
- Source review ID: 6134477853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756571092
- Concern: The round 1 entry stamped 14:24 UTC is in the commit made at 14:22:25 UTC.
- Solution: The finding is valid. The entry stays as written (the log is append-only); a correction entry in the Processing Log gives the real order.
- Current-tree verification: The Processing Log has the correction entry of 2026-12-01 15:39 UTC.
- Resolution reference: docs(pr-reviews): [#2993] record the review round 2 of the pull request 3110
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756652236

### F5 - The quoted internal-failure text is not the REST API form

- PR number: 3110
- Source review ID: 6134477853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756571113
- Concern: The release note quotes the HTTP and UDP tracker form of the internal-failure text; ADR rule 2 gives the REST API v1 a different reason.
- Solution: The finding is valid. The release note now names the protocols of each form and gives the REST API v1 form `failed to <operation>: internal tracker error (request id: <id>)`.
- Current-tree verification: `grep -n "internal tracker error (request id" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the REST form in the release note.
- Resolution reference: docs(issues): [#2993] record the fix of #3055 and state the REST internal-failure text
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756652768

### F6 - The request-log criterion's evidence omits the generated-key scenario

- PR number: 3110
- Source review ID: 6134477853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756571125
- Concern: AC11 names A5, the generated key, but its evidence cites only SI-A AC3 and scenario M3.
- Solution: The finding is valid. The AC11 row now also cites SI-A AC4: the generated-key tests (T5) and scenario M4 (T9), which the SI-A specification marks `DONE`.
- Current-tree verification: `grep -n "^| AC11" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` names SI-A AC4 and scenario M4.
- Resolution reference: docs(issues): [#2993] record the fix of #3055 and state the REST internal-failure text
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756653400

### F7 - The description's Files section lists one of the two files

- PR number: 3110
- Source review ID: 6134477853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756571141
- Concern: The PR description lists only `EPIC.md`, but the branch also adds this audit record.
- Solution: The finding is valid. The PR description Files section now lists both files (updated with the REST API on 2026-12-01 15:39 UTC).
- Current-tree verification: `gh-bot pr view 3110 --repo torrust/torrust-tracker --json body --jq .body` lists both files.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756654097
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756654097

### F8 - The description still lists #3055 among the open points

- PR number: 3110
- Source review ID: 6134928476
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756935876
- Concern: The PR description says the Outcome section names #3055 among the open points, but the EPIC now records #3055 as fixed by pull request 3104; the merge commit would copy the stale clause.
- Solution: The finding is valid, and the round 2 sweep missed the description. The description was edited at 16:00:18 UTC: the clause now names M4b and M6b, the v1 `500` replies that belong to EPIC #144, and the CI-tools draft.
- Current-tree verification: `gh-bot pr view 3110 --repo torrust/torrust-tracker --json body --jq .body | grep -c 3055` prints 0.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4757008285
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4757008285

### F9 - One new row uses a category outside the skill's list

- PR number: 3110
- Source review ID: 6134928476
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756935892
- Concern: The F4 row used the category `process`, which process-pr-review does not define.
- Solution: The finding is valid. The F4 row now uses `documentation`.
- Current-tree verification: `grep -n '^| F4' docs/pr-reviews/pr-3110-review/PR-REVIEW.md` shows `documentation`.
- Resolution reference: docs(pr-reviews): [#2993] use a defined category for the stamp finding of the pull request 3110
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4757008983

### F10 - The new rows record OPEN for threads the pull request author can resolve

- PR number: 3110
- Source review ID: 6134928476
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4756935902
- Concern: The rows F3 to F7 recorded `Thread state=OPEN`, but the bot identity can resolve the da2ce7 threads, and the reviewer questioned the `viewerCanResolve` statement of the 14:24 entry.
- Solution: The finding is valid for F3 to F7: GraphQL returns `viewerCanResolve: true` for the bot on the da2ce7 threads, so they were resolved after the validator run and now record `RESOLVED`. The 14:24 statement is about the coderabbitai[bot] threads of F1 and F2, where GraphQL still returns `viewerCanResolve: false` for this identity, so it stays as written.
- Current-tree verification: The GraphQL `reviewThreads` query of pull request 3110 shows the threads of F1 to F10 resolved.
- Resolution reference: docs(pr-reviews): [#2993] record the review round 3 of the pull request 3110
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4757009857

## Processing Log

- 2026-12-01 14:21 UTC - Review 6133061860 by `coderabbitai[bot]` (two findings) arrived at 14:16 UTC. Both were checked against the tree and are valid. Fixed both in one signed commit and pushed it before replying (push output at 14:21:24 UTC); replied on the F1 and F2 threads at 14:21:38 and 14:21:40 UTC (GitHub `created_at`), and updated the PR body to say two checkpoints stay open. This audit record follows in its own commit, so the pushed head never shows a reply URL as `PENDING`.
- 2026-12-01 14:24 UTC - Ran the validator (2 rows, 0 failures). Refreshed the thread data with GraphQL: both threads are resolved, by `coderabbitai[bot]` (`viewerCanResolve` is `false` for the bot identity on them), so I resolved none myself. No unresolved thread remains.
- 2026-12-01 15:39 UTC - Correction (F4): the entry above stamped 14:24 UTC was written before the commit that carries it (14:22:25 UTC), so before the validator run and thread refresh it reports. Those results hold at that head, but the stamp is wrong; this entry records it instead of editing the one above.
- 2026-12-01 15:39 UTC - Review 6134477853 by `da2ce7` (five findings) arrived at 15:33 UTC. All five were checked against the tree and `develop` and are valid. Fixed F3, F5 and F6 in one signed commit and pushed it before replying (push output at 15:38:42 UTC); updated the PR description for F7 at 15:39:02 UTC; replied on the five threads. The threads stay open for the reviewer. This audit record follows in its own commit.
- 2026-12-01 16:03 UTC - Review 6134928476 by `da2ce7` (three findings) arrived at 15:57 UTC. All three were checked and are valid (F10 for the rows F3 to F7; the 14:24 statement about the coderabbitai[bot] threads holds). Edited the description for F8 at 16:00:18 UTC; committed the F9 category fix and pushed it before replying (push output at 16:03:04 UTC); replied on the three threads by 16:03:18 UTC (`date -u`). GraphQL returns `viewerCanResolve: true` for the bot on the da2ce7 threads, so the rows F3 to F10 record `RESOLVED`; the threads are resolved after the validator run on this record, and this entry does not report that run.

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
