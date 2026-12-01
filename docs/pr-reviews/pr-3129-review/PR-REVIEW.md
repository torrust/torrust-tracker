---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3129 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3129.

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

Findings F5 and F6 come from review 6140812525 by `da2ce7` (two inline comments: one Suggestion, one Nit), approved, on the head of the commit `docs(pr-reviews): [#3116] record the review round 4 of the pull request 3129`.

Finding F4 comes from review 6140480421 by `coderabbitai[bot]` (one inline comment, Minor), on the head of the commit `docs(pr-reviews): [#3116] record the review round 3 of the pull request 3129`.

Finding F3 comes from review 6140096652 by `coderabbitai[bot]` (one inline comment, Minor), on the head of the commit `docs(issues): [#3116] align the EPIC AC1 evidence with the SI-C status and say who ticked the criteria`.

Findings F1 and F2 come from review 6139948599 by `da2ce7` (two inline comments, both Nit), approved, on the head of the commit `docs(issues): [#3116] record the task review of SI-C and correct the evidence it questioned`. The `claude[bot]` review (6139585525, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` status comment (7324828415, a review-limit notice) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3129-f1 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3129-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3129-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3129-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3129-f5 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3129-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The EPIC AC1 evidence still says SI-C is TODO

- PR number: 3129
- Source review ID: 6139948599
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4760815878
- Concern: The AC1 evidence of the EPIC says SI-C is `TODO` while row 3 of the Subissues table and the AC4 evidence say `IN_PROGRESS`.
- Solution: The AC1 evidence says `IN_PROGRESS`.
- Current-tree verification: `grep -n 'IN_PROGRESS' docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the row, AC1 and AC4 evidence consistent.
- Resolution reference: docs(issues): [#3116] align the EPIC AC1 evidence with the SI-C status and say who ticked the criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4760871876

### F2 - Say in the spec who ticked the acceptance criteria

- PR number: 3129
- Source review ID: 6139948599
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4760815893
- Concern: The `implement-task` skill leaves ticking the criteria to the task reviewer; here the author ticked AC1 to AC5 before the task review and the generic items after it, which the specification does not say.
- Solution: The Progress Log of the specification has an entry saying who ticked them and that each tick is backed by the verification matrix of the task review reply; the checkpoint "Reviewer validated acceptance criteria" stays unticked. The PR description was also corrected to say the task review reply holds six findings.
- Current-tree verification: `grep -n 'ticked AC1 to AC5' docs/issues/open/3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md` shows the entry.
- Resolution reference: docs(issues): [#3116] align the EPIC AC1 evidence with the SI-C status and say who ticked the criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4760872329

### F3 - The drain test can pass under the reserve mutation in a timing window

- PR number: 3129
- Source review ID: 6140096652
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4760938388
- Concern: `begin_shutdown` marks not ready and then cancels; a listener about to be stopped can still answer one request, so a first `503` landing in that gap could pass the test under the `reserve` mutation, which makes the check intermittent.
- Solution: after the first non-`200` answer the test sends a second request on a new connection, within one second and before the held connection is released, and requires `503` again; a listener that stopped early refuses it.
- Follow-up in the same thread: review 6140312301 by `coderabbitai[bot]` (the comment https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761117589, a reply on this thread) did not accept the second request as complete: both requests can still finish before the listener observes the cancellation, and the second request's timeout was not bounded by the drain budget; it asked for synchronization, a deterministic lower-level test, or a shared deadline. It is recorded here and not as a row of its own, because the audit validator accepts a reply only on the thread root of a row's source comment and this comment is inside the thread of F3. A second reply, https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761206618, answers it: one absolute deadline, 1.5 s after the signal and below the 2 s drain, now bounds the polling, the body read and the second request; the second request waits 300 ms first; the external gap cannot be closed without synchronization the process does not offer, and the deterministic in-process tests of `src/app.rs` (mark before cancel, and the stop order through the real `start_jobs` wiring) are the lower-level test. Commit: `test(torrust-tracker): [#3116] bound the drain test requests by one deadline and let the cancellation settle first`.
- Current-tree verification: the test passed 10 of 10 runs and the whole file (36 tests) after each change; mutations A and B failed 3 of 3 runs each and the swap stayed green 3 of 3 (`manual-verification-evidence.md` V3, round 2 and round 3 repeats). The timing gap cannot be forced from outside; in the mutation B runs the first poll already failed, so the second request was not what failed them.
- Resolution reference: test(torrust-tracker): [#3116] require the health check to keep answering 503 on a second connection while the drain lasts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761010065

### F4 - The settling pause can push the second health check past its deadline

- PR number: 3129
- Source review ID: 6140480421
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761255837
- Concern: the 300 ms pause runs after the first body read and is not bounded by the deadline, so a first body that completes late can start the second request after the deadline has expired and fail a correctly working health check.
- Solution: the pause is measured from the signal (`sleep_until` 300 ms after it), so it never uses the time the second request needs; the deadline is unchanged.
- Current-tree verification: the test passed 10 of 10 runs and the whole file (36 tests); mutations A and B failed 3 of 3 runs each and the swap stayed green 3 of 3 (`manual-verification-evidence.md` V3, round 4 repeat). `grep -n 'sleep_until' tests/lifecycle/shutdown_policy.rs` shows the pause measured from `signalled_at`.
- Resolution reference: test(torrust-tracker): [#3116] measure the drain test settle pause from the signal
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761321423

### F5 - One deadline for all three awaits halves the margin of the body read and the second request

- PR number: 3129
- Source review ID: 6140812525
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761529709
- Concern: only the poll needs a deadline below the 2 s drain, so that mutation A fails while the API still answers; the body read and the second request do not, because the API answers until the drain ends, and one deadline for all three lets the test pass only while a fresh-client localhost round trip stays under about 0.75 s, half of what the poll alone allowed.
- Solution: the poll keeps its deadline 1.5 s after the signal; the body read and the second request use a second deadline 1.8 s after the signal, still below the 2 s drain.
- Current-tree verification: the test passed 10 of 10 runs and the whole file (36 tests); mutations A and B failed 3 of 3 runs each and the swap stayed green 3 of 3 (`manual-verification-evidence.md` V3, round 5 repeat). `grep -n 'drain_deadline' tests/lifecycle/shutdown_policy.rs` shows the second deadline.
- Resolution reference: test(torrust-tracker): [#3116] give the drain test body read and second request their own deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761601261

### F6 - "Cannot make this check pass by chance" claims more than the test can show

- PR number: 3129
- Source review ID: 6140812525
- Source URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761529730
- Concern: a pass under the `reserve` mutation needs the woken shutdown task of the health-check API to stay unscheduled for about 300 ms, which is very unlikely but not impossible; the comment, and the evidence's "whatever the schedule", claim more.
- Solution: the test comment says "very unlikely"; the evidence says "a cancellation still unobserved after 300 ms is very unlikely".
- Current-tree verification: `grep -n 'by chance' tests/lifecycle/shutdown_policy.rs` and `grep -n 'whatever the schedule' docs/issues/open/3116-2993-si-c-health-check-failure-and-drain-evidence/manual-verification-evidence.md` print nothing.
- Resolution reference: test(torrust-tracker): [#3116] give the drain test body read and second request their own deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3129#discussion_r4761601729

## Processing Log

- 2026-12-01 20:51 UTC - Review 6139948599 by `da2ce7` approved the head with two Nit comments.
- 2026-12-01 20:56 UTC - Started audit after verifying both findings against the tree; the fix commit was pushed before replying, and the replies on the two threads were posted at 20:56:20 and 20:56:22 UTC.
- 2026-12-01 21:01 UTC - Review 6140096652 by `coderabbitai[bot]` arrived with one inline comment on the previous head. Verified it against the code, fixed it and the evidence in two commits, pushed, and replied at 21:08:02 UTC, after the push.
- 2026-12-01 21:17 UTC - Review 6140312301 by `coderabbitai[bot]` arrived as a reply on the thread of F3, which I had resolved. Verified both of its points against the test, fixed what could be fixed in two commits, pushed, and replied at 21:24:41 UTC, after the push. Recorded inside F3 and not as a new row (see its details).
- 2026-12-01 21:28 UTC - Review 6140480421 by `coderabbitai[bot]` arrived with one inline comment on the previous head. Verified it against the code, fixed it and the evidence in two commits, pushed, and replied at 21:34:36 UTC, after the push.
- 2026-12-01 21:52 UTC - Review 6140812525 by `da2ce7` approved the head with two inline comments, and he wrote an ACK of the same head. Verified both against the code, fixed them in two commits, pushed, and replied at 21:58:48 and 21:58:50 UTC, after the push. The commit of the fix was first made without the attribution footer and amended before the push.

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
