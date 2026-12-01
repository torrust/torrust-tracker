---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3114 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3114.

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

Review 6135919358 (`claude[bot]`) has no finding: it only says that automated review is disabled for a pull request from a fork.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3114-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3114-f2 | da2ce7 | Nit | testing | ORIGINAL | NO_ACTION | RESOLVED |
| F3 | review-finding:pr-3114-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3114-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3114-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3114-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - R0d has no commands and overstates the panic coverage

- PR number: 3114
- Source review ID: 6136146192
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4757914271
- Concern: `manual-verification-evidence.md` R0d records conclusions without the commands and output behind them, and says a real panic record is covered by tests when no test installs the hook.
- Solution: R0d has a Steps Performed block with the three commands and their output; the coverage sentence and the pull request body say the panic hook and `panic_record` are checked by neither a test nor a run. No child-process panic test was added in this pull request.
- Current-tree verification: `grep -n "checked by neither" docs/issues/open/2766-2758-daemon-json-logging/manual-verification-evidence.md` finds the sentence, and the Steps Performed block lists the commands.
- Resolution reference: docs(issues): [#2766] record the commands behind R0d and state the panic coverage
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4757956546

### F2 - The commit that switches main to exit_code() leaves a lifecycle assertion at exit 1

- PR number: 3114
- Source review ID: 6136146192
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4757914281
- Concern: From the first commit of this pull request `main` returns `error.exit_code()`, but `shutdown_policy.rs` expects exit 1 until the next commit, so a bisect at that commit sees an unrelated failure. The reviewer asked for no change and recorded it for the merge decision.
- Solution: No change: the repository keeps the branch history and prefers a commit on top to a rewrite during review.
- Current-tree verification: `grep -n "assert_exit_code(&exit, 2)" tests/lifecycle/shutdown_policy.rs` finds the corrected assertion in the later commit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4758004332
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4758004332

### F3 - The Errors section of run omits the usage error

- PR number: 3114
- Source review ID: 6136146192
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4757914289
- Concern: `src/console/profiling.rs` documents that `run` returns an error only when the initial tracker startup fails, but it now also returns `Error::Usage` for a wrong argument count or a duration that does not parse.
- Solution: The `# Errors` section names `Error::Usage` and the two cases next to the startup failure.
- Current-tree verification: `sed -n 195,203p src/console/profiling.rs` shows the section with `Error::Usage`.
- Resolution reference: docs(profiling): [#2766] document the usage error in the errors section of run
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4758003807

### F4 - The hung-component fixture exits 101 on a panic, not 1

- PR number: 3114
- Source review ID: 6136359339
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4758091850
- Concern: `hung-component-tracker` runs startup and shutdown directly on its `main` task, so a panic unwinds out of `main` and the process exits with Rust's code 101, while the daemon maps the same case to 1 (D6).
- Solution: The fixture runs the application in its own task, as the daemon does, and maps a `JoinError` to `exit_code::RUNTIME_FAILURE`.
- Current-tree verification: `grep -n "tokio::spawn(run(cli))" packages/hung-component-tracker/src/main.rs` finds the call; `cargo test -p torrust-tracker-hung-component-tracker` passes its 2 tests.
- Resolution reference: fix(hung-component-tracker): [#2766] run the application in its own task so a panic exits 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#discussion_r4758159318

### F5 - No review audit record

- PR number: 3114
- Source review ID: 6136651791
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#pullrequestreview-6136651791
- Concern: Four threads had replies but `docs/pr-reviews/pr-3114-review/PR-REVIEW.md` did not exist; `process-pr-review` has the author create it before the first reply.
- Solution: This record, created from the template with one row per finding; the late start is logged in the Processing Log.
- Current-tree verification: `python3 .claude/skills/process-pr-review/scripts/validate-audit-record.py --pr-number 3114` exits 0.
- Resolution reference: docs(pr-reviews): [#2766] record the review audit of pull request 3114
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#issuecomment-7319823986

### F6 - The generated summary in the body misstates the old profiling behaviour

- PR number: 3114
- Source review ID: 6136651791
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3114#pullrequestreview-6136651791
- Concern: The CodeRabbit release-notes summary appended to the pull request body says `profiling` commands now return the appropriate exit code instead of always a generic failure, but a usage mistake used to exit 0; the body goes into the merge commit.
- Solution: The generated summary was removed from the body, which now has only the description written by the author.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3114 --jq .body | grep -c "Summary by CodeRabbit"` prints 0.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3114#issuecomment-7319823986
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3114#issuecomment-7319823986

## Processing Log

- 2026-12-01 16:54 UTC - Review 6135919358 (`claude[bot]`) arrived; it has no finding.
- 2026-12-01 17:08 UTC - da2ce7's review 6136146192 arrived with F1, F2 and F3, each on an inline thread.
- 2026-12-01 17:11 UTC - Replied to F1 (pushed `bff50277e` first), F2 and F3 (pushed `e006bd7d6` first) before this record existed; this record is a late start, created after da2ce7's review 6136651791 (F5) pointed out its absence.
- 2026-12-01 17:21 UTC - CodeRabbit's review 6136359339 arrived with F4; fixed and replied.
- 2026-12-01 17:40 UTC - da2ce7's review 6136651791 arrived with F5 and F6, both in the review body with no inline thread.
- 2026-12-01 17:43 UTC - Created this record with F1 to F6 and resolved the threads of F1 to F3.
- 2026-12-01 17:47 UTC - Pushed the record and replied to F5 and F6 in one pull request conversation comment, because the findings have no thread to reply on.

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
