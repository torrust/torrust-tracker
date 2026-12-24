---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3324 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3324.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: review 6484627859 by `da2ce7` was submitted on 2026-12-23 at 18:16 UTC and was unprocessed when the pull request merged at 18:29 UTC. Before the merge the author asked the maintainer in the session chat: "Merge PR 3324 now and leave Cameron's four nits for the SI-2 document work?", and proposed to record them in this audit after the merge as follow-ups. The maintainer answered: "Yes, leave them". Disposition: the existing issue #3323 owns the four points, in its task T3, and this audit records them in a follow-up pull request. Given in the session chat on 2026-12-23; recorded here on 2026-12-23 18:30 UTC.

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

F1 comes from the body of review 6464205682 by `coderabbitai[bot]`. That review has no inline thread. F2 to F4 come from the inline threads of review 6464660364 by `da2ce7`, an approval at the head it reviewed. Its body has one more suggestion, for after the merge: point the issue bodies to the specifications in `open/`. It asks for no change in this pull request. F5 comes from the inline thread of review 6465288664 by `coderabbitai[bot]`, and F6 and F7 from its body. F8 comes from the inline thread of review 6465530089 by `coderabbitai[bot]`, and F9 and F10 from its body. F8 and F10 correct the rule added for F5. F11 to F15 come from the inline threads of review 6466304061 by `da2ce7`, an approval at the head it reviewed, and F16 and F17 from its body. F18 and F19 come from the inline threads of review 6466612971 by `coderabbitai[bot]`, and F20 from its body. F21 to F23 come from the inline threads of review 6467127364 by `da2ce7`, an approval at the head it reviewed; its body has no separate request. F24 to F26 come from the inline threads of review 6468016440 by `da2ce7`, also an approval; its body has no separate request. F27 to F30 come from the inline threads of review 6475445232 by `da2ce7`, an approval as well; its body has no separate request. F31 to F34 come from the body of review 6476628845 by `da2ce7`, an approval with no inline thread. F35 to F38 come from the body of review 6484627859 by `da2ce7`, an approval with no inline thread, submitted on 2026-12-23 at 18:16 UTC, 13 minutes before the merge. They were recorded after the merge.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3324-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3324-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3324-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3324-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3324-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3324-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F7 | review-finding:pr-3324-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3324-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3324-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3324-f10 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3324-f11 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3324-f12 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3324-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3324-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3324-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3324-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3324-f17 | da2ce7 | Suggestion | documentation | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F18 | review-finding:pr-3324-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3324-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3324-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3324-f21 | da2ce7 | Minor | correctness | RE_RAISE_OF:F20 | FIXED | RESOLVED |
| F22 | review-finding:pr-3324-f22 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3324-f23 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3324-f24 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3324-f25 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3324-f26 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3324-f27 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3324-f28 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3324-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3324-f30 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3324-f31 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F32 | review-finding:pr-3324-f32 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F33 | review-finding:pr-3324-f33 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F34 | review-finding:pr-3324-f34 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F35 | review-finding:pr-3324-f35 | da2ce7 | Nit | correctness | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F36 | review-finding:pr-3324-f36 | da2ce7 | Nit | documentation | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F37 | review-finding:pr-3324-f37 | da2ce7 | Nit | correctness | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F38 | review-finding:pr-3324-f38 | da2ce7 | Nit | documentation | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |

## Finding Details

### F1 - The author ticked an acceptance criterion of the EPIC

- PR number: 3324
- Source review ID: 6464205682
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6464205682
- Concern: The criterion "All required subissues are created and linked." was ticked by the author of the change, but only a reviewer ticks a criterion after verifying it.
- Solution: Unticked the criterion and recorded the correction in the progress log. The workflow checkpoints stay ticked, because they are not acceptance criteria.
- Current-tree verification: Read the rule in `.claude/skills/commit-changes/SKILL.md`. Searched the three specifications for ticked boxes from the heading `## Acceptance Criteria` to the end of each file: none.
- Resolution reference: docs(issues): leave the EPIC 3321 criterion for a reviewer to tick
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7959162430

### F2 - Two outcomes of the SI-1 experiment leave AC2 without an answer

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857899
- Concern: E7 and E8 read only the Always bypass mode, so a sufficient pull-request-only bypass would be reported as wider than needed. AC2 has no branch for a block that is not reproduced in E2.
- Solution: E7 and E8 use the narrowest mode that worked in E5 or E6. AC2 also accepts that the block was not reproduced, with the difference named.
- Current-tree verification: Read the scenario table and AC2 in the SI-1 specification after the change.
- Resolution reference: docs(issues): cover two more outcomes of the SI-1 experiment
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020947975

### F3 - The SI-2 note leaves out the wait for Q4

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857915
- Concern: The subissues table says that everything except the merge step can start at once, but steps 7 to 10 wait for the answer to Q4.
- Solution: The note said that steps 1 to 6 can start at once and that steps 7 to 10 wait for Q4. The later commit "docs(issues): record the maintainer's answer to Q4 of SI-2" changed the note again, because the maintainer answered Q4 on 2026-12-22.
- Current-tree verification: At the time of the fix, compared the note with the task table of the SI-2 specification: T3 depended on T1, which was open until Q4 was answered. In the current tree T1 is `DONE`, and the note reads "Only its merge step depends on SI-1. Q4 is answered, so every other step can start at once".
- Resolution reference: docs(issues): say in EPIC 3321 which SI-2 steps wait for Q4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020948412

### F4 - The log entries do not say where the instruction was given

- PR number: 3324
- Source review ID: 6464660364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020857923
- Concern: Policy 9 of the root `AGENTS.md` asks for the date and the place of an instruction given in a session. The entries in SI-1 and SI-2 give only the date.
- Solution: Appended an entry to each file that names the authoring session. The earlier entries are unchanged.
- Current-tree verification: Read the progress-log entry of 17:05 UTC that names the authoring session, in both specifications.
- Resolution reference: docs(issues): record where the SI-1 and SI-2 instruction was given
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5020948864

### F5 - E7 and E8 are undefined when neither E5 nor E6 works

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021377430
- Concern: E7 and E8 use the narrowest mode that worked in E5 or E6. If both fail, no mode qualifies and the two scenarios have no configuration.
- Solution: If neither shows the button, E7 is skipped and the evidence records that no tested bypass works. E8 is read without a bypass, one rule removed at a time, for option D.
- Current-tree verification: Read the paragraph after the scenario table in the SI-1 specification.
- Resolution reference: docs(issues): define E7 and E8 of SI-1 when no bypass mode works
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021477262

### F6 - The interim Q4 rule cannot be found from the canonical document

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465288664
- Concern: `SECURITY.md` leads only to `docs/security/vulnerability-remediation.md`, which still states the old rule and does not point to decision Q4.
- Solution: Not changed here, because this pull request contains only specifications. The commit "docs(issues): plan a pointer to decision Q4 in T2 of SI-2" adds the note to task T2 of issue #3323. Until then a reader of the document follows the stricter rule.
- Current-tree verification: Read the T2 row of the SI-2 specification, and confirmed with `git diff --stat torrust/develop...HEAD` that the pull request changes only files under `docs/issues/` and `docs/pr-reviews/`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582

### F7 - The verification of F3 describes the tree before Q4 was answered

- PR number: 3324
- Source review ID: 6465288664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465288664
- Concern: After the maintainer answered Q4, the EPIC note no longer says that steps 7 to 10 wait, but the entry of F3 still says so.
- Solution: The entry of F3 keeps what was verified at the time of its fix and adds the current state.
- Current-tree verification: Read the entry of F3 in this record and the SI-2 row of the EPIC's subissues table.
- Resolution reference: docs(pr-reviews): describe the current tree in finding F3 of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961435582

### F8 - A bypass mode added next to E5 is not counted

- PR number: 3324
- Source review ID: 6465530089
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021576262
- Concern: The experiment allows another bypass mode as a scenario next to E5. If only that mode works, the rule added for F5 records that no tested bypass works and skips E7.
- Solution: E7 and E8 use the narrowest tested mode that worked, and the rule applies when no tested mode shows the button.
- Current-tree verification: Read the E7 and E8 rows and the two paragraphs after the scenario table in the SI-1 specification.
- Resolution reference: docs(issues): count every tested bypass mode in E7 and E8 of SI-1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5021704986

### F9 - The plan does not say whether E3 to E8 run when E2 reproduces nothing

- PR number: 3324
- Source review ID: 6465530089
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465530089
- Concern: The scenario table says to stop when E2 does not reproduce the block, T2 is done when the difference is explained, and T3 then runs E3 to E8. AC2 accepts a block that is not reproduced. Both stopping and continuing are allowed.
- Solution: T2 removes a difference that can be removed and repeats E2. T3 records E3 to E8 as not needed when E2 never reproduced the block.
- Current-tree verification: Read the T2 and T3 rows of the SI-1 specification.
- Resolution reference: docs(issues): say in SI-1 what follows an E2 that reproduces nothing
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961998100

### F10 - The fallback reads E8 without its E3 condition

- PR number: 3324
- Source review ID: 6465530089
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6465530089
- Concern: The E8 row splits 87085 only if E3 shows that it blocks, but the rule added for F5 said that E8 is still read when no bypass works.
- Solution: The rule reads E8 only if E3 shows that 87085 blocks.
- Current-tree verification: Read the paragraph after the scenario table in the SI-1 specification.
- Resolution reference: docs(issues): keep the E3 condition of E8 when no bypass works in SI-1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7961998100

### F11 - The interim rule does not say what happens to the old rule's conditions

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022146581
- Concern: The existing rule allows a public pull request as disclosure only when the maintainers judge the added risk negligible and the reporter agrees. Q4 mentions neither, so a maintainer cannot tell whether the reporter must agree first.
- Solution: Asked the maintainer, who decided on 2026-12-22 in the authoring session: for an exploitable finding under Q4 the decision for the case replaces the risk judgment, and the reporter is told beforehand and can object, but need not agree. The specification records it and T3 writes the rule this way.
- Current-tree verification: Read the paragraph after the Q4 table in the SI-2 specification and lines 84 to 90 of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): say which conditions of the old rule apply with Q4 in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022292858

### F12 - Two rare outcomes of the SI-1 experiment have no instruction

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022146590
- Concern: Nothing says to stop when E1 shows no button without rulesets. When no bypass works and 87085 blocks only together with other rulesets, E8 is not read, although option D needs it.
- Solution: T2 stops after such an E1 and T3 records E3 to E8 as not needed. E8 is read when 87085 blocks alone or together with other rulesets, with those rulesets active, and its row says the same.
- Current-tree verification: Read the E8 row, the paragraph after the scenario table and the T2 and T3 rows of the SI-1 specification.
- Resolution reference: docs(issues): cover a failing E1 and a joint block of 87085 in SI-1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022293215

### F13 - AC2 of SI-1 says "no tested configuration" when only the bypasses fail

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022146599
- Concern: The configuration without rulesets may allow the merge, so the phrase is too wide.
- Solution: AC2 says that no tested bypass allows it.
- Current-tree verification: Read AC2 in the SI-1 specification.
- Resolution reference: docs(issues): narrow AC2 of SI-1 to the tested bypasses
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022293631

### F14 - No task owns the ADR that Q4 may need

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022146608
- Concern: Q4 changes the disclosure rule and was chosen over an alternative, but the specification names no ADR and no task for it.
- Solution: The section on architectural decisions names the ADR, and T3 and its commit point own it.
- Current-tree verification: Read the section on architectural decisions, the T3 row and its commit point in the SI-2 specification.
- Resolution reference: docs(issues): plan the ADR for the Q4 rule change in T3 of SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022294065

### F15 - The verification of F4 is overtaken by later log entries

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022146618
- Concern: The entry that says where the instruction was given is no longer the last one in either specification.
- Solution: The verification names the entry of 17:05 UTC.
- Current-tree verification: Read the entry of F4 in this record.
- Resolution reference: docs(pr-reviews): name the log entry in finding F4 of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022294467

### F16 - Two sentences of the description are out of date

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6466304061
- Concern: The description calls the commit that records Q4 the last one, and says that E7 and E8 choose only among the modes of E5 and E6. The merge commit copies this text.
- Solution: Edited the description before any other change of this round, so it needed no push.
- Current-tree verification: Read the description with `gh-bot api repos/torrust/torrust-tracker/pulls/3324 --jq .body`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7963523008
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7963523008

### F17 - One line on #3323 could state the Q4 decision

- PR number: 3324
- Source review ID: 6466304061
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6466304061
- Concern: The maintainer's `ACK` does not mention Q4, so nothing on GitHub states the decision in the maintainer's words.
- Solution: No comment was posted. The description of #3323 states the decision with its date, the specification is its source, and a comment by the maintainer is the maintainer's to write. The maintainer was told of the suggestion.
- Current-tree verification: Read the description of #3323 with `gh-bot api repos/torrust/torrust-tracker/issues/3323 --jq .body`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7963523008
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7963523008

### F18 - "A low-severity finding" can also be exploitable

- PR number: 3324
- Source review ID: 6466612971
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022405451
- Concern: The paragraph waives the reporter's agreement for an exploitable finding and keeps it for a low-severity finding. A finding can be both.
- Solution: The conditions stay for a low-severity hardening gap with no demonstrated exploit, the words of the document.
- Current-tree verification: Read the paragraph on the two conditions in the SI-2 specification and lines 87 to 90 of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): name the low-severity hardening gaps in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023246825

### F19 - A stop after E1 meets neither AC1 nor AC2 of SI-1

- PR number: 3324
- Source review ID: 6466612971
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022405440
- Concern: After the stop added for F12, E3 to E8 do not run, so no branch of AC1 or AC2 can be true, and no status is defined for that outcome.
- Solution: The evidence records the result, T2 is set to `BLOCKED`, AC1 and AC2 stay open with that reason, and the maintainer decides how the issue goes on. T3 waits for that decision.
- Current-tree verification: Read the T2 and T3 rows of the SI-1 specification.
- Resolution reference: docs(issues): say what a stop after E1 means for the SI-1 criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023247181

### F20 - T3 does not rewrite the confidentiality boundary

- PR number: 3324
- Source review ID: 6466612971
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6466612971
- Concern: The confidentiality boundary of the document also keeps a report confidential until the reporter agrees. T3 names only the rule on disclosure paths, so the finished document would state both.
- Solution: The background names the boundary as the second rule that Q4 changes, T3 rewrites both, and the separate consent for the reporter's name and original report stays.
- Current-tree verification: Read the background, the T3 row and its commit point in the SI-2 specification, and lines 20 to 22 and 32 to 33 of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): plan the change of the confidentiality boundary in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-7965935946

### F21 - The confidentiality rule also asks for the reporter's agreement

- PR number: 3324
- Source review ID: 6467127364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022827567
- Concern: The same concern as F20, raised on the sentence of the background that says the confidentiality rules stay. It also asks that the ADR cover the reporter's part.
- Solution: The change made for F20. The entry on the ADR also names the reporter's part.
- Current-tree verification: Read the background and the section on architectural decisions in the SI-2 specification.
- Resolution reference: docs(issues): plan the change of the confidentiality boundary in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023247544

### F22 - "Can object" has no procedure

- PR number: 3324
- Source review ID: 6467127364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022827583
- Concern: The text does not say who tells the reporter, how long before publication, what happens after an objection, or where it is recorded.
- Solution: Asked the maintainer, who decided on 2026-12-22 in the authoring session: the maintainer who owns the case tells the reporter before publishing and names a time to answer, set for the case, weighs an objection and decides, and records the objection and the answer in the private case record. Step 7 and the new AC8 carry it.
- Current-tree verification: Read the paragraph on how the reporter objects, step 7 and AC8 in the SI-2 specification.
- Resolution reference: docs(issues): record how a reporter objects under Q4 in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023247886

### F23 - The new rule can apply while the published text still promises agreement

- PR number: 3324
- Source review ID: 6467127364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5022827594
- Concern: A case that arrives before T3 follows Q4, so the reporter need not agree, while the document a reporter reads today says the opposite.
- Solution: Asked the maintainer, who decided on 2026-12-22 in the authoring session: the rule without the reporter's agreement covers only reports received after the published document states it. The sentence on earlier cases, the note of T2 and the EPIC say that an earlier report still needs the agreement.
- Current-tree verification: Read the two paragraphs after the Q4 table and the T2 row in the SI-2 specification, and the sentence on a real case in the EPIC's delivery strategy.
- Resolution reference: docs(issues): limit the Q4 reporter rule to later reports
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023248250

### F24 - The procedure does not say that publication waits for the reporter

- PR number: 3324
- Source review ID: 6468016440
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023556467
- Concern: "Before publishing" can be read as the advisory, while the fallback makes the finding public when the pull request opens. Nothing says that the maintainer waits for the answer or the end of the named time, what silence means, or that the reporter hears the answer to an objection.
- Solution: Asked the maintainer, who decided on 2026-12-23 in the authoring session: the reporter is told through their preferred channel before anything becomes public, the pull request of the fallback included; nothing becomes public until the reporter answers or the named time ends; silence after that time counts as no objection; and the reporter is told the answer.
- Current-tree verification: Read the paragraph on how the reporter objects in the SI-2 specification.
- Resolution reference: docs(issues): say what waits for the reporter's answer in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029050419

### F25 - The plan does not say what the confidentiality boundary asks after a release

- PR number: 3324
- Source review ID: 6468016440
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023556481
- Concern: The boundary asks for the reporter's agreement to every disclosure. The decision dropped it only for an exploitable finding that becomes public before a release, so the usual path would keep it and the exceptional one would not.
- Solution: Asked the maintainer, who decided on 2026-12-23 in the authoring session: an advisory published after a release does not need the reporter's agreement either, for the same reports, and the reporter is told the date beforehand where practical. T3 rewrites the boundary this way and brings the step on release and disclosure in line with it. AC8 covers it.
- Current-tree verification: Read the paragraph on the reporter's part after a release, the T3 row and AC8 in the SI-2 specification, and the step on release and disclosure of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): say what the boundary asks after a release in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029050643

### F26 - "Received" has no recorded moment

- PR number: 3324
- Source review ID: 6468016440
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5023556493
- Concern: A report can be sent, received and acknowledged on different days, so the report's side of the rule had no date that anyone can check.
- Solution: Asked the maintainer, who decided on 2026-12-23 in the authoring session: the intake date in the private case record is the date of a report, and the old rule applies when it is the day of the merge of the pull request of T3 or earlier.
- Current-tree verification: Read the paragraph on which reports the rule covers in the SI-2 specification, and the list of the private case record in `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): name the date that counts for a report in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029050908

### F27 - "The agreed moment" belongs to the path that keeps the reporter's agreement

- PR number: 3324
- Source review ID: 6475445232
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029512738
- Concern: The phrase is about disclosure by a public pull request for a low-severity hardening gap, a path that keeps the reporter's agreement. The paragraph added for F25 told T3 to bring it in line with a rule that needs none.
- Solution: T3 keeps the phrase for that path, changes only the sentence on coordinating the date for an advisory after a release, and the new text of the boundary keeps the agreement for the low-severity path.
- Current-tree verification: Read the paragraph on the reporter's part after a release in the SI-2 specification and the step on release and disclosure of `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(issues): keep the agreed moment for the low-severity path in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5030244599

### F28 - The time to answer has no lower limit and leaves no record

- PR number: 3324
- Source review ID: 6475445232
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029512745
- Concern: Silence counts as no objection when the time ends, but the text gives no shortest time and the case record does not hold when the reporter was told or which time was named. No moment is given for telling the reporter the answer.
- Solution: Asked the maintainer, who decided on 2026-12-23 in the authoring session: no fixed shortest time; the private case record holds when the reporter was told, the time named and, when it is short, the reason; the reporter is told the answer before anything becomes public.
- Current-tree verification: Read the paragraph on how the reporter objects in the SI-2 specification.
- Resolution reference: docs(issues): record the time given to the reporter in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5030244928

### F29 - "Two that decision Q4 changes" is no longer the full list

- PR number: 3324
- Source review ID: 6475445232
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029512756
- Concern: The decision on advisories after a release stands beside Q4 and also changes the step on release and disclosure. The background, the ADR entry and the commit point of T3 named only two rules and only Q4.
- Solution: The three places name the decision of 2026-12-23 and the step. One ADR records both decisions.
- Current-tree verification: Read the background, the section on architectural decisions and the commit points in the SI-2 specification.
- Resolution reference: docs(issues): name the decision on advisories after a release in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5030245265

### F30 - A report that arrives on the day the document changes

- PR number: 3324
- Source review ID: 6475445232
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5029512764
- Concern: The EPIC asked for the agreement when the report was received before the document states the new rule, while SI-2 uses the intake date and includes the day of the change.
- Solution: The sentence of the EPIC uses the intake date and the same day.
- Current-tree verification: Read the sentence on a real case in the EPIC's delivery strategy and the paragraph on which reports the rule covers in the SI-2 specification.
- Resolution reference: docs(issues): use the intake date in the EPIC's rule for a real case
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#discussion_r5030245612

### F31 - The added case record items do not reach the document's list

- PR number: 3324
- Source review ID: 6476628845
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6476628845
- Concern: The specification puts more into the private case record, but neither T3 nor AC8 carries it to the document's list of the required private case record.
- Solution: T3 adds it to that list, and AC8 asks for it.
- Current-tree verification: Read the T3 row and AC8 in the SI-2 specification.
- Resolution reference: docs(issues): carry the reporter's record to the case record list in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8000353770

### F32 - Two steps of the contributor do not point to the rule on the reporter

- PR number: 3324
- Source review ID: 6476628845
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6476628845
- Concern: Step 3 ties the push to a public fork only to the decision on the path, and step 8 lets the contributor open the pull request when everything is ready. The contributor cannot see what the maintainer told the reporter.
- Solution: Both steps wait for the maintainer's confirmation that the reporter's part, described under decision Q4, is done.
- Current-tree verification: Read steps 3 and 8 in the SI-2 specification.
- Resolution reference: docs(issues): tie the contributor's public steps to the reporter in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8000353770

### F33 - The ADR entry gives no alternative for its second decision

- PR number: 3324
- Source review ID: 6476628845
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6476628845
- Concern: The entry names the rejected alternative for the first decision, but neither the alternative nor the reason for the decision on advisories after a release.
- Solution: The entry names the alternative, to keep the agreement after a release, and why it was rejected.
- Current-tree verification: Read the section on architectural decisions in the SI-2 specification.
- Resolution reference: docs(issues): name the rejected alternative of the second ADR decision
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8000353770

### F34 - A reason only "when it is short" needs a judgement

- PR number: 3324
- Source review ID: 6476628845
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6476628845
- Concern: Nobody is named who decides what a short time is. A reason recorded for every time would need no such judgement.
- Solution: Asked the maintainer, who decided on 2026-12-23 in the authoring session: the private case record holds the reason for every time to answer.
- Current-tree verification: Read the paragraph on how the reporter objects in the SI-2 specification.
- Resolution reference: docs(issues): record a reason for every time to answer in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8000353770

### F35 - "The reporter's part is done" differs by path

- PR number: 3324
- Source review ID: 6484627859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6484627859
- Concern: Steps 3 and 8 wait until the reporter's part is done. For a low-severity hardening gap and for a report with an earlier intake date that part is the reporter's agreement; for other exploitable findings it is the notice, the time to answer and the answer to an objection. "Done" could be read as "told" where agreement is needed.
- Solution: Left to the SI-2 document work, as the maintainer chose (see the Ownership section). The author placed it in T3 of issue #3323, and the SI-2 specification names this finding there. The steps will name both conditions.
- Current-tree verification: Read on `develop` after the merge: the text is unchanged, so the point is live. Steps 3 and 8 of the SI-2 specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939

### F36 - The case record list leaves out the objection and its answer

- PR number: 3324
- Source review ID: 6484627859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6484627859
- Concern: T3 and AC8 bring "what is recorded about telling the reporter" into the document's list. Read literally, that leaves out the objection and the answer to it, which the specification also records.
- Solution: Left to the SI-2 document work, as the maintainer chose (see the Ownership section). The author placed it in T3 of issue #3323, and the SI-2 specification names this finding there. The list will name them too.
- Current-tree verification: Read on `develop` after the merge: the text is unchanged, so the point is live. The T3 row and AC8 of the SI-2 specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939

### F37 - T2 says that it has no dependency on Q4

- PR number: 3324
- Source review ID: 6484627859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6484627859
- Concern: T2 writes step 3, which now points to the reporter's part under Q4, and the document gets that rule only with T3.
- Solution: Left to the SI-2 document work, as the maintainer chose (see the Ownership section). The author placed it in T3 of issue #3323, and the SI-2 specification names this finding there. The T2 row will be corrected.
- Current-tree verification: Read on `develop` after the merge: the text is unchanged, so the point is live. The T2 row of the SI-2 specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939

### F38 - The ADR entry does not say whose reasons it gives

- PR number: 3324
- Source review ID: 6484627859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3324#pullrequestreview-6484627859
- Concern: The entry gives two reasons for the decision on advisories after a release. The second, that a reporter could hold back the advisory, is in no earlier comment, and neither the log nor this record says that the maintainer gave it.
- Solution: Left to the SI-2 document work, as the maintainer chose (see the Ownership section). The author placed it in T3 of issue #3323, and the SI-2 specification names this finding there. That reason was the author's wording in the option the maintainer chose. The maintainer confirms or removes it before the ADR is written.
- Current-tree verification: Read on `develop` after the merge: the text is unchanged, so the point is live. The section on architectural decisions of the SI-2 specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3324#issuecomment-8004291939

## Processing Log

- 2026-12-22 16:36 UTC - Fixed F1 in a signed commit.
- 2026-12-22 16:39 UTC - Pushed the fix.
- 2026-12-22 16:39 UTC - Replied to review 6464205682 in the pull request conversation.
- 2026-12-22 16:39 UTC - Late start: created this record from the template sections after the reply to F1 was posted, not before it.
- 2026-12-22 17:05 UTC - Fixed F2 to F4 in three signed commits.
- 2026-12-22 17:08 UTC - Pushed the fixes.
- 2026-12-22 17:08 UTC - Replied to F2 to F4 on their threads.
- 2026-12-22 17:08 UTC - Resolved the three threads.
- 2026-12-22 17:43 UTC - Fixed F5 and F7 and planned the follow-up of F6, in three signed commits.
- 2026-12-22 17:46 UTC - Pushed them.
- 2026-12-22 17:46 UTC - Replied to F5 on its thread, and to F6 and F7 in the pull request conversation.
- 2026-12-22 17:46 UTC - Resolved the thread of F5.
- 2026-12-22 18:00 UTC - Fixed F8 to F10 in three signed commits.
- 2026-12-22 18:04 UTC - Pushed the fixes.
- 2026-12-22 18:04 UTC - Replied to F8 on its thread, and to F9 and F10 in the pull request conversation.
- 2026-12-22 18:04 UTC - Resolved the thread of F8.
- 2026-12-22 18:41 UTC - Edited the pull request description for F16.
- 2026-12-22 18:49 UTC - Fixed F11 to F15 in five signed commits, after the maintainer chose in the authoring session to fix them in this pull request and answered the question of F11.
- 2026-12-22 18:52 UTC - Pushed the fixes. The push makes the `ACK` comments of the maintainer and of da2ce7 on the previous head stale.
- 2026-12-22 18:52 UTC - Replied to F11 to F15 on their threads, and to F16 and F17 in the pull request conversation.
- 2026-12-22 18:52 UTC - Resolved the five threads.
- 2026-12-22 20:05 UTC - Fixed F18 to F23 in five signed commits. This is a sixth round of fixes: the maintainer chose in the authoring session to fix them in this pull request, and answered the questions of F22 and F23.
- 2026-12-22 20:08 UTC - Pushed the fixes. The push makes the `ACK` comments of the maintainer and of da2ce7 on the previous head stale.
- 2026-12-22 20:09 UTC - Replied to F18, F19 and F21 to F23 on their threads, and to F20 in the pull request conversation.
- 2026-12-22 20:09 UTC - Resolved the five threads.
- 2026-12-23 07:10 UTC - Fixed F24 to F26 in three signed commits. This is a seventh round of fixes: the maintainer chose in the authoring session to fix them in this pull request, and answered the three questions.
- 2026-12-23 07:13 UTC - Pushed the fixes. The push makes the `ACK` comments of the maintainer and of da2ce7 on the previous head stale.
- 2026-12-23 07:13 UTC - Replied to F24 to F26 on their threads.
- 2026-12-23 07:13 UTC - Resolved the three threads.
- 2026-12-23 09:08 UTC - Fixed F27 to F30 in four signed commits. This is an eighth round of fixes: the maintainer chose in the authoring session to fix them in this pull request, and answered the question of F28.
- 2026-12-23 09:12 UTC - Pushed the fixes. The push makes the `ACK` comments of the maintainer and of da2ce7 on the previous head stale.
- 2026-12-23 09:12 UTC - Replied to F27 to F30 on their threads.
- 2026-12-23 09:12 UTC - Resolved the four threads.
- 2026-12-23 16:28 UTC - Fixed F31 to F34 in four signed commits. This is a ninth round of fixes: the maintainer chose in the authoring session to fix them in this pull request, and answered the question of F34.
- 2026-12-23 16:31 UTC - Pushed the fixes. The push makes the `ACK` comments of the maintainer and of da2ce7 on the previous head stale.
- 2026-12-23 16:31 UTC - Replied to F31 to F34 in the pull request conversation.
- 2026-12-23 18:29 UTC - The pull request merged with review 6484627859 unprocessed.
- 2026-12-23 18:32 UTC - Recorded the maintainer's approval in the Ownership section and named F35 to F38 in T3 of the SI-2 specification, in two signed commits on a follow-up branch cut from `develop`.
- 2026-12-23 18:36 UTC - Opened the follow-up pull request and replied to F35 to F38 in the conversation of pull request #3324.
- 2026-12-23 19:13 UTC - Corrected two fields of F35 to F38 after the first review of pull request #3348: the maintainer chose the SI-2 document work and the author chose T3, and pull request #3348 settles none of the four, so it is no longer named as their follow-up. The T2 row of the SI-2 specification also names F35 and F37.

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
