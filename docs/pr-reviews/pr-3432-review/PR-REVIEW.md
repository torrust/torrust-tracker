---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3432 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3432.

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

Round 1, on the head `test(tracker): [#3405] assert the validation result of every shipped template`: CodeRabbit review 6547322247 (one finding in the review body, no inline thread, valid). The review of `claude[bot]` (6545829214) holds no finding: its body says only that automated review is disabled for forks. The Greptile summary comment (8187806910) holds no finding.

Round 2, on the head `chore: [#3405] merge develop into the private mode branch`: CodeRabbit review 6560579765 (one inline finding, valid).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3432-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3432-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC3 is checked while four shipped configurations were never started

- PR number: 3432
- Source review ID: 6547322247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6547322247
- Concern: AC3 says that every shipped configuration file starts, but the evidence of the specification said that four templates were validated and not started. Start them before marking AC3 complete.
- Solution: The seven files in `share/default/config` were started unchanged with a release binary, the MySQL and PostgreSQL ones against new database containers. Each answered its health check and exited `0`. The results are section V4 of the evidence file, and the AC3 row of the specification cites it.
- Current-tree verification: `grep -c '^| .tracker\..*| yes | .*| 0 |' docs/issues/open/3405-2387-si-3-reject-private-mode-with-udp-trackers/manual-verification-evidence.md` prints `7`; `ls share/default/config/*.toml | wc -l` prints `7`.
- Resolution reference: docs(issues): [#3405] record the start of every shipped configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8191180324

### F2 - The security guide gives a later behavior to the commit it describes

- PR number: 3432
- Source review ID: 6560579765
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5098322777
- Concern: `docs/security/operator-guide.md` says that it describes `develop` at commit `51cbcb139`. At that commit a private tracker with UDP trackers logs a warning and continues without them, but the guide says that it refuses to start. Mark the rejection as a later change, or update the described commit.
- Solution: The bullet says that the behavior changed after that commit, in issue #3405, and what the tracker did before. The described commit stays, because the other statements of the guide were not checked against a later one.
- Current-tree verification: `git show 51cbcb139:src/app.rs | grep -n 'private mode'` prints the warning at line 565; `grep -c 'This changed after the commit above, in issue #3405' docs/security/operator-guide.md` prints `1`.
- Resolution reference: docs(security): [#3405] say when private mode with UDP trackers became an error
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5098373758

## Processing Log

- 2026-12-29 15:47 UTC - Started audit before the first reply. Review 6547322247 by `coderabbitai[bot]` has one finding in its body (F1), valid.
- 2026-12-29 15:51 UTC - After the push of the fix, replied to F1 in the pull request conversation. It has no thread to resolve.
- 2026-12-30 13:09 UTC - Review 6560579765 by `coderabbitai[bot]` has one inline finding (F2), valid. After the push of the fix, replied in its thread and resolved it.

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
