---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3389 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3389.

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
| F1 | review-finding:pr-3389-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3389-f2 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3389-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3389-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3389-f5 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F2 | NO_ACTION | SUPERSEDED |
| F6 | review-finding:pr-3389-f6 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3389-f7 | greptile-apps[bot] | Minor (inferred) | other | ORIGINAL | NO_ACTION | RESOLVED |

## Finding Details

### F1 - The `deny.toml` step excludes crates that depend on a restricted crate

- PR number: 3389
- Source review ID: 6530241142
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073784830
- Concern: Step 9 of the checklist applied only to a library or server in a restricted layer, but a tool or a library outside those layers that depends on a restricted crate also needs an entry in that crate's `wrappers` list. Following the kinds column would skip the edit and `cargo deny check bans` would fail.
- Solution: Step 9 now says to add the crate to the `wrappers` list of every restricted crate it depends on, and its kinds column says any kind: a crate in a restricted layer, or one that depends on a restricted crate. This matches the condition already in the table "Artifacts that name packages".
- Current-tree verification: Read step 9 of the checklist table and the `deny.toml` row of the artifacts table in `docs/issues/open/3386-package-creation-guide/ISSUE.md`: both state the dependency condition.
- Resolution reference: docs(issues): apply the deny.toml step of #3386 to any crate that depends on a restricted crate
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073910898

### F2 - The doc-test command fails for a binary-only crate

- PR number: 3389
- Source review ID: 6530241142
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073784834
- Concern: Step 13 required `cargo test --doc -p <crate>` for every kind, including binary-only tools. Cargo rejects that command for a package with no library target, so the checks could not pass for the binary-only case of scenario M2.
- Solution: Step 13 now gives the doc-test command only for a crate with a library target. The scope also adds the same note to the "Testing Packages" section of `packages/AGENTS.md`, which gives the command with no condition.
- Current-tree verification: Ran `cargo test --doc -p torrust-tracker-e2e-tools` (stable Rust toolchain of the workspace) on a binary-only package: it printed `error: no library targets found in package` and exited 101. Read step 13 in the specification: the command is conditional.
- Resolution reference: docs(issues): limit the doc-test command of #3386 to crates with a library target
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073911188

### F3 - Step 4 needs the exception for a path-only self dev-dependency

- PR number: 3389
- Source review ID: 6530247653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073790204
- Concern: Step 4 says workspace dependencies carry `version` and `path`, but the self dev-dependency of step 10 must omit `version`: the test-support ADR says a versioned self dev-dependency makes `cargo package` fail.
- Solution: Step 4 now states the exception: a package's dev-dependency on itself (step 10) has `path` only. Step 10 names it as the path-only self dev-dependency.
- Current-tree verification: Read rule A.3 of `docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md` ("It has no `version`") and steps 4 and 10 of the specification.
- Resolution reference: docs(issues): state that a self dev-dependency has no version in the spec of #3386
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073911441

### F4 - The test-support rule leaves out shared fixtures

- PR number: 3389
- Source review ID: 6530247653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073790217
- Concern: A library can expose a fixture that other packages' tests use without exposing a mock. The ADR requires that fixture behind the `testing` feature too, so the kinds column of step 10 and the summary of the `testing` feature in the Background should include shared fixtures.
- Solution: The Background summary and step 10 now say a mock or fixture that other packages' tests use, citing the ADR's amendment of 2026-11-16, and the kinds column of step 10 says a library with a shared mock or fixture. The summary also names the `cargo machete` ignore entry the amendment describes.
- Current-tree verification: Read the amendment of 2026-11-16 in the ADR (rule D covers any test fixture other packages' tests use) and `packages/primitives/Cargo.toml`, whose `testing` feature gates `peer::fixture` and whose `[package.metadata.cargo-machete]` ignores the self dev-dependency.
- Resolution reference: docs(issues): include shared fixtures in the testing-feature rule of the spec of #3386
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073911710

### F5 - Step 13 gives a doc-test command that fails for binary-only packages

- PR number: 3389
- Source review ID: 6530247653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073790222
- Concern: The same concern as F2: `cargo test --doc -p <crate>` fails for a package with no library target, and step 13 applies it to all kinds. The comment adds that `packages/AGENTS.md` line 133 has the same unconditional command.
- Solution: No further change: the commit that fixes F2 makes the command conditional and adds the `packages/AGENTS.md` note to the scope.
- Current-tree verification: Same verification as F2.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073912034
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073912034

### F6 - The audit marked F1 and F2 resolved before their replies existed

- PR number: 3389
- Source review ID: 6530416144
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073928833
- Concern: At commit `c744d867c` the audit recorded F1 and F2 as `RESOLVED`, but both threads were unresolved and had no replies. GitHub is authoritative for review-thread state, so the rows should stay `OPEN` until the replies and resolutions happen, and then record the real reply URLs.
- Solution: The concern was correct for that commit: the audit start was committed and pushed with the final thread states and placeholder reply URLs, before the replies. The replies were posted after the push, the open threads were resolved, and the next commit recorded the real reply URLs. No further change to the rows; the mistake is logged in the Processing Log.
- Current-tree verification: A GraphQL fetch of the review threads showed the threads of F1 to F5 resolved (F1, F2 and F5 by `josecelano-bot`, F3 and F4 by `coderabbitai[bot]`). `validate-audit-record.py --pr-number 3389` reported 0 failures.
- Resolution reference: docs(pr-reviews): record the replies to F1 to F5 in the PR #3389 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5077338933

### F7 - Review 6530209725 is skipped because of its author

- PR number: 3389
- Source review ID: 6530416144
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5073928847
- Concern: The log skips review 6530209725 only because it came from `claude[bot]`, while the repository asks to run `process-pr-review` on every review received, whoever wrote it. The reviewer asks to read that review and record its findings, or record that it has no actionable request.
- Solution: No action. The maintainer decided on 2026-12-28, in the session of this pull request's author, that this review is not processed (his words: "No, skip it"). The Processing Log records the decision and corrects the earlier entry that said he had been told.
- Current-tree verification: Read the Processing Log of this record: it names review 6530209725, the decision and its date.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5077339210
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3389#discussion_r5077339210

## Processing Log

- 2026-12-28 12:28 UTC - Started audit. Reviews on the pull request: 6530241142 (`greptile-apps[bot]`, two inline comments) and 6530247653 (`coderabbitai[bot]`, three inline comments), both on commit `f9d27f7c1`. Review 6530209725 (`claude[bot]`) is not processed: that account is not one of the reviewers this pull request's author processes, and the maintainer was told.
- 2026-12-28 12:28 UTC - Recorded F1 to F5 and committed the fixes for F1 to F4; F5 is a re-raise of F2. Replies are not posted yet.
- 2026-12-28 12:34 UTC - Pushed the fixes and the audit start (head `c744d867c`), then replied on the five threads between 12:33:41 and 12:33:49 UTC and recorded the reply URLs. CodeRabbit had resolved the threads of F3 and F4 after the replies; resolved the threads of F1, F2 and F5. `validate-audit-record.py --pr-number 3389` reported 5 rows and 0 failures. A GraphQL fetch showed no unresolved thread.
- 2026-12-28 18:25 UTC - Correction of two earlier entries. The first entry says "the maintainer was told" about review 6530209725; when that entry was written and pushed he had not been told. He was told later the same day, and he decided on 2026-12-28, in the author's session, that the review is not processed ("No, skip it"). The same commit recorded F1 to F5 with their final thread states before the replies were posted (finding F6).
- 2026-12-28 18:25 UTC - Recorded review 6530416144 (`greptile-apps[bot]`, two inline comments on commit `c744d867c`) as F6 and F7, after replying on both threads at 18:24:42 and 18:24:44 UTC. The threads are not resolved yet.
- 2026-12-28 18:26 UTC - Resolved the threads of F6 and F7. A GraphQL fetch showed no unresolved thread. `validate-audit-record.py --pr-number 3389` reported 7 rows and 0 failures.
- 2026-12-28 18:30 UTC - Correction of the previous entry, which says the threads of F6 and F7 were resolved by the author. A GraphQL fetch of `resolvedBy` showed that `greptile-apps[bot]` resolved the thread of F6 after the reply; the author resolved only the thread of F7.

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
