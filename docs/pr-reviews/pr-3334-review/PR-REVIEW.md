---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3334 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3334.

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

F1 to F6 come from the six inline threads of review 6467056902 by `da2ce7`, an approval at head `05aa2ff01`. The review body has one more Nit about the PR description (no validation performed), recorded as F7. The comment of `coderabbitai[bot]` is a rate-limit notice and the review of `claude[bot]` says automated review is disabled on forks: neither has a finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3334-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3334-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3334-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3334-f4 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3334-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3334-f6 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3334-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The reason given for filing a finished issue in `open/` points the other way

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769454
- Concern: Decision 1 of the EPIC, the `create-issue` skill, the README of `docs/issues/open/` and batch 1 put a finished issue in `closed/`, yet the sub-issue spec gave decision 1 as the reason for `open/` for #3069 and #3058, which are finished.
- Solution: Kept both specs in `open/`, because decision 4 of the EPIC and the coordinator brief say "open spec whatever the state of the issue"; the table row and the Risks section now give decision 4 as the reason, state the conflict with decision 1 and leave the choice to the maintainer, and each copy names the PR that finished the issue (#3251, #3190).
- Current-tree verification: Read the #3069 and #3058 rows of the scope table and the second Risks bullet of the sub-issue spec, and the note of both copies.
- Resolution reference: docs(issues): [#3333] explain why the finished #3069 and #3058 specs are in open
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023494083

### F2 - The decision on #2941 has a date but not where it was given

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769475
- Concern: The maintainer decision on #2941 has a date but not where it was given.
- Solution: The sub-issue spec now says it was given in the coordinator session of EPIC #3194 and relayed to this session, and quotes the maintainer's words.
- Current-tree verification: Read the "Maintainer decision on #2941" paragraph of the sub-issue spec.
- Resolution reference: docs(issues): [#3333] record where the decision on #2941 was given
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023494420

### F3 - The `Implementation Completion Review` section is missing

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769488
- Concern: The sub-issue spec has no `Implementation Completion Review` section, which the template and batch 1 have.
- Solution: Added the section with `Retrospective: Not yet assessed`.
- Current-tree verification: `grep -n "Implementation Completion Review"` on the sub-issue spec.
- Resolution reference: docs(issues): [#3333] add the implementation completion review section
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023494752

### F4 - The bot is the author of #2941

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769499
- Concern: The note said the bot cannot edit #2941 because it did not author it, but josecelano-bot opened it.
- Solution: The note now says the bot authored it and that the reason it is not edited is the EPIC rule that a batch does not edit or comment on a GitHub issue.
- Current-tree verification: Read the Notes section of the sub-issue spec; `gh-bot api repos/torrust/torrust-tracker/issues/2941 --jq .user.login` returns `josecelano-bot`.
- Resolution reference: docs(issues): [#3333] correct the reason the batch does not edit #2941
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023495141

### F5 - The scan of the opened pull request is not in the progress log

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769516
- Concern: The evidence said the scan of the opened PR is in the progress log, but the log ended before the PR was opened and M3 was `DONE` on the body file alone.
- Solution: Scanned the opened PR (title, body, commits; seven `Related to #` lines), added the progress-log entries for the PR opening and the scan, and made V3 cite them.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3334` title and body and `git log torrust/develop..HEAD` against the closing-keyword pattern: no match; `grep -c "^Related to #"` on the body: 7. Read the progress log.
- Resolution reference: docs(issues): [#3333] record the scan of the opened pull request
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023495521

### F6 - The validator has no non-strict mode, so the first run may have checked nothing

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5022769525
- Concern: The first run of the frontmatter validator was made before `git add`, so it probably read no file, and the evidence paragraph blamed a non-strict mode that does not exist.
- Solution: Reran the validator on the tracked files (exit 0) and ran a negative control (blank `branch` in one spec: exit 1, then reverted); corrected V1 and the paragraph in Failures and Follow-up.
- Current-tree verification: Ran the validator on the seven folders (exit 0) and, with `branch` blanked in one spec, on that folder (exit 1, "`branch` must not be empty").
- Resolution reference: docs(issues): [#3333] correct the frontmatter validator evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3334#discussion_r5023495948

### F7 - The description has no validation performed

- PR number: 3334
- Source review ID: 6467056902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3334#pullrequestreview-6467056902
- Concern: `open-pull-request` asks for the validation performed, and the description has none.
- Solution: Added a "Validation" section to the PR description with the commands that ran and their results.
- Current-tree verification: Read the description with `gh-bot api repos/torrust/torrust-tracker/pulls/3334 --jq .body` after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3334#issuecomment-7966591707
- Follow-up PR URL: N/A
- Reply URL: N/A

## Processing Log

- 2026-12-22 20:24 UTC - Started audit after da2ce7's review (19:29 UTC) and the ACKs of da2ce7 and the maintainer on `05aa2ff01`; the maintainer chose to fix the findings. No reply had been posted yet.
- 2026-12-22 20:24 UTC - Edited the PR description to add the validation performed (F7); its durable reference is the PR conversation response posted after the push.
- 2026-12-22 20:30 UTC - Pushed head `a4e5d710f` (six fix commits and the audit start); replied on the six inline threads and posted the PR conversation response (F7); recorded the reply URLs. The ACKs on `05aa2ff01` are stale; the maintainer needs to ACK the new head.
- 2026-12-22 20:31 UTC - Resolved the six threads and refreshed the thread data: no unresolved thread; `validate-audit-record.py --pr-number 3334` reports `failures: 0`.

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
