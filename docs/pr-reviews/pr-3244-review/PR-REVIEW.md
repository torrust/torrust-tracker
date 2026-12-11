---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3244 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3244.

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

Review 6305273038 (`da2ce7`, an approval submitted 2026-12-11 19:40 UTC on the head `chore(issues): [#3219] archive the spec of the closed issue to docs/issues/closed`) holds one inline finding (F1) and two findings in its body (F2 and F3). The maintainer's comment of 2026-12-11 19:27 UTC names the same head and holds no finding. Review 6305658843 (`da2ce7`, an approval submitted 2026-12-11 20:06 UTC on the head `docs(pr-reviews): [#3219] record the replies and resolutions of PR 3244 round 1`) holds one finding in its body (F4); its clarification about who validates the criteria asks for nothing and has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3244-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3244-f2 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3244-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3244-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The criteria credit a review that did not see the final code

- PR number: 3244
- Source review ID: 6305273038
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3244#discussion_r4892942887
- Concern: The acceptance criteria credit review 6302721901 of PR 3227, which did not see all of the evidence they list (the bytes tests were added after it), and the validation they credit is not in a tracked record.
- Solution: The AC1 cell now credits the approval that saw the final code, review 6303227298, and the AC4 cell and the progress-log entry cite both reviews by URL, saying what the earlier one found (AC1 to AC3 holding and AC4 for JSON, at its head) and that the approval of the final code followed the bytes tests.
- Current-tree verification: Read the `Acceptance Verification` table and the last progress-log entry in `docs/issues/closed/3219-key-validate-on-deserialize/ISSUE.md`.
- Resolution reference: chore(issues): [#3219] credit the review that saw the final code in the archived spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3244#discussion_r4893012482

### F2 - The title carries the issue reference

- PR number: 3244
- Source review ID: 6305273038
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3244#pullrequestreview-6305273038
- Concern: The title carries `[#3219]`, but the `open-pull-request` skill keeps `[#N]` for the issue a pull request implements or closes; the `cleanup-completed-issues` skill template differs, so the two skills disagree.
- Solution: Edited the pull request title to `chore(issues): archive the spec of issue 3219 to docs/issues/closed`, which the merge commit subject will carry. The commit subject keeps `[#3219]`, because rewriting the branch was not worth it for a subject that follows the `commit-changes` scope convention. The disagreement between the two skills is for the maintainer to resolve.
- Current-tree verification: Read the title returned by the `PATCH repos/torrust/torrust-tracker/pulls/3244` call that set it. The title is not in the tree.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7632571913
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7632571913

### F3 - The description names a field the file does not have

- PR number: 3244
- Source review ID: 6305273038
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3244#pullrequestreview-6305273038
- Concern: The description says the `spec-path` references of `manual-verification-evidence.md` were updated, but that file has no `spec-path`: the fields that changed are `issue-spec` and `related-artifacts`. The description becomes the merge commit body.
- Solution: Edited the description: it now names `issue-spec` and `related-artifacts`, and mentions this review round.
- Current-tree verification: Read the body returned by the same `PATCH` call, against the diff of `manual-verification-evidence.md`. The description is not in the tree.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7632571913
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7632571913

### F4 - The archive entry of the progress log was rewritten

- PR number: 3244
- Source review ID: 6305658843
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3244#pullrequestreview-6305658843
- Concern: The progress-log entry that recorded the archive at 19:13 was rewritten in place and now carries a later time, so the log no longer says when the specification was archived.
- Solution: Restored the 19:13 entry to its text in the archive commit and appended a dated correction entry that says what changed in the credit of the acceptance criteria and who the validation is by.
- Current-tree verification: Compared the 19:13 entry with `git show` of the archive commit `chore(issues): [#3219] archive the spec of the closed issue to docs/issues/closed`: the same text. Read the appended correction entry.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7633202387
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3244#issuecomment-7633202387

## Processing Log

- 2026-12-11 19:42 UTC - Started audit. Review 6305273038 (`da2ce7`, submitted 2026-12-11 19:40 UTC) triaged into F1 to F3. F1 fixed in a local commit; the title (F2) and the description (F3) were edited. Nothing pushed or replied to yet.
- 2026-12-11 19:46 UTC - Round 1: pushed the fix of F1 with the commit `docs(pr-reviews): [#3219] start the review audit of PR 3244` as head, replied on its thread and resolved it (`resolveReviewThread` returned `isResolved: true`). F2 and F3: the title and the description were edited before the push, and a consolidated response was posted on the pull request.
- 2026-12-11 20:07 UTC - Round 2: review 6305658843 (`da2ce7`, an approval submitted 2026-12-11 20:06 UTC) triaged into F4. Fixed in a local commit; nothing pushed or replied to yet for this round.
- 2026-12-11 20:10 UTC - Round 2: pushed the fix of F4 with the commit `docs(pr-reviews): [#3219] record review round 2 in the PR 3244 audit` as head and posted the consolidated response on the pull request; F4 is in a review body and has no thread to resolve.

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
