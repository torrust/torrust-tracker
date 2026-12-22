---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
last-updated-utc: "2026-12-21 23:20"
---

# Manual Verification Evidence

## Purpose

Record what the prepared implementation branch establishes for the issue's manual scenarios. Results that require the published branch or the repository checks remain open.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-01 18:24–18:39.
- Artifact under test: the sixteen prepared implementation commits, through `docs(skills): [#3073] correct the dictionary formatter path in run-linters`.
- Environment: local repository checkout based on `develop` `c2d60c0bc`.
- Prerequisites: the merged issue specification and the sixteen prepared changes were available locally.

## Verification Processes

### V1 - Every change rests on its basis

- Goal: compare every planned change with the passage, code, or history cited in its commit body.
- Initial state: the sixteen commits had been replayed on current `develop`; one template conflict was resolved against the current reply-file convention.
- Status: `DONE`

#### Steps Performed

1. Read the 72 labels in the merged specification and the `Friction:` and `Basis:` pairs in `git log --format=%B refs/remotes/work/develop..HEAD`. The two sets contain the same 72 labels, once each.
2. For each `path:line` basis, read that line from the prepared branch head with `git show HEAD:<path>`; for each revision-qualified basis, read the named revision with `git show <revision>:<path>`; read the cited historical commits where the basis names practice.
3. Compare the prepared changes with the merged specification's planned passages, including the four files that changed on `develop` after the branch base. The current reviewer-artifact heading is `Agents and Artifacts`, so the T8 pointer and its basis name that section.

#### Observed Result

The cited passages support the corresponding changed text. No planned row was already satisfied by current `develop`; each of the 72 has a change in its planned file family. The formatter-path correction is separate and carries no `Friction:` label.

<!-- cspell:ignore reearned subshell unexcluded unsourced -->

| Label | Changed file(s) | Basis at the prepared head or named revision | Result |
| --- | --- | --- | --- |
| `process-pr-review-validator-limit-sentence-inverted` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/process-pr-review/SKILL.md:147 - Stamp an event only after it | Verified |
| `audit-validator-concern-unchecked-against-source` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/process-pr-review/scripts/validate-audit-record.py:166 check_row reads only fixed fields | Verified |
| `process-pr-review-fix-reply-deferred-to-resolution` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/wait-for-pr-review/SKILL.md:178 - If you fixed something, commit, push, | Verified |
| `process-pr-review-author-reply-reviews-unexcluded` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/wait-for-pr-review/SKILL.md:165 Process each review, other than your own | Verified |
| `process-pr-review-pr-body-refresh-unruled` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:308 - [ ] PR body still matches | Verified |
| `audit-validator-requires-repository-root` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/process-pr-review/scripts/validate-audit-record.py:79 default audit path is relative | Verified |
| `audit-validator-comments-file-capture-point-unstated` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/process-pr-review/scripts/validate-audit-record.py:103 if args.comments_file: | Verified |
| `process-pr-review-checklist-omits-commit-id-check` | `.claude/skills/process-pr-review/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:80 the next rebase. Run this check from | Verified |
| `pr-review-template-reviewer-id-placeholder-lacks-na` | `docs/templates/PR-REVIEW-TEMPLATE.md` | .claude/skills/process-pr-review/SKILL.md:272 the original ID when reassigned; otherwise use | Verified |
| `pr-review-template-log-append-point-ambiguous` | `docs/templates/PR-REVIEW-TEMPLATE.md` | docs/templates/PR-REVIEW-TEMPLATE.md:126 Completion Rules follows Processing Log | Verified |
| `pr-review-template-resolution-reference-cell-grammar-unstated` | `docs/templates/PR-REVIEW-TEMPLATE.md` | .claude/skills/process-pr-review/scripts/validate-audit-record.py:204 resolution references split on semicolons | Verified |
| `pr-review-template-review-id-placeholder-unexplained` | `docs/templates/PR-REVIEW-TEMPLATE.md` | .claude/skills/process-pr-review/scripts/validate-audit-record.py:181 review ID compared as a whole string | Verified |
| `review-pr-description-item-unanchored` | `.claude/skills/review-pr/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:180 PR body content requirements | Verified |
| `review-pr-issue-link-forms-omit-related-to` | `.claude/skills/review-pr/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:199 spec-only PR uses Related to | Verified |
| `review-pr-closes-keyword-vs-spec-state-unchecked` | `.claude/skills/review-pr/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:203 closing requires full resolution | Verified |
| `review-pr-ack-not-reearned-after-force-push` | `.claude/skills/review-pr/SKILL.md` | .claude/skills/merge-pull-request/SKILL.md:80 ACK names one head commit | Verified |
| `review-pr-discussion-round-mode-missing` | `.claude/skills/review-pr/SKILL.md` | docs/discussions/AGENTS.md:69 opening-round block criteria | Verified |
| `review-pr-unwrap-rule-unsourced` | `.claude/skills/review-pr/SKILL.md` | .claude/skills/handle-errors-in-code/SKILL.md:146 unwrap policy distinguishes production | Verified |
| `review-pr-log-correction-form-unpointed` | `.claude/skills/review-pr/SKILL.md` | docs/templates/PR-REVIEW-TEMPLATE.md:120 append-only Processing Log correction | Verified |
| `resolve-review-threads-resolve-before-push-unchecked` | `.claude/skills/resolve-review-threads/SKILL.md` | .claude/skills/resolve-review-threads/SKILL.md:3 description: Resolve a pull request's review threads | Verified |
| `resolve-review-threads-single-resolve-skips-reply-check` | `.claude/skills/resolve-review-threads/SKILL.md` | .claude/skills/resolve-review-threads/SKILL.md:78 only proceed with all_replied | Verified |
| `open-pull-request-commit-id-check-blob-stderr` | `.claude/skills/open-pull-request/SKILL.md` | 66c12ffe1:.claude/skills/open-pull-request/SKILL.md:95 empty output means no branch commit id | Verified |
| `open-pull-request-id-check-exit-123-when-clean` | `.claude/skills/open-pull-request/SKILL.md` | 66c12ffe1:.claude/skills/open-pull-request/SKILL.md:95 empty output means no branch commit id | Verified |
| `open-pull-request-commit-id-check-stale-develop` | `.claude/skills/open-pull-request/SKILL.md` | 66c12ffe1:.claude/skills/open-pull-request/SKILL.md:90 comparison uses the remote develop | Verified |
| `open-pull-request-link-table-lacks-informing-form` | `.claude/skills/open-pull-request/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:203 closing requires full resolution | Verified |
| `open-pull-request-type-table-closes-sliced-issue` | `.claude/skills/open-pull-request/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:203 closing requires full resolution | Verified |
| `open-pull-request-closing-keyword-adjective-unwarned` | `.claude/skills/open-pull-request/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:220 pattern includes closed | Verified |
| `commit-changes-subject-reword-unnamed` | `.claude/skills/open-pull-request/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:128 Other rewrites permit rewording | Verified |
| `commit-changes-hook-step-list-stale` | `.claude/skills/commit-changes/SKILL.md` | contrib/dev-tools/git/hooks/pre-commit.sh:51 declare -a STEPS=( | Verified |
| `commit-changes-format-project-words-path-stale` | `.claude/skills/commit-changes/SKILL.md` | contrib/dev-tools/git/hooks/pre-commit.sh:52 hook invokes the checks path | Verified |
| `agents-md-commit-scope-reads-mandatory` | `AGENTS.md` | .claude/skills/commit-changes/SKILL.md:34 scope is optional | Verified |
| `agents-md-commit-type-list-diverges` | `AGENTS.md` | .claude/skills/commit-changes/SKILL.md:43 ### Commit Types | Verified |
| `git-hook-setup-section-copied-in-four-skills` | `.claude/skills/commit-changes/SKILL.md`, `.claude/skills/push-changes/SKILL.md` | AGENTS.md:113 6. Documentation single source of truth: do | Verified |
| `pre-push-step-list-copied-in-four-guides` | `.claude/skills/push-changes/SKILL.md`, `.claude/skills/run-pre-commit-checks/SKILL.md` | AGENTS.md:113 6. Documentation single source of truth: do | Verified |
| `pre-commit-linter-binary-unexplained` | `.claude/skills/run-pre-commit-checks/SKILL.md`, `contrib/dev-tools/git/hooks/pre-commit.sh` | .claude/skills/install-linter/SKILL.md:11 The project uses a unified linter binary | Verified |
| `run-pre-commit-checks-gate-example-double-run` | `.claude/skills/run-pre-commit-checks/SKILL.md` | .claude/skills/run-pre-commit-checks/SKILL.md:29 installed hook runs automatically | Verified |
| `run-pre-commit-checks-git-index-file-unmentioned` | `.claude/skills/run-pre-commit-checks/SKILL.md` | contrib/dev-tools/checks/frontmatter-validator/src/bin/frontmatter-validator/git.rs:50 /// Variables that can redirect a Git | Verified |
| `run-linters-lint-config-location-stale` | `.claude/skills/run-linters/references/linters.md`, `.claude/skills/run-linters/SKILL.md` | Cargo.toml:224 [workspace.lints.rust] | Verified |
| `agents-md-rustflags-location-stale` | `AGENTS.md` | Cargo.toml:224 [workspace.lints.rust] | Verified |
| `create-issue-bug-rule-lacks-observed-qualifier` | `.claude/skills/create-issue/SKILL.md` | .claude/skills/fix-bug/SKILL.md:20 Use this skill whenever the requested work | Verified |
| `create-issue-bug-draft-checklist-omits-reproduction` | `.claude/skills/create-issue/SKILL.md` | .claude/skills/fix-bug/SKILL.md:135 ### Reproduce Before Review | Verified |
| `create-issue-init-list-omits-conditional-sections` | `.claude/skills/create-issue/SKILL.md` | docs/templates/ISSUE.md:69 Write Not applicable when these concerns do | Verified |
| `create-issue-branch-key-vs-epic-template` | `.claude/skills/create-issue/SKILL.md` | docs/skills/semantic-skill-link-convention.md:173 Required metadata fields for EPIC specs: | Verified |
| `create-issue-open-status-value-unnamed` | `.claude/skills/create-issue/SKILL.md` | contrib/dev-tools/checks/frontmatter-validator/README.md:97 2. Use a lifecycle status that fits | Verified |
| `create-issue-move-skips-old-path-search` | `.claude/skills/create-issue/SKILL.md` | .claude/skills/create-issue/SKILL.md:410 3. Search for live references to the | Verified |
| `create-issue-autolink-check-cross-repo-unstated` | `.claude/skills/create-issue/SKILL.md` | .claude/skills/write-markdown-docs/SKILL.md:61 owner/repo#42 → cross-repo issue link | Verified |
| `closing-keyword-rule-restated-without-scan` | `.claude/skills/create-issue/SKILL.md`, `.claude/skills/reopen-issue/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:206 The keyword closes the issue wherever it | Verified |
| `reopen-issue-issue-body-link-timing-unstated` | `.claude/skills/reopen-issue/SKILL.md` | .claude/skills/reopen-issue/SKILL.md:131 Step 6 commits and opens the PR | Verified |
| `issue-template-retrospective-trigger-mismatch` | `docs/templates/ISSUE.md` | .claude/skills/create-issue/SKILL.md:166 - An evidence-based implementation completion review that | Verified |
| `issue-template-independent-reviewer-undefined` | `docs/templates/ISSUE.md` | docs/agents/orchestration.md:100 ## Agents and Artifacts | Verified |
| `issue-template-progress-log-stamp-source-unstated` | `docs/templates/ISSUE.md` | .claude/skills/process-pr-review/SKILL.md:147 event stamps use observed times | Verified |
| `issue-template-ac-ticking-authority-unstated` | `docs/templates/ISSUE.md` | .claude/skills/implement-task/SKILL.md:72 - Do not verify your own acceptance | Verified |
| `epic-template-log-append-point-ambiguous` | `docs/templates/EPIC.md` | docs/templates/EPIC.md:90 and docs/templates/EPIC.md:97 Progress Log heading and list entry | Verified |
| `implementation-retrospective-lesson-scope-unprompted` | `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` | AGENTS.md:113 6. Documentation single source of truth: do | Verified |
| `agent-review-reports-vs-branch-commit-id-rule` | `docs/templates/AGENT-REVIEW-REPORTS.md` | .claude/skills/open-pull-request/SKILL.md:74 Because a rebase rewrites the branch's commit | Verified |
| `cleanup-completed-issues-supplementary-stamp-bump-misplaced` | `.claude/skills/cleanup-completed-issues/SKILL.md` | .claude/skills/cleanup-completed-issues/SKILL.md:221 affected frontmatter gets current timestamp | Verified |
| `cleanup-completed-issues-archive-log-entry-placement` | `.claude/skills/cleanup-completed-issues/SKILL.md` | docs/templates/ISSUE.md:152 ### Progress Log | Verified |
| `cleanup-completed-issues-pr-body-omits-required-items` | `.claude/skills/cleanup-completed-issues/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:180 PR body must include: | Verified |
| `issues-closed-readme-legacy-skill-paths` | `docs/issues/closed/README.md` | .github/skills/README.md:3 The agent skills moved to [.claude/skills/](../../../../.claude/skills/README.md) in | Verified |
| `link-convention-issue-spec-rule-restated-thrice` | `docs/skills/semantic-skill-link-convention.md` | AGENTS.md:113 6. Documentation single source of truth: do | Verified |
| `semantic-link-convention-skill-placement-unstated` | `docs/skills/semantic-skill-link-convention.md` | contrib/dev-tools/checks/frontmatter-validator/src/repository.rs:81-87 `ownership` treats `SKILL.md` as externally governed and other files as repository-owned. | Verified |
| `write-markdown-docs-checklist-requires-optional-frontmatter` | `.claude/skills/write-markdown-docs/SKILL.md` | .claude/skills/write-markdown-docs/SKILL.md:66 Frontmatter use in docs/ varies by document | Verified |
| `actions-update-commit-allowlist-condition-conflict` | `.claude/skills/update-github-workflow-actions/SKILL.md` | .claude/skills/update-github-workflow-actions/SKILL.md:31 - When an organization allowed-actions policy update | Verified |
| `actions-update-skill-link-step-reads-as-add` | `.claude/skills/update-github-workflow-actions/SKILL.md` | .github/workflows/labels.yaml:2 # skill-link: update-github-workflow-actions | Verified |
| `actions-update-pr-text-refresh-unruled` | `.claude/skills/update-github-workflow-actions/SKILL.md` | .claude/skills/open-pull-request/SKILL.md:308 - [ ] PR body still matches | Verified |
| `write-unit-test-stopped-clock-default-misstated` | `.claude/skills/write-unit-test/SKILL.md` | ecbc59d44^:packages/clock/src/clock/stopped/mod.rs:181 non-test default uses application start time | Verified |
| `fix-bug-plan-vs-mutate-then-restore` | `.claude/skills/fix-bug/SKILL.md` | .claude/skills/fix-bug/SKILL.md:45 mutate-then-restore is allowed for an existing fix | Verified |
| `add-new-skill-governance-review-unreferenced` | `.claude/skills/add-new-skill/SKILL.md` | docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md:106 ### Review cadence | Verified |
| `tests-agents-md-structure-tree-stale` | `tests/AGENTS.md` | tests/CLAUDE.md:1 tracked adapter loads AGENTS.md | Verified |
| `discussions-index-registration-step-missing` | `docs/discussions/AGENTS.md` | 6e7303576 docs/index.md adds the opening discussion row; 1e9f5e73f, 1caf9e66a, cdf376df9, b2b43920b do the same | Verified |
| `testing-features-adr-build-check-unnamed` | `docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md` | .github/workflows/testing.yaml:187 workflow runs shipped feature check | Verified |
| `workspace-packages-shared-precondition-workspace-only` | `docs/release-process/workspace-packages.md` | docs/release-process/workspace-packages.md:37 The pkg/<crate-name>/ prefix only tells workspace crates | Verified |

#### Conclusion

All 72 planned row changes are carried by their cited basis at the prepared head or at the named revision. The current `Agents and Artifacts` heading replaces the older heading named by the T8 plan.

### V2 - The hook runs the same steps

- Goal: compare the pre-commit hook immediately before T5 with T5's commit.
- Initial state: each command ran in a clean checkout of the named commit on the compute node.
- Status: `DONE`
- Runtime: `rustc 1.102.0-nightly (75a3786af 2026-11-30)`; `cargo 1.102.0-nightly (39eba940b 2026-11-27)`; `linter 0.2.0`.

#### Steps Performed

1. At the commit titled `docs(skills): [#3073] link the hook steps and commit rules instead of copying them`, run `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh`. The node log stamps it 2026-12-01 18:46:47–18:48:01 UTC, wall 74 s, exit 0.
2. At the following commit titled `docs(skills): [#3073] point the commit and push skills at the hook check skills`, run the same command. The node log stamps it 2026-12-01 18:48:01–18:48:52 UTC, wall 50 s, exit 0.

#### Observed Result

Before T5, the hook printed:

```text
[Step 1/13] Formatting project dictionary ... PASS (0s)
[Step 2/13] Checking documented Clippy allows ... PASS (1s)
[Step 3/13] Checking that errors record no source locations ... PASS (3s)
[Step 4/13] Checking staged Markdown frontmatter ... PASS (2s)
[Step 5/13] Checking the agent skill layout ... PASS (0s)
[Step 6/13] Checking the agent skill descriptions ... PASS (0s)
[Step 7/13] Checking agent reply files ... PASS (1s)
[Step 8/13] Checking for unused dependencies (cargo machete --with-metadata) ... PASS (7s)
[Step 9/13] Checking workspace layer boundary bans (cargo deny check bans) ... PASS (1s)
[Step 10/13] Checking nightly Rust formatting ... PASS (1s)
[Step 11/13] Running all linters ... PASS (39s)
[Step 12/13] Linting Containerfile with hadolint ... PASS (0s)
[Step 13/13] Running documentation tests ... PASS (19s)
SUCCESS: All pre-commit checks passed! (1m 14s)
```

At T5, it printed:

```text
[Step 1/13] Formatting project dictionary ... PASS (0s)
[Step 2/13] Checking documented Clippy allows ... PASS (0s)
[Step 3/13] Checking that errors record no source locations ... PASS (2s)
[Step 4/13] Checking staged Markdown frontmatter ... PASS (0s)
[Step 5/13] Checking the agent skill layout ... PASS (0s)
[Step 6/13] Checking the agent skill descriptions ... PASS (1s)
[Step 7/13] Checking agent reply files ... PASS (0s)
[Step 8/13] Checking for unused dependencies (cargo machete --with-metadata) ... PASS (6s)
[Step 9/13] Checking workspace layer boundary bans (cargo deny check bans) ... PASS (1s)
[Step 10/13] Checking nightly Rust formatting ... PASS (1s)
[Step 11/13] Running all linters ... PASS (33s)
[Step 12/13] Linting Containerfile with hadolint ... PASS (0s)
[Step 13/13] Running documentation tests ... PASS (6s)
SUCCESS: All pre-commit checks passed! (50s)
```

The two lists name the same thirteen checks in the same order, and both commands exited 0. The source log includes cgroup samples from a cgroup shared by all sessions on the node; those samples do not measure either run's own resource use.

#### Conclusion

M2 passed. The hook's static `STEPS` array also has the same thirteen executable entries as current `develop`.

### V3 - New links lead where they say

- Goal: open each changed file on the pushed branch and follow every link and anchor this implementation adds.
- Initial state: the implementation branch was published with the same tree as this checkout's prepared tip.
- Status: `IN_PROGRESS`; the thirty-two pages and 37 links passed at their observed published tip. The retrospective page and its issue #3157 link opened after a source-page click. All 36 audit links have now been clicked across the two published tips. One review comment did not become selected after click and entry loading, and fifteen other occurrences required a separate fragment request. No link observation remains pending; these selection limits await reviewer judgment.

On the published branch, open every changed file page below in a browser, including the review audit and any other conditional artifact once added. Click every rendered link occurrence the pull request adds from its source page. A file-heading link passes when it opens the named file and brings the named heading into view. A comment link passes when its destination page loads and the named comment is selected after click and entry loading: CSS `:target` or the page's own highlight of that comment counts as selection. A separate fragment request is an additional action, not a click-only pass; if selection needs it or does not occur, record the destination, named comment and limit for reviewer judgment rather than marking M3 done from that result. The comment's scroll position is not a pass condition. Other links pass when they open their stated destinations. Record the published ref, observation time, each source and destination, the selected comment or visible heading where applicable, any extra action and any failure. A later branch change that adds or alters a link requires repeating the affected observation. The thirty-two existing pages and their 37 added link occurrences were clicked from their source pages at the observed tip. The earlier review-audit inspection by address established target existence but did not click the audit's rendered links.

Pages to open on the published branch:

- `.claude/skills/add-new-skill/SKILL.md`
- `.claude/skills/cleanup-completed-issues/SKILL.md`
- `.claude/skills/commit-changes/SKILL.md`
- `.claude/skills/create-issue/SKILL.md`
- `.claude/skills/fix-bug/SKILL.md`
- `.claude/skills/open-pull-request/SKILL.md`
- `.claude/skills/process-pr-review/SKILL.md`
- `.claude/skills/push-changes/SKILL.md`
- `.claude/skills/reopen-issue/SKILL.md`
- `.claude/skills/resolve-review-threads/SKILL.md`
- `.claude/skills/review-pr/SKILL.md`
- `.claude/skills/run-linters/SKILL.md`
- `.claude/skills/run-linters/references/linters.md`
- `.claude/skills/run-pre-commit-checks/SKILL.md`
- `.claude/skills/update-github-workflow-actions/SKILL.md`
- `.claude/skills/write-markdown-docs/SKILL.md`
- `.claude/skills/write-unit-test/SKILL.md`
- `AGENTS.md`
- `contrib/dev-tools/git/hooks/pre-commit.sh`
- `docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md`
- `docs/discussions/AGENTS.md`
- `docs/issues/closed/README.md`
- `docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md`
- `docs/issues/open/3073-2003-close-text-only-friction-register-rows/implementation-retrospective.md` (observed at the published tip)
- `docs/issues/open/3073-2003-close-text-only-friction-register-rows/manual-verification-evidence.md`
- `docs/pr-reviews/pr-3130-review/PR-REVIEW.md` (published)
- `docs/release-process/workspace-packages.md`
- `docs/skills/semantic-skill-link-convention.md`
- `docs/templates/AGENT-REVIEW-REPORTS.md`
- `docs/templates/EPIC.md`
- `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`
- `docs/templates/ISSUE.md`
- `docs/templates/PR-REVIEW-TEMPLATE.md`
- `tests/AGENTS.md`

| Source at current branch tip | Link destination |
| --- | --- |
| `.claude/skills/add-new-skill/SKILL.md:166` | `../../../docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md#review-cadence` |
| `.claude/skills/commit-changes/SKILL.md:118` | `../run-pre-commit-checks/SKILL.md#git-hook-recommended-setup` |
| `.claude/skills/commit-changes/SKILL.md:135` | `../run-pre-commit-checks/SKILL.md` |
| `.claude/skills/create-issue/SKILL.md:60` | `../open-pull-request/SKILL.md#issue-linking-rules` |
| `.claude/skills/create-issue/SKILL.md:206` | `../fix-bug/SKILL.md#reproduce-before-review` |
| `.claude/skills/create-issue/SKILL.md:314` | `../../../contrib/dev-tools/checks/frontmatter-validator/README.md#migrating-a-legacy-spec-to-v1` |
| `.claude/skills/create-issue/SKILL.md:358` | `../open-pull-request/SKILL.md#issue-linking-rules` |
| `.claude/skills/process-pr-review/SKILL.md:62` | `../wait-for-pr-review/SKILL.md#the-review-loop` |
| `.claude/skills/process-pr-review/SKILL.md:106` | `../open-pull-request/SKILL.md#post-creation-validation` |
| `.claude/skills/process-pr-review/SKILL.md:110` | `../wait-for-pr-review/SKILL.md#the-review-loop` |
| `.claude/skills/process-pr-review/SKILL.md:337` | `#statements-in-your-own-records` |
| `.claude/skills/process-pr-review/SKILL.md:394` | `../open-pull-request/SKILL.md` |
| `.claude/skills/push-changes/SKILL.md:45` | `../run-pre-push-checks/SKILL.md#git-hook-recommended-setup` |
| `.claude/skills/push-changes/SKILL.md:65` | `../run-pre-push-checks/SKILL.md#automated-checks` |
| `.claude/skills/push-changes/SKILL.md:71` | `../run-pre-commit-checks/SKILL.md#automated-checks` |
| `.claude/skills/reopen-issue/SKILL.md:143` | `../open-pull-request/SKILL.md#issue-linking-rules` |
| `.claude/skills/resolve-review-threads/SKILL.md:57` | `#batch-pattern` |
| `.claude/skills/review-pr/SKILL.md:17` | `../../../docs/discussions/AGENTS.md#merge-gate-for-a-round` |
| `.claude/skills/review-pr/SKILL.md:20` | `../../../docs/discussions/AGENTS.md#decision-round` |
| `.claude/skills/review-pr/SKILL.md:38` | `../open-pull-request/SKILL.md#title-and-description-convention` |
| `.claude/skills/review-pr/SKILL.md:41` | `../open-pull-request/SKILL.md#issue-linking-rules` |
| `.claude/skills/review-pr/SKILL.md:173` | `../../../docs/templates/PR-REVIEW-TEMPLATE.md` |
| `.claude/skills/review-pr/SKILL.md:175` | `../process-pr-review/SKILL.md` |
| `.claude/skills/review-pr/SKILL.md:186` | `../merge-pull-request/SKILL.md#an-ack-names-one-commit` |
| `.claude/skills/run-pre-commit-checks/SKILL.md:94` | `../install-linter/SKILL.md` |
| `.claude/skills/run-pre-commit-checks/SKILL.md:120` | `#git-hook-recommended-setup` |
| `.claude/skills/run-pre-commit-checks/SKILL.md:210` | `../run-pre-push-checks/SKILL.md#automated-checks` |
| `.claude/skills/update-github-workflow-actions/SKILL.md:86` | `../../../docs/templates/GITHUB-WORKFLOW-ACTIONS-UPDATE-PR.md` |
| `.claude/skills/update-github-workflow-actions/SKILL.md:86` | `../open-pull-request/SKILL.md#post-creation-validation` |
| `.claude/skills/write-markdown-docs/SKILL.md:132` | `#frontmatter` |
| `AGENTS.md:169` | `https://www.conventionalcommits.org/` |
| `docs/discussions/AGENTS.md:44` | `../index.md#discussions` |
| `docs/issues/closed/README.md:36` | `../../../.claude/skills/cleanup-completed-issues/SKILL.md` |
| `docs/issues/closed/README.md:37` | `../../../.claude/skills/reopen-issue/SKILL.md` |
| `docs/skills/semantic-skill-link-convention.md:28` | `#issue-spec-lifecycle` |
| `docs/skills/semantic-skill-link-convention.md:307` | `#issue-spec-lifecycle` |
| `docs/templates/ISSUE.md:148` | `../agents/orchestration.md#agents-and-artifacts` |

At 2026-12-01 22:33:49 UTC, the published branch's rendered pages were read through the forge API at the tree of `docs(issues): [#3073] record implementation verification evidence`. All thirty planned row-file pages were served. The 37 link occurrences above were resolved from their source paths: all 36 relative destinations were served, and their named anchors appeared in the rendered pages with the reported heading text; the external destination answered HTTP 200. The source and destination for each occurrence are in the observation record. This method fetched rendered pages and resolved destinations directly through the API; nobody clicked links in a browser. It does not establish that browser navigation opens the named heading or passage. All 37 source lines matched their destinations at the observed tree. The later `create-issue` wording moved one occurrence from line 354 to line 358; the list above uses its current line, which has been checked in this tree. The specification's link is unchanged from the base, and the link text quoted in this evidence file is inside a code span; neither issue-local file adds a rendered link.

At 2026-12-01 23:36–23:45 UTC, a desktop browser at the published tip titled `docs(issues): [#3073] re-anchor the link list after draft-path wording` opened all thirty-two changed file pages. For each of the 37 listed link occurrences, a script located the rendered link on its source page and clicked that element in the browser. The browser then reported its destination, selected heading text and heading position within a 900 px viewport. All 28 fragment links scrolled their named headings into view, 125–244 px from the top; eight links without fragments opened their named files, and the external link opened its site. Delayed rendering and scrolling were allowed to finish before the result was measured. No person judged passage meaning by eye; M1 covers the text comparison. This completes the browser portion for that published tip. The review audit did not exist there, so its page and any new links remain pending.

At 2026-12-02 01:18 UTC, a signed-out browser with a 1280 by 900 viewport opened the published audit page at the tip titled `docs(pr-reviews): [#3073] record commit-id scan follow-up`. The page rendered its title, sections and thirteen finding rows. It contained 31 external link occurrences, reaching 28 distinct targets: the pull request, the issue comment and 26 review comments. The pull-request page loaded; the issue comment's target element appeared 377 px from the viewport top. After one click on the conversation's "Load more" control, setting the address to each review-comment fragment made all 26 target elements exist with non-zero height; resolved threads expanded. A fresh deep link to one comment in a collapsed, paged-out thread remained at the page top for 20 seconds until the hidden entries were loaded. The later fragment changes did not establish scrolling to the target: positions read after 1.3 seconds were not near the viewport top. This was one signed-out browser and viewport; no signed-in view or other browser was tried. The audit page and target existence were established by setting destination addresses, but the rendered links were not clicked from their source page. M3 remains in progress.

At about 2026-12-02 01:26 UTC, a second attempt used the same browser with the conversation entries already expanded. After waits of 2.5 to 4.5 seconds, fragment navigation and clicks on each comment's own permalink made the comment element the page target, but did not change the scroll position. This establishes selected comment targets in that browser, with the unchanged scroll position as a limit. It does not establish that the rendered links were followed from the audit page, so M3 remains in progress.

At 2026-12-03 08:54–09:12 UTC, a signed-out browser with a 1280 by 900 viewport reloaded each source page and clicked each rendered anchor before reading its destination. The audit page rendered thirteen finding rows and 34 external link occurrences; all 34 were clicked. The retrospective page rendered its expected sections, and its single issue #3157 link was clicked and opened that issue. Clicks were scripted on rendered anchors, not pointer input; no person judged the passages by eye. The audit results below use each link's order on the rendered page:

| Audit link indexes | Result after source-page click |
| --- | --- |
| 0 | The pull-request page loaded with the expected title. |
| 12, 33 | Issue #3157 opened with its expected title. |
| 32 | The maintainer's conversation comment existed on arrival and was the CSS target. |
| 22 | The issue comment existed in view inside the forge's highlighted container after each of two clicks; CSS `:target` did not match it. The page's own highlight identifies the named comment. |
| 11, 13, 14, 29, 30, 31 | Six review-comment occurrences were CSS targets on arrival. |
| 10, 16, 18, 21, 23, 25, 28 | Seven review-comment occurrences became CSS targets after hidden entries were loaded. |
| 1–9, 17, 19, 20, 24, 26, 27 | Fifteen review-comment occurrences became CSS targets only after hidden entries were loaded and a separate, script-dispatched request of the same fragment. These are not click-only passes. |
| 15 | The Copilot source comment existed after hidden entries loaded but was not selected after the click and loading alone. It became the CSS target only after the address fragment was cleared and set again. This is not a click-only pass. |

The forge varied which entries were hidden across loads. One fresh deep link to a paged-out comment stayed at the page top until hidden entries were loaded. The separate fragment requests were synthetic events, not user actions; a manual repeat of the link was not tried. Scroll position varied and is recorded as a limit, not a pass condition for comment links. One signed-out browser and viewport were used; no signed-in view or other browser was tried. The selection limits above remain for reviewer judgment, so M3 is still in progress.

At 2026-12-03 09:28 UTC, a signed-out browser with a 1280 by 900 viewport clicked the audit's two newer rendered links from the published audit page. The page then contained 36 external link occurrences; the other 34 had been clicked at the earlier published tip and were not clicked again. Link index 30 opened issue #3158 with its expected title. Link index 35 opened the pull-request page; the maintainer response existed on arrival as the CSS target, with no entry loading or extra fragment request. The click method was scripted on the rendered anchors, not pointer input. No person judged passage meaning by eye. Both new links passed, and no link observation is pending. The recorded comment-selection limits remain for reviewer judgment, so M3 stays in progress.

## Automatic Verification

The node reported the following results for clean checkouts of the prepared commits. Its Rust toolchain was `rustc 1.102.0-nightly (75a3786af 2026-11-30)` and `cargo 1.102.0-nightly (39eba940b 2026-11-27)`; the linter was version `0.2.0`.

| Checkout named by subject | Command | UTC interval | Wall | Exit |
| --- | --- | --- | --- | --- |
| `docs(skills): [#3073] align process-pr-review and the audit template with the rules they rely on` | `cargo run --quiet --package agent-review-report-contract` | 18:48:52–18:48:52 | 0 s | 0 |
| `docs(templates): [#3073] prompt for the owning document and durable commit names in record templates` | `cargo run --quiet --package agent-review-report-contract` | 18:48:52–18:48:52 | 0 s | 0 |
| `docs(skills): [#3073] correct the dictionary formatter path in run-linters` | `linter all` | 18:48:52–18:49:27 | 35 s | 0 |

Both report-contract runs printed `Agent review report contract check passed.` The final lint run printed:

```text
2026-12-01T18:49:09.512191Z  INFO markdown: All markdown files passed linting! (16.537s)
2026-12-01T18:49:09.588869Z  INFO lychee: All local Markdown links passed checking! (0.076s)
2026-12-01T18:49:09.932871Z  INFO yaml: All YAML files passed linting! (0.343s)
2026-12-01T18:49:10.013111Z  INFO toml: All TOML files passed linting and formatting checks! (0.079s)
2026-12-01T18:49:24.494230Z  INFO cspell: All files passed spell checking! (14.480s)
2026-12-01T18:49:24.900451Z  INFO clippy: Clippy linting completed successfully! (0.406s)
2026-12-01T18:49:25.731757Z  INFO rustfmt: Rust formatting check passed! (0.831s)
2026-12-01T18:49:27.017812Z  INFO shellcheck: shellcheck passed (1.286s)
2026-12-01T18:49:27.017831Z  INFO torrust_linting::cli: All linters passed
```

On 2026-12-01, the node ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` in a clean checkout for each of the other fifteen prepared commits, with that commit's change staged on its parent. All fifteen runs printed thirteen passing checks and exited 0. The runtime was `rustc 1.102.0-nightly (75a3786af 2026-11-30)`, `cargo 1.102.0-nightly (39eba940b 2026-11-27)` and `linter 0.2.0`. The cgroup samples in the node log cover a shared cgroup and are not measurements of individual runs.

| Staged change named by subject | UTC interval on 2026-12-01 | Wall | Exit |
| --- | --- | --- | --- |
| `docs(skills): [#3073] align process-pr-review and the audit template with the rules they rely on` | 21:57:27–21:59:52 | 145 s | 0 |
| `docs(skills): [#3073] align review-pr with issue links and review records` | 21:59:52–22:01:07 | 75 s | 0 |
| `docs(skills): [#3073] require a pushed fix and a reply before resolve-review-threads resolves one thread` | 22:01:07–22:02:13 | 66 s | 0 |
| `docs(skills): [#3073] correct the commit-id check and the issue-linking forms in open-pull-request` | 22:02:13–22:03:27 | 74 s | 0 |
| `docs(agents): [#3073] name [workspace.lints] in Cargo.toml as the home of the lint levels` | 22:03:27–22:04:24 | 57 s | 0 |
| `docs(skills): [#3073] align create-issue and reopen-issue with the rules they restate` | 22:04:24–22:06:24 | 120 s | 0 |
| `docs(templates): [#3073] state the review, ticking and progress-log rules in the spec templates` | 22:06:24–22:07:54 | 90 s | 0 |
| `docs(templates): [#3073] prompt for the owning document and durable commit names in record templates` | 22:07:55–22:09:29 | 94 s | 0 |
| `docs(skills): [#3073] complete the archive steps and the PR body of cleanup-completed-issues` | 22:09:29–22:10:41 | 72 s | 0 |
| `docs(skills): [#3073] link the issue-spec rule and state skill frontmatter placement in the link convention` | 22:10:41–22:14:52 | 251 s | 0 |
| `docs(skills): [#3073] make update-github-workflow-actions agree with its own conditions and the PR body rule` | 22:14:52–22:16:28 | 96 s | 0 |
| `docs(skills): [#3073] correct the stopped-clock default and align fix-bug and add-new-skill with their owners` | 22:16:28–22:19:40 | 192 s | 0 |
| `docs: [#3073] bring the tests guide, discussions guide, testing-features ADR and package release notes up to date` | 22:19:40–22:21:32 | 112 s | 0 |
| `docs(skills): [#3073] correct the dictionary formatter path in run-linters` | 22:21:32–22:22:57 | 85 s | 0 |
| `docs(issues): [#3073] record implementation verification evidence` | 22:22:57–22:24:11 | 74 s | 0 |

For `docs(templates): [#3073] state the review, ticking and progress-log rules in the spec templates`, the staged frontmatter check was step 4 of 13 and passed in 1 s. That run exited 0, so the T8 staged result is established.

At the published tip titled `docs(issues): [#3073] record implementation verification evidence`, the node ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-push.sh` on 2026-12-01 22:24:11–22:24:31 UTC (wall 20 s). Its first four nightly checks passed: format, workspace check, documentation build and library documentation build. Step 5, packaging every workspace crate, could not start because `cargo +stable` tried to synchronize the unavailable stable toolchain and could not create a temporary file under `/usr/local/rustup/tmp/` (permission denied). The hook exited 1 before step 6; the pre-push hook did not pass.

The node then ran the two unstarted checks separately at that same titled tip with its installed nightly toolchain (`rustc 1.102.0-nightly (75a3786af 2026-11-30)`; `cargo 1.102.0-nightly (39eba940b 2026-11-27)`). `cargo package --workspace --no-verify --allow-dirty` ran 2026-12-01 22:27:33–22:28:01 UTC (wall 28 s), exit 0. `cargo test --tests --benches --examples --workspace --all-targets --all-features` ran 22:28:01–22:31:56 UTC (wall 235 s), exit 0. These runs do not establish that the pre-push hook passes with its required stable toolchain.

The node subsequently reported that the pre-commit hook and full lint run passed after import of `docs(issues): [#3073] record published verification and staged checks`; their output and timing are not recorded here.

On 2026-12-01, the node ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` in a clean checkout for each of the following seven changes, with each change staged on its parent. All seven runs printed thirteen passing checks and exited 0. The installed versions were `rustc 1.102.0-nightly (75a3786af 2026-11-30)`, `cargo 1.102.0-nightly (39eba940b 2026-11-27)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` and `linter 0.2.0`. The cgroup samples in the node log cover a shared cgroup and are not measurements of individual runs.

| Staged change named by subject | UTC interval on 2026-12-01 | Wall | Exit |
| --- | --- | --- | --- |
| `docs(issues): [#3073] include the required review audit in scope` | 23:15:49–23:17:37 | 108 s | 0 |
| `docs(skills): [#3073] search both draft path forms when opening issues` | 23:17:37–23:18:33 | 56 s | 0 |
| `docs(skills): [#3073] stop the commit-id scan when fetch fails` | 23:18:33–23:20:04 | 91 s | 0 |
| `docs(skills): [#3073] clarify the effective nursery lint level` | 23:20:04–23:21:51 | 107 s | 0 |
| `docs(skills): [#3073] condition workflow policy updates on need` | 23:21:51–23:23:11 | 80 s | 0 |
| `docs(issues): [#3073] keep browser link verification open` | 23:23:11–23:24:44 | 93 s | 0 |
| `docs(issues): [#3073] re-anchor the link list after draft-path wording` | 23:24:45–23:26:10 | 85 s | 0 |

At the published tip titled `docs(issues): [#3073] re-anchor the link list after draft-path wording`, `linter all` ran 2026-12-01 23:26:10–23:27:00 UTC (wall 50 s), exit 0. The node then ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-push.sh` at that same tip 23:27:00–23:31:13 UTC (wall 253 s), exit 0. It printed six passing checks in order: nightly format, nightly workspace check, nightly documentation build, nightly library documentation build, stable workspace packaging and stable full workspace tests. The earlier failed pre-push run remains recorded above as the result before the stable toolchain was installed; the later run establishes a full pre-push pass at the published tip.

On 2026-12-02, the node ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` in a clean checkout for each of the following five changes, with each change staged on its parent. All five runs printed thirteen passing checks and exited 0. Installed versions were `rustc 1.102.0-nightly (75a3786af 2026-11-30)`, `cargo 1.102.0-nightly (39eba940b 2026-11-27)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` and `linter 0.2.0`. The cgroup samples in the node log cover a shared cgroup and are not measurements of individual runs.

| Staged change named by subject | UTC interval on 2026-12-02 | Wall | Exit |
| --- | --- | --- | --- |
| `docs(tests): [#3073] list native tracker fixture files` | 00:00:28–00:02:34 | 126 s | 0 |
| `docs(skills): [#3073] fetch develop into the ref the scan reads` | 00:02:34–00:04:08 | 94 s | 0 |
| `docs(skills): [#3073] check workflow actions against full policy` | 00:04:08–00:05:41 | 93 s | 0 |
| `docs(issues): [#3073] include the review audit in link verification` | 00:05:41–00:06:50 | 69 s | 0 |
| `docs(issues): [#3073] record staged hooks and full pre-push pass` | 00:06:51–00:08:06 | 75 s | 0 |

At the tip titled `docs(issues): [#3073] record staged hooks and full pre-push pass`, `linter all` ran 2026-12-02 00:08:06–00:08:48 UTC (wall 42 s), exit 0; its Markdown, local-link, YAML, TOML, spelling, Clippy, Rust formatting and shell checks each reported success. The node then ran `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-push.sh` there 00:08:48–00:10:51 UTC (wall 123 s), exit 0. It printed six passing checks in order: nightly format, nightly workspace check, nightly documentation build, nightly library documentation build, stable workspace packaging and stable full workspace tests. This run used the installed nightly and stable versions above.

On 2026-12-02, the node checked six further published changes in clean checkouts, each staged on its parent. The command for each staged check was `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh`; all thirteen checks passed and each run exited 0. The installed versions were `rustc 1.102.0-nightly (75a3786af 2026-11-30)`, `cargo 1.102.0-nightly (39eba940b 2026-11-27)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` and `linter 0.2.0`. The cgroup samples in the node logs cover a shared cgroup and are not measurements of individual runs.

| Staged change named by subject | UTC interval on 2026-12-02 | Wall | Exit |
| --- | --- | --- | --- |
| `docs(pr-reviews): [#3073] record implementation review findings and replies` | 00:34:00–00:35:01 | 61 s | 0 |
| `docs(issues): [#3073] record final staged checks before audit` | 00:35:01–00:36:02 | 61 s | 0 |
| `docs(skills): [#3073] keep failed fetch inside scan subshell` | 00:36:03–00:36:57 | 54 s | 0 |
| `docs(pr-reviews): [#3073] record resolved subshell finding` | 00:59:19–01:00:23 | 64 s | 0 |
| `docs(skills): [#3073] qualify commit-id scan output` | 01:00:23–01:01:37 | 74 s | 0 |
| `docs(pr-reviews): [#3073] record commit-id scan follow-up` | 01:07:42–01:09:11 | 89 s | 0 |

At each of the three published tips below, `linter all` exited 0 and the full pre-push hook ran all six checks and exited 0. The pre-push command was `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-push.sh`.

| Published tip named by subject | `linter all` UTC interval, wall | Pre-push UTC interval, wall |
| --- | --- | --- |
| `docs(skills): [#3073] keep failed fetch inside scan subshell` | 00:36:57–00:37:36, 39 s | 00:37:36–00:39:34, 118 s |
| `docs(skills): [#3073] qualify commit-id scan output` | 01:01:37–01:02:13, 36 s | 01:02:13–01:04:01, 108 s |
| `docs(pr-reviews): [#3073] record commit-id scan follow-up` | 01:09:11–01:10:24, 73 s | 01:10:24–01:12:22, 118 s |

The audit validator was run against the published audit and the forge's comment and commit lists. On 2026-12-02 at the tip titled `docs(skills): [#3073] qualify commit-id scan output`, it used 29 review comments and 35 commits; it reported status `ok`, 12 rows, 10 log entries and 0 failures, with exit 0 and wall 6 s, ending at 01:04:57 UTC. At the tip titled `docs(pr-reviews): [#3073] record commit-id scan follow-up`, the reported run used 30 review comments and 36 commits; it reported status `ok`, 13 rows, 13 log entries and 0 failures, with exit 0 and wall 7 s, ending at 01:13:42 UTC. The first result is in the validator output; the second is reported with the browser observation. Both results cover the audit as published at their named tips, before this evidence change.

On 2026-12-02, the node checked the imported but unpublished tip titled `docs(issues): [#3073] record audit-page observation and node checks` in a clean checkout. With that change staged on its parent, `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` ran 01:27:29–01:29:01 UTC (wall 92 s), printed thirteen passing checks and exited 0. `linter all` ran at the tip 01:29:01–01:30:23 UTC (wall 82 s), reported passing Markdown, local-link, YAML, TOML, spelling, Clippy, Rust formatting and shell checks, and exited 0. `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-push.sh` ran there 01:30:23–01:32:20 UTC (wall 117 s), printed six passing checks and exited 0. The installed nightly, stable and linter versions matched those listed above. These results cover that named tip, not the later changes.

On 2026-12-03, an initial staged check of later changes stopped on an unknown word in the audit log. That text was corrected before publication; the failing state was never published. At the corrected tip titled `docs(pr-reviews): [#3073] link filed audit-source follow-up`, the node then ran the staged pre-commit hook for each of five changes beginning with `docs(pr-reviews): [#3073] record maintainer conversation feedback`; all exited 0. `linter all` and the full pre-push hook at that tip also exited 0. The combined wall was 832 s, ending at 08:45:05 UTC. At the published tip titled `docs(issues): [#3073] define comment-link browser result`, the staged pre-commit hook for that change, `linter all` and the full pre-push hook each exited 0; combined wall 325 s, ending at 08:50:58 UTC. The audit validator at that tip used 30 review comments and 48 commits and reported status `ok`, thirteen rows, sixteen log entries and zero failures, exit 0, wall 5 s, ending at 08:51:44 UTC. These results predate the two new audit links and this evidence update.

At the published tip titled `docs(issues): [#3073] record clicked audit links and node results`, the node ran the staged pre-commit hook for each of the two new changes, `linter all` and the full pre-push hook; each exited 0. The combined wall was 410 s, ending 2026-12-03 09:27:23 UTC. The audit validator at that tip used 30 review comments and 50 commits and reported status `ok`, thirteen rows, seventeen log entries and zero failures, exit 0, wall 5 s, ending at 09:27:40 UTC. These results cover the published tip before this evidence update.

## File-set assessment

The sixteen prepared commits change exactly the thirty files planned under T1 to T15. The hook changes by one comment in `STEPS`, with its thirteen executable entries unchanged. The issue specification and this evidence file make the base plan thirty-two files. The committed pull-request review audit and issue-local retrospective add two allowed artifacts, bringing the branch to thirty-four changed files.

The issue-local retrospective records reusable lessons found during review after the earlier no-retrospective assessment. No issue-local agent reply file or legacy review report is presently required by this work. Add each such file only if its condition occurs; pull-request review findings use the separate audit record.

## Failures and Follow-up

M3's rendered-page and anchor checks passed by the API method, and clicked file links passed at the observed thirty-two-file tip. At the later published tip, the retrospective page and its issue #3157 link opened after a source-page click. All 34 audit links were clicked: the issue comment received the forge's highlight, one review comment did not become selected after click and entry loading, and fifteen other review-comment occurrences needed a separate fragment request to select. Those actions and the signed-out browser limit are recorded above for reviewer judgment; M3 is not marked done. The audit's two newer links also passed by source-page click; no link observation remains pending. The earlier pre-push hook exited 1 when the stable toolchain was absent, then later runs passed all six checks after it was installed. The unpublished spelling failure was corrected before publication. Node checks and audit validation passed at the published tips named above; this evidence update still needs its own node checks. No issue-local agent reply artifact was required by this work.

## Current base and citation locations

The 51 published commits were replayed onto `develop` `f7a20180c22065f0b1a842c218ecbe9324f49663` in their original order, with their subjects and bodies unchanged. The conflict in `.claude/skills/open-pull-request/SKILL.md` combined the branch's issue-link wording with `develop`'s exception for the closed specification of a completed legacy issue. The conflict in `.claude/skills/create-issue/SKILL.md` kept the branch's title, body and commit-message scan and `develop`'s legacy-issue exception. Both files keep `develop`'s `metadata.version` values. `AGENTS.md` merged without a conflict.

The earlier dated checks above remain evidence for the trees and dates they name. At this branch head, the following unqualified `Basis:` and evidence citations resolve through this location map. The destination points to the passage described by the citation; some earlier line numbers already pointed near, rather than at, the quoted words. Revision-qualified citations retain their named revision.

| Earlier citation | Current passage |
| ---------------- | --------------- |
| `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md:106` | `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md:113` |
| `.claude/skills/open-pull-request/SKILL.md:308` | `.claude/skills/open-pull-request/SKILL.md:316` |
| `.claude/skills/open-pull-request/SKILL.md:180` | `.claude/skills/open-pull-request/SKILL.md:186` |
| `.claude/skills/open-pull-request/SKILL.md:199` | `.claude/skills/open-pull-request/SKILL.md:210` |
| `.claude/skills/create-issue/SKILL.md:166` | `.claude/skills/create-issue/SKILL.md:180` |
| `docs/agents/orchestration.md:100` | `docs/agents/orchestration.md:102` |
| `.claude/skills/create-issue/SKILL.md:410` | `.claude/skills/create-issue/SKILL.md:430` |
| `.claude/skills/open-pull-request/SKILL.md:220` | `.claude/skills/open-pull-request/SKILL.md:218` |
| `.claude/skills/create-issue/SKILL.md:206` | `.claude/skills/create-issue/SKILL.md:220` |
| `.claude/skills/create-issue/SKILL.md:314` | `.claude/skills/create-issue/SKILL.md:328` |
| `.claude/skills/create-issue/SKILL.md:358` | `.claude/skills/create-issue/SKILL.md:372` |
| `docs/skills/semantic-skill-link-convention.md:173` | `docs/skills/semantic-skill-link-convention.md:172` |
| `AGENTS.md:169` | `AGENTS.md:180` |

The rebase changes no row label or planned file family. The 72 `Friction:` labels still occur once each, and their bases were checked against the current passages or their named revisions. The branch still changes the same 34 files allowed by the specification. The rebased tree and this evidence update need the repository checks on the node; the older results do not cover them. M3 and T16 remain in progress for reviewer judgment of the recorded comment-selection limits.

## Later base and citation locations

The 52 published commits were replayed onto `develop` `80e90485ce632e936a1e39e505bc36701514be36` in their original order with their messages unchanged. In `.claude/skills/resolve-review-threads/SKILL.md`, the checklist conflict was resolved by retaining the branch's reply check for a single thread or batch and `develop`'s rule to read resolution state before interpreting permission. The skill keeps `develop`'s `metadata.version` value of `1.2`. The other files changed on both sides merged without conflict: the review skill and template retain the new resolved-thread and post-merge approval guidance, `AGENTS.md` and the package guide retain the MSRV policy, and the test guide retains its new examples alongside the fixture inventory.

The preceding dated results and the 11 December base statement remain historical. At this branch head, use this map for unqualified `Basis:` and evidence citations whose passages moved after that statement. The earlier location map still explains its original citations; where a destination there moved again, this map gives its current line. Revision-qualified citations retain their named revision.

| Earlier citation | Current passage |
| ---------------- | --------------- |
| `.claude/skills/process-pr-review/SKILL.md:147` | `.claude/skills/process-pr-review/SKILL.md:149` |
| `.claude/skills/process-pr-review/SKILL.md:272` | `.claude/skills/process-pr-review/SKILL.md:277` |
| `.claude/skills/process-pr-review/SKILL.md:337` | `.claude/skills/process-pr-review/SKILL.md:342` |
| `.claude/skills/process-pr-review/SKILL.md:394` | `.claude/skills/process-pr-review/SKILL.md:399` |
| `docs/templates/PR-REVIEW-TEMPLATE.md:120` | `docs/templates/PR-REVIEW-TEMPLATE.md:124` |
| `docs/templates/PR-REVIEW-TEMPLATE.md:126` | `docs/templates/PR-REVIEW-TEMPLATE.md:130` |
| `Cargo.toml:224` | `Cargo.toml:233` |
| `.github/workflows/testing.yaml:187` | `.github/workflows/testing.yaml:228` |
| `AGENTS.md:169` | `AGENTS.md:183` |
| `AGENTS.md:180` | `AGENTS.md:183` |

The 72 row labels and their bases remain present, and the changed-file set remains the same 34 paths. The current text checks and the repository checks on the node still need to cover this rebased tree. M3 and T16 remain in progress for reviewer judgment of the recorded comment-selection limits.
