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
| F4 | review-finding:pr-3218-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3218-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3218-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3218-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3218-f8 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3218-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3218-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3218-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3218-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3218-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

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

### F4 - The month-end boundary of the window is not defined

- PR number: 3218
- Source review ID: 6298775531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887804873
- Concern: A release published on 30 November has no day 30 in February, and the rule did not say when it qualifies.
- Solution: The rule now says that when the third month has no day D the release qualifies from the last day of that month, with the 30 November example.
- Current-tree verification: `grep -c "has no day D" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#2183] define the month-end boundary of the MSRV window
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887887017

### F5 - A raise made between two releases does not reach the release notes

- PR number: 3218
- Source review ID: 6298775531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887804886
- Concern: A maintenance pass can raise the pin for an advisory before the next tracker release. At that release the calendar result is lower, T5 is a no-op, and nothing carries the raise or the advisory identifier into the release notes the rule requires.
- Solution: T5 now makes each release step list every change of the pin since the previous release of the tracker, or of that package, and carry each into the release notes or the changelog entry, with the advisory identifier for a security raise. AC7 requires it also when the recomputation is a no-op.
- Current-tree verification: `grep -c "since the previous release" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `3` (T5, the progress log and AC7).
- Resolution reference: docs(issues): [#2183] carry MSRV raises made between releases into the release record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887887394

### F6 - The floor is not checked again when a package is published

- PR number: 3218
- Source review ID: 6298775531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887804886
- Concern: Second finding of the same comment as F5. A version-bump pull request prepared before 2027-01-01 and published afterwards would carry `1.98` although the rule then yields `1.99`; the reviewer asked for a check at publication and a way to update the release commit.
- Solution: The requested check was not added. The rule now states that it names the moments of recomputation and does not require the pin to equal the calendar value on the day of a publication: the pin may lag between two of those moments, a lower floor is still a floor the workspace builds on, and the next recomputation raises it. The sentence in T5 that claimed a package is never published with an older floor was removed, because it promised more than the rule does. The maintainer may still ask for the check.
- Current-tree verification: `grep -c "never published with a floor" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `0`; `grep -c "lag behind the calendar value\|lagging behind the calendar value" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `3` (the rule, T5 and the progress log).
- Resolution reference: docs(issues): [#2183] state that the MSRV pin may lag between recomputation moments
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887887394

### F7 - The committed audit has pending reply URLs

- PR number: 3218
- Source review ID: 6298775531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887804897
- Concern: The three rows of the audit, on the head that added this record, had a pending reply URL, so the committed record could not pass the validator.
- Solution: The commit that records the reply URLs existed locally when that head was reviewed and is now pushed. The URLs exist only after the replies, and the replies follow the push, so the record of a round reaches the pull request with the next push.
- Current-tree verification: `grep -c '^- Reply URL: pending' docs/pr-reviews/pr-3218-review/PR-REVIEW.md` prints `0`; the validator reported `failures: 0`.
- Resolution reference: docs(pr-reviews): record the replies and resolutions of round 1 on PR 3218
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887887732

### F8 - The audit cites a branch commit by its id

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888241555
- Concern: The entry of F7 cited the branch commit that added this record by its abbreviated id, which the commit-id check of `open-pull-request` reports and which a rebase would make wrong.
- Solution: The entry of F7 now says "on the head that added this record" and cites no id.
- Current-tree verification: The commit-id check of `open-pull-request`, run against `torrust/develop` before the push, printed no `PR-branch commit id` line.
- Resolution reference: docs(pr-reviews): correct four statements in the audit record of PR 3218
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888331304

### F9 - A stated verification command prints 2, not 0

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888241564
- Concern: The verification of F7 stated an unanchored `grep -c` for the pending reply URL text that prints `2` at the reviewed head, because it matches the entry of F7 itself.
- Solution: The verification of F7 now states the anchored pattern, and its Concern no longer contains the searched text.
- Current-tree verification: `grep -c '^- Reply URL: pending' docs/pr-reviews/pr-3218-review/PR-REVIEW.md` prints `0`.
- Resolution reference: docs(pr-reviews): correct four statements in the audit record of PR 3218
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888331647

### F10 - A count breakdown names the wrong lines

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888241573
- Concern: The verification of F5 gave the right count, `3`, with a wrong breakdown: the three matching lines are T5, the newest progress-log entry at that head, and AC7.
- Solution: The breakdown now reads "(T5, the progress log and AC7)". The other breakdowns of this record were rechecked with `grep -n` against the spec and name the right lines.
- Current-tree verification: `grep -n "since the previous release" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md | cut -d: -f1` prints `144`, `211` and `222`: T5, the round 2 progress-log entry and AC7.
- Resolution reference: docs(pr-reviews): correct four statements in the audit record of PR 3218
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888332236

### F11 - The reason for leaving one review out departs from the skill

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888241582
- Concern: The 12:35 log entry said review 6298512959 was not processed because its author is not on a reviewer list. `process-pr-review` processes every author; the right reason is that the review body holds no request.
- Solution: A correction entry was appended to the Processing Log, which is append-only, with the right reason.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3218/reviews/6298512959/comments --jq length` prints `0`, and the review body only says that automated review is disabled for a pull request from a fork.
- Resolution reference: docs(pr-reviews): correct four statements in the audit record of PR 3218
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888332702

### F12 - The Background names one of the two conditions for reconsidering the window

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888241599
- Concern: The Background gave one condition for reconsidering the window while the rule gives two.
- Solution: The Background now names both conditions and points to the rule.
- Current-tree verification: `grep -c "conditions for reconsidering the window" docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2` (the Background and the round 3 progress-log entry).
- Resolution reference: docs(issues): [#2183] name both conditions for reconsidering the MSRV window in the Background
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4888333140

### F13 - The description file list omits the audit record

- PR number: 3218
- Source review ID: 6299331698
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3218#pullrequestreview-6299331698
- Concern: Finding in the review body, with no thread: the "Files touched" list of the description named only the spec.
- Solution: The description was edited through the REST API: it lists the audit record and summarizes what the review rounds added.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3218 --jq .body | grep -c "PR-REVIEW.md"` prints `1`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3218#issuecomment-7621981888
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3218#issuecomment-7621981888

## Processing Log

- 2026-12-11 12:30 UTC - Started audit. Review 6298580094 (`coderabbitai[bot]`, `COMMENTED`) has three inline findings and no finding in its body; recorded as F1 to F3.
- 2026-12-11 12:35 UTC - Pushed the three fix commits and this record in one push, replied on the three threads (12:34 UTC, GitHub `created_at`), and recorded the reply URLs. `validate-audit-record.py --pr-number 3218` reported `rows: 3`, `failures: 0`. The threads of F1 and F2 were already resolved when read after the replies; resolved the thread of F3. A GraphQL refresh shows the three threads resolved. Review 6298512959 by `claude[bot]` is not processed here: that account is not on the maintainer's reviewer list, and the maintainer was told.
- 2026-12-11 12:48 UTC - Round 2. Review 6298775531 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 1) has three inline comments holding four findings and no finding in its body; recorded as F4 to F7. Pushed three fix commits and the round 1 record commit in one push, then replied on the three threads (12:48 UTC, GitHub `created_at`). A GraphQL refresh shows the threads of F4 and F7 resolved by `coderabbitai[bot]`. The thread of F5 and F6 is left open: F6 declines the requested check, and that choice is the maintainer's to confirm.
- 2026-12-11 12:50 UTC - Review 6298904710 (`coderabbitai[bot]`, `COMMENTED`, 12:49 UTC) is one reply on the thread of F5 and F6 (https://github.com/torrust/torrust-tracker/pull/3218#discussion_r4887905647): it confirms F5 and withdraws the recheck recommendation of F6, and the reviewer resolved the thread. No new finding. A GraphQL refresh shows the six threads resolved.
- 2026-12-11 13:24 UTC - Correction to the 12:35 entry: its reason for leaving review 6298512959 (`claude[bot]`) out was wrong. `process-pr-review` processes every author. The review has no inline comment, and its body only says that automated review is disabled for a pull request from a fork; it holds no request, so the normalization rule gives it no row. Review 6299331698 (`da2ce7`, `APPROVED`, 13:19 UTC) raised this with five other findings; in this record three statements of F5 and F7 were corrected in place in their detail entries, and the log is appended only.
- 2026-12-11 13:28 UTC - Round 3. Review 6299331698 (`da2ce7`, `APPROVED`) has five inline findings and one more in its body; recorded as F8 to F13. Its other body items are a verdict and checks with no request. Pushed one spec fix commit and one commit correcting this record, edited the description, replied on the five threads (13:27 to 13:28 UTC, GitHub `created_at`) and posted the conversation response for F13. Resolved the five threads; a GraphQL refresh shows no unresolved thread. The `ACK` that `da2ce7` posted names the head before this round, so the new head needs a new one.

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
