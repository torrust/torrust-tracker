---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3249 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3249.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3249-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3249-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3249-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3249-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3249-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3249-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3249-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3249-f8 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3249-f9 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3249-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3249-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3249-f12 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3249-f13 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3249-f14 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3249-f15 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3249-f16 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The Quick Reference block continues after a failed update

- PR number: 3249
- Source review ID: 6307266235
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894458248
- Concern: `pipefail` changes the status of a failed first `cargo update` but does not stop the block, so the dry run still ran and could report a held list from a stale lockfile.
- Solution: The Quick Reference and Step 2 set `-e` as well (`set -eo pipefail`), and Step 2 says that in an interactive shell the commands are run one at a time with their exit status checked. A mock probe with a failing function in a script: with `pipefail` alone the line after the pipeline ran and the script exited 0; with `set -eo pipefail` it stopped with exit 101.
- Current-tree verification: `grep -c '^  set -eo pipefail$' .claude/skills/update-dependencies/SKILL.md` prints `3`: the three lines are indented, inside the subshells of F4.
- Resolution reference: docs: [#2183] make the update-dependencies blocks stop on failure and describe a raise-only PR; docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894502442

### F2 - Step 6 directs a raise-only pull request to a template that does not fit

- PR number: 3249
- Source review ID: 6307266235
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894458266
- Concern: When only the floor rose and `Cargo.lock` did not change, Step 6 still pointed to the dependency-update template, which says the lockfile was updated and lists it as touched.
- Solution: Step 6 has a paragraph for a raise alone: the title `chore: raise the MSRV from <old> to <new>`, and how to correct the summary, the touched files and the output section of the template.
- Current-tree verification: `grep -c 'For a raise alone (Step 2, an unchanged lockfile)' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] make the update-dependencies blocks stop on failure and describe a raise-only PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894502812

### F3 - The held-list block does not set `pipefail` in a fresh shell

- PR number: 3249
- Source review ID: 6307266235
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#pullrequestreview-6307266235
- Concern: Finding in the review body ("Outside the diff"): the held-list block relied on the option set in the update block and, run in a fresh shell, returned the status of `tee` for a failed dry run.
- Solution: The held-list block sets `set -eo pipefail` itself and the text says it also works in a fresh shell.
- Current-tree verification: The same `grep` as for F1 counts the third occurrence, in the held-list block of Step 2.
- Resolution reference: docs: [#2183] make the update-dependencies blocks stop on failure and describe a raise-only PR; docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7636307797

### F4 - The pasted block closes an interactive shell on a failed update

- PR number: 3249
- Source review ID: 6307432745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894590502
- Concern: `-e` in the Quick Reference closed an interactive Bash shell when the update failed.
- Solution: The update commands of the Quick Reference and Step 2 run in a subshell. Mock probe: the subshell stopped with status 101 and the outer shell stayed alive.
- Current-tree verification: `grep -c '^($' .claude/skills/update-dependencies/SKILL.md` prints `3` (the three subshells).
- Resolution reference: docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894639125

### F5 - The interactive alternative omits `pipefail`

- PR number: 3249
- Source review ID: 6307432745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894590516
- Concern: Without `pipefail`, a successful `tee` hides a failed Cargo update when a user runs the commands one at a time.
- Solution: The text says to set `pipefail` only, not `-e`, and to check each exit status.
- Current-tree verification: `grep -c 'set .pipefail. only' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894639424

### F6 - The held-list block assumes `TIMESTAMP` and `.tmp` in a fresh shell

- PR number: 3249
- Source review ID: 6307432745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894590528
- Concern: A fresh shell has no `TIMESTAMP`, so the block wrote `.tmp/-held-by-msrv.txt`.
- Solution: The block runs `mkdir -p .tmp` and stops with `${TIMESTAMP:?...}` if it is unset.
- Current-tree verification: `grep -c 'TIMESTAMP:?' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894639709

### F7 - The F1 check of this record no longer holds

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953593
- Concern: `grep -c '^set -eo pipefail$'` prints `0` at the head: the subshell commit indented the three lines, and F3 relies on the same count.
- Solution: F1 now counts the indented line and names the subshell commit in its Resolution reference. A sweep that ran every recorded `grep -c` check of both audits against the tree found three more failures in the PR 3226 audit, fixed in the same commit (F8).
- Current-tree verification: `grep -c '^  set -eo pipefail$' .claude/skills/update-dependencies/SKILL.md` prints `3`.
- Resolution reference: docs(pr-reviews): [#2183] make the recorded checks of both audits hold at the merge
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911086911

### F8 - The F24 check of the PR 3226 audit no longer holds

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953603
- Concern: The `awk` of F24 prints two lone numbers, not two pairs, because no unindented `set -o pipefail` line is left; its Solution describes an intermediate fix, and F25 points to it.
- Solution: F24's Solution describes the fix as it stands, its Resolution reference names the three commits that shaped it, and its check holds. The same commit fixes three further stale checks of that audit found by the sweep: a count of the unindented line (the held-list finding) and two reads of the spec at its old `open/` path.
- Current-tree verification: In `.claude/skills/update-dependencies/SKILL.md`, `awk '/^  set -eo pipefail$/{p=NR} /^  cargo update 2>&1 \| tee "\$UPDATE_OUTPUT"/{print p, NR}'` prints two pairs in which the first number is the smaller; `grep -c 'docs/issues/open/2183' docs/pr-reviews/pr-3226-review/PR-REVIEW.md` prints `0`.
- Resolution reference: docs(pr-reviews): [#2183] make the recorded checks of both audits hold at the merge
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911087298

### F9 - The post-merge approval of the follow-up is not recorded

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953607
- Concern: The PR 3226 audit says `Post-merge workflow approval: N/A`, its threads were resolved before this follow-up merged, and the reason given cites no comment; an `ACK` accepts a head, not a follow-up.
- Solution: The Ownership section of the PR 3226 audit records the maintainer's approval comment https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7696135117, as an after-the-fact record: it gives the time the follow-up started (2026-12-11 21:35 UTC, its first commit) and the comment's creation time (2026-12-14 10:52 UTC). The F24 Solution there cites the maintainer's `ACK` by URL. The skill asks to resolve the merged pull request's threads after the follow-up merges; they were resolved earlier, which the PR 3226 audit records.
- Current-tree verification: `grep -c 'Post-merge workflow approval: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7696135117' docs/pr-reviews/pr-3226-review/PR-REVIEW.md` prints `1`.
- Resolution reference: docs(pr-reviews): [#2183] record the post-merge approval and review round 3 of PR 3249
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911087736

### F10 - A progress-log stamp precedes the event it reports

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953617
- Concern: The spec's close-out entry is stamped 21:40 UTC but reports the AC4 tick that the review report stamps 21:42 UTC.
- Solution: The progress log is append-only, so the entry stays and a dated correction entry records the order of events.
- Current-tree verification: `grep -c 'Correction to the entry of 2026-12-11 21:40 UTC' docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#2183] correct a stamp and a claim in the archived records
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911088157

### F11 - The verification record cites a wrong log line and an unchecked claim

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953620
- Concern: V5 calls the cited line the job log's first line (it is line 132 of 1507) and states as fact that the earlier run was the first run of the job, which the review report did not check.
- Solution: V5 cites line 132, written by the checkout step, and says that the first-run question was not checked.
- Current-tree verification: `grep -c 'as line 132' docs/issues/closed/2183-adopt-calendar-msrv-policy/manual-verification-evidence.md` prints `1`; `grep -c 'that was the first run' docs/issues/closed/2183-adopt-calendar-msrv-policy/manual-verification-evidence.md` prints `0`.
- Resolution reference: docs(issues): [#2183] correct a stamp and a claim in the archived records
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911088666

### F12 - The update block does not guard `UPDATE_OUTPUT`

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4894953626
- Concern: In a fresh shell `tee ''` fails only after `cargo update` has rewritten the lockfile, so the output that Step 5 commits is lost.
- Solution: The update block of Step 2 stops on an unset `UPDATE_OUTPUT` before the update, as the held-list block does for `TIMESTAMP`.
- Current-tree verification: `grep -c 'UPDATE_OUTPUT:?' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] guard UPDATE_OUTPUT in the update block of update-dependencies
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911089109

### F13 - The title carries an already-closed issue

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#pullrequestreview-6307907231
- Concern: Finding in the review body: `open-pull-request` keeps an already-closed issue in the description only, but the title carried `[#2183]`.
- Solution: The title is now `chore(issues): close out issue 2183 and stop update-dependencies on a failed update`; the description keeps `Related to #2183`.
- Current-tree verification: The title is pull-request metadata, not a repository file; the reply records the change.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7694516256
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7694516256

### F14 - The description gives a wrong skill version and omits the subshell change

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#pullrequestreview-6307907231
- Concern: Finding in the review body: the description said version 1.8 (it is 1.10 at that head) and did not mention the subshells; it is copied into the merge commit.
- Solution: The description gives version 1.11, the version after this round, and describes the subshells and both guards.
- Current-tree verification: The description is pull-request metadata, not a repository file; the reply records the change.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7694516256
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7694516256

### F15 - The moved retrospective has no frontmatter

- PR number: 3249
- Source review ID: 6307907231
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#pullrequestreview-6307907231
- Concern: Finding in the review body: `cleanup-completed-issues` Step 3 asks a moved supplementary document without frontmatter for a minimal block.
- Solution: `implementation-retrospective.md` has `spec-path`, `last-updated-utc` and `semantic-links` back to `ISSUE.md`.
- Current-tree verification: `head -2 docs/issues/closed/2183-adopt-calendar-msrv-policy/implementation-retrospective.md | grep -c 'spec-path:'` prints `1`.
- Resolution reference: docs(issues): [#2183] correct a stamp and a claim in the archived records
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#issuecomment-7694516256

### F16 - The touched files of a raise-only PR omit the Clippy fixes

- PR number: 3249
- Source review ID: 6328288415
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4911172810
- Concern: Step 1b puts the fixes of lints that a raised floor enables in the raise commit, so a raise-only pull request can change source files, but Step 6 lists only `Cargo.toml` and the documents that repeat the number as its touched files.
- Solution: Step 6 lists, for a raise alone, any source files changed by the Clippy fixes of Step 1b among the touched files.
- Current-tree verification: `grep -c 'source files changed by the Clippy' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] list the Clippy fixes among the touched files of a raise-only PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3249#discussion_r4912739934

## Processing Log

- 2026-12-11 22:02 UTC - Round 1. Review 6307165161 (`claude[bot]`, `COMMENTED`) has no inline comment, and its body only says that automated review is disabled for a pull request from a fork; it holds no request and no row. Review 6307266235 (`coderabbitai[bot]`, `COMMENTED`) has two inline findings and one more in its body ("Outside the diff"); recorded as F1 to F3. Pushed one fix commit, then replied on the two threads (first reply 22:02 UTC, GitHub `created_at`) and answered the review body finding in a conversation comment (22:02 UTC). The audit record was created before the first reply and is pushed right after the replies. A GraphQL refresh at 2026-12-11 22:03 UTC showed both threads resolved, by `coderabbitai[bot]` and not by this account.
- 2026-12-11 22:16 UTC - Round 2. Review 6307432745 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 1) has three inline findings, recorded as F4 to F6. All three are valid and fixed in one commit; pushed before replying, first reply 22:16 UTC (GitHub `created_at`). The audit record is pushed right after the replies.
- 2026-12-14 09:53 UTC - Round 3. Review 6307907231 (`da2ce7`, `APPROVED`, on the head of round 2, submitted 2026-12-11 22:51 UTC) has six inline findings and three Nits in its body; its two body Minors repeat inline findings and get no row of their own. Recorded as F7 to F15. The poller had stopped at the maintainer's `ACK` of 22:24 UTC, so this review was not seen until the maintainer asked on 2026-12-14 whether the pull request was ready; he then approved fixing every finding in one push, which makes the two `ACK`s on the round-2 head stale. Pushed three fix commits in one push, updated the title and description, replied on the six threads (first reply 09:53 UTC, GitHub `created_at`) and answered the body Nits in a conversation comment (09:53 UTC). Five threads were resolved by this account; the F9 thread stayed open until the approval URL was recorded. The maintainer posted the approval comment at 10:52 UTC; this record, with its URL, is pushed in a push of its own and the F9 thread is resolved right after it.
- 2026-12-14 12:10 UTC - Round 4. Review 6328288415 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 3, submitted 10:00 UTC) has one inline finding, recorded as F16; it was seen only after the approval record was pushed, because the poller was not restarted after the round-3 push. The post-merge approval record was pushed first, as the maintainer asked, and the F9 thread was resolved by this account right after it. The F16 fix was then pushed in a commit of its own before replying (reply 12:10 UTC, GitHub `created_at`), and this account resolved the thread.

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
