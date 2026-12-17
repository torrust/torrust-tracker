---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3306 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3306.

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

F1 to F8 come from the inline threads of review 6388664014 by `da2ce7`, an approval at the head it reviewed. F9 to F15 come from the inline threads of review 6389102909 by `coderabbitai[bot]`. F16 comes from the inline thread of review 6389249188 by `da2ce7`. No body has a separate request: the third one comments on the CodeRabbit findings F9 to F15, which were already in progress.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3306-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3306-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3306-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3306-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3306-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3306-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3306-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3306-f8 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3306-f9 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3306-f10 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3306-f11 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3306-f12 | coderabbitai[bot] | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3306-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3306-f14 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3306-f15 | coderabbitai[bot] | Minor | security | ORIGINAL | NO_ACTION | SUPERSEDED |
| F16 | review-finding:pr-3306-f16 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The drafts date and describe one specific case

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117723
- Concern: D6 allows no detail of a specific advisory, but the background of all three drafts dated the first use and told how it went.
- Solution: Took the stricter of the two options offered, because the maintainer's brief asked for no details of any specific advisory. The gaps stay; the date and the story are removed. Earlier progress-log entries still say that a first case existed, because the logs are append-only.
- Current-tree verification: Searched the three drafts for `2026-12-15`, `first case`, `first use` and `used once`: what remains is the dates of documentation and API reads, of the maintainer's decisions, and progress-log entries.
- Resolution reference: docs(issues): remove the account of one case from the advisory drafts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960318793

### F2 - The test commits must satisfy ruleset 94133 on their own

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117738
- Concern: Unsigned test commits could make 94133 block in E3 for a reason that has nothing to do with how the advisory page merges.
- Solution: The repository paragraph of the experiment design now requires, for every private pull request, only commits with a signature that GitHub verifies, with the reason.
- Current-tree verification: Read "The repository" paragraph in the SI-1 draft.
- Resolution reference: docs(issues): require verified signatures on the SI-1 test commits
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960319127

### F3 - E7 has no input when only a combination blocks

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117752
- Concern: E7 named only the rulesets found by E3, while E4 runs exactly when E3 finds none.
- Solution: E7 now uses the rulesets that E3 or E4 found to block and, for a pair, tries one member at a time first.
- Current-tree verification: Read the E7 row in the SI-1 draft.
- Resolution reference: docs(issues): let SI-1 scenario E7 use a blocking pair found by E4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960319526

### F4 - The record of a reading leaves out the bypass setting

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117762
- Concern: E5 to E7 differ only in the bypass, which the applied rules of a branch do not show.
- Solution: The read-back after each ruleset change and the record of each reading now include the enforcement and the bypass list of each ruleset, read with the maintainer's account.
- Current-tree verification: Read the "Reading and merging are separate" and "Record for each reading" paragraphs in the SI-1 draft.
- Resolution reference: docs(issues): record the bypass lists in each SI-1 reading
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960319926

### F5 - T7 can delete the test repository before M2 runs

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117773
- Concern: The clean-up depended only on T4, M2 needs the ADR of T5, and no task ran M2.
- Solution: M2 is now task T7, which depends on T5. The clean-up is T8 and depends on T7. The commit points and the note under the scenarios agree.
- Current-tree verification: Read the implementation plan, the commit points and the note under the manual scenarios in the SI-1 draft.
- Resolution reference: docs(issues): run SI-1 scenario M2 before the test repository is deleted
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960320265

### F6 - The rulesets document does say something about bypass actors

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117784
- Concern: The draft said that `docs/github-rulesets.md` does not say anything about a bypass actor, but its table has a Bypass column.
- Solution: The sentence now says that the policy does not mention bypass actors, although the table records them.
- Current-tree verification: Compared the sentence with the Policy section and the Bypass column of `docs/github-rulesets.md`.
- Resolution reference: docs(issues): state exactly what the rulesets document says about bypasses
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960320675

### F7 - The documents to adjust leave out the root AGENTS.md

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117800
- Concern: Its security rule tells everyone to report by email, so it would contradict the private report form, and the AC6 check would not notice.
- Solution: The root `AGENTS.md` is in the scope, the related artifacts, T4, its commit point, AC5 and the AC6 check.
- Current-tree verification: `grep -rnlE 'info@nautilus-cyberneering' --include='*.md' .` lists the root `AGENTS.md` and one closed specification.
- Resolution reference: docs(issues): add the root AGENTS.md to the documents SI-2 aligns
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960321056

### F8 - The fallback conflicts with a disclosure rule that the draft keeps

- PR number: 3306
- Source review ID: 6388664014
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960117811
- Concern: The existing document accepts a public pull request as disclosure only for low-severity hardening gaps with no demonstrated exploit. The fallback had no such limit.
- Solution: Which findings the fallback covers is the maintainer's decision, so it is recorded as open question Q4 with a proposal. Until it is answered, the existing rule applies; the EPIC says the same for a case that arrives early.
- Current-tree verification: Compared step 8, Q4 and the EPIC's delivery strategy with step 4 of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): ask which findings the SI-2 fallback covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960321378

### F9 - Phase 1 can finish without a merge path for exploitable findings

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468829
- Concern: If SI-1 finds no private merge and Q4 keeps the current rule, the fallback does not cover exploitable findings, but phase 1 and AC3 of SI-2 would accept it.
- Solution: Both now ask for a permitted path for every kind of finding, and phase 1 stays open until the maintainer resolves a missing one.
- Current-tree verification: Read the exit criteria of phase 1 and AC3 of SI-2.
- Resolution reference: docs(issues): require a merge path for every kind of finding
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960636088

### F10 - E4 skips pairs when one ruleset blocks alone

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468846
- Concern: With one ruleset blocking alone and the other two only together, the pair was never tested and the smallest bypass could not be found.
- Solution: E4 tests each pair of rulesets that do not block alone. E7 puts the bypass on every ruleset that blocks alone and on one member of each blocking pair.
- Current-tree verification: Checked the E4 and E7 rows against the case in the finding: the second pair is now tested and enters E7.
- Resolution reference: docs(issues): test the remaining pairs in SI-1 scenario E4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960636477

### F11 - The completion review has no conditions

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468877
- Concern: The section did not say when a retrospective is needed, or what to record when it is not.
- Solution: Added both conditions, as the issue template states them, to SI-1 and also to SI-2, which had the same gap.
- Current-tree verification: Compared both sections with `docs/templates/ISSUE.md`.
- Resolution reference: docs(issues): say when the advisory drafts need a retrospective
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960636831

### F12 - Publication without a release conflicts with the advisory-first rule

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468891
- Concern: D5, step 9 and AC4 allow publication without a release, while the existing rule releases the fix first for an exploitable finding.
- Solution: It is the same maintainer decision as Q4, so Q4 now asks about both, and the existing rule applies until it is answered. `docs/security/vulnerability-remediation.md` is not changed here: SI-2 changes it in its implementation.
- Current-tree verification: Compared D5, Q4, step 9, AC4 and the EPIC's delivery strategy with step 4 of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): extend Q4 to a publication without a release
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960637193

### F13 - Step 3 forbids the public branch that step 8 needs

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468905
- Concern: The branch was never to be pushed to a public fork, but the fallback opens a public pull request from it.
- Solution: Step 3 now forbids the push only before the decision of step 7 allows it.
- Current-tree verification: Read steps 3, 7 and 8 of SI-2 together.
- Resolution reference: docs(issues): tie the public push of a fix to the disclosure decision
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960637578

### F14 - The fallback exposes the fix before the merge

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468946
- Concern: The fix is public from the opening of the pull request, and public CI first runs there, not on `develop`.
- Solution: Step 8 and the risk now say so. The window is stated until the publication, not only until the merge as the finding suggests, because users are told only then.
- Current-tree verification: `.github/workflows/testing.yaml` runs on `pull_request`. Read step 8 and the risk.
- Resolution reference: docs(issues): state how long the SI-2 fallback exposes the fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960637948

### F15 - A progress-log entry mentions a first case

- PR number: 3306
- Source review ID: 6389102909
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960468961
- Concern: The SI-1 log entry of 2026-12-15 19:30 UTC says that a first case existed and how its fork was read. The finding asks to rewrite it.
- Solution: No change. The logs are append-only. The entry does not identify an advisory, its weakness or its reporter, which is what AC5 of the EPIC checks, and the text would stay in the branch history. The maintainer is told, and can decide otherwise.
- Current-tree verification: Read the SI-1 entry of 2026-12-15 19:30 UTC against D6 and AC5 of the EPIC.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960638303
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960638303

### F16 - T2 needs the answer to Q4 too

- PR number: 3306
- Source review ID: 6389249188
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960587895
- Concern: T2 writes step 7, which must say when the public pull request merged at once fits and who decides, but only T3 waits for the answer to Q4.
- Solution: Step 7 moves to T3, which depends on T1. T2 writes steps 1 to 6. The commit points agree.
- Current-tree verification: Read the implementation plan, the commit points and the sentence that introduces Q4 in SI-2.
- Resolution reference: docs(issues): write step 7 of SI-2 after the answer to Q4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3306#discussion_r4960701174

## Processing Log

- 2026-12-17 09:53 UTC - Started the audit for review 6388664014 (submitted 2026-12-17 09:43 UTC). The eight fixes are committed and not pushed yet. Replies are pending.
- 2026-12-17 09:58 UTC - The fixes are on the pull request branch. Replied on the eight threads and resolved them; a GraphQL read afterwards showed all eight as resolved.
- 2026-12-17 10:19 UTC - Round 2: processed review 6389102909 (submitted 2026-12-17 10:10 UTC). Six findings are fixed in commits that are not pushed yet, and F15 needs no change. Replies are pending.
- 2026-12-17 10:25 UTC - The round 2 fixes are on the pull request branch, and the seven threads of round 2 have a reply and are resolved.
- 2026-12-17 10:25 UTC - Round 3: processed review 6389249188 (submitted 2026-12-17 10:20 UTC, on the head before the round 2 push). Its one finding is fixed in a commit that is not pushed yet. The reply is pending.
- 2026-12-17 10:29 UTC - The round 3 fix is on the pull request branch. Replied on its thread and resolved it; a GraphQL read afterwards showed all 16 threads as resolved.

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
