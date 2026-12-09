---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3170 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3170.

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

One row for the inline comment of review 6175909738, whose body repeats the same finding, and one
row for the single finding in the body of review 6176335655. Review 6264484417
(`coderabbitai[bot]`) at the rebased head has three inline comments, F3 to F5; its body only lists
them.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3170-f1 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3170-f2 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3170-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3170-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3170-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - A live reference to the old draft path survives outside the moved folder

- PR number: 3170
- Source review ID: 6175909738
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4789429443
- Concern: The sibling table of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` still gave `docs/issues/drafts/announce-port-zero-udp-http-parity/ISSUE.md`, which this move removes; it is a code span, so the link check does not report it.
- Solution: Pointed the row at `docs/issues/open/3169-announce-port-zero-udp-http-parity/ISSUE.md` and added the issue number; the dated sentence under the table is unchanged. PR #3164 moves that file; `git merge-tree` of this change and the head of PR #3164 against `develop` is clean in either order.
- Current-tree verification: `git grep -n drafts/announce-port-zero -- docs ':!docs/pr-reviews/pr-3170-review'` on the current tree matches only the historical checkpoint line inside the moved spec; without the exclusion it also matches this audit record's own account of the concern.
- Resolution reference: docs(issues): repoint the scrape-cap sibling row to the open port=0 spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4789509585

### F2 - The description's Files section omits two files the PR now changes

- PR number: 3170
- Source review ID: 6176335655
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3170#pullrequestreview-6176335655
- Concern: The Files section of the PR description listed only the two moved files, while the PR also changes `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` and adds this audit record; the merge commit copies the description.
- Solution: Edited the PR description (no push) to list both files.
- Current-tree verification: `git diff --name-status torrust/develop...HEAD` lists four paths (the two renames, `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md` and this audit record), and the live description's Files section lists the same four. The scrape-cap spec was still a draft when this finding was raised; PR #3164 moved it to that open path, and the rebase of this branch on 2026-12-09 carried the change along.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3170#issuecomment-7388857206
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3170#issuecomment-7388857206

### F3 - The text around the scrape-cap sibling table is out of date

- PR number: 3170
- Source review ID: 6264484417
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859776600
- Concern: The row now names issue #3169, but the paragraph above the table said no sibling had an issue number and the sentence below it said all four spec PRs were open; the column heading said `Draft spec`.
- Solution: Rewrote both dated sentences: all four spec PRs are merged, announce `port = 0` has issue #3169 and an open spec, the other three are drafts with no issue, and all four paths exist on `develop` (checked 2026-12-09). Renamed the column to `Spec`. After the second rebase on 2026-12-09, `develop` (PRs #3149 and #3176) had already rewritten this text and moved the `ip` spec to issue #3175; the fix commit now changes only the sentence under the table, which says that the `ip` and `port = 0` specs are open and the other two are drafts.
- Current-tree verification: the GitHub API reports PRs #3142, #3143, #3144, #3146 and #3148 merged; `ls -d` finds `docs/issues/open/3175-align-ip-adr-with-rejecting-code` and the two drafts `docs/issues/drafts/num-want-parity` and `docs/issues/drafts/inbound-rejection-counter`.
- Resolution reference: docs(issues): update the sibling status text in the scrape-cap spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859864365

### F4 - The recorded F1 grep result omits the audit's own matches

- PR number: 3170
- Source review ID: 6264484417
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859776621
- Concern: The F1 verification said its `git grep` matched only the moved spec's checkpoint line, but the command also matched this audit record.
- Solution: The command now excludes `docs/pr-reviews/pr-3170-review`, and the entry says what it matches without the exclusion.
- Current-tree verification: `git grep -n drafts/announce-port-zero -- docs ':!docs/pr-reviews/pr-3170-review'` prints one line, `docs/issues/open/3169-announce-port-zero-udp-http-parity/ISSUE.md:244`.
- Resolution reference: docs(pr-reviews): correct two verification statements in the PR #3170 audit
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859864904

### F5 - The F2 verification names the old scrape-cap path

- PR number: 3170
- Source review ID: 6264484417
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859776637
- Concern: After the rebase, the diff lists `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`, but the F2 verification still named the scrape-cap draft.
- Solution: The F2 verification now names the open path and says the file was a draft when F2 was raised.
- Current-tree verification: `git diff --name-status torrust/develop...HEAD` lists `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`, the two renames and this audit record.
- Resolution reference: docs(pr-reviews): correct two verification statements in the PR #3170 audit
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3170#discussion_r4859865648

## Processing Log

- 2026-12-03 18:31 UTC - Started audit after pushing the fix commit and replying on the thread of review 6175909738 (`da2ce7`, APPROVED at the previous head); recorded F1.
- 2026-12-03 18:54 UTC - Review 6176335655 (`da2ce7`, APPROVED at `321cd3c90`) raised F2; edited the PR description and replied in the PR conversation, then recorded F2.
- 2026-12-09 16:16 UTC - Rebased the branch on `develop` after PR #3164 moved the scrape-cap spec to `docs/issues/open/3163-scrape-info-hash-cap-policy/`; the rebase had no conflicts, and the PR description's Files section now names the open path.
- 2026-12-09 16:25 UTC - Review 6264484417 (`coderabbitai[bot]`, COMMENTED at `10037a0d2`) raised F3 to F5; pushed the two fix commits, replied on the three threads, then recorded F3 to F5.
- 2026-12-09 16:43 UTC - Rebased the branch on `develop` again after PRs #3149 and #3176 changed the same sibling section of the scrape-cap spec. Resolved the two conflicts by keeping `develop`'s text, pointing the `port = 0` row at the open spec and correcting the sentence under the table, and reworded the status-text commit to match its smaller diff.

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
