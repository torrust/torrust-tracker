---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3250 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3250.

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

Review 6307661417 (`coderabbitai[bot]`, COMMENTED) has no inline comment; its body lists one finding
outside the diff, F1.
Review 6308026937 (`da2ce7`, APPROVED) has one inline comment, F2.
Review 6308151595 (`coderabbitai[bot]`, COMMENTED) has one inline comment, F3.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3250-f1 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3250-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3250-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The draft spec still treats #3169 as unmerged

- PR number: 3250
- Source review ID: 6307661417
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#pullrequestreview-6307661417
- Concern: `docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` still said task T0 was blocked until #3169 merged and that no code starts before it, although #3169 merged in PR #3236.
- Solution: T0 is `TODO` and now says to re-check the provisional names against the merged conversions on `develop`; the risk line and the "#3169 merged" checkpoint say it merged; the background sentence says the names could change before the merge. The re-check itself stays T0's work, and the decisions of that spec are untouched.
- Current-tree verification: `rg -n "Blocked on #3169|before #3169 merges|Wait for #3169|\| T0  \| BLOCKED" docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` prints nothing (exit code 1). The first version of this line used the pattern `BLOCKED|before #3169 merges|Blocked on #3169` and said it printed nothing without running it; it prints three lines (the two status legends of the file, lines 290 and 396, and the progress-log entry for this finding, line 355), none of them a blocked task. See F3.
- Resolution reference: docs(issues): unblock task T0 of the non-zero port spec after #3169 merged
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7637212793

### F2 - The sentence on the provisional names still says they are not on `develop`

- PR number: 3250
- Source review ID: 6308026937
- Reviewer finding ID: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895047066
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895047066
- Concern: After the F1 edit the background paragraph of the draft spec still said the names are not on `develop` or in the #3169 specification, which contradicted the T0 row; the regression-test note said "on the branch of issue #3169"; the M1 row said "V2 recheck, provisional".
- Solution: The paragraph now says the names were taken from the branch before it merged, are on `develop` at `6d001485d` and in the archived spec, and that T0 re-checks this spec against them; the verified-on sentence says the branch merged afterwards; the regression-test note says the test merged with #3169; the M1 row cites "Recheck After the Fix", V2.
- Current-tree verification: `rg -n "V2 recheck|provisional\)|on the branch of issue #3169|not on .develop." docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` prints nothing (exit code 1). The first version of this line used the pattern `V2 recheck|unmerged|not on .develop.` and said it printed nothing without running it; that pattern prints one line, the progress-log entry for this finding (line 356), which contains the word `unmerged`. See F3.
- Resolution reference: docs(issues): say the #3169 names are on develop in the non-zero port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895089981

### F3 - The recorded output of the F1 and F2 checks is wrong

- PR number: 3250
- Source review ID: 6308151595
- Reviewer finding ID: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895142487
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895142487
- Concern: The "Current-tree verification" lines of F1 and F2 said the commands print nothing. I wrote them without running the commands, and both patterns match: the F1 pattern prints three lines (two status legends and a progress-log entry) and the F2 pattern prints the progress-log entry that names the word `unmerged`.
- Solution: I ran both commands. The F1 and F2 lines now use narrower patterns, give the exit code of each (1, nothing printed) and say what the original patterns printed and why. The checks are now run before they are recorded.
- Current-tree verification: `rg -n "Blocked on #3169|before #3169 merges|Wait for #3169|\| T0  \| BLOCKED" docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` and `rg -n "V2 recheck|provisional\)|on the branch of issue #3169|not on .develop." docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` both print nothing (exit code 1), run at this commit.
- Resolution reference: docs(pr-reviews): record the real output of the verification checks of PR #3250
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895180546

## Processing Log

- 2026-12-11 22:32 UTC - Started audit for review 6307661417. Applied F1 to the draft spec this PR already touches for a link. The finding says to revise the names to the merged ones; T0 does that, because the maintainer's decisions of that spec are still open.
- 2026-12-11 22:35 UTC - Pushed the fix and replied on the PR conversation, because the finding sits in the review body and has no thread: https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7637212793
- 2026-12-11 23:04 UTC - Review 6308026937 (`da2ce7`, APPROVED, one minor inline finding F2, non-blocking) applied in the same file as F1.
- 2026-12-11 23:07 UTC - Pushed the F2 fix, replied on the thread (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895089981) and resolved it. The `ACK` of `da2ce7` on the previous head is stale.
- 2026-12-11 23:16 UTC - Review 6308151595 (`coderabbitai[bot]`, COMMENTED, one inline finding F3) is right: the verification lines of F1 and F2 were written without running the commands. Corrected in the rows above, with the output of the commands as run.
- 2026-12-11 23:19 UTC - Pushed the F3 correction, replied on the thread (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895180546) and resolved it.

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
