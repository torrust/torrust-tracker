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

`greptile-apps[bot]` submitted no review. It has one conversation comment, which it edits for each new head, and that comment has
no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3458-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3458-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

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

## Processing Log

- 2026-12-30 19:02 UTC - Read review 6565023205 of `coderabbitai[bot]`: one inline finding (F1).
- 2026-12-30 19:05 UTC - After pushing the fix, replied to F1 and resolved its thread. No thread of the pull request is open.
- 2026-12-30 19:09 UTC - Read review 6565095875 of `coderabbitai[bot]`: one inline finding (F2). It arrived while the audit of round 1 was pushed.
- 2026-12-30 19:12 UTC - After pushing the fix, replied to F2 and resolved its thread. No thread of the pull request is open.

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
