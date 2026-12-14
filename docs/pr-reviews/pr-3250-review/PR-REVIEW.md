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
Review 6308658645 (`da2ce7`, APPROVED) has three inline comments, F7, F8 and F9; its findings are recorded below F6.
Review 6308026937 (`da2ce7`, APPROVED) has three inline comments, F2, F4 and F5, and one finding in its body
with no thread, F6.
Review 6308151595 (`coderabbitai[bot]`, COMMENTED) has one inline comment, F3.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3250-f1 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3250-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3250-f3 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F5 | FIXED | RESOLVED |
| F4 | review-finding:pr-3250-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3250-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3250-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3250-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3250-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3250-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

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
- Reviewer finding ID: NA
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
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895142487
- Concern: The "Current-tree verification" lines of F1 and F2 said the commands print nothing. I wrote them without running the commands, and both patterns match: the F1 pattern prints three lines (two status legends and a progress-log entry) and the F2 pattern prints the progress-log entry that names the word `unmerged`. This re-raises F5, which da2ce7 posted first (comment 4895047092, 23:02:25Z, against the F1 line only); this comment (23:14:16Z) also asked for the F2 line to be rerun, which was new.
- Solution: I ran both commands. The F1 and F2 lines now use narrower patterns, give the exit code of each (1, nothing printed) and say what the original patterns printed and why. The checks are now run before they are recorded.
- Current-tree verification: `rg -n "Blocked on #3169|before #3169 merges|Wait for #3169|\| T0  \| BLOCKED" docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` and `rg -n "V2 recheck|provisional\)|on the branch of issue #3169|not on .develop." docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` both print nothing (exit code 1), run at this commit.
- Resolution reference: docs(pr-reviews): record the real output of the verification checks of PR #3250
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895180546

### F4 - The scrape-cap spec says all sibling specs are under `docs/issues/open/`

- PR number: 3250
- Source review ID: 6308026937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895047083
- Concern: The sentence under the sibling table of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md` still said the `ip`, `port = 0` and `num_want` specs are under `docs/issues/open/`, while the row for #3169 now points under `docs/issues/closed/`. The old-path search of the archive skill cannot find it, because the sentence names no folder of the spec.
- Solution: The sentence now says the `ip` and `num_want` specs are under `docs/issues/open/` and that issue #3169 is closed and its spec archived under `docs/issues/closed/`.
- Current-tree verification: `rg -n "so their paths are under" docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md` prints nothing (exit code 1), run at this commit.
- Resolution reference: docs(issues): say in the scrape-cap spec that the spec of #3169 is archived
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895372516

### F5 - The F1 check does print something

- PR number: 3250
- Source review ID: 6308026937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895047092
- Concern: The original F1 pattern matches the two `Status values:` lines and the progress-log entry, so "prints nothing" was wrong. This is the first report of it; F3 re-raises it later and adds the F2 line.
- Solution: Fixed by the F3 correction, which replaces the pattern with one anchored on the T0 row and the two phrases, records that it prints nothing (exit code 1), and names the three lines the original pattern prints and why they are not a regression.
- Current-tree verification: see F3 and F1; the anchored pattern prints nothing at this commit.
- Resolution reference: docs(pr-reviews): record the real output of the verification checks of PR #3250
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895372743

### F6 - The description omits what the draft spec change covers

- PR number: 3250
- Source review ID: 6308026937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#pullrequestreview-6308026937
- Concern: The "Files touched" section of the PR description says one link changes in each of the three specs and omits the audit record, but the draft spec also changes task T0, a risk line, a checkpoint, a background sentence and its log. The merge tool copies the description into the merge commit.
- Solution: The description is edited to name the audit record and to say what changed in each of the three specs.
- Current-tree verification: the live description of https://github.com/torrust/torrust-tracker/pull/3250 lists the audit record and the edits of the draft spec.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7638994511
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7638994511

### F7 - The audit marks the earlier comment as the re-raise

- PR number: 3250
- Source review ID: 6308658645
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895509668
- Concern: Row F5 (comment 4895047092, 23:02:25Z) was marked as a re-raise of F3 (comment 4895142487, 23:14:16Z), but F3 is the later comment, so the first report showed as a repeat.
- Solution: F5 is now `ORIGINAL` and F3 is `RE_RAISE_OF:F5`; the F3 detail says it also asked for the F2 line to be rerun, which was new, and the F5 detail says F3 re-raises it.
- Current-tree verification: `rg -n "RE_RAISE_OF" docs/pr-reviews/pr-3250-review/PR-REVIEW.md` shows one row, F3, as a re-raise of F5.
- Resolution reference: docs(pr-reviews): fix the re-raise direction and the finder ids in the audit of PR #3250
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556188

### F8 - The log of the draft spec still says one finding

- PR number: 3250
- Source review ID: 6308658645
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895509679
- Concern: The progress-log entry for review 6308026937 in `docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` says "approved, one minor finding", but that review had four findings.
- Solution: A dated correction entry is appended to the log (the log is append-only); the entry above it is unchanged.
- Current-tree verification: `rg -n "Correction to the entry above: review 6308026937" docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md` prints one line.
- Resolution reference: docs(issues): correct the review count in the log of the non-zero port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556506

### F9 - The Reviewer finding ID field repeats the Source URL

- PR number: 3250
- Source review ID: 6308658645
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895509686
- Concern: `Reviewer finding ID` held the comment URL in F2, F3, F4 and F5, repeating `Source URL`; the field is for an ID the reviewer gave and then reassigned, and none of these comments gave one.
- Solution: The field is `NA` in all four rows. The file's other rows write `NA`, not `N/A`, and the validator accepts it, so the file's spelling is kept.
- Current-tree verification: `rg -n "^- Reviewer finding ID: https" docs/pr-reviews/pr-3250-review/PR-REVIEW.md` prints nothing (exit code 1); the pattern is anchored at the start of the line so that this line does not match itself.
- Resolution reference: docs(pr-reviews): fix the re-raise direction and the finder ids in the audit of PR #3250
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556739

## Processing Log

- 2026-12-11 22:32 UTC - Started audit for review 6307661417. Applied F1 to the draft spec this PR already touches for a link. The finding says to revise the names to the merged ones; T0 does that, because the maintainer's decisions of that spec are still open.
- 2026-12-11 22:35 UTC - Pushed the fix and replied on the PR conversation, because the finding sits in the review body and has no thread: https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7637212793
- 2026-12-11 23:04 UTC - Review 6308026937 (`da2ce7`, APPROVED, one minor inline finding F2, non-blocking) applied in the same file as F1.
- 2026-12-11 23:07 UTC - Pushed the F2 fix, replied on the thread (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895089981) and resolved it. The `ACK` of `da2ce7` on the previous head is stale.
- 2026-12-11 23:16 UTC - Review 6308151595 (`coderabbitai[bot]`, COMMENTED, one inline finding F3) is right: the verification lines of F1 and F2 were written without running the commands. Corrected in the rows above, with the output of the commands as run.
- 2026-12-11 23:19 UTC - Pushed the F3 correction, replied on the thread (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895180546) and resolved it.
- 2026-12-11 23:37 UTC - I had read only the first of the three inline comments of review 6308026937 from the poller event; the other two threads (F4 and F5) and the body finding F6 were found when I listed the review threads. Correction: all four findings of the review are now recorded here and handled.
- 2026-12-11 23:41 UTC - Pushed the F4 fix, edited the description (F6), replied on the F4 and F5 threads (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895372516, https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895372743) and on the conversation (https://github.com/torrust/torrust-tracker/pull/3250#issuecomment-7638994511), and resolved both threads.
- 2026-12-12 00:04 UTC - Review 6308658645 (`da2ce7`, APPROVED, three inline findings F7 to F9, none blocking) applied: the re-raise direction and the finder ids in this record, and a correction entry in the log of the draft spec. `da2ce7` had ACKed the head `03926a4a7`; the push makes that ACK stale.
- 2026-12-12 00:09 UTC - Pushed the F7 to F9 fixes, replied on the three threads (https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556188, https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556506, https://github.com/torrust/torrust-tracker/pull/3250#discussion_r4895556739) and resolved them. This is review round 4 of at most 5.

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
