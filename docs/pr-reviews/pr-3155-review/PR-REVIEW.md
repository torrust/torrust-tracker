---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3155-review/PR-REVIEW.md. -->

# PR #3155 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3155.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from CodeRabbit inline comments.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3155-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3155-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3155-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3155-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3155-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Limit the upper-bound duration claim to foreground calls

- PR number: 3155
- Source review ID: 6158208683
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775419330
- Concern: The caveat called durations upper bounds for the work, but a background call records only the launch.
- Solution: The upper-bound claim was first limited to foreground calls and the background caveat now says their hours exclude later work. F5 later removed the upper-bound claim altogether.
- Current-tree verification: Read the Caveats section on the current tree: no duration is called an upper bound, and the last caveat excludes later background work.
- Resolution reference: docs(research): [#2003] address CodeRabbit findings on durations, poller count and loop totals
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775479017

### F2 - Poller launch count mixed launches and reads

- PR number: 3155
- Source review ID: 6158208683
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775419342
- Concern: The table labelled 1,918 calls "launch and read" while the text called them launches and computed a 91% background share on that base.
- Solution: The table label is now "launches"; every counted command contains a `cargo run` of the poller, so the base is launches only.
- Current-tree verification: Searched the document for "launch and read": no match; section 4.2 and the table both say launches.
- Resolution reference: docs(research): [#2003] address CodeRabbit findings on durations, poller count and loop totals
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775479766

### F3 - GitHub wait counts did not reconcile

- PR number: 3155
- Source review ID: 6158208683
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775419349
- Concern: The text said 201 loops while the split into 90, 84 and 47 totals 221.
- Solution: Section 4.3 now states 221 exclusive loops and that 201 of them call `gh-bot` or `git ls-remote` directly.
- Current-tree verification: Read section 4.3: 90 + 84 + 47 = 221 and the 201 subset is named.
- Resolution reference: docs(research): [#2003] address CodeRabbit findings on durations, poller count and loop totals
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775480352

### F4 - Foreground durations can understate detached work

- PR number: 3155
- Source review ID: 6158337180
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775522977
- Concern: A foreground call ending in `&` returns at launch, so its duration is shorter than the work it starts.
- Solution: The caveat now covers a trailing `&` and states that 6 of 33,634 calls end in `&`; detaching in the middle of a command was not counted.
- Current-tree verification: Counted foreground Bash calls whose command ends in a single `&`: 6 of 33,634; the Caveats section states this count and, after F5, no longer applies an upper-bound claim to foreground calls.
- Resolution reference: docs(research): [#2003] qualify the foreground duration caveat for detached commands
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775581826

### F5 - Foreground durations can understate work detached in the middle of a command

- PR number: 3155
- Source review ID: 6158521193
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775668194
- Concern: a foreground command can detach work with `&` in the middle, not only at its end, so F1 and F4 should not stay recorded as fixed while the document still applies the upper-bound claim to those calls.
- Solution: the document no longer calls any duration an upper bound and states that foreground calls can detach work and that the dataset does not show how many do.
- Current-tree verification: read the Caveats section of the research document: no "upper bound" statement remains for foreground calls.
- Resolution reference: docs(research): [#2003] drop the upper-bound claim for foreground durations
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3155#discussion_r4775733030

## Processing Log

- 2026-12-02 20:35 UTC - Started audit. Late start: the replies to F1 to F4 were posted and the threads resolved before this record existed; it is created now from the template and the reply URLs are filled in from GitHub.
- 2026-12-02 20:35 UTC - Review 6158168005 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer was told.
- 2026-12-02 20:35 UTC - CodeRabbit comment 4775558808 only confirms the F1 fix and carries no finding.
- 2026-12-02 20:45 UTC - Added F5 (round 3) after its fix was pushed and the thread was replied to.
- 2026-12-02 20:48 UTC - Updated the F1 and F4 solution and verification text so that they describe the current tree after F5, and ran the validation script again.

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
