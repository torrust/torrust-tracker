---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3369 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3369.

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

All findings come from review 6514330961 by `da2ce7`, submitted on 2026-12-26 with the state `APPROVED`. F1 and F2
are its inline comments; F3 to F7 are in its body, in the order of the body. The severities are the reviewer's.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | `review-finding:pr-3369-f1` | `da2ce7` | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | `review-finding:pr-3369-f2` | `da2ce7` | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | `review-finding:pr-3369-f3` | `da2ce7` | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | `review-finding:pr-3369-f4` | `da2ce7` | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | `review-finding:pr-3369-f5` | `da2ce7` | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | `review-finding:pr-3369-f6` | `da2ce7` | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | `review-finding:pr-3369-f7` | `da2ce7` | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The fix changes what the container reports, and the specification does not say so

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#discussion_r5060440301
- Concern: Today a stuck service leaves the health check without an answer, so the container turns unhealthy. With the limit of 2 seconds the report arrives in time and with HTTP `200`, which the container check counts as healthy. The specification presented the answer in time as a gain and did not name the change.
- Solution: The maintainer was asked in the session that processed this review and accepted the change on 2026-12-28 at 10:12 UTC with the words "Accept and record". The specification records it: a section "What the fix changes for a monitor", Q3 in Design Decisions, an Out of Scope item, a risk, and the HTTP `200` in AC2. Q1 points to Q3.
- Current-tree verification: Read `probe_services` in `packages/axum-health-check-api-server/src/handlers.rs`: it returns `Json<Report>` with no status code. Read `src/bin/http_health_check.rs`: it exits `0` when `response.status().is_success()`. `grep -n "Q3" ISSUE.md` shows the new section, the decision, the table row, the Out of Scope item and the risk.
- Resolution reference: docs(issues): [#3365] record that the container stays healthy after the fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#discussion_r5072861781

### F2 - Parts of AC2, AC3 and AC4 have no planned test

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#discussion_r5060440306
- Concern: The planned tests assert the failed check of one silent listener. Nothing planned asserts the real result of the other services (AC2), the single `WARN` (AC3) or that the connection closes when the client left first (AC4).
- Solution: The Regression Test Strategy plans three tests for each service: R1 with a passing service next to the silent one (AC1, AC2), R2 for exactly one `WARN` line that names the URL of the silent listener (AC3), and R3 where the silent listener reads the end of the stream after an abandoned health check (AC4). AC5 relies on the existing tests. T1 names the tests, and T2 says that the `WARN` line names the probed URL.
- Current-tree verification: Read the Regression Test Strategy table of `ISSUE.md`. Read `packages/axum-health-check-api-server/tests/server/contract.rs`: the test of the probe that panicked registers two services. Read `packages/test-helpers/src/logging.rs`: `setup` captures `WARN` lines in a buffer that tests can read.
- Resolution reference: docs(issues): [#3365] plan regression tests for every acceptance criterion
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#discussion_r5072862072

### F3 - The M1 command lacks its arguments and M2 cannot use the same script

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#pullrequestreview-6514330961
- Concern: The command of M1 lacks the three arguments of the script. M2 says "the same script", but port 17070 is fixed in three lines of it.
- Solution: The script takes the port of the silent service as an optional fourth argument, 17070 when it is not given. M1 shows the full command and M2 adds `11212`. Both reproductions were run with the final script, the REST API one for the first time; both reproduce the bug and are V1 and V2 of the evidence file. The specification no longer says that the REST API probe was not run.
- Current-tree verification: Ran `unshare -rn bash evidence/v1-stuck-service.sh <binary> evidence/v1-tracker.toml <run directory>` and the same with `11212`: both ended with exit code 0, no answer in 30 seconds and 1, 7 and 7 open connections. `shellcheck` passes on the script.
- Resolution reference: docs(issues): [#3365] reproduce the bug for the REST API with a port argument
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#issuecomment-8147342460

### F4 - The paragraph about the Python parts describes parts that do not exist

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#pullrequestreview-6514330961
- Concern: The paragraph says that the Python parts hold a lock or edit a configuration file. The one Python part opens a listener; `sed` edits the configuration.
- Solution: The paragraph now describes the one Python part: it opens a listener that accepts connections and never answers.
- Current-tree verification: `grep -n python3 evidence/v1-stuck-service.sh` shows one use, the listener. Read the paragraph under the Manual Verification Scenarios table.
- Resolution reference: docs(issues): [#3365] describe the one Python part of the reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#issuecomment-8147342460

### F5 - The specification does not name its pull request

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#pullrequestreview-6514330961
- Concern: `related-pr` is `null` and the progress log does not name pull request 3369, which the `open-pull-request` skill asks for.
- Solution: The frontmatter has `related-pr: 3369` and the references list the pull request. The first progress log entry of 2026-12-28 names it with its URL.
- Current-tree verification: `grep -n 3369 ISSUE.md` shows the frontmatter field, the progress log entry and the references.
- Resolution reference: docs(issues): [#3365] record pull request 3369 in the specification; docs(issues): [#3365] record that the container stays healthy after the fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#issuecomment-8147342460

### F6 - Say where the 2 seconds live

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#pullrequestreview-6514330961
- Concern: The specification does not say where the value of the limit is defined. Both server packages share `axum-server`, so one constant there would serve both probes.
- Solution: Design and Ownership Review has a point "Where the value lives": one constant in `packages/axum-server`, used by both probes. The UDP probe keeps its own value.
- Current-tree verification: `grep -n torrust-tracker-axum-server packages/axum-http-server/Cargo.toml packages/axum-rest-api-server/Cargo.toml` shows the dependency in both, and both `server.rs` files import `torrust_tracker_axum_server::error_chain::error_chain`.
- Resolution reference: docs(issues): [#3365] say where the time limit of the probes lives
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#issuecomment-8147342460

### F7 - The network rule goes away only with the namespace

- PR number: 3369
- Source review ID: 6514330961
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3369#pullrequestreview-6514330961
- Concern: The script leaves its `nft` rule to the end of the network namespace. Deleting the table in the trap would also cover a run as root without `unshare`.
- Solution: The trap of the script deletes the table. A run as root without `unshare` was not tried.
- Current-tree verification: In a network namespace, `nft add table ip stuck`, then a subshell with the trap command `nft delete table ip stuck`, then `nft list tables` printed no table. Both reproductions ran with the final script and ended with exit code 0.
- Resolution reference: docs(issues): [#3365] delete the network rule when the reproduction ends
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3369#issuecomment-8147342460

## Processing Log

- 2026-12-28 10:12 UTC - The maintainer answered the question of F1 in the session that processed the review: the
  change for the container is accepted and recorded in the specification.
- 2026-12-28 10:31 UTC - Pushed the fixes of F1 to F7, and one more commit that answers no finding:
  "docs(issues): [#3365] cite the tested commit of the evidence by its subject".
- 2026-12-28 10:31 UTC - Replied on the threads of F1 and F2 and answered F3 to F7 in one conversation comment.
- 2026-12-28 10:33 UTC - Started audit. Late start: the three replies were posted before this record existed. Review
  6514330961 by `da2ce7` holds seven findings, F1 to F7. The Greptile summary has no finding, and CodeRabbit
  reviewed nothing.
- 2026-12-28 10:33 UTC - The validation script reported no failure. Resolved the threads of F1 and F2.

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
