---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3166-review/PR-REVIEW.md. -->

# PR #3166 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3166.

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
| F1 | review-finding:pr-3166-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3166-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3166-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3166-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Allow the issue spec to retain the proposed rule

- PR number: 3166
- Source review ID: 6174133187
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788024392
- Concern: Task T1 copies the proposed text into `AGENTS.md`, but the spec keeps that text under "Proposed rule", so AC5 (no other file repeats the rule) would fail after the implementation.
- Solution: AC5, manual scenario M3 and its grep now exempt this spec: the proposal stays in it as the historical record and is not removed when the rule lands.
- Current-tree verification: Read AC5, M3 and the M3 command in the spec on the current tree; each says the spec is exempt.
- Resolution reference: docs(issues): exempt the spec's historical proposal from the no-repeat criterion
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788120966

### F2 - Fix the grep alternation in M3

- PR number: 3166
- Source review ID: 6174360914
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788200630
- Concern: In the raw file the M3 command wrote `\|` inside a `grep -E` pattern, where it reads as a literal pipe, so a document with only one of the two phrases would be missed. (In the rendered table GitHub shows `|`, but the raw file is what an agent copies.)
- Solution: The command now uses two `-e` patterns and has no pipe character.
- Current-tree verification: Read the M3 row on the current tree: the command has `-e "source of truth" -e "secondary source"` and no `|`.
- Resolution reference: docs(issues): fix the repeated-text search in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788264863

### F3 - Search all documents covered by AC5 in M3

- PR number: 3166
- Source review ID: 6174360914
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788200630
- Concern: The M3 search covered only `AGENTS.md`, `docs` and `.claude`, so a duplicate in a root README or a package-local agent file would be missed. This was the second finding in the same inline comment as F2.
- Solution: The command now searches every Markdown file from the repository root, excluding this spec's folder, `.git` and `target`; each hit is read.
- Current-tree verification: Read the M3 row on the current tree: the search root is `.` with `--include="*.md"` and the spec folder excluded.
- Resolution reference: docs(issues): fix the repeated-text search in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788264863

### F4 - M3 fails on the policy's owning record

- PR number: 3166
- Source review ID: 6174544387
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788347065
- Concern: M3 searches every Markdown file including `AGENTS.md`, so once policy 9 exists its text matches the search, and the expected result accepted only unrelated hits or links, so M3 could not pass.
- Solution: The expected result now names policy 9 in `AGENTS.md` as the one accepted occurrence of the rule text; hits in any other document must be unrelated or only link to it.
- Current-tree verification: Read the M3 row on the current tree: its expected result accepts policy 9 in `AGENTS.md` and still requires other documents to be unrelated or link-only.
- Resolution reference: docs(issues): accept the AGENTS.md policy as the owning record in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788434955

## Processing Log

- 2026-12-03 16:45 UTC - Started audit.
- 2026-12-03 16:45 UTC - Review 6174082404 by `claude[bot]` is not from a listed reviewer account, says automated review is disabled for forks and carries no finding; it was not processed. The maintainer is told in the hand-over report.
- 2026-12-03 16:45 UTC - CodeRabbit issue comment 7385164778 is a review-in-progress notice and carries no finding.
- 2026-12-03 16:47 UTC - Replied to F1 and resolved the thread after the push; recorded the reply URL.
- 2026-12-03 16:51 UTC - CodeRabbit review 6174284148 and its reply 4788140945 confirm the F1 fix, but were written against the earlier head, where the reply URL still read `NA`. The URL was already recorded and the validator passed on the current head; no new finding.
- 2026-12-03 16:55 UTC - Round 2: review 6174360914 by `coderabbitai[bot]` has one inline comment with two findings; added F2 and F3 after the fix commit and before replying.
- 2026-12-03 16:58 UTC - Replied to F2 and F3 and resolved the thread after the push; recorded the reply URL.
- 2026-12-03 17:08 UTC - Round 3: review 6174544387 by `coderabbitai[bot]` has one inline finding; added F4 after the fix commit and before replying.
- 2026-12-03 17:11 UTC - Replied to F4 and resolved the thread after the push; recorded the reply URL.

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
