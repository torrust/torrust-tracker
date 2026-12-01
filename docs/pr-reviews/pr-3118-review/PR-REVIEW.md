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

Findings F1 to F4 come from review 6137584495 by `da2ce7` (four inline comments: two Minor, one Nit, one Suggestion), approved with `ACK f9eb2aa9e32b31b31f980b45d7934b64e934eaff`, on the head of the commit `docs(issues): [#3116] add issue specification for SI-C of EPIC #2993`. The `claude[bot]` review (6137157155, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` status comment (7320477967, a review-limit notice) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3118-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3118-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3118-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3118-f4 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |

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

## Processing Log

- 2026-12-01 18:35 UTC - Review 6137584495 by `da2ce7` approved the head and wrote `ACK f9eb2aa9e32b31b31f980b45d7934b64e934eaff`.
- 2026-12-01 18:41 UTC - Started audit after verifying the four claims against the tree; replied on the four threads at 18:41:48 to 18:41:56 UTC, after the fix commits were pushed (committed 18:38 UTC).
- 2026-12-01 18:42 UTC - Ran `validate-audit-record.py` (0 failures) and resolved the four threads; GraphQL shows no unresolved thread. The audit commit makes the `ACK` of 18:35 UTC stale: the head needs new `ACK`s.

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
