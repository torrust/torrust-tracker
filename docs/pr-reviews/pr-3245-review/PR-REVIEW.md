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
| F3 | review-finding:pr-3245-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3245-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3245-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3245-f6 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3245-f7 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3245-f8 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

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

### F3 - The test placement and helper reuse are not recorded

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893421636
- Concern: The spec asks the implementer to record why the test lives where it does and whether the `native_tracker` helpers fit; neither the spec entry, the evidence nor the test says why the test is in `packages/e2e-tools/tests/` with its own spawn code.
- Solution: The spec progress log and a new V4 section of the evidence record the reason: `CARGO_BIN_EXE_profiling` exists only for tests of the package that owns the binary, and the root crate's `tests/common` is not reachable from it.
- Current-tree verification: `grep -n "Test placement" docs/issues/open/3239-profiling-stdout-shutdown-message/ISSUE.md` matches, and `grep -n "V4 - Test placement" docs/issues/open/3239-profiling-stdout-shutdown-message/manual-verification-evidence.md` matches.
- Resolution reference: docs(issues): [#3239] record the test placement and point AC4 at its evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893531252

### F4 - The AC4 row cites evidence that does not cover AC4

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893421644
- Concern: All five Acceptance Verification rows cite the same evidence cell, which covers the streams and the exit code but not the rustdoc and `docs/profiling.md` that AC4 is about.
- Solution: The AC4 row now cites the two documentation commits by subject and a grep that shows only the intended mentions remain.
- Current-tree verification: `grep -n "^| AC4" docs/issues/open/3239-profiling-stdout-shutdown-message/ISSUE.md` shows the commit subjects.
- Resolution reference: docs(issues): [#3239] record the test placement and point AC4 at its evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893532067

### F5 - "or below" points at no output

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893421663
- Concern: No example output follows the paragraph on `docs/profiling.md`, so "the output above or below" is wrong.
- Solution: Dropped "or below".
- Current-tree verification: `sed -n 122,123p docs/profiling.md` reads "does not appear in the output above."
- Resolution reference: docs(profiling): [#3239] fix the reference to output that does not follow the paragraph
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893532873

### F6 - The reason for the two dev-dependencies is not recorded

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893421674
- Concern: The `add-rust-dependency` skill asks the change to say why a dependency is added; the commit and description do not.
- Solution: A comment above the two dev-dependencies in `packages/e2e-tools/Cargo.toml` says what each is for, and the commit that adds the comment says it; the earlier commit keeps its message (history is not rewritten).
- Current-tree verification: `sed -n 24,30p packages/e2e-tools/Cargo.toml` shows the comment.
- Resolution reference: chore(e2e-tools): [#3239] record why the two dev-dependencies are needed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893533601

### F7 - A Windows temporary path breaks the TOML string

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893421679
- Concern: The absolute database path goes into a TOML basic string, where a Windows backslash starts an escape, so the configuration would fail to parse on Windows.
- Solution: The configuration uses the relative path `./sqlite3.db`, as the profiling configuration does; the child already runs in the temporary directory.
- Current-tree verification: `grep -n "sqlite3.db" packages/e2e-tools/tests/profiling_output.rs` shows only the relative path; `cargo test -p torrust-tracker-e2e-tools --test profiling_output` passes both tests (stable Rust toolchain).
- Resolution reference: test(e2e-tools): [#3239] use a relative database path in the profiling test configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#discussion_r4893534338

### F8 - The title has no `[#3239]`

- PR number: 3245
- Source review ID: 6305901388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3245#pullrequestreview-6305901388
- Concern: The title has no `[#3239]`; the `open-pull-request` skill asks for the implemented issue's reference so the merge subject links it.
- Solution: Added `[#3239]` to the PR title (a change outside the repository tree).
- Current-tree verification: `gh pr view 3245 --json title` returns `fix(profiling): [#3239] log the shutdown message as a record instead of printing it on stdout`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3245#issuecomment-7633876495
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3245#issuecomment-7633876495

## Processing Log

- 2026-12-11 19:39 UTC - Started audit for review 6305220822 (`coderabbitai[bot]`, COMMENTED, one inline finding).
- 2026-12-11 19:43 UTC - Pushed the fix and audit commits, replied on and resolved the thread (F1).
- 2026-12-11 19:52 UTC - Started round 2: review 6305420760 (`coderabbitai[bot]`, COMMENTED, a failed pre-merge check with no inline thread). Row F2 declined with a PR conversation reply; no code change.
- 2026-12-11 20:28 UTC - Started round 3: review 6305901388 (da2ce7, APPROVED, five inline findings and a title nit). Fixes committed in separate commits; the title edited.
- 2026-12-11 20:31 UTC - Pushed the fix and audit commits, replied on and resolved the five threads (F3-F7), edited the title and posted the consolidated response (F8).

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
