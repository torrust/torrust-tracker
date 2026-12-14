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

## Processing Log

- 2026-12-11 22:02 UTC - Round 1. Review 6307165161 (`claude[bot]`, `COMMENTED`) has no inline comment, and its body only says that automated review is disabled for a pull request from a fork; it holds no request and no row. Review 6307266235 (`coderabbitai[bot]`, `COMMENTED`) has two inline findings and one more in its body ("Outside the diff"); recorded as F1 to F3. Pushed one fix commit, then replied on the two threads (first reply 22:02 UTC, GitHub `created_at`) and answered the review body finding in a conversation comment (22:02 UTC). The audit record was created before the first reply and is pushed right after the replies. A GraphQL refresh at 2026-12-11 22:03 UTC showed both threads resolved, by `coderabbitai[bot]` and not by this account.
- 2026-12-11 22:16 UTC - Round 2. Review 6307432745 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 1) has three inline findings, recorded as F4 to F6. All three are valid and fixed in one commit; pushed before replying, first reply 22:16 UTC (GitHub `created_at`). The audit record is pushed right after the replies.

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
