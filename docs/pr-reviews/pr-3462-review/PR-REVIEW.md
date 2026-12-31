---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md. -->

# PR #3462 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3462>.

<!-- Copied verbatim into each audit record after placeholder replacement. -->

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

<!-- Copied verbatim into each audit record. -->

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
| F1 | review-finding:pr-3462-f1 | Copilot | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The lifetime guarantee did not say what a live decrease does to issued IDs

- PR number: 3462
- Source review ID: 6575150084
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3462#discussion_r5109997881>
- Concern: An immediate decrease of `L` contradicts the stated guarantee that an issued ID remains valid for at least `L`, and the lifetime guarantee of Theorem 1. The ADR should either keep the original window for issued IDs or say that the guarantee applies only until a reconfiguration. The review overview marks the finding as medium severity. The comment is attached to line 399 of the reviewed commit, a blank line in Section 5.2 of that version; its text is about Proposition 1.
- Solution: The first part holds for the ADR's own prose, which stated the guarantee in the Description and in the Positive consequences without an exception for a decrease. Both statements now say when the guarantee holds. The Description and the Agreement now say that a changed lifetime applies at once to issued IDs, and the Agreement says what is guaranteed after a decrease: the new lifetime, counted from the moment of issue. A new Negative consequence says that IDs which are too old for the lowered value expire at once. The second part does not hold: Theorem 1 is stated for one fixed state with one `W`, and Proposition 1 states the effect of a change. The specification is unchanged, and the Agreement now says that Theorem 1 is for fixed parameters.
- Current-tree verification: Read every statement about the lifetime in the Description, the Agreement and the Consequences against Theorem 1 and Proposition 1. `grep -nE 'parameters do not change|applies at once|is not lowered|fixed parameters, the exact' docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md` matches the corrected statements. A comparison with the file before this change shows the same bytes in the `Specification` section and the same formulas in the whole file.
- Resolution reference: docs(adrs): say how a lowered cookie lifetime affects issued IDs
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3462#discussion_r5110143888>

## Processing Log

- 2026-12-31 14:37 UTC - Started audit. Review 6575150084 has one inline finding (F1). Review 6574720963 contains no request, so it has no row.
- 2026-12-31 14:52 UTC - Pushed `docs(adrs): say how a lowered cookie lifetime affects issued IDs`. Replied on the thread of F1 and resolved it; the thread list shows no unresolved thread.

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
