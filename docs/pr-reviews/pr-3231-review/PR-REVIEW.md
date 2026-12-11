---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3231-review/PR-REVIEW.md. -->

# PR #3231 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3231.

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

One row for each independent concern, from the review of `coderabbitai[bot]` (review 6303404030).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3231-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The UDP manual scenario cannot use the tracker client

- PR number: 3231
- Source review ID: 6303404030
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4891445908
- Concern: Scenario M1 offered the tracker client for a UDP announce with port 0, but the client refuses port 0 before sending; and since #3169 the check runs after authentication, so the announce needs a valid connection id.
- Solution: M1 now uses a packet tool that sends a BEP 15 connect request, takes the connection id, then sends the announce with `port = 0`, as the #3169 evidence (V2 recheck) does with Python's standard library.
- Current-tree verification: `parse_non_zero_port` in `console/tracker-client/src/console/clients/unified/udp.rs` bails on port 0; read scenario M1 in `docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md`.
- Resolution reference: docs(issues): use a packet tool for the UDP port 0 manual check
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4891536393

## Processing Log

- 2026-12-11 17:37 UTC - Started audit before the first reply. Review 6303333610 by `claude[bot]` is a notice that automated review is disabled for forks, from an account that is not a listed reviewer; not processed, and the maintainer is told. CodeRabbit comment 7628976701 is its "review in progress" placeholder and carries no finding.
- 2026-12-11 17:41 UTC - Fix and audit pushed (after "docs(pr-reviews): [PR 3231] add review audit record"); replied to F1 and recorded its reply URL. The thread is resolved after the validator runs.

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
