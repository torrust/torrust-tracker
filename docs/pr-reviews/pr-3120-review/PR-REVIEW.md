---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3120 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3120.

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

Findings F12 and F13 come from review 6149140338 by `coderabbitai[bot]` (COMMENTED, submitted 2026-12-02T10:37:12Z) on the head whose last commit is `docs(pr-reviews): [#2904] fix the resolution reference of finding F10`, two inline comments.

Findings F10 and F11 come from review 6146976370 by `coderabbitai[bot]` (COMMENTED, submitted 2026-12-02T08:16:20Z) on the head whose last commit is `docs(pr-reviews): [#2904] record review round 2 of the pull request 3120`, two inline comments.

Findings F8 and F9 come from review 6139799907 by `da2ce7` (APPROVED, submitted 2026-12-01T20:42:33Z) on the head whose last commit is `docs(pr-reviews): [#2904] record the reply URLs and the thread states of review round 1 of the pull request 3120`, two inline nits.

Findings F1 to F7 come from review 6138878689 by `da2ce7` (COMMENTED, submitted 2026-12-01T19:52:09Z) on the head whose last commit is `docs(issues): [#2003] mark the agents migration row done in the EPIC`, seven inline comments:

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3120-f1 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3120-f2 | da2ce7 | Minor | documentation | ORIGINAL | NO_ACTION | OPEN |
| F3 | review-finding:pr-3120-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3120-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3120-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3120-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3120-f7 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3120-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3120-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3120-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3120-f11 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | RESOLVED |
| F12 | review-finding:pr-3120-f12 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | RESOLVED |
| F13 | review-finding:pr-3120-f13 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | RESOLVED |

## Finding Details

### F1 - Archived spec frontmatter

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037689
- Concern: The archived spec keeps `status: in-progress` and an old `last-updated-utc`, and the progress log has no entry for the move.
- Solution: The frontmatter is `status: done` with a current `last-updated-utc`, and a progress-log entry records the archival.
- Current-tree verification: `grep -n "status: done" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` finds line 5
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760391161

### F2 - The box says the issue is closed but the description says `Related to`

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037709
- Concern: The checkpoint 'Issue closed' stays untrue after the merge, because the description links #2904 with `Related to`; the reviewer suggests `Closes #2904`.
- Solution: No change to the keyword: this contributor's instructions use `Related to #N` and no closing keyword, and the maintainer closes the issue. The progress log now says that the checkpoint becomes true when the maintainer closes it, and the maintainer is told in one line. The thread stays open on purpose, for the reviewer to accept the answer or for the maintainer to decide the keyword; it is not resolved by this record.
- Current-tree verification: `grep -n "stays open and the checkpoint" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` finds the note
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760391744
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760391744

### F3 - An edited verbatim record

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037730
- Concern: `evidence/m3-run-records.md` line 320 sits inside an agent report called verbatim, and the rewrite makes the record say something the run did not print.
- Solution: The old `open/` path is restored.
- Current-tree verification: `grep -n "issues/open/2904-2003" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/evidence/m3-run-records.md` finds line 320
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760392358

### F4 - Stand-ins not recorded

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037747
- Concern: The folder records one stand-in (the handler of #3049); nothing records the stand-ins the retrospective asserts for T5 to T11, and nothing records the T12 review's.
- Solution: The retrospective names only the stand-ins the evidence shows (the handler rounds of #3049 and the T12 review), and a progress-log entry names the T12 stand-in.
- Current-tree verification: `grep -n "claims none" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/implementation-retrospective.md` finds the scoped sentence
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760392895

### F5 - The times of the T12 review disagree

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037766
- Concern: The entry was added as 19:29 and restamped 19:27, `task-reviewer-t12-r2.json` cites 19:30, and its `created-utc` is later than its commit; reply files are immutable.
- Solution: The progress-log entry of this round names these times as the commits show them.
- Current-tree verification: `grep -n "Times of the T12 review" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` finds the note
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760393639

### F6 - Three retrospective statements differ from the evidence

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037790
- Concern: "18" counts audit-only pushes only; the pull requests ran on two models, not three; not every agent writes a reply file.
- Solution: The three sentences now match V6 and the agent files.
- Current-tree verification: `grep -n "two models" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/implementation-retrospective.md` finds the sentence
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760394224

### F7 - `last-updated-utc` not refreshed

- PR number: 3120
- Source review ID: 6138878689
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760037813
- Concern: The EPIC and `manual-verification-evidence.md` keep old `last-updated-utc` values although they changed.
- Solution: Both fields carry the date of this round.
- Current-tree verification: `git grep -n "last-updated-utc" -- docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md` shows the new values
- Resolution reference: docs(issues): [#2904] answer the first review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760394751

### F8 - The retrospective counts two reply files with a late `created-utc`, the log records three

- PR number: 3120
- Source review ID: 6139799907
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760702610
- Concern: Item 5 of the retrospective says two reply files have a `created-utc` later than their commit, while the progress-log entry records a third, `task-reviewer-t12-r2.json`.
- Solution: Item 5 now says three and names the files (`task-reviewer-t11-r1.json`, `-t11-r2.json`, `-t12-r2.json`).
- Current-tree verification: `grep -n "three task-reviewer reply files" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/implementation-retrospective.md` finds item 5
- Resolution reference: docs(issues): [#2904] answer the second review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4766518656

### F9 - The F2 row keeps its thread open without saying why

- PR number: 3120
- Source review ID: 6139799907
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4760702617
- Concern: The F2 row keeps its thread `OPEN` with a free-form reply; `process-pr-review` step 7 asks for the `Superseded by` reply and a resolution, or a statement that the thread stays open on purpose.
- Solution: The F2 row now says the thread stays open on purpose, for the reviewer to accept the answer or for the maintainer to decide the keyword.
- Current-tree verification: `grep -n "stays open on purpose" docs/pr-reviews/pr-3120-review/PR-REVIEW.md` finds the sentence in the F2 row
- Resolution reference: docs(issues): [#2904] answer the second review round of the close-out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4766519056

### F10 - The retrospective says the guard cannot be passed without a reply file

- PR number: 3120
- Source review ID: 6146976370
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4766559876
- Concern: The retrospective says the `task-reviewer` cannot finish without a valid file, but `agent-reply-guard` permits the finish after 3 refusals, and the specification records runs without reply files.
- Solution: The sentence now says the agent is refused a finish without a valid file and that the stop hook permits the finish after 3 refusals, so it enforces the file with a bound.
- Current-tree verification: `grep -n "enforces the file with a bound" docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/implementation-retrospective.md` finds the sentence
- Resolution reference: docs(pr-reviews): [#2904] record review round 3 of the pull request 3120
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768198598

### F11 - The reply URLs of F8 and F9 are pending

- PR number: 3120
- Source review ID: 6146976370
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4766559888
- Concern: The audit rows of F8 and F9 keep `PENDING` as their reply reference.
- Solution: None needed. The comment was made on the head before the commit `docs(pr-reviews): [#2904] record the reply URLs of review round 2 of the pull request 3120`, which records both URLs.
- Current-tree verification: `grep -n "discussion_r4766518656\|discussion_r4766519056" docs/pr-reviews/pr-3120-review/PR-REVIEW.md` finds both URLs in the F8 and F9 details
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768199105
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768199105

### F12 - The reply URL of F10 is pending

- PR number: 3120
- Source review ID: 6149140338
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768236235
- Concern: The audit row of F10 keeps `https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768931587` as its reply URL.
- Solution: None needed. The comment was made on the head before `docs(pr-reviews): [#2904] record the reply URLs of review round 3 of the pull request 3120`, which records the URL.
- Current-tree verification: `python3 .tmp/validate-bot.py --pr-number 3120 --base torrust/develop` reports no failures, and `grep -c https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768931587 docs/pr-reviews/pr-3120-review/PR-REVIEW.md` finds none in a finding row
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768931587
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768931587

### F13 - The reply URL of F11 is pending

- PR number: 3120
- Source review ID: 6149140338
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768236242
- Concern: The audit row of F11 keeps `https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768932023` as its reply URL.
- Solution: None needed. The comment was made on the head before `docs(pr-reviews): [#2904] record the reply URLs of review round 3 of the pull request 3120`, which records the URL.
- Current-tree verification: `python3 .tmp/validate-bot.py --pr-number 3120 --base torrust/develop` reports no failures, and `grep -c https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768932023 docs/pr-reviews/pr-3120-review/PR-REVIEW.md` finds none in a finding row
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768932023
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3120#discussion_r4768932023

## Processing Log

- 2026-12-01 20:14 UTC - Started audit. Review 6138878689 of `da2ce7` (seven inline comments, F1 to F7) on the head named above; the other reviews are the `claude[bot]` notice (automated review disabled on fork pull requests) and the CodeRabbit summary comment, which carry no findings. A listing of the review threads shows seven, all from this review. F2 is a no-change finding about the closing keyword (the maintainer is told); the other six are fixed in one commit, and the replies follow the push.
- 2026-12-01 20:19 UTC - Pushed the fixes and the audit record, replied on the seven threads (F2 explained, thread left open for the reviewer), resolved the six fixed threads, and recorded the reply URLs and thread states with this commit.
- 2026-12-02 08:07 UTC - Review 6139799907 of `da2ce7` (APPROVED, two nits, F8 and F9) on the head of the last push of round 1; both are fixed in one commit, and the replies and the thread resolutions follow the push.
- 2026-12-02 08:12 UTC - Pushed the fixes of F8 and F9 and the audit record, replied on both threads and resolved them; the reply URLs are recorded by this commit. The thread of F2 stays open on purpose.
- 2026-12-02 10:29 UTC - Review 6146976370 of `coderabbitai[bot]` (two inline comments, F10 and F11) on the head before the reply-URL commit of round 2. F10 is fixed in the commit that records this round; F11 is already fixed by that commit, so it gets a reply with the reason and no change. The replies follow the push.
- 2026-12-02 10:34 UTC - Pushed the fixes of F10 and the audit record, replied on both threads and resolved the thread of F10 (the thread of F11 was already resolved); the reply URLs are recorded by this commit.
- 2026-12-02 11:37 UTC - Review 6149140338 of `coderabbitai[bot]` (two inline comments, F12 and F13) on the head before the reply-URL commit of round 3. Both ask for reply URLs that the later commit records, so each gets a reply with the reason and no change. The replies and the thread resolutions follow, and the audit and the URLs ride in one push.
- 2026-12-02 11:38 UTC - Replied on both threads and resolved them; the reply URLs are recorded by this commit. The thread of F2 stays open on purpose.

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
