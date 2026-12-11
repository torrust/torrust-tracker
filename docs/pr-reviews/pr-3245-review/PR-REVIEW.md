---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3245 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3245.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3245-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3245-f2 | coderabbitai[bot] | Minor | other | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - Clear the inherited tracker configuration before spawning the child

- PR number: 3245
- Source review ID: 6305220822
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4892900233
- Concern: If the shell exports `TORRUST_TRACKER_CONFIG_TOML` or `TORRUST_TRACKER_CONFIG_OVERRIDE_*`, the child ignores or overrides the generated file (inline TOML and per-value overrides take priority over the path), so the `info` test could fail on a developer's machine.
- Solution: The test removes `TORRUST_TRACKER_CONFIG_TOML` and every `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable from the child's environment before setting the fixture path.
- Current-tree verification: `TORRUST_TRACKER_CONFIG_TOML='[metadata]' TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__LISTED=true cargo test -p torrust-tracker-e2e-tools --test profiling_output` passes both tests (stable Rust toolchain); an inherited `[metadata]` inline configuration would otherwise make the child fail to start.
- Resolution reference: test(e2e-tools): [#3239] isolate the profiling output tests from the inherited tracker configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4892972768

### F2 - The audit record is flagged as an out-of-scope change

- PR number: 3245
- Source review ID: 6305420760
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#pullrequestreview-6305420760
- Concern: The failed "Out of Scope Changes" pre-merge check asks to remove `docs/pr-reviews/pr-3245-review/PR-REVIEW.md` from the pull request and keep review audit records in a separate process change.
- Solution: No change. The `process-pr-review` skill makes the PR author create and keep this record in the pull request that receives the review; removing it would break the process, and changing the process is outside this PR.
- Current-tree verification: `grep -n "The PR author owns one tracked audit record" .claude/skills/process-pr-review/SKILL.md` matches the first lines of the skill; `ls docs/pr-reviews` lists one folder per recent pull request.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3245#issuecomment-7632713865
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#issuecomment-7632713865

## Processing Log

- 2026-12-11 19:39 UTC - Started audit for review 6305220822 (`coderabbitai[bot]`, COMMENTED, one inline finding).
- 2026-12-11 19:43 UTC - Pushed the fix and audit commits, replied on and resolved the thread (F1).
- 2026-12-11 19:52 UTC - Started round 2: review 6305420760 (`coderabbitai[bot]`, COMMENTED, a failed pre-merge check with no inline thread). Row F2 declined with a PR conversation reply; no code change.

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
