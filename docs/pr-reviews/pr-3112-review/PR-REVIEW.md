---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3112 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3112.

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

Findings F1 and F2 come from review 6135399132 by `coderabbitai[bot]` (COMMENTED, submitted 2026-12-01T16:24:57Z) on the head whose last commit is `docs(issues): [#2904] record the passed task review of T11 and tick AC9`, two inline comments:

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3112-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | OPEN |
| F2 | review-finding:pr-3112-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | OPEN |

Findings F3 to F8 come from review 6135596019 by `da2ce7` (submitted 2026-12-01T16:36:43Z, dismissed when the next push landed) on the head whose last commit is `docs(issues): [#2904] record the passed task review of T11 and tick AC9`, six inline comments (F3 and F7 were already fixed by the push that answered F1 and F2):

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F3 | review-finding:pr-3112-f3 | da2ce7 | Minor | documentation | RE_RAISE_OF:F1 | FIXED | OPEN |
| F4 | review-finding:pr-3112-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | OPEN |
| F5 | review-finding:pr-3112-f5 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | OPEN |
| F6 | review-finding:pr-3112-f6 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | OPEN |
| F7 | review-finding:pr-3112-f7 | da2ce7 | Nit | documentation | RE_RAISE_OF:F2 | FIXED | OPEN |
| F8 | review-finding:pr-3112-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | OPEN |

Findings F9 and F10 come from review 6135939048 by `coderabbitai[bot]` (COMMENTED, submitted 2026-12-01T16:56:01Z) on the head whose last commit is `docs(pr-reviews): [#2904] record review round 1 of the pull request 3112`, two inline comments:

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F9 | review-finding:pr-3112-f9 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | OPEN |
| F10 | review-finding:pr-3112-f10 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC9 counts a pull request that the review handler did not run

- PR number: 3112
- Source review ID: 6135399132
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757318076
- Concern: AC9 and M6 count the first three pull requests handled by `pr-review-handler`, but #3049 had no round run by that agent (a `general-purpose` agent ran its first three rounds, the owning session the rest), and the progress entry of 2026-11-25 13:47 UTC says the agent ran round 2 of #3049. The reviewer asks for a maintainer decision that counts substitute rounds, with its scope, or a count limited to pull requests the agent handled.
- Solution: The finding is valid. The maintainer decided on 2026-12-01 to keep #2963, #3002 and #3049, with the scope stated in V6 (the agent ran 7 of the 16 rounds), as long as the rounds of later pull requests can be measured again. V6 records the decision and a "Measuring again" method; the progress entry of 2026-11-25 13:47 UTC now names the `general-purpose` agent, and a new entry records the decision.
- Current-tree verification: `git grep -n "pr-review-handler" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` shows the entry of 2026-11-25 13:47 UTC naming the `general-purpose` agent; V6 has the maintainer's decision and the section "Measuring again"
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757694336

### F2 - The comparison with the baseline is wrong

- PR number: 3112
- Source review ID: 6135399132
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757318088
- Concern: V6 says the reviews with a `FIXED` finding are not lower for every pull request, but 5, 17 and 10 are all lower than the baseline's 19.
- Solution: The sentence now says all three counts are lower than 19 and that #3002's 17 is close to it, with the reason.
- Current-tree verification: `grep -n "lower than the baseline" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md` finds the corrected sentence
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757694917

### F3 - The progress entry of 13:47 UTC still says the handler ran round 2 of #3049

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481862
- Concern: The entry of 2026-11-25 13:47 UTC said `pr-review-handler` processed round 2 of #3049, which contradicts the V6 row; the reviewer suggests a sentence that says what the entry means.
- Solution: Already fixed by the push that answered F1: the entry names the `general-purpose` agent that followed the handler's file, and says that it was corrected on 2026-12-01.
- Current-tree verification: `grep -n "corrected on 2026-12-01" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` finds the entry
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757787814

### F4 - The models of #3002 and #3049 have no stored evidence

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481874
- Concern: The sentence says the model lines are stored in `evidence/m3-run-records.md`, which has nothing for #3002 and #3049, so 12 of the 16 rounds carried their model only as a conclusion.
- Solution: `evidence/m6-run-records.md` stores the model lines of the six agent runs of #3002 and #3049 and the models of the owning session in the window of each of the other eight rounds, with the script that printed them; the V6 sentence names both files.
- Current-tree verification: `git grep -c "claude-opus-5-5" -- docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/evidence/m6-run-records.md` counts the lines; the V6 method bullet links the file
- Resolution reference: docs(issues): [#2904] store the models of the rounds of pull requests 3002 and 3049 and answer the second review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757788381

### F5 - The `created-utc` of both reply files is later than the commit that adds them

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481892
- Concern: `task-reviewer-t11-r1.json` says 16:15 and `-r2.json` says 16:25; the commits that add them are dated 16:14:28 and 16:15:37 UTC. A reply file is never edited.
- Solution: No edit of a reply file. A progress-log entry records that the values are later than their commits by `git log`, that the reviewer wrote them and that the cause is not established.
- Current-tree verification: `git log --format="%h %ci %s" torrust/develop..HEAD` shows the commit times; the new progress-log entry says it
- Resolution reference: docs(issues): [#2904] store the models of the rounds of pull requests 3002 and 3049 and answer the second review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757789052

### F6 - The round rule does not separate the counted and the uncounted rounds of #3002

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481906
- Concern: "A push that carries only the audit record is not a round" is not the rule applied: round 5 of #3002 counts although its fix edits the audit record; what sets rounds 2 and 6 apart is that they fixed none of their findings.
- Solution: The method bullet, the #3002 row, the caveat bullet and the "Measuring again" paragraph now say "a push that fixes none of the round's findings is not a round".
- Current-tree verification: `grep -n "fixes none" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md` finds four places; `grep -n "only the audit record"` finds none
- Resolution reference: docs(issues): [#2904] store the models of the rounds of pull requests 3002 and 3049 and answer the second review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757789556

### F7 - "are not lower for every pull request" reads as false

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481925
- Concern: 5, 17 and 10 are all below 19; the point is that #3002's 17 is close.
- Solution: Already fixed by the push that answered F2: the sentence says all three counts are lower than 19 and that #3002's 17 is close, with the reason.
- Current-tree verification: `grep -n "is close to it" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md` finds it
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757790098

### F8 - The deviation from the Commit Points table is not recorded

- PR number: 3112
- Source review ID: 6135596019
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757481946
- Concern: The table gives T11 one commit per recorded pull request, but the first commit records #3002 and #3049 and makes the count of #2963 final.
- Solution: The T11 progress-log entry now has a clause recording the deviation and the reason, as the T10 entry does for its own; history is not rewritten.
- Current-tree verification: `grep -n "Deviation from the Commit Points table, which gives T11" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` finds it
- Resolution reference: docs(issues): [#2904] store the models of the rounds of pull requests 3002 and 3049 and answer the second review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757790704

### F9 - The scope of `OPEN` in the Status Values does not match the Completion Rules

- PR number: 3112
- Source review ID: 6135939048
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757749607
- Concern: The Status Values limit `OPEN` to approved follow-up work, while the Completion Rules also require `OPEN` for an in-PR thread that the current identity cannot resolve; the reviewer asks whether the exception applies to in-PR audits too.
- Solution: No change. The section is the text of `docs/templates/PR-REVIEW-TEMPLATE.md`, copied unchanged into every audit record, and the exception is stated in the same section and in the Completion Rules; rewording one record would make it differ from the template, so the wording is left to the template's owner and the maintainer is told. The thread stays open for the reviewer.
- Current-tree verification: `grep -n "OPEN" docs/templates/PR-REVIEW-TEMPLATE.md docs/pr-reviews/pr-3112-review/PR-REVIEW.md` shows the same lines in both
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757802710
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757802710

### F10 - The reply URLs are pending

- PR number: 3112
- Source review ID: 6135939048
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757749627
- Concern: At the head the reviewer read, F1 and F2 had `Reply URL: PENDING`, which the audit validator rejects.
- Solution: The reply URLs of F1 to F9 are recorded in the commit named below; the URL of F10 is recorded by the commit that follows its reply.
- Current-tree verification: `python3 .tmp/validate-bot.py --pr-number 3112 --base torrust/develop` after this commit reports no failure for F1 to F9
- Resolution reference: docs(pr-reviews): [#2904] record the reply URLs of the review rounds of the pull request 3112
- Follow-up PR URL: N/A
- Reply URL: PENDING

## Processing Log

- 2026-12-01 16:48 UTC - Started audit. Review 6135399132 of `coderabbitai[bot]` (two inline comments, F1 and F2) on the head named above; a listing of the reviews showed no other review with a finding (the `claude[bot]` review says automated review is disabled on fork pull requests). F1 waited on the maintainer's decision, given in this session; both fixes are committed locally and go out with one push, followed by the replies.
- 2026-12-01 16:53 UTC - Review 6135596019 of `da2ce7` (six inline comments, F3 to F8) was submitted at 16:36 UTC on the head before the first push of this round and was dismissed by that push; the replies to F1 and F2 were posted at 16:51 UTC (replies `discussion_r4757694336` and `discussion_r4757694917`) and I found the six threads only afterwards, in the thread listing taken to resolve them. F3 and F7 were already fixed by that push. The fixes of F4 to F8 are committed locally and go out in one push, followed by the replies. The thread of F2 is already resolved (GitHub resolved it, `viewerCanResolve` false); the thread of F1 is open.
- 2026-12-01 16:59 UTC - Review 6135939048 of `coderabbitai[bot]` (two inline comments, F9 and F10) on the head of the first push of this round: F9 is a no-change finding about the template's wording (replied, thread left open for the reviewer; the maintainer is told); F10 asks for the reply URLs, which this commit records for F1 to F9. Pushed alone, because the reviewer's only fix point is the missing URLs.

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
