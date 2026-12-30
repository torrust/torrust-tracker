---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3392 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3392.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3392-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3392-f2 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC6 would fail the documentation sentence that D4 requires

- PR number: 3392
- Source review ID: 6530343063
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3392#discussion_r5073868446
- Concern: AC6 of the SI-D specification allows a remaining `token=` only in tests, but decision D4 requires user documentation that says "the server does not accept `?token=`; send the header". Following D4 would fail AC6. The reviewer asks to allow text that explains the refused form while still banning instructions to use it. The reviewer marked it `P2`.
- Solution: Valid. AC6 now lists what a remaining `token=` may be: text that says the server refuses the query form (the documentation sentence of D4, the rustdoc and the skills), a test of the refusal, a test of the log masking or of the client's URL stripping, or a line that is not about the admin token. The first sentence of AC6 still bans a line that teaches the query form or says the server accepts it.
- Current-tree verification: Read AC6 and the D4 table of `docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md` after the change: the documentation sentence of D4 option A is now one of the allowed kinds. `git grep -n "token=" -- ':!docs/issues' ':!docs/pr-reviews'` on the branch lists one line that is not about the admin token (`cancellation_token=` in `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md`), which is why AC6 names that kind. The pre-commit hook passed on the commit.
- Resolution reference: docs(issues): [#3388] let AC6 keep the text that says the server refuses the query form
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3392#discussion_r5073921661

### F2 - The AC4 evidence row of the EPIC disagreed with its ticked checklist entry

- PR number: 3392
- Source review ID: 6530343063
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3392#discussion_r5073868456
- Concern: The pull request set the AC4 evidence row of the EPIC specification to `TODO` until SI-D finishes, but the checklist entry of AC4 stayed ticked, and AC4 only asks whether the EPIC status reflects its subissues. Listing SI-D as `TODO` already meets it. The reviewer asks to keep AC4 complete, or to change the criterion and the checkbox together. The reviewer marked it `P2`.
- Solution: Valid; AC4 stays complete. The evidence row is `DONE` again and says that row 4 (SI-D) is `TODO`, which is its actual state. The workflow checkpoint "Epic acceptance criteria reviewed and checked off" no longer names AC4. The progress log keeps the entry of 2026-12-28 12:14 UTC that said "AC4 is open again" and has a correction entry after it. That SI-D is not done stays recorded under "Left open". Sweep for the same statement: the pull request description said "AC1 and AC4 name the new sub-issue" and is corrected; the body of the first commit of the branch says the same and cannot be changed without rewriting history, so it stays.
- Current-tree verification: Read the Acceptance Criteria list, the Acceptance Verification table, the Workflow Checkpoints and the progress log of `docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` after the change: the entry "Epic status reflects actual state of linked subissues" is ticked and the AC4 row is `DONE`. `grep -n "AC4" docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md` shows only the AC4 of the SI-D specification itself, which is another criterion. The pre-commit hook passed on the commit.
- Resolution reference: docs(issues): [#2993] keep AC4 of the EPIC done with SI-D listed as TODO
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3392#discussion_r5073921937

## Processing Log

- 2026-12-28 12:32 UTC - Started audit. Review 6530343063 by `greptile-apps[bot]` (submitted 2026-12-28 12:28:29 UTC on the commit "docs(issues): [#2993] state exit code 2 for a private configuration with a UDP tracker") has two inline threads, F1 and F2; its summary comment 8150230862 repeats them and has no other request. Comment 8150166176 of `coderabbitai[bot]` says its review limit was reached and holds no finding. Review 6530315782 of `claude[bot]` is an automatic notice that fork pull requests are not reviewed, with no request in it. Neither has a row. Both fixes are committed locally; nothing is pushed or replied yet.
- 2026-12-28 12:35 UTC - The two fixes are pushed (`git ls-remote` showed the local head on the fork before the replies; the head is the commit "docs(issues): [#2993] keep AC4 of the EPIC done with SI-D listed as TODO"). Replied on the thread of F1 (comment 5073921661, created 12:34:57 UTC) and of F2 (comment 5073921937, created 12:34:59 UTC), corrected the pull request description for F2 and added the sentence about this record to it, then resolved both threads; the `resolveReviewThread` mutation returned `isResolved: true` for each. A new GraphQL fetch of the review threads counted 0 unresolved threads, and `validate-audit-record.py --pr-number 3392` reported 2 rows and 0 failures.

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
