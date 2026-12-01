---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3098 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3098.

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

Round 1 is CodeRabbit's review `6117427363` (2026-11-30 17:46 UTC, comment) of the head whose last commit is
`docs(issues): [#2902] record the S5 pull request`. Its two inline findings carry no reviewer IDs and are recorded as
F1 and F2 in source order. The review `6117289959` of `claude[bot]` says that automated review is disabled for a fork
and needs no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3098-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3098-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The verification commands abbreviated the info hash

- PR number: 3098
- Source review ID: 6117427363
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3098#discussion_r4743141163
- Concern: The commands of the manual verification wrote the info hash as `%aa…%aa`, so a reader could not reproduce the recorded announce and scrape.
- Solution: Wrote `%aa` twenty times in the M1 announce and scrape, the M2 announce and the M3 announce.
- Current-tree verification: `grep -c '%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa' docs/issues/open/2902-1347-add-tests-tracker-core/manual-verification-evidence.md` prints 4 and `grep -n '%aa…' docs/issues/open/2902-1347-add-tests-tracker-core/manual-verification-evidence.md` finds no command.
- Resolution reference: docs(issues): [#2902] complete the verification commands and the mutation run state after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3098#discussion_r4743900593

### F2 - The mutation run did not name the tree it ran on

- PR number: 3098
- Source review ID: 6117427363
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3098#discussion_r4743141179
- Concern: The description placed the run after the last test increment, although the missed mutant of that run led to a new test.
- Solution: Named the commit the run used (before the zero-case test) and said that the retest of the two `count_peerless_torrents` mutants ran on the tree with that test.
- Current-tree verification: `grep -n 'before the zero-case test' docs/issues/open/2902-1347-add-tests-tracker-core/mutation-evidence.md` finds the sentence.
- Resolution reference: docs(issues): [#2902] complete the verification commands and the mutation run state after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3098#discussion_r4743901100
