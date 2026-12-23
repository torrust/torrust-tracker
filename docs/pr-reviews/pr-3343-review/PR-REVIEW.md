---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3343 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3343.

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
| F1 | review-finding:pr-3343-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3343-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3343-f3 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3343-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3343-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3343-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3343-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3343-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3343-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3343-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

F1 comes from Greptile's review 6476366347 of the first head, `docs(issues): [#3312] record the evidence of group A and start the EPIC row`. Its summary comment repeats it. CodeRabbit reviewed up to `docs(issues): [#3312] record the pull request of group A` and reported no actionable comments.

F2 to F6 come from da2ce7's review 6476853628 of the head `docs(pr-reviews): [#3312] record the review of PR 3343`. The review approved that head and says that none of them needs a push before the merge. The maintainer chose to fix them in this pull request.

F7 and F8 come from da2ce7's review 6478149223 of the head `docs(pr-reviews): [#3312] record the findings and replies of da2ce7's review of PR 3343`, before the rebase. The review approved that head, and neither finding blocks. The maintainer chose to fix them in this pull request.

F9 and F10 come from da2ce7's review 6484246337 of the head `docs(pr-reviews): [#3312] record the overlap with the principle of PR 3300 and its replies`. The review approved that head, and neither finding blocks. The maintainer chose to fix them in this pull request.

## Finding Details

### F1 - Link the follow-up pull request in the audit of PR 3313

- PR number: 3343
- Source review ID: 6476366347
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030262665
- Concern: The `Follow-up PR URL` fields of F29 to F32 said `N/A`, although this pull request carries the fixes.
- Solution: The four fields hold the URL of this pull request. The number did not exist when the reviewed head was pushed, so the next commit added it. `FOLLOW_UP` stays, as the comment asks.
- Current-tree verification: `git show HEAD:docs/pr-reviews/pr-3313-review/PR-REVIEW.md` has this pull request's URL in the `Follow-up PR URL` field of F29, F30, F31 and F32, and the four rows still say `FOLLOW_UP`.
- Resolution reference: docs(issues): [#3312] record the pull request of group A
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030340435

### F2 - Say what overlaps a fix and when to ask

- PR number: 3343
- Source review ID: 6476853628
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030660603
- Concern: Policy 10 did not say what overlaps, who decides, or what to do when no fix has started. 10 of the 11 open bug specifications are `planned`.
- Solution: Overlap now means touching the same files, and when no fix is in progress, or the overlap is unclear, the agent asks the maintainer. The maintainer approved the new wording in the session chat on 2026-12-23 at 10:27 UTC, and the specification records it.
- Current-tree verification: Read policy 10 in `AGENTS.md` and row A1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: the text is the same.
- Resolution reference: docs(agents): [#3312] say what overlaps a fix and what the best state is
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031203073

### F3 - Say what the best state is measured by

- PR number: 3343
- Source review ID: 6476853628
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030660622
- Concern: "Best state" named no measure, so two agents could claim it for opposite designs.
- Solution: Policy 11 says "in the best state by the Development Principles below". The maintainer approved the new wording in the session chat on 2026-12-23 at 10:27 UTC, and the specification records it.
- Current-tree verification: Read policy 11 in `AGENTS.md` and row A2 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: the text is the same.
- Resolution reference: docs(agents): [#3312] say what overlaps a fix and what the best state is
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031203466

### F4 - Bound the sentence on CI runs and a second ACK

- PR number: 3343
- Source review ID: 6476853628
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030660628
- Concern: The sentence was bounded only by "belongs", did not ask to tell anybody, and its exception could be read as covering the whole policy.
- Solution: Policy 11 asks to tell the maintainer when the push makes an `ACK` stale. The last sentence now says what an urgent pull request may do: leave such a commit for a follow-up. The maintainer approved the new wording in the session chat on 2026-12-23 at 10:27 UTC, and the specification records it. The policy does not decide whether a non-blocking finding belongs in the pull request, so the open row in the matrix of #2278 stays open.
- Current-tree verification: Read policy 11 in `AGENTS.md` and row A3 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: the text is the same.
- Resolution reference: docs(agents): [#3312] say what overlaps a fix and what the best state is
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031203864

### F5 - Search the passages closest to policy 11

- PR number: 3343
- Source review ID: 6476853628
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030660638
- Concern: The recorded searches missed `fix-bug`, `implement-task` and the `ACK` passages of `review-pr` and `wait-for-pr-review`, and the description claimed more than they show.
- Solution: The searches are wider and ran again on the present wording. The result says how "the smallest production change" of `fix-bug` and policy 11 fit: one sets the size of a change, the other the design to recommend. The description now names the recorded searches.
- Current-tree verification: Read section V1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`: the output lists the four skills.
- Resolution reference: docs(issues): [#3312] widen the evidence search of group A
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031204262

### F6 - Name the source of the approval time

- PR number: 3343
- Source review ID: 6476853628
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030660644
- Concern: The time of the post-merge approval, 08:56 UTC, had no source.
- Solution: The record says that the time comes from the log of the session, which is not in the repository.
- Current-tree verification: Read "Ownership" in `docs/pr-reviews/pr-3313-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): [#3312] name the source of the approval time for PR 3313
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031204678

### F7 - Ask about a missing fix only when there is a bug

- PR number: 3343
- Source review ID: 6478149223
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031653072
- Concern: "When no fix is in progress" is also true in an area without any bug, and read alone it would send the maintainer a question every time.
- Solution: Policy 10 now says "When a known bug concerns those files and no fix is in progress, or the overlap is unclear, ask the maintainer". The maintainer approved this wording in the session chat on 2026-12-23 at 16:46 UTC, and the specification records it.
- Current-tree verification: Read policy 10 in `AGENTS.md` and row A1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: the text is the same.
- Resolution reference: docs(agents): [#3312] build policy 11 on the right-option principle
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5035745827

### F8 - Remove the overlap with the principle of PR 3300

- PR number: 3343
- Source review ID: 6478149223
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5031653081
- Concern: #3300 added "Choose the right option before the fast one" to `AGENTS.md`. Policy 11 differed from it on effort and on urgency, and nothing said which rule prevails.
- Solution: The principle stays as it is and holds the rules on CI runs, another `ACK`, agent work and urgency. Policy 11 points to it and keeps what it adds: the measure of a design, the maintainer's choice when only effort speaks for a smaller one, the split into an EPIC, and the word to the maintainer about a stale `ACK`. For effort alone it now says to recommend the better design. This replaces the sentences on CI runs and on urgent pull requests of F4. The maintainer approved this wording in the session chat on 2026-12-23 at 16:46 UTC, and the specification records it. The branch is rebased onto `develop` at `a6c2f4374`, the evidence searches ran again there, and rows A2 and A3 name the principle.
- Current-tree verification: Read the principle and policy 11 in `AGENTS.md`, rows A2 and A3 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`, and section V1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`.
- Resolution reference: docs(agents): [#3312] build policy 11 on the right-option principle; docs(issues): [#3312] record the wording of group A that builds on the principle of #3300; docs(issues): [#3312] run the group A searches again on the rebased text
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5035746192

### F9 - Name the develop commit that the branch stands on

- PR number: 3343
- Source review ID: 6484246337
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5036457438
- Concern: The records name `e0535df38` as the base of the rebase, but the branch stands on `a6c2f4374`.
- Solution: The evidence file and the Solution of F8 name `a6c2f4374`. The two log entries stay as written, and a new entry in each log corrects them. My reply https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5035746192 has the same error: the commit it should name is `a6c2f4374`.
- Current-tree verification: `git merge-base HEAD torrust/develop` gives `a6c2f4374`. `git diff --quiet e0535df38 a6c2f4374` on `AGENTS.md`, `.claude/skills`, `.claude/agents`, `docs/templates` and `docs/agents` exits 0, so the recorded searches still hold.
- Resolution reference: docs(issues): [#3312] name the develop commit that the group A branch stands on; docs(pr-reviews): [#3312] correct the base commit in the audit record of PR 3343
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5036858139

### F10 - Say what policy 11 repeats from the principle

- PR number: 3343
- Source review ID: 6484246337
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5036457462
- Concern: "Repeats none of these" is too strong: policy 11 says the rule on effort again for a design. The lists also leave out that the maintainer chooses.
- Solution: The evidence says that policy 11 does not repeat the rules on CI runs, another `ACK` and urgency, applies the one on effort to a design, and adds that the maintainer chooses. The Solution of F8 names that choice too.
- Current-tree verification: Read the bullet on the principle in section V1 of `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`, and F8 in `docs/pr-reviews/pr-3343-review/PR-REVIEW.md`.
- Resolution reference: docs(issues): [#3312] say what policy 11 repeats from the principle; docs(pr-reviews): [#3312] correct the base commit in the audit record of PR 3343
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5036858634

## Processing Log

- 2026-12-23 09:20 UTC - Started audit with F1. The fix was already pushed, in the commit that records the number of this pull request.
- 2026-12-23 09:20 UTC - Replied to F1. The thread was already resolved: GitHub names `greptile-apps[bot]` as the account that resolved it.
- 2026-12-23 10:34 UTC - Pushed the fixes of F2 to F6 from review 6476853628.
- 2026-12-23 10:34 UTC - Updated the pull request description and replied to F2 to F6.
- 2026-12-23 10:34 UTC - `validate-audit-record.py` exited 0; resolved the threads of F2 to F6.
- 2026-12-23 16:53 UTC - Rebased the branch onto `develop` at `e0535df38` and pushed the fixes of F7 and F8 from review 6478149223.
- 2026-12-23 16:53 UTC - Updated the pull request description and replied to F7 and F8.
- 2026-12-23 16:53 UTC - `validate-audit-record.py` exited 0; resolved the threads of F7 and F8.
- 2026-12-23 18:22 UTC - Correction of the entry of 16:53 UTC: the rebase put the branch on `develop` at `a6c2f4374`, not at `e0535df38`. The Solution of F8 named the same wrong commit and left out what policy 11 adds on effort; both are corrected there.
- 2026-12-23 18:26 UTC - Pushed the fixes of F9 and F10 from review 6484246337.
- 2026-12-23 18:26 UTC - Replied to F9 and F10.
- 2026-12-23 18:26 UTC - `validate-audit-record.py` exited 0; resolved the threads of F9 and F10.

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
