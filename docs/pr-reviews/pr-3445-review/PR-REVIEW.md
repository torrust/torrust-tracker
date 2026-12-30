---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3445 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3445.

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
| F1 | review-finding:pr-3445-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3445-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3445-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The amendment list of the secrecy ADR omitted the earlier amendment

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100808278
- Concern: This pull request added an `## Amendments` section to the secrecy ADR with only its own entry. The amendment of 2026-11-24 stayed only as an inline note in the Agreement, so the section did not give the complete history.
- Solution: Valid. The `create-adr` skill says to collect older inline amendment notes into the section, with their original dates, oldest first. The 2026-11-24 entry is now first; the inline note stays.
- Current-tree verification: Read the Amendments section and the inline note of the Agreement in `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md`; a search for `amend` in the file finds the banner, that note and the section. The pre-commit hook passed on the commit.
- Resolution reference: docs(adrs): [#3388] collect the 2026-11-24 amendment of the secrecy ADR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100870648

### F2 - The operator guide said too broadly that the query form is refused

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100808292
- Concern: The guide said that a client that sends the token in the URL is refused. A request with a valid header and a `token` query parameter is served and the parameter is ignored, so an operator could expect the server to reveal a client that still puts its token in the URL.
- Solution: Valid. The guide now says that a request is refused when the token is only in the URL, that next to a valid header the query token is ignored and not reported, and that the operator has to check that no client still adds it. Sweep for the same claim: `docs/containers.md`, the client error text ADR and the release note of the EPIC already say "no header" or "only"; the sentences that the server does not accept the token in the URL are true and stay.
- Current-tree verification: `auth.rs` looks for the query parameter only when the header holds no token; the unit cases of a valid header next to a query token are served. The pre-commit hook passed on the commit.
- Resolution reference: docs(security): [#3388] say that a query token next to a valid header is ignored, not refused
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100870942

### F3 - "Changes no status" was wrong for a duplicated `token` parameter

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6563679985
- Concern: EPIC #144 said that removing the query parameter changes no status. A duplicated `token` parameter used to answer `400`; it now answers `500` without a header, or is served with a valid one. The finding is in the review body, so it has no thread.
- Solution: Valid. EPIC #144 now says that the refusal uses the status and body shape of every v1 authentication failure, and names the duplicated parameter. Sweep for the same claim: the 2026-12-30 amendment of the secrecy ADR made it too and is corrected in the same commit. That entry was added by this pull request and is not on `develop`, so editing it rewrites no published history.
- Current-tree verification: Read both texts after the change. `manual-verification-evidence.md` of the specification records that the duplicate is no longer a `400`. The pre-commit hook passed on the commit.
- Resolution reference: docs: [#3388] say which status changes when the query token is refused
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8228595893

## Processing Log

- 2026-12-30 17:13 UTC - Started audit. Review 6563679985 by `coderabbitai[bot]` (submitted 2026-12-30 17:06:38 UTC on the commit "docs(issues): [#3388] record where the query form is still sent outside the repository") has two inline threads, F1 and F2, and one additional comment in its body, F3. Comments 8224656892 of `coderabbitai[bot]` and 8224729075 of `greptile-apps[bot]` (no actionable issues) hold no finding. Review 6561970672 of `claude[bot]` is an automatic notice that fork pull requests are not reviewed, with no request in it. None of the three has a row. The three fixes were committed and pushed, the replies posted on the two threads and, for F3, as a pull request comment, and both threads resolved (`resolveReviewThread` returned `isResolved: true` for each).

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
