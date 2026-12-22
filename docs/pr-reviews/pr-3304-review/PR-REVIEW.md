---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3304 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3304.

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

All rows come from CodeRabbit (`coderabbitai[bot]`) inline threads of review 6358264632 (round 1, head f3eec016b).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3304-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3304-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3304-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3304-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Reproduce with the workspace tracing-core version

- PR number: 3304
- Source review ID: 6358264632
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935187985
- Concern: The reproduction pinned tracing-core 0.1.37 while Cargo.lock resolves 0.1.36 (Cargo.lock lines 5560-5561), so V1 did not use the versions of the failing binary.
- Solution: Pinned tracing-core 0.1.36 in the evidence manifest, reran the reproduction (no lock: 36 and 29 misses of 320000; with lock: 0), recorded the earlier 0.1.37 run as such, and corrected two spec lines that still said 0.1.37 and "all 41".
- Current-tree verification: Read Cargo.lock lines 5559-5561 (tracing-core 0.1.36); grep of the issue folder for 0.1.37 and "all 41" shows only the labelled earlier-run note.
- Resolution reference: docs(issues): [#3303] fix the reproduction pin and the verification steps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935568063

### F2 - Cover the span tests with the shared lock

- PR number: 3304
- Source review ID: 6358264632
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935188003
- Concern: layers_told_about_a_new_span calls with_default without written_by, so a lock only in written_by leaves it unlocked and AC1 is not met.
- Solution: Widened In Scope: every with_default of the module (written_by and layers_told_about_a_new_span) goes through one helper that takes the lock.
- Current-tree verification: grep with_default src/bootstrap/logging.rs shows two calls (lines 343 and 565); ISSUE.md In Scope names both.
- Resolution reference: docs(issues): [#3303] fix the reproduction pin and the verification steps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935568523

### F3 - Provide the whole-binary verification steps

- PR number: 3304
- Source review ID: 6358264632
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935188019
- Concern: M2 gave no build or loop command, M3 referred to absent steps, and the V2 evidence section had no procedure.
- Solution: Added the V2 procedure (build both binaries, loop 1000 runs, count non-zero exits, expected before and after) and concrete M1 to M3 commands in the spec.
- Current-tree verification: Read V2 in manual-verification-evidence.md and the M1 to M3 rows of ISSUE.md: M2 and M3 reference the V2 procedure for both feature sets.
- Resolution reference: docs(issues): [#3303] fix the reproduction pin and the verification steps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935568955

### F4 - Document how to run the unlocked variant

- PR number: 3304
- Source review ID: 6358264632
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935188034
- Concern: The reproduction always took the lock, so the documented steps ran the locked variant twice.
- Solution: The lock is taken only when WITH_LOCK is set; V1 steps and the M1 row give the commands for the unlocked and locked runs.
- Current-tree verification: Read evidence/stress-repro-main.rs.txt (lock guarded by std::env::var_os("WITH_LOCK")) and V1 step 3.
- Resolution reference: docs(issues): [#3303] fix the reproduction pin and the verification steps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3304#discussion_r4935569403

## Processing Log

- 2026-12-15 19:14 UTC - Started audit; fixes for F1 to F4 were committed before the audit and verified against the tree. A second signed commit corrected two stale figures found while verifying F1.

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
