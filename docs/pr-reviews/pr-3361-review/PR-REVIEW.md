---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3361 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3361.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3361-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - A cached install layer prints no checksum line for M1 and M4

- PR number: 3361
- Source review ID: 6507905742
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3361#pullrequestreview-6507905742
- Concern: Scenarios M1 and M4 of the spec expect the checksum output in the build log. A cached install layer does not run `sha256sum` again, so a successful build can lack that output, and the `Container` workflow uses build caches. The reviewer asks for an uncached run in M1 and for a rule on how M4 verifies a cached CI build.
- Solution: Valid. M1 now builds with `--no-cache-filter chef,tester --progress=plain` and expects the install step to run in both stages. A new "Build cache" note under the scenarios says why M2 needs no such flag, and how M4 is recorded: the checksum line of the run when the step ran, or, when the step is `CACHED`, another run with the same install instruction and `ARG` values that shows the line, or else M4 passes for the build only and M1 carries the checksum part.
- Current-tree verification: Read `.github/workflows/container.yaml`: the `Build Tracker Image` step sets `cache-from` and `cache-to` to the GitHub Actions cache on GitHub-hosted runners. Ran `docker build --help` (Docker with buildx v0.26.1) and found the `--no-cache-filter` option. Read the M1 and M4 rows and the "Build cache" note in the spec after the change. `linter markdown` passed.
- Resolution reference: docs(issues): make the #3354 verification plan account for cached install layers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3361#issuecomment-8067250452

## Processing Log

- 2026-12-25 13:12 UTC - Started audit. Review 6507905742 by `coderabbitai[bot]` holds one finding, F1, in its body, so it has no thread. The Greptile summary (comment 8067077873) has no finding, and review 6507893146 of `claude[bot]` is an automatic notice with no request in it, so neither has a row.
- 2026-12-25 13:16 UTC - The fix is pushed. Answered F1 in a conversation comment (8067250452, created 13:16:27 UTC).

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
