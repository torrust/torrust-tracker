---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3235-review/PR-REVIEW.md. -->

<!-- cspell:ignore digitse eajk zaaaaaaaa zaaaaaaaaaaaaaaaaa -->

# PR #3235 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3235.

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

One row for each independent concern, from the inline comments of the review `da2ce7` submitted at 2026-12-11 18:27 UTC (state `CHANGES_REQUESTED`, six findings F1 to F6: three Major, three Nit) and of the review `da2ce7` submitted at 2026-12-11 19:23 UTC (state `APPROVED`, one Minor finding F7) and of the review `coderabbitai[bot]` submitted at 2026-12-11 20:40 UTC (state `COMMENTED`, one Minor finding F8).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3235-f1 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3235-f2 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3235-f3 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3235-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3235-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3235-f6 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3235-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3235-f8 | coderabbitai[bot] | Minor | process | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Name the V2 artifact by its commit subject, not by `715e3c41d`

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063331
- Concern: The evidence names the V2 artifact by the commit id `715e3c41d`, which the rebase onto `develop` removed; `fix-bug` and `open-pull-request` require a commit that is not on `develop` to be named by its Conventional Commit subject.
- Solution: The "Artifact under test" line of V2 now names the fix commit by its subject, `fix(http-protocol): [#3198] reject malformed percent escapes in info_hash and peer_id`. The V2 record was also rewritten for F4 and keeps the subject.
- Current-tree verification: Searched `docs/` for `715e3c41d`: it occurs only in this audit record, which quotes the finding. The remaining commit ids in the record (`eb9439295`, `dddfbd91e`, `2d9d60aee`) are on `develop`.
- Resolution reference: docs(issues): [#3198] [review] fix: name the fix commit by its subject in the spec and the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892236469

### F2 - Name the green run by the fix commit subject, not by `715e3c41d`

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063340
- Concern: The green-run section of the evidence names its commit by `715e3c41d`, an id the rebase removed.
- Solution: The line now names the fix commit by its subject.
- Current-tree verification: Read the "Green run" section of `manual-verification-evidence.md` on the pushed head: it names the subject and no id.
- Resolution reference: docs(issues): [#3198] [review] fix: name the fix commit by its subject in the spec and the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892236834

### F3 - Name the fix in the progress log by its subject, not by `715e3c41d`

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063352
- Concern: The progress log of the spec names the fix by `715e3c41d`, an id the rebase removed.
- Solution: The progress-log entry now names the fix commit by its subject.
- Current-tree verification: Read the Progress Log of `ISSUE.md` on the pushed head: the entry names the subject and no id.
- Resolution reference: docs(issues): [#3198] [review] fix: name the fix commit by its subject in the spec and the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892237212

### F4 - Record the time, status line, command and output of every V2 step

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063368
- Concern: The V2 record gives no time per dependent step, the added control has no command or output, step 1 quotes the body and not the status line, and the frontmatter date of the evidence file is stale.
- Solution: The five steps were repeated on the build the pull request carries, with `-i` on every request, and the V2 section now gives the time of the run and the order of the steps (the clock resolution is one second, all six requests ran within the same second, which the record says), the status line of every answer, the command and output of the added control, and a new frontmatter date.
- Current-tree verification: Read the V2 section of `manual-verification-evidence.md` on the pushed head: it lists the time, the status line, the control command and its output, and the frontmatter reads `last-updated-utc: "2026-12-11 18:37"`.
- Resolution reference: docs(issues): [#3198] [review] fix: record each step of V2 with its status line, command and time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892237598

### F5 - The parity section says a test notes UDP parity, but no test does

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063382
- Concern: The Parity section of the spec says the test notes that rule 7 needs no parity row, while no test of the change mentions UDP or parity.
- Solution: The sentence now says the section is the record of the decision and that no test mentions it; the choice is to remove the claim, not to add a note to a decoder test, because a malformed escape cannot be expressed on UDP and a test comment would only repeat the spec.
- Current-tree verification: Read the "Parity (ADR rule 7)" section of `ISSUE.md` on the pushed head: it makes no claim about a test.
- Resolution reference: docs(issues): [#3198] [review] fix: say that the spec, not a test, records the UDP parity decision
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892237952

### F6 - Keep fixture fragments out of the shared dictionary

- PR number: 3235
- Source review ID: 6304197924
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892063413
- Concern: The four entries `digitse`, `eajk`, `zaaaaaaaa` and `zaaaaaaaaaaaaaaaaa` of `project-words.txt` are pieces of fixtures and not terms; `run-linters` reserves the shared dictionary for technical terms.
- Solution: The four entries are removed from `project-words.txt`. A file-local `cspell:ignore` comment covers each where it occurs: three of them in the tests of `percent_encoding.rs` and `digitse` in the evidence file.
- Current-tree verification: Ran `linter cspell` after the change: all files pass. `grep` of `project-words.txt` for the four words finds none.
- Resolution reference: chore(http-protocol): [#3198] [review] fix: keep fixture fragments out of the shared dictionary
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892238320

### F7 - The processing log names the reviewed head by a branch commit id

- PR number: 3235
- Source review ID: 6305051996
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4892757378
- Concern: The first processing-log entry names the reviewed head by the branch commit id of that head; review audits must name a branch commit by its subject, and the log is append-only, so the repair is an appended correction.
- Solution: A correction entry is appended to the processing log. It names the head that review 6304197924 and the maintainer's earlier `ACK` refer to by its subject, `docs(issues): [#3198] record the green run and the recheck`, and later entries name heads the same way. The first entry is not rewritten.
- Current-tree verification: Read the Processing Log in this audit on the pushed head: the correction entry names that head by subject, and the entries after the first name no commit id.
- Resolution reference: docs(pr-reviews): correct the head named in the PR 3235 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4893534778

### F8 - The acceptance criteria are ticked by the author

- PR number: 3235
- Source review ID: 6306186760
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4893625216
- Concern: AC1 to AC6 are ticked while the reviewer-validation checkpoint is still open; only criteria a reviewer verified are ticked, and the author never ticks them.
- Solution: The finding holds. AC1 to AC6 and the three generic criteria below them (`linter all`, relevant tests, criteria re-reviewed) are unticked, and a progress-log entry says why. The reviewer ticks them when validating; the evidence of each stays in the spec and `manual-verification-evidence.md`.
- Current-tree verification: Read the Acceptance Criteria of `ISSUE.md` on the pushed head: all nine boxes are unticked and the reviewer-validation checkpoint is open.
- Resolution reference: docs(issues): [#3198] [review] fix: leave the acceptance criteria for the reviewer to tick
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3235#discussion_r4893694254

## Processing Log

- 2026-12-11 18:37 UTC - Started audit before replying. Review 6304197924 of `da2ce7` (CHANGES_REQUESTED, six inline findings, reviewed head `7e134ee4a`) reported by the poller at 2026-12-11 18:27 UTC. The `claude[bot]` review 6303532076 is not from a listed reviewer and was not processed; the CodeRabbit issue comment 7629388729 is its review-limit notice with no finding. The maintainer's `ACK` of 2026-12-11 17:58 UTC names the reviewed head and becomes stale with the push of this round.

- 2026-12-11 18:43 UTC - Pushed the review-fix commits and this audit (the push of this round), replied on the six threads (reply URLs above) and resolved them. Three of the replies were edited after posting to correct a claim: the removed id occurs in `docs/` only in this audit record, which quotes the finding (the first wording said no occurrence). GraphQL review threads show no unresolved thread.

- 2026-12-11 19:25 UTC - Review 6305051996 of `da2ce7` (APPROVED, one inline Minor finding F7, on the head whose commit has the subject `docs(pr-reviews): record the replies of the PR 3235 audit`) reported by the poller at 2026-12-11 19:23 UTC. The audit row F7 was added before replying. Correction of the first entry: it names the head reviewed by review 6304197924 by a branch commit id; that head is the commit with the subject `docs(issues): [#3198] record the green run and the recheck`, and the maintainer's `ACK` of 2026-12-11 17:58 UTC names the same head. The entry itself is not rewritten.

- 2026-12-11 20:42 UTC - Review 6306186760 of `coderabbitai[bot]` (COMMENTED, one inline Minor finding F8) reported by the poller at 2026-12-11 20:40 UTC. The audit row F8 was added before replying. The maintainer's `ACK` of 2026-12-11 20:37 UTC names the head of the commit with the subject `docs(pr-reviews): record the reply of finding F7 in the PR 3235 audit`; the fix of this round moves the head, so that `ACK` goes stale.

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
