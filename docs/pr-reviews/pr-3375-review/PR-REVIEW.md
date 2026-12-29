---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3375 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3375.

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
| F1 | review-finding:pr-3375-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3375-f2 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3375-f3 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3375-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3375-f5 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3375-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3375-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3375-f8 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The review checklist no longer clearly asks for the commands, output and logs of a bug row

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5060441722
- Concern: "The rows of a bug follow the next item" in the checklist of `review-task` can be read as taking the reproduction and the recheck out of the demand for commands, output, logs and conclusions, and the next item does not name what `fix-bug` requires for a `BLOCKED` row. Four scenario reports of the pull request point at the sentence.
- Solution: The sentence now says that the rows of a bug need the same record and that the next item says on which artifact each one runs and what a `BLOCKED` one needs. The next item names the attempted commands, the blocking constraint, the substitute evidence and the acceptance record. This is the wording that the reviewer proposed.
- Current-tree verification: `grep -n "need the same record" .claude/skills/review-task/SKILL.md` prints the checklist line, and the next item has "the attempted commands, the blocking constraint, the substitute evidence and the acceptance record".
- Resolution reference: docs(skills): [#3318] keep the evidence of a bug row in the review checklist
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5073022009

### F2 - Ask for the maintainer's own words when the acceptance was given outside GitHub

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5060441726
- Concern: For an acceptance given in a session, the record is the only trace, an agent may have written it, and all four fields can be filled by paraphrase. The reviewer suggests asking for the question and the answer, quoted, and notes that this adds to point 4 of the specification, so it is the maintainer's decision.
- Solution: The maintainer decided on 2026-12-28, in the session with the author's agent, to add it to this pull request; the specification records the question and the answer as D17. `fix-bug` ("Acceptance") asks for the question and the answer, both quoted, when the acceptance was given outside GitHub; the evidence template has a field for them; `review-task` does not pass a record that lacks them; point 4 and AC14 of the specification say the same. A third variant of scenario M4 exercises it, and a third round of the task review checked AC14.
- Current-tree verification: `grep -n "both quoted and not paraphrased" .claude/skills/fix-bug/SKILL.md` and `grep -n "Maintainer's words" docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` each print one line; `evidence/run-6/v4c.txt` in the issue folder has the result `REVIEW FAILED` for a record without the words.
- Resolution reference: docs(skills): [#3318] quote the maintainer's words for an acceptance given outside GitHub; docs(issues): [#3318] record the decision to quote the maintainer's words; docs(skills): [#3318] name the quoted question and answer in review-task
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5073022198

### F3 - `implement-task` asks for an acceptance whenever a step cannot show its result

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#pullrequestreview-6514333104
- Concern: Step 5 of `implement-task` asks for an acceptance "when either cannot show its result". A real run beside a seam test cannot show it and needs none.
- Solution: The step now asks for the acceptance "when the row of either is `BLOCKED`", as the reviewer proposed.
- Current-tree verification: `grep -n "when the row of either is" .claude/skills/implement-task/SKILL.md` prints the line of step 5.
- Resolution reference: docs(skills): [#3318] ask for the acceptance in implement-task only for a blocked row
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672

### F4 - The description lacks the sentence about the audit record

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#pullrequestreview-6514333104
- Concern: `process-pr-review` wants its sentence about the audit record in the description of the pull request that carries the record.
- Solution: The pull request carried the audit record of #3320 with its follow-up rows, and now also this record. The sentence, with the path of this record, was added to the description on 2026-12-28 at 10:42 UTC, before the push that adds this file.
- Current-tree verification: `gh-bot pr view 3375 --repo torrust/torrust-tracker --json body --jq .body` contains "The review audit `docs/pr-reviews/pr-3375-review/PR-REVIEW.md` is in scope of this pull request".
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672

### F5 - The follow-up rows of #3320 have commit subjects where a reply URL belongs

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#pullrequestreview-6514333104
- Concern: A `FOLLOW_UP` row takes a reply URL as its `Resolution reference`. Rows F30 to F36 of the audit record of #3320 had commit subjects.
- Solution: A consolidated reply for review 6475898195 was posted on #3320 (https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204). Rows F30 to F36 of that record now have its URL as their reference, F30 also the URL of its thread reply, and the commit subjects are in `Solution`.
- Current-tree verification: The audit validator for #3320 reports `"status": "ok"` with 36 rows; `grep -c "issuecomment-8147507204" docs/pr-reviews/pr-3320-review/PR-REVIEW.md` is 13.
- Resolution reference: docs(pr-reviews): [#3318] give the follow-up rows of pull request 3320 their reply
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672

### F6 - The evidence calls the fifth run the only one on the final text

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#pullrequestreview-6514333104
- Concern: After run 5 the branch was rebased, which brought the changes of #3349 to `create-issue` and `docs/templates/ISSUE.md`; five of the seven sessions read those files. No passage on the bug workflow changed.
- Solution: The evidence file says so in "Runs". The scenarios also ran a sixth time for the other findings of this review, on the files with those changes, and the file says that a later rebase can again change files that the sessions read.
- Current-tree verification: `grep -n "After run 5 the branch was rebased" docs/issues/open/3318-accept-infeasible-bug-evidence/manual-verification-evidence.md` prints one line.
- Resolution reference: docs(issues): [#3318] record the scenario run on the text with the quoted words
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672

### F7 - The description leaves out some of the wording that was not put to the maintainer

- PR number: 3375
- Source review ID: 6514333104
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#pullrequestreview-6514333104
- Concern: The "items added here" of the description named three items. The specification lists more for this pull request: the changes for the last review of #3320 and the wider point 2 from the task review.
- Solution: The description now lists the items in three groups: from the last review of #3320, from the first scenario run, and from the task review. It also names D17.
- Current-tree verification: The description of the pull request has the list under "Wording not put to the maintainer as a question"; compared by reading with the list in "Decisions" of the specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672

### F8 - The specification cites this audit record before it is on the branch

- PR number: 3375
- Source review ID: 6529310167
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5073042220
- Concern: On the head of round 1, the progress log and D17 of the specification cite this record and its findings F2 and F5, but the file was not on the branch yet. The reviewer rates it P2 and asks to add the record before the merge and to check the numbers.
- Solution: The record was already written and was pushed five minutes after the review, in the commit that adds it. F2 and F5 are the findings that the specification cites. No further change was needed.
- Current-tree verification: `git ls-files docs/pr-reviews/pr-3375-review/` prints the file, and `grep -n "^### F2 \|^### F5 "` on it prints the two headings that D17 and the progress log name.
- Resolution reference: docs(pr-reviews): [#3318] add the review audit of pull request 3375
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5077578714

## Processing Log

- 2026-12-28 10:47 UTC - Started audit. Review 6514333104 (`da2ce7`, approved, 2026-12-26 12:19:27 UTC) has two inline findings and four smaller points in its body, one of which holds two requests: F1 to F7. The maintainer asked on 2026-12-28 to correct them in this pull request and decided F2 (D17 of the specification). Reviews without a finding: Greptile reviewed two heads and reported no issue; CodeRabbit reached its review limit and did not review. Review 6510115255 of `claude[bot]` is not processed in this record, on the maintainer's instruction to the author.
- 2026-12-28 10:50 UTC - Round 1: eight commits were made on 2026-12-28 from 10:33 to 10:45 UTC (commit times) and pushed: four to the skills and the evidence template, one to the audit record of #3320, and three to the specification and its evidence, among them the sixth scenario run and a third round of the task review. The description was edited at 10:42 UTC for F4 and F7. The two thread replies and the consolidated reply https://github.com/torrust/torrust-tracker/pull/3375#issuecomment-8147780672 were posted after the push, and both threads were resolved; a GraphQL fetch shows 0 unresolved threads. The push makes the `ACK` of `da2ce7` of 2026-12-26 12:19:30 UTC and the `ACK` of `josecelano` of 2026-12-28 10:23:28 UTC, both on the previous head, stale.
- 2026-12-28 10:52 UTC - The maintainer acknowledged the head of round 1 at 10:50:09 UTC (GitHub `createdAt`), before this record was pushed. The push of the commit that adds this record makes that `ACK` stale too.
- 2026-12-28 18:51 UTC - Round 2, no change to the feature: review 6529310167 of `greptile-apps[bot]` (2026-12-28 10:52:19 UTC, on the head of round 1) has one finding, F8. It arrived between the two pushes of round 1 and before the cursor of the author's watcher, so it was seen only at 18:47 UTC, after the maintainer had acknowledged the head at 18:46:40 UTC. The second push of round 1 had already met it, and the reviewer resolved its own thread. The maintainer asked on 2026-12-28, in the session with the author's agent, to record it before the merge. The reply https://github.com/torrust/torrust-tracker/pull/3375#discussion_r5077578714 was posted; the push of this entry makes that `ACK` stale.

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
