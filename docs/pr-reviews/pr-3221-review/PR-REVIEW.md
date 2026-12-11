---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3221 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3221.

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

Review 6298818747 (`claude[bot]`) only says that automated review is disabled for fork pull requests: it holds no request, so it has no row. Review 6298889215 (`coderabbitai[bot]`) holds one inline finding. Review 6299403467 (`da2ce7`, submitted on the head whose last commit records the round 1 reply and resolution, later dismissed by a push) holds three inline findings (F2 to F4) and one finding in its body (F5). Review 6299729071 (`coderabbitai[bot]`, on the head whose last commit records the maintainer's decisions for Q2, Q3 and Q4) holds two inline findings (F6 and F7): the same concern in two files. Review 6300385202 (`da2ce7`, an approval) holds three inline findings (F8 to F10).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3221-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3221-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3221-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3221-f4 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3221-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3221-f6 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3221-f7 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3221-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3221-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3221-f10 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Require the original reproduction in the final recheck

- PR number: 3221
- Source review ID: 6298889215
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4887894342
- Concern: The plan ran only the M2 rejection check as the final recheck and said not to rerun the V2 test, while the bug-fix process asks for a like-for-like recheck of the original reproduction (or a reason it is infeasible).
- Solution: The Bug-Fix Process of the spec and the `Final recheck` section of the evidence file now also require the original V2 test to be run once after the fix, in the same temporary way. Its assertion of the bug is expected to fail, and that failure with the printed `Err` values is recorded as the proof. The M2 check stays.
- Current-tree verification: Read the last bullet of `Bug-Fix Process` in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md` and the `Final recheck` section of `manual-verification-evidence.md` in the same folder.
- Resolution reference: docs(issues): [#3219] require the original reproduction in the final recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4887978859

### F2 - The Processing Log edits an entry in place and cites a branch commit id

- PR number: 3221
- Source review ID: 6299403467
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888299280
- Concern: The round 1 audit commit rewrote the 12:53 log entry in place, although the log is append-only, and the 12:56 entry names the pushed head by a branch commit id instead of a commit subject.
- Solution: Restored the 12:53 entry to its first text and appended a correction that names the rewritten content and the commit subject the 12:56 entry means. The 12:56 entry itself is not edited, because that would rewrite the log again.
- Current-tree verification: Compared the 12:53 entry with `git show ba2aac7cf:docs/pr-reviews/pr-3221-review/PR-REVIEW.md`: the same text. Read the appended correction entry.
- Resolution reference: docs(pr-reviews): [#3219] restore the rewritten log entry of the PR 3221 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888588161

### F3 - The recorded decisions name no durable source

- PR number: 3221
- Source review ID: 6299403467
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888299300
- Concern: Q1 was recorded as decided without saying where, and Q2 to Q4 were left to be confirmed in the review, so the merged spec would keep saying they are pending.
- Solution: The maintainer answered Q2, Q3 and Q4 in the implementation session after this review was submitted; the commit `docs(issues): [#3219] record the maintainer's decisions for Q2, Q3 and Q4` adds a `Decisions` section and removes the pending wording. The fix commit adds the provenance: no decision was made on GitHub, so there is no comment URL; Q1 came in the session brief, Q2 to Q4 in the session, and the maintainer's `ACK` of a head carrying the section is the confirmation on the forge.
- Current-tree verification: Read `Open Questions` and its `Decisions` subsection in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md`; `grep -n "working decision" ISSUE.md` finds nothing.
- Resolution reference: docs(issues): [#3219] record where the maintainer's decisions were made
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888588522

### F4 - T2 says all its tests fail on the derive; two pass there

- PR number: 3221
- Source review ID: 6299403467
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888299310
- Concern: The derived `Deserialize` already accepts a valid key and round-trips it, so those two tests are green before T3.
- Solution: The T2 row and its Commit Points row now name the red tests (every rejection test, the `PeerKey` test and the no-value test) and the two that are already green and kept as guards.
- Current-tree verification: Read the T2 row of `Implementation Plan` and of `Commit Points` in the spec. The claim about the derive follows from the evidence file: its V2 run shows the derive accepting any string.
- Resolution reference: docs(issues): [#3219] name which T2 tests are red on the current derive
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888588954

### F5 - The description covers only the first commit

- PR number: 3221
- Source review ID: 6299403467
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#pullrequestreview-6299403467
- Concern: The pull request description does not mention the final-recheck change or the audit record.
- Solution: Edited the pull request description (through the REST API): it now lists the decisions record, the final-recheck change, the T2 change and the audit record.
- Current-tree verification: Read the body returned by the `PATCH repos/torrust/torrust-tracker/pulls/3221` call that set it: the `Summary` list has the five items. The description is not in the tree.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3221#issuecomment-7622560169
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#issuecomment-7622560169

### F6 - Use a distinctive value for the secrecy check (spec)

- PR number: 3221
- Source review ID: 6299729071
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888561505
- Concern: The final recheck searches the error for the rejected V2 value `x`, but the length error text holds that letter (`expected 32 characters, got 1`), so the check fails with no leak.
- Solution: The last bullet of `Bug-Fix Process` and the M2 row of the spec now keep the V2 inputs for the rejection check only, and run the no-value check on a third input: the distinctive 32-character value of Q2.
- Current-tree verification: Read the last bullet of `Bug-Fix Process` and the M2 row in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md`.
- Resolution reference: docs(issues): [#3219] use a distinctive value for the secrecy check of the final recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888675863

### F7 - Use a distinct input for the secrecy check (evidence file)

- PR number: 3221
- Source review ID: 6299729071
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888561519
- Concern: The final recheck searches the error for the rejected V2 value `x`, but the length error text holds that letter (`expected 32 characters, got 1`), so the check fails with no leak.
- Solution: Point 1 of `Final recheck` in the evidence file now says the secrecy check does not use `x` and why, and uses the distinctive value of Q2. It is the same concern as F6 in another file, fixed in the same commit; it is not a re-raise, because it asks for a change in a different place.
- Current-tree verification: Read `Final recheck` in `docs/issues/open/3219-key-validate-on-deserialize/manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3219] use a distinctive value for the secrecy check of the final recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4888676197

### F8 - The Findings paragraph cites two branch commit ids

- PR number: 3221
- Source review ID: 6300385202
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889063154
- Concern: The introduction of `## Findings` named the heads of two reviews by branch commit ids, which a rebase changes.
- Solution: The paragraph now names each head by what its last commit does. The 12:56 log entry and the F2 verification line keep their commit id, as the reviewer checked: the log is append-only and the line states the command that ran.
- Current-tree verification: Read the introduction of `## Findings` in this record: it holds no commit id.
- Resolution reference: docs(pr-reviews): [#3219] name commits by what they do in the Findings paragraph of the PR 3221 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889166492

### F9 - `last-updated-utc` predates three later edits of the spec

- PR number: 3221
- Source review ID: 6300385202
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889063172
- Concern: Three commits changed the spec after 13:38 without moving `last-updated-utc`.
- Solution: Set the field from the clock in its own commit, and again in the F10 commit, which edits the spec after it.
- Current-tree verification: `grep -n last-updated-utc docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md` prints `2026-12-11 14:31`, the clock time when the last edit was written; `git log -1 --format=%cI` for that file prints `2026-12-11T14:32:14Z`, the time its commit was created.
- Resolution reference: docs(issues): [#3219] bring last-updated-utc of the spec up to date
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889166866

### F10 - Q3's sentence on the delivery layer is wider than the code

- PR number: 3221
- Source review ID: 6300385202
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889063186
- Concern: Read as a general rule, `the delivery layer checks only that the field is a string` does not hold for the HTTP tracker, whose extractor parses the key into a `Key`.
- Solution: The sentence is scoped to the REST API, and a parenthesis states what the HTTP tracker's extractor does. The decision is unchanged.
- Current-tree verification: `git show torrust/develop:packages/axum-http-server/src/v1/extractors/authentication_key.rs` lines 104 to 121: `extract_key` calls `parse_key`, which runs `key.parse::<Key>()` and maps `ParseKeyError` to a response. Read the Q3 item of `Decisions` in the spec.
- Resolution reference: docs(issues): [#3219] scope the delivery-layer sentence of Q3 to the REST API
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4889167239

## Processing Log

- 2026-12-11 12:53 UTC - Started audit (review 6298889215 arrived at 12:48 UTC). F1 fixed in a local commit, not yet pushed or replied to.
- 2026-12-11 12:56 UTC - Pushed the fix (head `ba2aac7cf`) and replied on the F1 thread. The thread was already resolved by `coderabbitai[bot]` when read (the bot account cannot resolve: `viewerCanResolve` is `false`).
- 2026-12-11 13:46 UTC - Correction (F2): the commit `docs(pr-reviews): [#3219] record the reply and resolution of PR 3221 round 1` rewrote the 12:53 entry in place, dropping `, not yet pushed or replied to`; the entry is restored above. The 12:56 entry names the pushed head by a branch commit id; the commit it means is `docs(pr-reviews): [#3219] start the review audit of PR 3221`. That entry is left as written, because the log is append-only.
- 2026-12-11 13:47 UTC - Round 2: review 6299403467 (`da2ce7`, submitted 2026-12-11 13:25 UTC) triaged into F2 to F5. F2, F3 and F4 fixed in local commits; nothing pushed or replied to yet for this round.
- 2026-12-11 13:50 UTC - Round 2: pushed the fixes of F2, F3 and F4 with the commit `docs(pr-reviews): [#3219] record review round 2 in the PR 3221 audit` as head, replied on their three threads and resolved them (`resolveReviewThread` returned `isResolved: true` for each). F5: edited the pull request description and posted the consolidated response.
- 2026-12-11 13:55 UTC - Round 3: review 6299729071 (`coderabbitai[bot]`, submitted 2026-12-11 13:48 UTC, found when the threads were listed after the round 2 push) triaged into F6 and F7. Both fixed in one local commit; nothing pushed or replied to yet for this round.
- 2026-12-11 13:58 UTC - Round 3: pushed the fix of F6 and F7 with the commit `docs(pr-reviews): [#3219] record review round 3 in the PR 3221 audit` as head, replied on both threads and resolved them (`resolveReviewThread` returned `isResolved: true` for each).
- 2026-12-11 14:33 UTC - Round 4: review 6300385202 (`da2ce7`, an approval submitted 2026-12-11 14:29 UTC) triaged into F8, F9 and F10. Each fixed in its own local commit; nothing pushed or replied to yet for this round.
- 2026-12-11 14:37 UTC - Round 4: pushed the fixes of F8, F9 and F10 with the commit `docs(pr-reviews): [#3219] record review round 4 in the PR 3221 audit` as head, replied on the three threads and resolved them (`resolveReviewThread` returned `isResolved: true` for each). This entry's commit also corrects the F9 verification line, which said the field and the commit time were in the same minute; they are one minute apart.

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
