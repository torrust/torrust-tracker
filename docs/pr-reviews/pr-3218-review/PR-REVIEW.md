---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3218 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3218.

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
| F1 | review-finding:pr-3218-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3218-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3218-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The spec does not say where a floor raise is recorded for a package

- PR number: 3218
- Source review ID: 6298580094
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887654087
- Concern: The plan sends the record of a raise to GitHub Releases, but `docs/release-process/workspace-packages.md` says packages get no GitHub release, so a package could be published with a raised floor and no record.
- Solution: The rule and task T5 in `docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` now name the places: the message of the commit that changes `rust-version` (every raise has it), the notes of the GitHub release for a tracker release, and the package changelog entry, when the package keeps a changelog, for a package release.
- Current-tree verification: `grep -n "No GitHub release is created for a package" docs/release-process/workspace-packages.md` matches line 40, which confirms the concern. `grep -c "the message of the commit that changes" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2` (the rule and T5).
- Resolution reference: docs(issues): [#2183] name where an MSRV raise is recorded for a package
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887742306

### F2 - Recomputation after an early security raise is not defined

- PR number: 3218
- Source review ID: 6298580094
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887654097
- Concern: After an advisory raises the floor above the calendar value, the next calendar computation can return a lower value. T5 handled only an equal result or a raise, and the three-month guarantee in the Risks section did not mention security raises.
- Solution: The rule now says the pin is never lowered: after a security raise it stays until the calendar value reaches or passes it. T5 and AC7 say the step is a no-op when the computed value is not higher than the pin. The Risks section names the security raise as the exception to the three-month guarantee.
- Current-tree verification: `grep -c "reaches or passes it" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2` (the "only ever rises" bullet and the security bullet); `grep -c "not higher than the pin" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2` (T5 and AC7); `grep -c "until the calendar value catches up" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `1` (Risks).
- Resolution reference: docs(issues): [#2183] keep an early security raise until the calendar catches up
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887742692

### F3 - The package release process has no recomputation step

- PR number: 3218
- Source review ID: 6298580094
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887654105
- Concern: Packages are released with `docs/release-process/workspace-packages.md`, not with the tracker procedure, so a package could be published with a floor the rule has already left behind.
- Solution: T5 now also adds the recomputation step to `docs/release-process/workspace-packages.md` and `.claude/skills/release-workspace-package/SKILL.md`, before the version-bump pull request. The In Scope list, the rule, AC7, the commit point of T5 and the `related-artifacts` list were updated to match.
- Current-tree verification: `grep -c "workspace-packages.md" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2` (the `related-artifacts` list and T5); `ls docs/release-process/workspace-packages.md .claude/skills/release-workspace-package/SKILL.md` lists both files.
- Resolution reference: docs(issues): [#2183] recompute the MSRV floor in the package release process too
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887743028

## Processing Log

- 2026-12-11 12:30 UTC - Started audit. Review 6298580094 (`coderabbitai[bot]`, `COMMENTED`) has three inline findings and no finding in its body; recorded as F1 to F3.
- 2026-12-11 12:35 UTC - Pushed the three fix commits and this record in one push, replied on the three threads (12:34 UTC, GitHub `created_at`), and recorded the reply URLs. `validate-audit-record.py --pr-number 3218` reported `rows: 3`, `failures: 0`. The threads of F1 and F2 were already resolved when read after the replies; resolved the thread of F3. A GraphQL refresh shows the three threads resolved. Review 6298512959 by `claude[bot]` is not processed here: that account is not on the maintainer's reviewer list, and the maintainer was told.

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
