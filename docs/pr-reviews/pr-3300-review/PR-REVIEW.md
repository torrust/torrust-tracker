---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3300 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3300.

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

F1 comes from the body of CodeRabbit's review 6358951603, which has no inline thread.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3300-f1 | coderabbitai[bot] | Nit (inferred) | testing | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The never-panics generator cannot produce general strings

- PR number: 3300
- Source review ID: 6358951603
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#pullrequestreview-6358951603
- Concern: The generator of `whatever_the_text_of_the_query::it_should_never_panic` joins a fixed list of pieces, so NUL, U+0080 and `ip=%A` are never generated. The reviewer asks for a general-string branch next to the pieces and the valid announce prefix.
- Solution: Untrusted text now mixes the pieces with any character. The prefix was replaced, not kept: with it, the parsers of the announce params almost never received untrusted text, because one malformed segment refuses the whole query. Half of the cases are now a valid announce in which one param's value is untrusted text; the other half are separators and untrusted text in any order. The property's assertion is unchanged.
- Current-tree verification: Panics planted one at a time in production code, 20 runs each: NUL and U+0080 in the query were caught in 0 runs by the old generator and in 20 by the new one; a malformed escape in `ip` in 0 and 17. The full table is in `docs/issues/open/3192-1347-add-tests-http-protocol/test-refactor-plans/v1-query.md`. `cargo test -p torrust-tracker-http-protocol --lib`: 224 passed.
- Resolution reference: test(http-protocol): [#3192] let the never-panics property reach every param parser
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#issuecomment-7747987895

## Processing Log

- 2026-12-15 19:53 UTC - Started audit. Verified F1 against the current tree and fixed it locally. The `claude[bot]` review 6356467707 only says that automated review is disabled for forks; it has no finding.
- 2026-12-15 19:58 UTC - Pushed the round 1 commits, then replied to F1 in a PR comment.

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
