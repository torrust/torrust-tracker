---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3118 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3118.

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

Findings F1 to F4 come from review 6137584495 by `da2ce7` (four inline comments: two Minor, one Nit, one Suggestion), approved with an ACK of that head, on the head of the commit `docs(issues): [#3116] add issue specification for SI-C of EPIC #2993`. The `claude[bot]` review (6137157155, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` status comment (7320477967, a review-limit notice) hold no actionable assertion and have no row.

Findings F5 to F7 come from review 6137758436 by `coderabbitai[bot]` (three inline comments, each labelled Minor), on the head of the commit `docs(issues): [#2993] list SI-C (#3116) in the EPIC Subissues table`.

Findings F8 to F11 come from review 6138243119 by `da2ce7` (four inline comments: two Minor, two Nit), approved, on the head of the commit `docs(pr-reviews): [#3116] record the review round 2 of the pull request 3118`.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3118-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3118-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3118-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3118-f4 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3118-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3118-f6 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3118-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3118-f8 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3118-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3118-f10 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3118-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The held partial request lives about 5 s, not for the 15 s drain

- PR number: 3118
- Source review ID: 6137584495
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759033134
- Concern: The HTTP listener closes a connection with no complete first request after 5 s, so the manual scenario M1 and the Background overstate the window, and a longer drain budget in the Design review gains nothing.
- Solution: The Background, the Design and Ownership Review and scenario M1 state the 5 s cap; M1 runs as one scripted line; the longer-drain variant is dropped and the poll deadline is bounded by the shorter of the drain budget and the cap.
- Current-tree verification: `first_request` and `http1_header_read` are 5 s in `packages/axum-server/src/custom_axum_server.rs`; `grep -n '15 s'` on the spec finds no remaining claim of a 15 s window.
- Resolution reference: docs(issues): [#3116] correct the SI-C drain window, mutation example and deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759113817

### F2 - The example mutation would leave the planned drain test green

- PR number: 3118
- Source review ID: 6137584495
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759033156
- Concern: Swapping `cancel()` and `mark_not_ready()` still marks not ready within the same synchronous call, so a test that polls to the first non-200 answer passes; AC2 as written may not be verifiable.
- Solution: AC2 and the Regression Test Strategy name two mutations the test catches (removing `mark_not_ready()`; `reserve` instead of `reserve_stop_last`) and say why the swap is not one; D2's Alternative cites the in-process order tests of `src/app.rs`.
- Current-tree verification: `health_check_handler` in `packages/axum-health-check-api-server/src/handlers.rs` reads readiness per request; `begin_shutdown` in `src/app.rs` marks not ready in the same call as `cancel()`; both cited tests exist in `src/app.rs`.
- Resolution reference: docs(issues): [#3116] correct the SI-C drain window, mutation example and deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759114423

### F3 - `wait_for_exit` is bounded by the fixture's 30 s deadline

- PR number: 3118
- Source review ID: 6137584495
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759033167
- Concern: The Deadlines bullet says `wait_for_exit` is bounded by the configured process deadline; it is bounded by the fixture's own `SHUTDOWN_DEADLINE`, after which it kills and reaps the child.
- Solution: The Deadlines bullet names the fixture's 30 s `SHUTDOWN_DEADLINE` and says the configured process deadline bounds the tracker itself.
- Current-tree verification: `SHUTDOWN_DEADLINE` is 30 s and `wait_for_exit` kills the child on timeout in `tests/common/native_tracker/mod.rs`.
- Resolution reference: docs(issues): [#3116] correct the SI-C drain window, mutation example and deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759114925

### F4 - List SI-C in the EPIC Subissues table now

- PR number: 3118
- Source review ID: 6137584495
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759033182
- Concern: Until T4 lands the EPIC table does not list this sub-issue while its checkpoint and AC4 evidence say the sub-issues are created and done; the EPIC registered SI-A and SI-B when they were created.
- Solution: The EPIC Subissues table lists SI-C (#3116) as row 3, status `TODO`; AC1 and AC4 evidence are qualified for it and the EPIC progress log records it. The AC6 evidence and the Outcome stay for T4. The spec's scope and T4 lines match.
- Current-tree verification: `grep -n '3116' docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the row, the AC1 and AC4 evidence and the log entry.
- Resolution reference: docs(issues): [#2993] list SI-C (#3116) in the EPIC Subissues table
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759115427

### F5 - Keep AC1 open until SI-C is linked

- PR number: 3118
- Source review ID: 6137758436
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759168556
- Concern: The EPIC marks AC1 (all required sub-issues created and linked) done while #3116 has no GitHub sub-issue link; the evidence itself says the maintainer still adds it.
- Solution: AC1 is unchecked with status `TODO` in the EPIC and says it stays open until the link exists; the sub-issue details are unchanged.
- Current-tree verification: `grep -n 'AC1' docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the unchecked box and the `TODO` row.
- Resolution reference: docs(issues): [#2993] keep AC1 open until SI-C (#3116) is linked as a sub-issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759224714

### F6 - Add the required test-review stops to the plan

- PR number: 3118
- Source review ID: 6137758436
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759168578
- Concern: The plan has a design review before the T1 commit but not the maintainer review after the final test increment or the independent Task Reviewer before the PR that `create-issue` requires for test-producing work.
- Solution: T1 requires the maintainer stop before final verification, commit or pull request; T5 names the independent Task Reviewer; the design review is kept.
- Current-tree verification: `.claude/skills/create-issue/SKILL.md` requires both stops; rows T1 and T5 of the spec carry them.
- Resolution reference: docs(issues): [#3116] add the maintainer and Task Reviewer stops to the SI-C plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759225172

### F7 - Wait for the shutdown response in M1

- PR number: 3118
- Source review ID: 6137758436
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759168588
- Concern: Scenario M1 sends one request right after `SIGTERM`; the signal handler marks not ready shortly after, so it can return `200` although shutdown works.
- Solution: M1 polls every 100 ms for at most 3 s until the first non-`200` answer and expects `503` there; the pre-signal check and the held-connection setup are unchanged.
- Current-tree verification: The M1 row of the spec states the poll, its interval and its deadline.
- Resolution reference: docs(issues): [#3116] poll for the first non-200 answer in the manual scenario M1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759265322

### F8 - The audit quotes an ACK with a branch commit id

- PR number: 3118
- Source review ID: 6138243119
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759542635
- Concern: The audit quotes the first ACK with the full id of a pull-request branch commit, in the findings paragraph and the processing log; no durable reference may cite such an id because a rebase changes it.
- Solution: Both places say an ACK of that head; the audit holds no branch commit id.
- Current-tree verification: The commit-id check of `open-pull-request` prints nothing at this head.
- Resolution reference: docs(pr-reviews): [#3116] stop quoting a pull-request branch commit id in the audit of 3118
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759634417

### F9 - The description's Files touched line lists only the new ISSUE.md

- PR number: 3118
- Source review ID: 6138243119
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759542647
- Concern: The pull request also changes the EPIC and adds the audit record; the merge tool copies the body into the merge commit, so a reader would not learn that the EPIC changed.
- Solution: The pull request body's Files touched line lists the three files and what changed in the EPIC. The fix is outside the repository tree, so its durable reference is the reply URL, which states it.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3118 --jq .body` shows the new line; the closing-keyword scan of the body has no match; `git diff --name-only torrust/develop...HEAD` lists exactly those three files.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759635010
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759635010

### F10 - last-updated-utc and the Progress Log of the spec are stale

- PR number: 3118
- Source review ID: 6138243119
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759542654
- Concern: `last-updated-utc` reads 18:03 and the Progress Log has no entry for the commits that changed the Background, the design review, AC2, T1, T5 and M1.
- Solution: The date is current and the log has one entry per review round.
- Current-tree verification: The frontmatter date and the Progress Log entries of the spec.
- Resolution reference: docs(issues): [#3116] bring the SI-C progress log and date up to date
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759635459

### F11 - EPIC checkpoints disagree with the reopened AC1

- PR number: 3118
- Source review ID: 6138243119
- Source URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759542662
- Concern: With AC1 reopened the checkpoint "Epic acceptance criteria reviewed and checked off" is still ticked, and the checkpoint "Subissues created and linked" names only #2999 and #3000.
- Solution: The first checkpoint is unticked with the reason; the second names #3116 as created and listed, waiting for the maintainer's GitHub sub-issue link.
- Current-tree verification: `grep -n 'Epic acceptance criteria reviewed' docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows it unticked.
- Resolution reference: docs(issues): [#2993] keep the EPIC checkpoints consistent with the reopened AC1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3118#discussion_r4759636063

## Processing Log

- 2026-12-01 18:35 UTC - Review 6137584495 by `da2ce7` approved the head and wrote an ACK of it (since superseded by the head moving).
- 2026-12-01 18:41 UTC - Started audit after verifying the four claims against the tree; replied on the four threads at 18:41:48 to 18:41:56 UTC, after the fix commits were pushed (committed 18:38 UTC).
- 2026-12-01 18:42 UTC - Ran `validate-audit-record.py` (0 failures) and resolved the four threads; GraphQL shows no unresolved thread. The audit commit makes the `ACK` of 18:35 UTC stale: the head needs new `ACK`s.
- 2026-12-01 18:46 UTC - Review 6137758436 by `coderabbitai[bot]` arrived with three inline comments. Verified each against the tree and fixed them in three commits (committed 18:47:28, 18:48:07 and 18:51:12 UTC). Replied on the first two threads at 18:50:46 and 18:50:48 UTC, after the first two commits were pushed, and found the third thread only then; replied on it at 18:53:59 UTC, after its commit was pushed.
- 2026-12-01 19:15 UTC - Review 6138243119 by `da2ce7` approved the head with four inline comments, and the maintainer wrote an ACK of the same head at 19:00 UTC. Verified each finding against the tree, fixed three in commits (pushed before replying) and the fourth in the pull request body (edited before replying), and replied on the four threads at 19:21 to 19:22 UTC.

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
