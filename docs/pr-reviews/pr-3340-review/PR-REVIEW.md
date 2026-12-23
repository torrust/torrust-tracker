---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3340 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3340>.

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

F1 to F4 come from review 6468313403 by `da2ce7`, an approval of the head `docs(skills): explain the audit record in the pull request description`; its body summarizes the same four and makes no other request. F5 to F8 come from review 6468743906 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 1 of PR 3340`, and F9 to F12 from review 6469209138 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 2 of PR 3340`; their bodies summarize them and make no other request. F13 comes from review 6469432229 by `coderabbitai[bot]`, whose body only links to it. F14 to F17 come from review 6474968479 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 4 of PR 3340`; its body summarizes them and makes no other request. F18 comes from review 6477591929 by `coderabbitai[bot]`, whose body only links to it. F19 to F22 come from review 6484250672 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 6 of PR 3340`; its body summarizes them and makes no other request. F23 comes from review 6485407687 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 7 of PR 3340`; its body summarizes it and makes no other request. Review 6467994201 by `claude[bot]`, review 6478164518 by `da2ce7` (an approval), review 6483440274 by `coderabbitai[bot]` (only the reply 5035787377 in the thread of F18, which says that the fix addresses the finding and asks for no change), and the summary comments of `coderabbitai[bot]` and `greptile-apps[bot]` hold no finding and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3340-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3340-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3340-f3 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3340-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3340-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3340-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3340-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3340-f8 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3340-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3340-f10 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3340-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3340-f12 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3340-f13 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3340-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3340-f15 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3340-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3340-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3340-f18 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3340-f19 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3340-f20 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3340-f21 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3340-f22 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3340-f23 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The skill does not say what to do when the check flags the record anyway

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806498
- Concern: The paragraph covers prevention only. Earlier records answer such a flag in two ways, and only the specification says that the first flag ends the trial.
- Solution: The skill says to keep the file and the sentence, answer `NO_ACTION` and tell the maintainer, because the first such flag ends the trial. It also says that a finding about the record's content is processed like any other.
- Current-tree verification: `grep -c 'because this skill requires the file' .claude/skills/process-pr-review/SKILL.md` prints `1`. F5 and F9 later rewrote this text.
- Resolution reference: `docs(skills): say what to do when the scope check still flags the audit record`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023906349

### F2 - The checklist item always applies, but the paragraph covers only the time before the first push

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806507
- Concern: Two cases are left to guess: the record is already pushed, or another pull request carries it, as in a follow-up after a merge.
- Solution: The sentence goes in the description of the pull request that carries the record, and before the next push when the record is already pushed. The checklist item says the same. That a flag on a pull request opened before T1 merges can end the trial but not count as a run is intended: the counting rules say so.
- Current-tree verification: `grep -c 'the description of the pull request that carries the' .claude/skills/process-pr-review/SKILL.md` prints `2`: the paragraph and the checklist item.
- Resolution reference: `docs(skills): say which description gets the audit-record sentence, and when`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023906744

### F3 - Nobody is named to save the evidence of a run

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806515
- Concern: The runs happen on other pull requests, whose agents follow `process-pr-review`, and that skill does not ask them to save the result before the service overwrites it.
- Solution: Whoever processes the reviews saves the evidence as a comment on issue #3339 before the next push. The specification says the same, and that T2 copies it into the evidence file.
- Current-tree verification: The request is gone since F9: read the item "Evidence of a run" in `docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md`, which gives the evidence to T2.
- Resolution reference: `docs(skills): name who saves the evidence of the audit-record trial`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023907115

### F4 - The time stamp and one sentence of the specification stop before T1

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806532
- Concern: `last-updated-utc` is one minute older than the last log entry, and the stale-text section says in the present tense that the skill has no step that edits the description.
- Solution: The time stamp is updated, and the section says that the step was missing when the specification was drafted and that T1 adds it.
- Current-tree verification: `grep -c 'when this was drafted' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): bring the spec of issue #3339 up to date with T1`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023907436

### F5 - The rule for a flag does not cover a description without the sentence, and also fits a passing check

- PR number: 3340
- Source review ID: 6468743906
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024140414
- Concern: With the record pushed before the sentence exists, the answer to a flag is open again. "Still names the record" also fits a passing explanation, so an agent could report the end of the trial by mistake.
- Solution: The rule applies when the check fails because of the record. It says what to do with and without the sentence: do not reword it, or add it before the next push. The answer is `NO_ACTION` in both cases.
- Current-tree verification: `grep -c 'check fails because of the record' .claude/skills/process-pr-review/SKILL.md` prints `1`.
- Resolution reference: `docs(skills): cover a scope-check flag with and without the sentence`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024221665

### F6 - Nothing on issue #3339 says that the trial has ended

- PR number: 3340
- Source review ID: 6468743906
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024140432
- Concern: An agent that reads that the flag ends the trial can skip the evidence comment, and an agent on another pull request cannot learn that the trial is over.
- Solution: The trial runs until a comment on issue #3339 says that it has ended. The comment is written also for a failure, and then says so.
- Current-tree verification: The comments on the issue are gone since F9: `grep -c 'has ended' .claude/skills/process-pr-review/SKILL.md` prints `0`.
- Resolution reference: `docs(skills): look for passing runs of the trial and announce its end`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024221963

### F7 - Nothing prompts the agent to look for a passing run

- PR number: 3340
- Source review ID: 6468743906
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024140446
- Concern: A clean run can leave only the summary comment, which CodeRabbit edits in place, and the poller compares creation times. No step or checklist item mentions the evidence.
- Solution: The agent reads the summary comment before each push and before it reports the pull request as ready. A checklist item asks for it, and the saved comment says whether the description had the sentence.
- Current-tree verification: The step is gone since F9: T2 finds a passing run in the edit history. Read the item "Evidence of a run" in `docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md`.
- Resolution reference: `docs(skills): look for passing runs of the trial and announce its end`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024222412

### F8 - The removal after a failure covers only the sentence

- PR number: 3340
- Source review ID: 6468743906
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024140457
- Concern: The skill now also has text about a flag, about the evidence and a checklist item that depend on the sentence, and Option A still needs the instruction to keep the file.
- Solution: T2 names what is removed at the end of the trial, what is also removed after a failure, and that the instruction to keep the file and answer `NO_ACTION` stays. The scope, the commit point, AC2 and the risk follow it.
- Current-tree verification: Read row T2 of the implementation plan in `docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md`.
- Resolution reference: `docs(issues): name what leaves the skill when the trial ends`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024222769

### F9 - Nobody announces the end of the trial after three passes

- PR number: 3340
- Source review ID: 6469209138
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024454953
- Concern: The trial runs until a comment on issue #3339 says that it has ended, but that comment is asked for only after a failure. Any account could write it.
- Solution: Fixed by removal: GitHub keeps every version of the summary comment, so T2 collects the evidence afterwards. The trial paragraph, its checklist item and the comments on issue #3339 are gone. No agent on another pull request has to know whether the trial runs: it answers a flag the same way, and tells the maintainer when the sentence was there.
- Current-tree verification: `grep -c 'has ended' .claude/skills/process-pr-review/SKILL.md` prints `0`.
- Resolution reference: `docs(skills): take the evidence of the trial from the edit history of the comment`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024519528

### F10 - A comment is asked for after every run, although few runs can count

- PR number: 3340
- Source review ID: 6469209138
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024454964
- Concern: The counting rules use at most one run for each pull request, and the same result can be posted twice.
- Solution: Fixed by removal: GitHub keeps every version of the summary comment, so T2 collects the evidence afterwards. The trial paragraph, its checklist item and the comments on issue #3339 are gone. No comment is asked for.
- Current-tree verification: `grep -c 'comment on the issue' .claude/skills/process-pr-review/SKILL.md` prints `0`.
- Resolution reference: `docs(skills): take the evidence of the trial from the edit history of the comment`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024519963

### F11 - The pull request description does not mention the comments on issue #3339

- PR number: 3340
- Source review ID: 6469209138
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024454976
- Concern: The step came after the maintainer's confirmation that decision 6 records, and the description, which the merge tool copies, does not name it.
- Solution: Fixed by removal: GitHub keeps every version of the summary comment, so T2 collects the evidence afterwards. The trial paragraph, its checklist item and the comments on issue #3339 are gone. The description no longer says that the skill names who saves the evidence, and says where T2 reads it.
- Current-tree verification: Read the Changes section of the pull request description.
- Resolution reference: `docs(skills): take the evidence of the trial from the edit history of the comment`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024520326

### F12 - After three passes, the removal leaves the trial wording in the skill

- PR number: 3340
- Source review ID: 6469209138
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024454982
- Concern: The words about the trial stay in the paragraph that introduces the sentence, the text that reports a later flag to the maintainer would be removed, and the options table still says that only the sentence has to go.
- Solution: T2 names the words that go after three passes and says that the agent still tells the maintainer about a flag. The options table says that the text T1 added has to go.
- Current-tree verification: `grep -c 'After three passes, remove only the words' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): say what leaves the skill after three passes`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024520761

### F13 - A new follow-up pushes its record before its pull request exists

- PR number: 3340
- Source review ID: 6469432229
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024627531
- Concern: The first commit of a post-merge follow-up holds the audit record, and the branch is pushed before the pull request can be created, so its description cannot be edited before that push.
- Solution: The skill says to open such a follow-up with the sentence in its description. The rule to add the sentence before the next push now names an open pull request.
- Current-tree verification: `grep -c 'its record is pushed before it is opened' .claude/skills/process-pr-review/SKILL.md` prints `1`.
- Resolution reference: `docs(skills): open a post-merge follow-up with the audit-record sentence`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5024896741

### F14 - Nobody is told when to look for passing runs

- PR number: 3340
- Source review ID: 6474968479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5029121229
- Concern: A failure is reported to the maintainer, but a pass has no signal, and no event or date says when to collect the evidence.
- Solution: The counting rules say when to look: when three pull requests opened after T1 merged, each with a closing keyword and an audit record, have merged, or on 2027-01-31, whichever comes first. They also say where to find those pull requests and what to do if the trial has not ended by then. T2 points to that rule.
- Current-tree verification: `grep -c 'When to look for passing runs' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): say when to look for passing runs of the trial`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5031225926

### F15 - The edit history shows that the failed run on pull request 3275 read the added sentence

- PR number: 3340
- Source review ID: 6474968479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5029121235
- Concern: The specification says that the repository does not show which text that run read, but the version of 18:23:53Z repeats the first wording and does not accept the workflow as a reason.
- Solution: Confirmed in the edit history. The section about that trial says what the run read, that the new sentence gives the same reason and can fail in the same way, and in which two points it differs. The risk says so too.
- Current-tree verification: `grep -c 'That run read the added sentence' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`. The version is in the `userContentEdits` of the CodeRabbit summary comment on pull request 3275.
- Resolution reference: `docs(issues): record what the failed scope check of PR 3275 read`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5031226315

### F16 - After a failure, part of the kept paragraph still talks about the removed sentence

- PR number: 3340
- Source review ID: 6474968479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5029121242
- Concern: Followed literally, T2 keeps the text about a description with or without the sentence, without the sentence it refers to.
- Solution: T2 also removes that part of the flag paragraph after a failure, and names what stays: keep the file, give the flag its own row, answer `NO_ACTION`, and the rule for findings about what the record says.
- Current-tree verification: `grep -c 'the part of the flag paragraph' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): say which part of the flag paragraph goes after a failure`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5031226724

### F17 - A follow-up now opens with a record, but the scope says that no pull request does

- PR number: 3340
- Source review ID: 6474968479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5029121250
- Concern: The skill says that a follow-up after a merge opens with its record, so the reason given for not using `open-pull-request` is no longer exact.
- Solution: The scope item names that follow-up as the only pull request that opens with a record, and says that `process-pr-review` covers it.
- Current-tree verification: `grep -c 'only a follow-up after a merge, or a pull request that replaces another, opens with a record' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`. F21 added the replacement.
- Resolution reference: `docs(issues): name the follow-up that opens with an audit record`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5031227134

### F18 - Discover qualifying runs on unmerged pull requests

- PR number: 3340
- Source review ID: 6477591929
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5031258892
- Concern: A run does not require its pull request to merge, but the folders in `docs/pr-reviews/` show only merged ones, so T2 can miss a run.
- Solution: T2 now lists every pull request opened after T1 merged, in any state, and looks for the record in its changed files. A pull request closed without merging also counts for the time to look.
- Current-tree verification: `grep -c 'So do not rely on those folders' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`. F19 later replaced the list of pull requests with a search.
- Resolution reference: `docs(issues): look for trial runs on unmerged pull requests too`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5035774203

### F19 - Search the descriptions for the sentence instead of listing every pull request

- PR number: 3340
- Source review ID: 6484250672
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036461137
- Concern: The rule is correct, but it means checking the changed files of roughly 300 pull requests.
- Solution: T2 now searches the descriptions, in any state, for the fixed part of the sentence and checks the conditions of a run on each result. The text says that a sentence removed later is missed.
- Current-tree verification: `grep -c 'search the descriptions, in' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`. The search, run without the date, returned pull requests 3305 and 3340.
- Resolution reference: `docs(issues): find the trial runs by searching the descriptions`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036793593

### F20 - After the merge, version 1.14 names two different texts

- PR number: 3340
- Source review ID: 6484250672
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036461151
- Concern: `develop` raised the skill from 1.13 to 1.14 with another change, and both sides made the same edit to the line, so the merge is clean but the number is not unique.
- Solution: `develop` is merged into the branch and the skill has version 1.15. A progress-log entry corrects the version that the specification names.
- Current-tree verification: `grep -c 'version: "1.15"' .claude/skills/process-pr-review/SKILL.md` prints `1`.
- Resolution reference: `docs(skills): give process-pr-review its own version after merging develop`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036793931

### F21 - A pull request that replaces another can also open with a record

- PR number: 3340
- Source review ID: 6484250672
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036461177
- Concern: Pull request 2389 replaced 2383 and brought its record with it, so a follow-up after a merge is not the only case.
- Solution: The scope item names both kinds of pull request and says that `process-pr-review` covers both.
- Current-tree verification: `grep -c 'or a pull request that replaces another' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): name the replacement that opens with an audit record`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036794256

### F22 - `related-pr` is still empty

- PR number: 3340
- Source review ID: 6484250672
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036461196
- Concern: `open-pull-request` on `develop` now asks for the number of the pull request in the specification.
- Solution: The field names this pull request.
- Current-tree verification: `grep -c 'related-pr: 3340' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): record the pull request and the skill version of issue #3339`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5036794674

### F23 - The list of reviews without a finding leaves out review 6483440274

- PR number: 3340
- Source review ID: 6485407687
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5037369544
- Concern: The review holds only the reply 5035787377 and asks for no change, so it needs no row, but the paragraph does not account for it.
- Solution: The paragraph that introduces the findings now names the review, with the reason why it has no row.
- Current-tree verification: `grep -c '^F1 to F4 come from.*review 6483440274 by' docs/pr-reviews/pr-3340-review/PR-REVIEW.md` prints `1`. The pattern is anchored to the start of the paragraph, so it does not count this line.
- Resolution reference: `docs(pr-reviews): record review round 8 of PR 3340`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5038562436

## Processing Log

- 2026-12-22 21:01 UTC - Claude Code (Opus 5.6). Started audit. Round 1: review 6468313403, findings F1 to F4, all valid; the fixes are committed and not yet pushed.
- 2026-12-22 21:05 UTC - Claude Code (Opus 5.6). Added the sentence about this record to the pull request description, then pushed the round 1 fixes. Replied on the four threads, resolved them and recorded the reply URLs.
- 2026-12-22 21:30 UTC - Claude Code (Opus 5.6). Round 2: review 6468743906, findings F5 to F8, all valid; the fixes are committed and not yet pushed. The verifications of F1 and F3 were updated, because this round rewrote the text they quoted.
- 2026-12-22 21:33 UTC - Claude Code (Opus 5.6). Pushed the round 2 fixes, replied on the four threads, resolved them and recorded the reply URLs.
- 2026-12-22 21:58 UTC - Claude Code (Opus 5.6). Round 3: review 6469209138, findings F9 to F12, all valid; the fixes are committed and not yet pushed. F9 to F11 are fixed by removing the trial paragraph that F3, F6 and F7 had added, so the verifications of F1, F3, F6 and F7 were updated.
- 2026-12-22 22:01 UTC - Claude Code (Opus 5.6). Edited the pull request description, pushed the round 3 fixes, replied on the four threads, resolved them and recorded the reply URLs.
- 2026-12-22 22:34 UTC - Claude Code (Opus 5.6). Round 4: review 6469432229 by `coderabbitai[bot]`, finding F13, valid; the fix is committed and not yet pushed.
- 2026-12-22 22:37 UTC - Claude Code (Opus 5.6). Pushed the round 4 fix, replied on the thread of F13, resolved it and recorded the reply URL.
- 2026-12-23 10:32 UTC - Claude Code (Opus 5.6). Round 5: review 6474968479, findings F14 to F17, all valid. The maintainer chose in the session chat to fix them now instead of with T2. The fixes are committed and not yet pushed.
- 2026-12-23 10:36 UTC - Claude Code (Opus 5.6). Edited the pull request description, pushed the round 5 fixes, replied on the four threads, resolved them and recorded the reply URLs.
- 2026-12-23 16:52 UTC - Claude Code (Opus 5.6). Round 6: review 6477591929 by `coderabbitai[bot]`, finding F18, valid. This is one round over the limit of five; the maintainer asked for it in the session chat, knowing that it makes the ACK of the previous head stale. The fix is committed and not yet pushed.
- 2026-12-23 16:55 UTC - Claude Code (Opus 5.6). Pushed the round 6 fix, replied on the thread of F18, resolved it and recorded the reply URL.
- 2026-12-23 18:17 UTC - Claude Code (Opus 5.6). Round 7: review 6484250672, findings F19 to F22, all valid. The maintainer asked for this round in the session chat, knowing that it makes the ACKs of the previous head stale. Merged `develop` first, because the version of the skill changed on both sides. The fixes are committed and not yet pushed. The verifications of F17 and F18 were updated, because this round rewrote the text they quoted.
- 2026-12-23 18:21 UTC - Claude Code (Opus 5.6). Edited the pull request description, pushed the round 7 fixes, replied on the four threads, ran the validator, resolved the threads and recorded the reply URLs.
- 2026-12-23 20:58 UTC - Claude Code (Opus 5.6). Round 8: review 6485407687, finding F23, valid. A first reply on the thread proposed to leave the fix for the pull request of T2; the maintainer then approved this round in the session chat, knowing that it makes the ACKs of the previous head stale. The fix is committed and not yet pushed.
- 2026-12-23 21:01 UTC - Claude Code (Opus 5.6). Pushed the round 8 fix, replied on the thread, ran the validator, resolved the thread and recorded the reply URL.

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
