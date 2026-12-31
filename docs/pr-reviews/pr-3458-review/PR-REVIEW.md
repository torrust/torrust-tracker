---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3458 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3458.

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

`greptile-apps[bot]` has one conversation comment, which it edits for each new head. Its first submitted review is 6572666268 (F9).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3458-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3458-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3458-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3458-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3458-f5 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3458-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3458-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3458-f8 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3458-f9 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3458-f10 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F9 | FIXED | RESOLVED |

## Finding Details

### F1 - The test accepts a diagnostic that is not valid UTF-8

- PR number: 3458
- Source review ID: 6565023205
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5101938334>
- Concern: `parse_single_diagnostic` decoded the stderr with `String::from_utf8_lossy`, which replaces an invalid byte. A diagnostic with such a byte would pass the tests, and the earlier version of the helper refused it.
- Solution: The helper decodes with `std::str::from_utf8` again, and its failure message has the decoding error and the whole run. The lossy decoding stays only in the `Display` of the run, for the report.
- Current-tree verification: An invalid byte was inserted into the stderr of the usage-error test in a local edit that was not committed. The test passed with the lossy decoding and failed with the strict one (`the stderr is not UTF-8`). `cargo test -p clippy-allow-reasons --test cli` passes without that edit.
- Resolution reference: `test(dev-tools): [#2972] refuse a clippy-allow-reasons diagnostic that is not UTF-8`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5101982652>

### F2 - A diagnostic without a message hides the report of the run

- PR number: 3458
- Source review ID: 6565095875
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5101998862>
- Concern: `it_should_report_a_changed_allow_without_a_native_reason` called `unwrap()` on the `message` field. If the validator left the field out, the test would panic before it showed the command and the output, which AC4 of #2972 asks for.
- Solution: The assertion checks the optional text itself and shows the run when the text is missing or different.
- Current-tree verification: With the name of the field changed in a local edit that was not committed, the test failed and showed the command, the exit status and the stderr. A search of the test bodies above the helpers finds no `unwrap` and no `expect(`. `cargo test -p clippy-allow-reasons --test cli` passes without that edit.
- Resolution reference: `test(dev-tools): [#2972] show the run when a clippy-allow-reasons diagnostic has no message`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5102044459>

### F3 - The test of the run report checks only two of its four parts

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107867976>
- Concern: The new test of `ValidatorRun` looked for the command and the stderr only. The exit status or the stdout could be removed from the report and the test would still pass, while section R17 of the evidence and the description name all four parts.
- Solution: The test also looks for the exit status and for a text that it puts in the stdout, because the validator prints nothing there. It has a new name that says so.
- Current-tree verification: With the exit status removed from `fmt`, and then with the stdout removed, in local edits that were not committed, the test failed each time. `cargo test -p clippy-allow-reasons --test cli` passes without them.
- Resolution reference: `test(dev-tools): [#2972] cover every part of the clippy-allow-reasons run report`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107930106>

### F4 - A log entry and a reviewer reply disagree

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107867983>
- Concern: The log entry of 2026-12-30 17:47 UTC in `ISSUE.md` records the first acceptance review, and the second reviewer reply, created at 17:55 UTC, says that the log has no such entry. The entry also describes section R17 and the test change as present, and both came in the next commit.
- Solution: A new dated entry says that the reply is wrong and gives the times of both commits. The old entry and the reply are unchanged.
- Current-tree verification: The local reflog and the author dates of the two commits give 17:47:26 UTC for the commit with the entry and 17:48:28 UTC for the test change with section R17.
- Resolution reference: `docs(issues): [#2972] correct the progress log about the first acceptance review`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107930379>

### F5 - The title names an issue that is already closed

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#pullrequestreview-6572575181>
- Concern: The title of the pull request had `[#2972]`. The `open-pull-request` skill puts an issue that is already closed in the description only.
- Solution: The title has no issue reference. The description keeps `Related to #2972`.
- Current-tree verification: GitHub returned the new title after the edit.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3458#issuecomment-8250328731>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#issuecomment-8250328731>

### F6 - The specification log does not have the last corrections of the test file

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#pullrequestreview-6572575181>
- Concern: The log of `ISSUE.md` ended with the approval of the test change. The two later corrections, the UTF-8 decoding (F1) and the missing `message` (F2), were only in this record.
- Solution: The new log entry names the corrections made after that approval, also those of F3 and F8, and points to this record.
- Current-tree verification: Read the new entry against the commits of the branch that change `tests/cli.rs`.
- Resolution reference: `docs(issues): [#2972] correct the progress log about the first acceptance review`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#issuecomment-8250328731>

### F7 - This record counts reviews that Greptile did not submit

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#pullrequestreview-6572575181>
- Concern: This record said "the two reviews of `greptile-apps[bot]`". That account has one conversation comment, which it edits, and no submitted review.
- Solution: The sentence above the table says so.
- Current-tree verification: The list of submitted reviews of the pull request on GitHub has none of `greptile-apps[bot]`, and the list of conversation comments has one.
- Resolution reference: `docs(pr-reviews): [#2972] correct what Greptile posted on PR 3458`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#issuecomment-8250328731>

### F8 - A failed fixture `git` command does not show its stdout

- PR number: 3458
- Source review ID: 6572575181
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#pullrequestreview-6572575181>
- Concern: The message of a failed fixture `git` command had only the stderr. `git commit` explains an empty commit on its stdout.
- Solution: The message has the stdout and the stderr. A new test makes an empty commit and looks for the explanation of Git.
- Current-tree verification: With the stdout removed from the message in a local edit that was not committed, the new test failed. `cargo test -p clippy-allow-reasons --test cli` passes without it.
- Resolution reference: `test(dev-tools): [#2972] show the stdout of a failed fixture git command`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#issuecomment-8250328731>

### F9 - A global Git hook breaks the empty commit test

- PR number: 3458
- Source review ID: 6572666268
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107943383>
- Concern: The test added for F8 makes a commit without disabling hooks. If the global Git configuration of a developer sets `core.hooksPath` and its pre-commit hook rejects the commit, Git does not print the text that the test looks for. Greptile marks the finding as P1; the severity here is inferred, because only this test is affected, and only on a machine with such a hook.
- Solution: The commit has `-c core.hooksPath=/dev/null`, like the other fixture commits.
- Current-tree verification: With a global Git configuration whose `core.hooksPath` has a pre-commit hook that rejects every commit, the test failed before the change. After it, `cargo test -p clippy-allow-reasons --test cli` passes with that configuration and without it.
- Resolution reference: `test(dev-tools): [#2972] keep global git hooks out of the empty commit test`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107990613>

### F10 - The empty commit test does not disable hooks

- PR number: 3458
- Source review ID: 6572677317
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107952703>
- Concern: The same concern as F9, about the same line.
- Solution: The change of F9.
- Current-tree verification: With a global Git configuration whose `core.hooksPath` has a pre-commit hook that rejects every commit, the test failed before the change. After it, `cargo test -p clippy-allow-reasons --test cli` passes with that configuration and without it.
- Resolution reference: `test(dev-tools): [#2972] keep global git hooks out of the empty commit test`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3458#discussion_r5107990930>

## Processing Log

- 2026-12-30 19:02 UTC - Read review 6565023205 of `coderabbitai[bot]`: one inline finding (F1).
- 2026-12-30 19:05 UTC - After pushing the fix, replied to F1 and resolved its thread. No thread of the pull request is open.
- 2026-12-30 19:09 UTC - Read review 6565095875 of `coderabbitai[bot]`: one inline finding (F2). It arrived while the audit of round 1 was pushed.
- 2026-12-30 19:12 UTC - After pushing the fix, replied to F2 and resolved its thread. No thread of the pull request is open.
- 2026-12-31 09:31 UTC - Read review 6572575181 of `da2ce7`, an approval with two inline findings (F3, F4) and four findings in its body (F5 to F8). None blocks. The maintainer asked for the fixes in the session.
- 2026-12-31 09:38 UTC - After pushing the fixes, replied to F3 and F4 and resolved their threads, and answered F5 to F8 in one conversation comment. No thread of the pull request is open.
- 2026-12-31 09:43 UTC - Read review 6572666268 of `greptile-apps[bot]` and review 6572677317 of `coderabbitai[bot]`: one inline finding each (F9, F10), about the same line. The F8 change of round 3 introduced the problem.
- 2026-12-31 09:47 UTC - After pushing the fix, replied to F9 and F10 and resolved their threads. No thread of the pull request is open.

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
