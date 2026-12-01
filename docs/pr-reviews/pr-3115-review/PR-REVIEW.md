---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3115 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3115.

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
- Author class: `Copilot`, `Human`, `Unknown`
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

F1 to F3 come from CodeRabbit's review 6137042471 (COMMENTED on the first head, "docs(issues): [#2387] sync the drafts with the JSON logs of #2766"), in source order. CodeRabbit is a bot other than Copilot, so its author class is `Unknown`; severities are CodeRabbit's own labels. The `claude[bot]` review 6136952402 only says automated review is disabled for forks and has no findings.

| Finding ID | Review finding reference | Author class | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | ------------ | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3115-f1 | Unknown | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3115-f2 | Unknown | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3115-f3 | Unknown | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - SI-12 AC1 cannot be checked on JSON output

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609060
- Concern: CodeRabbit noted that the SI-12 finding says AC1 and AC4 are checked on the JSON output, but the JSON record has no span fields, so AC1 (every lifecycle span has only the identity fields) cannot be seen there.
- Solution: AC1 is checked on a `full` style capture at `debug`, where spans show their fields, and AC4 on the JSON output; the finding line and both acceptance criteria say so.
- Current-tree verification: `grep -n "AC1\|AC4" docs/issues/drafts/2387-si-12-*/ISSUE.md` shows the three places.
- Resolution reference: docs(issues): [#2387] check SI-12 AC1 on a text capture and AC4 on JSON
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758683444

### F2 - SI-2 records #2766 as closed while it is open

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609070
- Concern: CodeRabbit noted that the SI-2 dependency line says #2766 is closed, while the issue is open and `docs/logging.md` does not exist yet, which contradicts the EPIC rule that holds SI-2 until #2766 closes.
- Solution: The line now says #2766 is open at this recheck, that it creates `docs/logging.md`, and that SI-2 starts only after #2766 closes.
- Current-tree verification: `grep -n "Depends on" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows the new line.
- Resolution reference: docs(issues): [#2387] record #2766 as open and the real record kinds in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758683912

### F3 - SI-2 lists record kinds that develop does not emit

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609096
- Concern: CodeRabbit noted that SI-2 lists the kinds `startup_failure`, `help` and `panic`, while the inspected source emits only `log` and `usage_error`. The kinds `startup_failure`, `help` and `panic` come with PR 3114 of #2766, which was still open.
- Solution: The text now says `develop` emits `log` and `usage_error` (`src/bin/http_health_check.rs`), that PR 3114 adds the others, and that the catalogue lists the kinds that exist when SI-2 runs. I verified the emitters with `git grep` on `torrust/develop`.
- Current-tree verification: `grep -n "usage_error" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows the corrected sentence.
- Resolution reference: docs(issues): [#2387] record #2766 as open and the real record kinds in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758684453

## Processing Log

- 2026-12-01 18:03 UTC - The poller returned CodeRabbit's review 6137042471 (COMMENTED, submitted 18:02:32Z) with three inline findings, F1 to F3, on the first head. Two earlier returns of the poller were a `claude[bot]` fork notice and a CodeRabbit "review in progress" comment, neither with a finding.
- 2026-12-01 18:09 UTC - Fixed F1 to F3 in two commits, pushed them (pre-push hook passed; head e8d7d0d3b), replied on the three threads (replies posted by 18:08:42 UTC by `date -u`) and resolved them (`resolveReviewThread` returned `true` for each). The audit was written after the replies and the resolutions, against the skill's order, because the reply URLs are needed in the rows; it rides in the next push.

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
