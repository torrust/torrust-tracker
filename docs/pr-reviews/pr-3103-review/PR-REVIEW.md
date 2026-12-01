---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3103 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3103.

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

Review 6128477388 (`claude[bot]`) has no finding: it only says that automated review is disabled for a pull request from a fork.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3103-f1 | coderabbitai[bot] | Nit | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3103-f2 | coderabbitai[bot] | Nit | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The json layer does not disable the colour codes explicitly

- PR number: 3103
- Source review ID: 6128603777
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3103#pullrequestreview-6128603777
- Concern: The other three layers call `with_ansi(false)`; the `json` layer does not, so a later change of the formatter could bring the colour codes back without a signal in the layer setup.
- Solution: The `json` layer calls `with_ansi(false)`.
- Current-tree verification: `grep -c "with_ansi(false)" src/bootstrap/logging.rs` prints 4 for the four layers.
- Resolution reference: fix(bootstrap): [#2766] disable the colour codes of the json layer explicitly and fail on logs without a JSON record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3103#issuecomment-7307107704

### F2 - The logs parser hides a format or stream regression behind an empty result

- PR number: 3103
- Source review ID: 6128603777
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3103#pullrequestreview-6128603777
- Concern: `parse_from_logs` drops every line that is not a JSON record, so a change of the format or the stream gives empty lists of services, which no caller can tell from "no service started".
- Solution: `parse_from_logs` panics with the logs when they are not empty but none of their lines is a JSON record; empty logs and logs with at least one record behave as before.
- Current-tree verification: `grep -c "none of their lines is a JSON record" src/console/ci/e2e/logs_parser.rs` finds the message and the test that expects it.
- Resolution reference: fix(bootstrap): [#2766] disable the colour codes of the json layer explicitly and fail on logs without a JSON record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3103#issuecomment-7307107704

## Processing Log

- 2026-12-01 09:29 UTC - Review 6128477388 (`claude[bot]`) arrived; it has no finding.
- 2026-12-01 09:38 UTC - CodeRabbit's review 6128603777 arrived with F1 and F2, both in the review body with no inline thread.
- 2026-12-01 09:43 UTC - Committed the fix for F1 and F2 and pushed it.
- 2026-12-01 09:43 UTC - Replied to F1 and F2 in one pull request conversation comment, because the findings have no thread to reply on.
- 2026-12-01 09:43 UTC - Added F1 and F2 to this record.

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
