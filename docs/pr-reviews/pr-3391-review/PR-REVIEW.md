---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3391 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3391.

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
| F1 | review-finding:pr-3391-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3391-f2 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3391-f3 | coderabbitai[bot] | Minor | metadata | RE_RAISE_OF:F2 | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The early exit of update-dependencies drops a pass that updates only a pinned tool

- PR number: 3391
- Source review ID: 6530291389
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3391#discussion_r5073825728
- Concern: The new Step 1c of the `update-dependencies` skill can commit an update of a tool pinned in the `Containerfile`, but Step 2 and the Quick Reference still stop before the push and the pull request when `Cargo.lock` is unchanged and the MSRV floor was not raised. A pass that updates only `cargo-binstall`, `cargo-nextest` or `torrust-cargo-chef` leaves the update on a local branch.
- Solution: Valid. The early exit in Step 2 and in the Quick Reference now also requires that Step 1c updated no tool, and a commit of Step 1b or Step 1c goes on to the push and the pull request without a dependency commit. Step 6 gives the title and the template corrections for a pull request that carries a raise, tool updates or both. The Quick Reference now names Step 1c, and Step 1c says how to write the commit message. The finding asks for a change to a skill, so the maintainer was asked first; he approved the fix on 2026-12-28 in the working session with the agent.
- Current-tree verification: Read the Quick Reference, Step 1c, Step 2 and Step 6 of `.claude/skills/update-dependencies/SKILL.md` after the change: each early-exit condition names the tool updates. `linter markdown` and `linter cspell` passed.
- Resolution reference: docs(skills): deliver pinned tool updates when Cargo.lock does not change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3391#discussion_r5076524138

### F2 - The links of the update-dependencies skill sit where the validator ignores them

- PR number: 3391
- Source review ID: 6533679613
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3391#discussion_r5076549580
- Concern: The new `Containerfile` and `docs/containers.md` links are in a top-level `semantic-links` block. The convention requires `metadata.semantic-links` in a skill, and the frontmatter validator ignores the top-level block. The reviewer asks to move the whole block under `metadata`.
- Solution: Valid. The whole block is now under `metadata`, with the same entries. The placement is older than this pull request, and seven other skills still have it; they are not changed here. The finding asks for a change to a skill, so the maintainer was asked first; he approved the move on 2026-12-28 in the working session with the agent.
- Current-tree verification: Ran `frontmatter-validator` on the skill file three times. With an unknown key in the nested block it exits 1 with `invalid-semantic-links`; with the same key in the old top-level block it exits 0; the committed file exits 0. The validator checks the shape of the block in a skill, not that each path exists, so the paths were checked separately: every `related-artifacts` path exists.
- Resolution reference: docs(skills): nest the links of update-dependencies under metadata
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3391#discussion_r5077087980

### F3 - The new artifact links belong under metadata.semantic-links

- PR number: 3391
- Source review ID: 6533765029
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3391#pullrequestreview-6533765029
- Concern: The two new entries extend the top-level `semantic-links` block of the skill, which the validator does not read. The reviewer asks to nest the block under `metadata`, with these entries. Same change as F2.
- Solution: Valid, and fixed with F2 by the same commit.
- Current-tree verification: Same runs as F2.
- Resolution reference: docs(skills): nest the links of update-dependencies under metadata
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3391#issuecomment-8159338410

## Processing Log

- 2026-12-28 16:57 UTC - Started audit. Review 6530291389 by `greptile-apps[bot]` holds one finding, F1, in an inline thread. The Greptile summary (comment 8150103356) and the CodeRabbit review-limit notice (comment 8150036762) have no finding, and review 6530263936 of `claude[bot]` is an automatic notice with no request in it, so none of them has a row.
- 2026-12-28 17:01 UTC - The fix is pushed. Replied to F1 (comment 5076524138, created 17:01:11 UTC) and resolved its thread.
- 2026-12-28 17:55 UTC - Second round: review 6533679613 by `greptile-apps[bot]` holds F2 in an inline thread, and review 6533765029 by `coderabbitai[bot]` holds F3 in its body, so F3 has no thread. F3 asks for the same change as F2.
- 2026-12-28 17:58 UTC - The fix is pushed. Replied to F2 (comment 5077087980, created 17:58:00 UTC) and resolved its thread, and answered F3 in a conversation comment (8159338410, created 17:58:02 UTC).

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
