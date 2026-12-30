---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 2003
spec-path: docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-30 18:53"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
  related-artifacts:
    - .claude/skills
    - .claude/agents
    - .github/workflows
    - .github/workflows/testing.yaml
    - .githooks
    - contrib/dev-tools/git/hooks
    - contrib/dev-tools/git/install-git-hooks.sh
    - contrib/dev-tools/analysis/workspace-coupling
    - deny.toml
    - project-words.txt
    - AGENTS.md
    - docs/templates/EPIC.md
    - docs/issues/open/1843-migrate-git-hooks-scripts-from-bash-to-rust/ISSUE.md
    - docs/issues/open/1774-automate-cleanup-completed-issues-skill-script/ISSUE.md
    - docs/issues/open/1768-refactor-update-dependencies-skill-automation/ISSUE.md
    - docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md
    - docs/issues/open/2003-overhaul-guardrails-and-automation/initial-inventory.md
    - docs/issues/open/2003-overhaul-guardrails-and-automation/previous-single-runner-proposal.md
    - docs/issues/closed/2233-2003-tune-unified-pr-review-process/ISSUE.md
    - docs/issues/open/2264-2003-refactor-semantic-link-conventions/EPIC.md
    - docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/EPIC.md
    - docs/issues/open/2347-2003-triage-post-merge-review-findings/ISSUE.md
    - docs/issues/closed/2866-2003-move-skills-to-claude-skills/ISSUE.md
    - docs/issues/closed/2873-2003-shorten-skill-descriptions/ISSUE.md
    - docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md
    - docs/schemas/frontmatter-v1.schema.json
    - "issue #2264"
    - "issue #2278"
    - "issue #2347"
    - "issue #2866"
    - "issue #2873"
    - "issue #2904"
---

<!-- skill-link: create-issue -->

# EPIC #2003 - Overhaul: Automation Tools and AI Agent Guardrails

**EPIC owner:** josecelano, from its creation until 2026-09-28 and again since 2026-11-06. da2ce7 held it from 2026-09-28 to 2026-11-06 ([hand-off](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5873655520), [acknowledgement](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5874065152)) to reorganize it and file the friction register.

## Goal

Research, design, implement, and progressively adopt repository automation and AI-agent guardrails that make repetitive tasks deterministic where practical and give humans and agents deterministic, timely feedback about whether work satisfies repository rules.

The EPIC starts with discovery, research, and comparison of alternatives. It does not select a tool shape, implementation language, crate layout, or single execution model in advance. After maintainers record the design decision, the EPIC continues through implementation, progressive migration, and removal of superseded paths.

This specification is the EPIC's record. Decisions, findings and plans first posted as comments on the issue are carried here; the comment thread keeps only the friction register index and the current ownership record visible.

## Previous Design Discussion

An earlier discussion explored consolidating repository guardrails into one extensible Rust runner. That proposal introduced independently implemented guardrails, policy-based execution, dependency resolution, shared repository context, standardized results, and identical local and CI entry points.

The discussion is preserved in [`previous-single-runner-proposal.md`](previous-single-runner-proposal.md) as design input. It is not the selected architecture. Its assumptions and trade-offs must be evaluated alongside distributed and incremental alternatives during this EPIC.

## Why This Is Needed

Repository checks and procedures have grown across several independently maintained surfaces:

- `pre-commit.sh` and `pre-push.sh` contain duplicated step-runner, logging, argument-parsing, and output-format logic around different check lists.
- `.github/workflows/testing.yaml` is an existing composite guardrail. It repeats some local checks and also enforces broader guarantees through formatting, linters, documentation tests, workspace tests across targets and features, Cargo layer-boundary bans, container image builds, tracker E2E tests, and qBittorrent E2E tests against SQLite, MySQL, and PostgreSQL.
- Skills and agent instructions describe repeatable workflows and objective rules, but rules expressed only as instructions still depend on an agent interpreting and following them.
- Some architecture rules are already deterministic through `cargo deny check bans`, while other possible repository-policy checks remain manual or have not been evaluated.
- Existing automation proposals choose different script locations, interfaces, and implementation approaches without a shared repository-wide decision framework.

This distribution is not inherently wrong. The problem is that the repository lacks a current inventory showing ownership, overlap, execution cost, feedback behavior, and which rules should remain guidance versus become deterministic applications or tests. Without that evidence, a large consolidation could replace working checks with a more complex system without proving a benefit.

The friction register below adds a second kind of evidence: recorded frictions, places where following a skill, guide or template literally and doing the work accurately diverged, most of them still open, plus two CI findings filed beside them; part 3 of the register's index carries their live counts.

## Design Principles

The research and options analysis must apply these principles:

1. **Maximize determinism**: when a workflow step or rule has objective inputs and pass/fail semantics, prefer an executable application, test, or linter over instructions asking an agent to reproduce the procedure. Keep skills and agent instructions for orchestration, judgment, and context that cannot be encoded reliably.
2. **Minimize inference-token and execution waste**: reduce instructions that only restate deterministic behavior, and avoid repeating expensive checks when an equivalent successful result can be reused safely. Any cache must key results by the exact relevant inputs, configuration, tool versions, and check version. Pre-commit checks may need staged-tree identity, while pre-push and CI checks may use commit or tree identity; branch name or commit identity alone is not always sufficient.
3. **Design for AI agents and humans**: automation must be non-interactive, composable, idempotent where practical, and explicit about side effects. Commands must provide stable exit codes, actionable diagnostics, and streaming machine-readable events using JSON Lines (JSONL/NDJSON) in accordance with the repository CLI output contract. Human-readable presentation may be layered over the same event model.
4. **Preserve local and CI parity**: checks should have one authoritative implementation that can be invoked consistently by developers, agents, hooks, and CI, even when those entry points select different check profiles.
5. **Fail safely and explain recovery**: cached results, skipped checks, partial failures, and destructive operations must be visible and auditable. Automation must state why a result was reused or invalidated and what action is required after failure.

## Tooling Taxonomy

Automation actions and guardrail checks are related but are not equivalent. The EPIC must model their different safety and result contracts while assessing which infrastructure they can share.

| Type | Purpose | Side effects | Typical result |
| ---- | ------- | ------------ | -------------- |
| **Action** | Perform repository work, such as updating dependencies or moving issue specs | Expected; dry-run/apply and idempotency safeguards may be required | Changed, unchanged, skipped, failed |
| **Check** | Evaluate whether repository work satisfies an objective rule | Read-only by default | Passed, warning, skipped, failed |
| **Policy** | Select and order actions/checks for a context such as pre-commit, pre-push, CI, nightly, or release | Inherits the selected operations' effects | Aggregate execution result and event stream |

Actions and checks may share configuration loading, repository discovery, Git/Cargo metadata, dependency planning, caching infrastructure, JSONL/NDJSON events, diagnostics, and progress reporting. They must not share a contract that hides whether an operation mutates state.

Workflows and hooks can themselves be **composite guardrails** when they orchestrate multiple checks into one merge or lifecycle gate. In particular, `.github/workflows/testing.yaml` is a current composite CI guardrail even though its implementation also performs setup and container build actions needed by its checks.

## Scope

### In Scope

- Catalog current automation and guardrails across local hooks, CI workflows, skills, custom agents, repository instructions, linters, dependency checks, and reusable analysis tools.
- Validate and maintain the initial baseline in [`initial-inventory.md`](initial-inventory.md), including explicit unknowns rather than treating the first pass as complete evidence.
- Trace each check or workflow by purpose, owner/source of truth, invocation sites, inputs, outputs, runtime tier, environment requirements, duplication, and failure feedback.
- Distinguish repetitive task automation from verification guardrails; both are relevant, but they require different side-effect, result, retry, and cache contracts even if they share an execution framework.
- Treat hooks and CI workflows as composite guardrails where they aggregate checks, and inventory their setup/action steps separately from the guarantees they enforce.
- Identify objective skill and instruction rules that could be enforced mechanically, while retaining human judgment where a deterministic rule would be brittle or incomplete.
- Assess the likely context and inference-token effect of replacing selected instructions with executable checks, using a documented measurement or estimation method rather than assuming savings.
- Inventory repeated checks and design safe result reuse based on exact input identity so hooks and agents do not rerun unchanged work unnecessarily.
- Research multiple implementation and execution models. Options must include retaining distributed tools with clearer contracts as well as one or more consolidation approaches.
- Compare options using explicit criteria: correctness, feedback latency, local/CI parity, testability, maintainability, portability, incremental adoption, failure modes, developer and agent usability, runtime cost, and migration risk.
- Evaluate check placement across pre-commit, pre-push, CI, and any future repository-policy or architecture-check category without assuming that every check belongs in one runner.
- Explore future architecture-check candidates, including dictionary ordering and dependency policy. Document existing coverage from Cargo and `deny.toml`, remaining gaps, false-positive risk, and whether a new category is justified; do not select a framework prematurely.
- Add a required deterministic check that verifies `project-words.txt` uses one documented ordering rule and contains no duplicate entries. Decide its package and execution tier through the EPIC design rather than coupling it to the tracker library.
- Permit the narrowly scoped interim formatter described by [`2019-automatically-format-project-dictionary/ISSUE.md`](../../closed/2019-automatically-format-project-dictionary/ISSUE.md). It supplies immediate developer feedback but does not select the EPIC's long-term architecture, execution tier, or check/action contract, and may be replaced or refactored after the design decision.
- Permit low-risk, additive, independently verifiable documentation, skill, profile, template, and focused validation subissues to proceed before the EPIC architecture decision when they do not select or depend on a shared runner, cache, enforcement platform, external workflow tool, or broad consumer migration. These exceptions must document their current integration point and remain replaceable by the later design. The approved candidates are the subissues in the Subissues table below; each row states why it may proceed.
- Coordinate the child EPIC to refactor semantic-link and frontmatter conventions. That child owns document metadata and reference semantics, typed profiles, accepted and rejected examples, compatibility policy, and validation behavior. This EPIC retains ownership of shared automation architecture, final binary and package placement, command and event contracts, policy composition, caching, and local/CI/agent integration.
- Permit the child EPIC's small, read-only frontmatter validator to proceed before the architecture decision with pre-commit as its single integration tier, direct path inputs for focused use, and a whole-tree mode for manual validation. It must remain independently testable and replaceable and must not introduce CI integration, a shared runner, cache, policy engine, or orchestration framework before this EPIC selects them. Two modes of the validator already run in the `Docs Lint` job, which this item was not updated for; the one exception approved under it is the CI step of issue #3374, see Decisions Recorded on This EPIC.
- Keep the friction register (see Friction Register) as discovery evidence for Proposed Subissues 1 and 2 and as input for the owners named in Decisions Recorded on This EPIC.
- Re-evaluate #1843, #1774, and #1768 against the resulting evidence and recommend whether each should proceed unchanged, be re-scoped, be split, or be superseded.
- Present the evidence and options for maintainer review before selecting a full design.
- Define implementation subissues from the approved design, including ownership, dependency order, migration boundaries, compatibility periods, and independent verification.
- Implement the approved action, check, policy, output, and result-reuse capabilities through those subissues, including the dictionary-integrity check.
- Migrate local, agent, and CI consumers progressively; remove superseded implementations and instructions only after parity and rollback evidence is recorded.

### Out of Scope

- Implementing, migrating, or consolidating automation tools or checks before the design decision and implementation subissues are approved, except for the explicitly approved interim project dictionary formatter linked in Scope, issue #3374 and the draft `2003-check-package-catalog-against-workspace-members`; see Decisions Recorded on This EPIC.
- Prescribing a `workspace-tools` crate, a single Rust binary, Bash scripts, a task runner, or any other tool shape before alternatives are compared and reviewed.
- Prototyping architecture tests before the research identifies a question that requires a bounded proof of concept and maintainers approve that follow-up.
- Changing the CI/CD provider, release process, or the external `torrust-linting` project.
- Treating every agent instruction as suitable for deterministic enforcement.
- Shutdown and runtime task-ownership work. Issue #1586 belongs with shutdown EPIC #1488 and is unrelated to repository automation or agent guardrails.
- Selecting, requiring, or routing work to a named model or vendor for any review or implementation role. The one approved exception is issue #2904; see Decisions Recorded on This EPIC.

## Known Existing Issues

These issues are paused dependencies of the EPIC. Their current implementation choices are proposals to re-evaluate, not constraints on the EPIC design. Implementation must not resume until the architecture decision records whether each issue proceeds, is re-scoped or split, or is superseded.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue | Local Spec | Status | Relationship |
| ----- | ----- | ---------- | ------ | ------------ |
| 1 | #1843 - Migrate git hooks scripts from Bash to Rust | `docs/issues/open/1843-migrate-git-hooks-scripts-from-bash-to-rust/ISSUE.md` | BLOCKED | Pause implementation; runner shape, contracts, check ownership, and migration depend on the design decision |
| 2 | #1774 - Automate cleanup of completed issue specs | `docs/issues/open/1774-automate-cleanup-completed-issues-skill-script/ISSUE.md` | BLOCKED | Pause implementation; action placement, dry-run/apply, GitHub access, and output contract depend on the design decision |
| 3 | #1768 - Refactor update-dependencies skill automation | `docs/issues/open/1768-refactor-update-dependencies-skill-automation/ISSUE.md` | BLOCKED | Pause implementation; action decomposition, shared infrastructure, and validation policy depend on the design decision |

The hold ends only through the Phase 3 decision (AC7), and the three paused specifications do not yet point back to this EPIC; the register tracks that gap as `epic-2003-known-issue-hold-no-exit` (OPEN).

### Findings Without an Owning Subissue

These findings were recorded on this EPIC without an owning subissue; the first now has one, named in its entry. The CI findings are rows in the register's CI group; the others are open questions for Proposed Subissue 1.

- **CI: intermittent `clippy-allow-reasons` CLI test failure** ([comment 5680002696](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5680002696)). One test in `contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs` failed once with `Git command failed` on a fork mirror of `develop`, then passed unchanged elsewhere. The test's `git` helper does not report which command failed or its stderr. Proposed fixes so the failure explains itself: include the command and its stderr in the assertion message, and fail loudly when the fixture's temporary root already exists. Register label `clippy-allow-reasons-cli-test-flake` (OPEN). Owner since 2026-12-03: #2972 (order 28), which takes both proposed fixes into its scope. Cause, found in #2972: two tests of one process read the same nanosecond, so their fixtures got one folder name. The second implementation pull request of #2972 makes both proposed changes and gives each fixture its own folder; the finding is closed when it is merged.
- **CI: the clippy-allows base-ref fallback breaks on fork push events** ([comment 5681397737](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5681397737)). On a push event, `BASE_REF: ${{ github.base_ref || 'develop' }}` in `.github/workflows/testing.yaml` resolves to the fork's own `develop`. A stale fork therefore reports allowances the pull request never touched. This is the same family as #2179: a merge-base against the upstream remote, or skipping the job on non-`develop` pushes, would fix both. Register label `testing-yaml-base-ref-fork-push-fallback` (OPEN).
- **Hook-gate descriptions disagree** ([comment 5813999181](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5813999181), at `fa698c43`). Seven texts give four different pre-commit step counts: `contrib/dev-tools/git/hooks/pre-commit.sh`, the `run-pre-commit-checks` skill, root `AGENTS.md`, `docs/testing.md`, this EPIC's `initial-inventory.md` and the #1843 body. Also, `AGENTS.md` and the `run-pre-push-checks` skill say pre-push repeats no pre-commit step, yet both hooks run a nightly format check. Open questions: which description is the reference, and whether the repeated nightly format check is intended (Proposed Subissue 4 targets such repeats).
- **Folder-style leftovers after #2159** ([comment 5814000222](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5814000222)). Three texts are out of step:
  - `docs/issues/open/AGENTS.md` keeps a legacy-standalone paragraph although no standalone specification remains.
  - `docs/copilot-pr-reviews/pr-2241-copilot-suggestions.md` is the only flat review record outside `docs/pr-reviews/`.
  - `docs/adrs/README.md` does not name `docs/templates/ADR.md`, although the `create-adr` skill does.

  Open questions: move the flat record or keep it as a historical exception; drop the legacy paragraph; point the ADR README at the template.

## Subissues

Rows 1 to 26 are the approved early-implementation subissues. Each meets the Scope exception for low-risk, additive, independently verifiable work and selects no long-term automation or orchestration architecture. Final GitHub issue creation for a new row remains subject to maintainer approval of its draft specification.

Rows 27 and 29 to 36 are listed but not yet approved: their issues exist on GitHub, and the maintainer has not reviewed their specifications. A row is approved only when the maintainer explicitly approves its specification; a review that asks for changes is not an approval. Implementation of a row does not start before that approval. Row 28 (#2972) is approved: the maintainer decided its open questions, merged its specification in PR #3332 on 2026-12-23, and said on 2026-12-25 to start its implementation. Rows 27 and 29 to 35 are expected to meet the Scope exception, or to be bug fixes, and that is confirmed at the same review. Row 28 is a bug fix. Row 36 does not meet it as written. It stays `TODO` and its implementation does not start until the maintainer makes the decisions its specification lists, which may narrow it to work that meets the exception or make it wait for the architecture decision, as the harness-workspace draft under Drafts Awaiting Issues does.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #2155 - Document AI agent orchestration | `docs/issues/closed/2155-2003-document-ai-agent-orchestration/ISSUE.md` | DONE | Documents current profiles and creates evidence for future enforcement; selects no enforcement tool. No dependencies. |
| 2 | #2156 - Create Markdown template skill | `docs/issues/closed/2156-2003-create-markdown-template-skill/ISSUE.md` | DONE | Documentation convention and skill only; does not alter shared execution architecture. No dependencies. |
| 3 | #2157 - Require documented Clippy allows | `docs/issues/closed/2157-2003-require-documented-clippy-allows/ISSUE.md` | DONE | Focused policy and validator at an existing validation tier; prospective baseline remains replaceable. Depends on existing lint entry points. |
| 4 | #2158 - Inventory existing Clippy allows | `docs/issues/closed/2158-2003-inventory-existing-clippy-allows/ISSUE.md` | DONE | Evidence and incremental remediation; does not redesign the linter runner. Follows #2157's policy conventions. |
| 5 | #2159 - Adopt folder-style issue specifications | `docs/issues/closed/2159-2003-adopt-folder-style-issue-specs/ISSUE.md` | DONE | Documentation, templates, and root ADR only; prospective and reversible for new work. Leftovers are listed under Findings Without an Owning Subissue. |
| 6 | #2160 - Persist independent agent review reports | `docs/issues/closed/2160-2003-persist-independent-agent-review-reports/ISSUE.md` | DONE | Profile/template documentation and explicit records; does not enforce transitions technically. Follows #2155's documentation conventions. |
| 7 | #2185 - Triage advisory external-link check findings | `docs/issues/closed/2185-2003-triage-advisory-external-link-check-findings/ISSUE.md` | DONE | Evidence-driven refinement of an existing advisory workflow; does not redesign the linter or workflow runner. Builds on the #2162 external-link workflow. |
| 8 | #2219 - Unify PR review-processing workflow | `docs/issues/closed/2219-2003-unify-pr-review-processing/ISSUE.md` | DONE | Low-risk, additive, independently verifiable local/CI formatting parity plus skill, template, and review-audit process improvements; selects no shared automation architecture. Depends on existing pre-commit, pre-push, and PR-review entry points. |
| 9 | #2233 - Tune unified PR-review process | `docs/issues/closed/2233-2003-tune-unified-pr-review-process/ISSUE.md` | DONE | Evidence-driven follow-up to #2219; refines skills, templates, audit process, and design notes without selecting shared automation architecture. |
| 10 | #2264 - Refactor semantic-link and frontmatter conventions (child EPIC) | `docs/issues/open/2264-2003-refactor-semantic-link-conventions/EPIC.md` | IN_PROGRESS | Defines document metadata and reference semantics. Its read-only frontmatter validator may use pre-commit as its single integration tier but must remain replaceable by the architecture selected here; the CI step of #3374 (row 39) is an approved exception, see Decisions Recorded on This EPIC. #2266, #2280 and #2281 (the validator command and its pre-commit rollout) are closed. |
| 11 | #2278 - Strengthen PR review author self-audit and evidence generation (child EPIC) | `docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/EPIC.md` | IN_PROGRESS | Converted from a task by #2288 after its improvement matrix showed several independently reviewable artifacts; split into one-PR subissues. It owns the author-side register items (see Decisions Recorded on This EPIC) and, from #2347, its order 8 and #2362 (order 11). It remains read-only at the helper boundary and selects no model, shared runner, cache, policy engine, or CI integration. Evidence: PR #2270, #2271 and #2272 retrospectives, #2219 and #2233, and #2266 for check-crate placement. |
| 12 | #2347 - Triage post-merge review findings on PRs #2290, #2293, #2300, #2313, and #2320 | `docs/issues/open/2347-2003-triage-post-merge-review-findings/ISSUE.md` | IN_PROGRESS | Processes the 32 findings through the existing `process-pr-review` post-merge workflow: audits, approved dispositions and documentation fixes only; workflow, CI and Rust changes become their own issues. Every finding has an approved disposition, a disposition reply and an audit row; the implementation is PR #2363. The close-out PR #2367 merged; the issue and its specification were still open on 2026-11-06, so archiving needs checking against the #2347 specification, which is the record. See Order 12 Close-Out. |
| 13 | #2360 - Resolve the crate-level scope of the UDP protocol `empty_enums` allowance | `docs/issues/open/2360-2003-resolve-udp-protocol-empty-enums-allowance-scope/ISSUE.md` | BLOCKED | Follow-up of #2347 (`review-finding:pr-2290-f4`); approved 2026-09-28 and landed with PR #2363. On hold by maintainer decision since 2026-11-17: T1 and T2 are done (outcome: Temporary). The hold is a deferral, not an upstream dependency: T3 is deferred until the next maintainer review, when the status of upstream google/zerocopy#3414 is checked again. The maintainer decided on 2026-12-03 that it stays a subissue of this EPIC, which therefore cannot close before it. |
| 14 | #2375 - Define unambiguous issue specification directory names | `docs/issues/open/2375-2003-unambiguous-issue-spec-names/ISSUE.md` | TODO | Documentation convention, a name-consistency check at the existing `frontmatter-validator` tier, and a mechanical rename of `drafts/` and `open/` specs. Selects no automation architecture; coordinates validator placement and path references with #2264 (frontmatter and semantic-link conventions). Scheduling: implementation starts only after a fresh review of the spec against the current tree, the rule the spec itself introduces. That review settles two open points from the #2377 review: whether a slug may begin with a reserved `i<digits>-` or `e<digits>-` prefix, and whether the guarantee covers `closed/` names. The name check's placement follows #2264. |
| 15 | #2473 - Run design discussions as asynchronous, attributed rounds | `docs/issues/closed/2473-2003-asynchronous-discussion-rounds/ISSUE.md` | DONE | Documentation process and a Markdown template only: rewrites the `docs/discussions/` lifecycle so participants contribute through attributed rounds and only the decision needs agreement. Selects no automation architecture. No dependencies; proposed in PR #2467. |
| 16 | #2581 - Deterministic `wait-for-pr-review` poller for AI agents | `docs/issues/closed/2581-2003-pr-review-wait-poller/ISSUE.md` | DONE | A self-contained Rust poller inside the skill that uses it, so agents wait for PR reviewers without spending tokens. Selects no shared runner, cache or policy engine; closed by PR #2683. |
| 17 | #2712 - `wait-for-pr-review` waits without limit after a `gh` call that already exited | `docs/issues/closed/2712-2003-wait-for-pr-review-pipe-wait-after-exit/ISSUE.md` | DONE | Bug in the #2581 poller: the timeout and signal handling must hold on every path of a `gh` call. Independent of the other poller bugs; fixed by PR #2750, with a follow-up for Copilot's late review in PR #2756. |
| 18 | #2713 - `wait-for-pr-review` panics when `--timeout-seconds` is too large | `docs/issues/closed/2713-2003-wait-for-pr-review-timeout-overflow-panic/ISSUE.md` | DONE | Bug in the #2581 poller: an oversized timeout overflows the deadline. Fixed by PR #2802: `--timeout-seconds` is bounded to 1..=86400. |
| 19 | #2714 - `wait-for-pr-review` can report a review of a newer commit than the head it reports | `docs/issues/closed/2714-2003-wait-for-pr-review-head-race-between-requests/ISSUE.md` | DONE | Bug in the #2581 poller: a race between its two requests. Fixed by PR #2815: the head is fetched after the feedback. |
| 20 | #2822 - `wait-for-pr-review`: add a `--gh-command` option to name the GitHub CLI command | `docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/ISSUE.md` | DONE | Enhancement to the #2581 poller: the caller names the command, so no `gh` stand-in on `PATH` is needed, and the identity it runs as is reported. Selects no shared runner, cache or policy engine. Independent of the other poller work; spec PR #2826, implemented by PR #2835. |
| 21 | #2866 - Move the agent skills to `.claude/skills/` so Claude Code discovers them | `docs/issues/closed/2866-2003-move-skills-to-claude-skills/ISSUE.md` | DONE | Moves the 53 skills to a flat `.claude/skills/<name>/` with an index by area and redirect stubs at the old paths, so Claude Code discovers them. Must merge before the custom-agents migration is implemented, because agent definitions name skills. Selects no shared runner, cache or policy engine. |
| 22 | #2873 - Shorten the agent skill descriptions so they fit Claude Code's skill listing budget | `docs/issues/closed/2873-2003-shorten-skill-descriptions/ISSUE.md` | DONE | Follow-up of #2866 (its task T1): shortens the 53 skill descriptions to 200 characters or less so the listing fits its 1% budget, fixes the `write-markdown-docs` description that YAML cuts at a `#`, and adds a `frontmatter-validator` rule. Selects no shared runner, cache or policy engine. Spec PR #2875, implemented by PR #2893. |
| 23 | #2904 - Migrate the custom agents to Claude Code and add an explicit orchestrator | `docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` | DONE | Replaces the ten Copilot profiles in `.github/agents/` with six Claude Code agents in `.claude/agents/`, led by an `orchestrator` that is the session the contributor talks to. Started agents write JSON reply files validated against a schema; a stop hook holds the task reviewer until its reply is valid. Delivered in small pull requests that merge independently, after #2866. Selects no shared runner, cache or policy engine. |
| 24 | #2949 - Keep the strict ACK and document the re-ACK after an audit-only commit | `docs/issues/closed/2949-2003-keep-reviewer-ack-after-audit-only-commits/ISSUE.md` | DONE | The maintainer decided on 2026-11-19 that an `ACK <hash>` counts only on the commit it names: after a commit that changes only the pull request's own audit record, the reviewer and the maintainer ACK the new head. The rule first proposed here (keep the ACK valid) and da2ce7's metadata branch are recorded as rejected alternatives. The specification merged with PR #2950 and the skill text with PR #2989 (2026-11-22): `merge-pull-request` has the section "An ACK Names One Commit", and `wait-for-pr-review` and `process-pr-review` point to it; the merge tool did not change. Reported on PR #2947; earlier on PR #2363. |
| 25 | #3037 - PR review without a mandatory Copilot review: make the review process reviewer-neutral | `docs/issues/closed/3037-2003-reviewer-neutral-pr-review/ISSUE.md` | DONE | Goes before #2977 (maintainer, 2026-11-24): every agent session reads the Copilot-centred skills today. No skill, tool default or document requires a review from a named reviewer; the `wait-for-pr-review` poller watches every account except the pull request's author; audit records name the reviewer by login; review-bot check runs do not gate readiness; AI agents never trigger a review. Takes "who re-requests a review" from #2977, which keeps the 60-minute deadline and the hand-over report. Does not edit `.github/agents/` (#2904). Selects no shared runner, cache or policy engine. Specification merged with PR #3039 and the change with PR #3044 (2026-11-25). |
| 26 | #3073 - Close the text-only rows of the EPIC #2003 friction register | `docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md` | IN_PROGRESS | Text-only edits to skills, templates and guides that restate what the repository already decides: 72 register rows in one implementation pull request of sixteen prepared commits plus an evidence commit (17 planned commits and 32 files before conditional artifacts), including the 7 `review-pr` rows re-anchored after #3070 merged. A required retrospective adds one file; each required agent reply adds one issue-local JSON file, or a review on a branch without the reviewer agent uses one legacy report file. Falls under the Scope exception: prose and one shell comment, no new check, and it selects no shared runner, cache or policy engine. Leaves `epic-2003-known-issue-hold-no-exit` to the EPIC owner, and the tooling rows and maintainer questions to their owners. Specification approved on 2026-11-26. The issue was closed on 2026-12-22 and its edits are on `develop`; the row stays IN_PROGRESS until the specification is closed out and archived. |
| 27 | #2969 - `create-issue`: add the command-instruction search step and task rows for review steps to issue specs | `docs/issues/open/2969-2003-create-issue-command-search-step-and-review-task-rows/ISSUE.md` | TODO | Skill and template text only: two steps that the retrospectives of #2765 and #2768 asked for and that are in neither `create-issue` nor `docs/templates/ISSUE.md`. Selects no shared runner, cache or policy engine. No dependencies. |
| 28 | #2972 - Fix the flaky CLI tests that reject pre-push runs | `docs/issues/open/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/ISSUE.md` | IN_PROGRESS | Bug, so it goes before the other open rows. Up to four CLI tests of the developer tools (`wait-for-pr-review`, `shipped-features-check`, `clippy-allow-reasons`) have failed a pre-push run and passed on retry. All four are identified; the likely causes are a script that is started while a parallel test still holds it open for writing, and two fixtures with one folder name. It owns the register label `clippy-allow-reasons-cli-test-flake`. Changes tests, and a tool only if a tool defect is the cause. |
| 29 | #2973 - Review tools: let the caller name the GitHub CLI command | `docs/issues/open/2973-2003-review-tools-name-the-github-cli-command/ISSUE.md` | TODO | Enhancement that reuses the #2822 design (`--gh-command`) for the five places that still hardcode `gh`: `validate-audit-record.py`, `github-review-threads` and three `resolve-review-threads` scripts, which write to GitHub. Selects no shared runner, cache or policy engine. |
| 30 | #2974 - Check links in `.claude/**/*.md` (the agent skills) with lychee | `docs/issues/open/2974-2003-check-links-in-claude-markdown-files/ISSUE.md` | TODO | Follow-up of #2866. The gap is confirmed: neither `linter lychee` nor the online link check reads the 64 Markdown files under `.claude/`; no link there is broken today. Configuration here, and an issue for `torrust-linting` if its file list must change. |
| 31 | #2976 - `wait-for-pr-review`: report workflow runs that wait for a maintainer's approval | `docs/issues/open/2976-2003-wait-for-pr-review-report-runs-waiting-for-approval/ISSUE.md` | TODO | Enhancement to the #2581 poller. Since #3037 the shell loop of `watch-pull-request-checks` already ends on `action_required`, and #3137 reworks that loop, so the first open decision is whether the wait belongs in the poller at all. Depends on that decision and on #3137. |
| 32 | #2977 - `wait-for-pr-review` skill: deadline for a review a maintainer requested, and a fixed hand-over report | `docs/issues/open/2977-2003-wait-for-pr-review-review-deadline-and-hand-over-report/ISSUE.md` | TODO | Skill text only. Narrowed on 2026-11-24: #3037 took "who re-requests a review". Keeps the 60-minute deadline and the hand-over report, and reconciles the two Round Limit definitions of the skill. Starts from the text #3037 left. |
| 33 | #2978 - `AGENTS.md`: tell agents to read the matching skill before four key steps, and say when an issue is closed out | `docs/issues/open/2978-2003-agents-md-read-the-skill-before-key-steps/ISSUE.md` | TODO | Two proposed sentences for `AGENTS.md`; one of the four steps (waiting for reviews) is already covered. The exact text needs the maintainer's approval. No dependencies. |
| 34 | #2979 - Free build and worktree resources at the step that ends their use | `docs/issues/open/2979-2003-free-build-and-worktree-resources-when-their-use-ends/ISSUE.md` | TODO | Skill and guide text: no skill, and neither `AGENTS.md` nor `docs/git-hooks.md`, mentions `cargo clean` or `git worktree`. The owner of the step and the safety conditions for removing a worktree are open decisions in the specification. Adds no tool. |
| 35 | #2980 - Skill wording fixes from the retrospectives of seven reviewed pull requests | `docs/issues/open/2980-2003-skill-wording-fixes-from-seven-pr-retrospectives/ISSUE.md` | TODO | Text-only fixes rebuilt from the review retrospectives of PRs #2805 to #2815, plus one disagreement and one wording gap between Status Values and Completion Rules in `docs/templates/PR-REVIEW-TEMPLATE.md`. Names its overlaps with #3073, #2362 and #2503 and leaves those edits to them; #3073 is closed, so it no longer waits for that issue. Since 2026-12-30 it also settles the conflict between append-only logs and the rule against PR-branch commit ids (its item W10 and decision D6, decided on that day: in a pushed entry the id is replaced by the commit subject). |
| 36 | #2981 - Maintainer tools for contributor pull requests: queue, request reviews, approve runs | `docs/issues/open/2981-2003-maintainer-tools-for-contributor-pull-requests/ISSUE.md` | TODO | Feature, and not a Scope exception as written: it adds tool crates, and its approve-runs helper leads to contributor code running on the self-hosted runner. Location, split, shape and whether two of the three tools are still wanted are open decisions for the maintainer; implementation waits for them. |
| 37 | #3263 - Process pull-request reviews only from listed reviewers | `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md` | TODO | Partly reverses #3037 (row 25): findings are processed the same way for every listed reviewer, and a review or comment from any other account is not processed. The default list is a tracked file read from the base branch, the poller refuses to start without a list, and an unlisted account rides on the poller's next result without waking it or causing a push. Changes the same poller and skills as #2976 and #2977 (rows 31 and 32). A new ADR partly supersedes the ADR of 2026-11-24. |
| 38 | #3312 - Record working rules that only agent notes hold in the repository guidance | `docs/issues/closed/3312-2003-record-working-rules-in-guidance/ISSUE.md` | DONE | 14 rules the repository does not state, or states only in part, go to `AGENTS.md`, `create-issue`, `open-pull-request`, `process-pr-review`, two security skills, `cleanup-completed-issues`, `reopen-issue`, `create-feature-branch`, `review-pr`, `implement-task` and the issue and EPIC templates, in three pull requests. Text only. Its Coordination section lists the open issues that edit the same passages. Answers decision D6 of #2982. |
| 39 | #3374 - Check the acceptance criteria before a specification is archived | `docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md` | TODO | A new mode of `frontmatter-validator` that fails when a specification is archived with unsettled acceptance criteria, workflow checkpoints or verification-table rows, and skill text that names who ticks them and at which step. Not a Scope exception as written: it implements a new check and adds a pre-commit step and a CI step. The maintainer approved it as an exception on 2026-12-25; see Decisions Recorded on This EPIC. |

Rows 27 to 36 were filed as GitHub issues on 2026-11-19 without a specification, and received one on 2026-12-03 to bring this file in step with GitHub. They are listed by issue number, which is not an order of work. No order is fixed ahead: the next row is chosen each time a session is free, and a bug goes first (see "No order of work is fixed ahead" under Decisions Recorded on This EPIC). Each specification was written from the issue text and checked against `develop` at `939c3dd79`; the maintainer has not yet reviewed them one by one, except row 28, and each may be refined in its own pull request before its implementation starts.

Row 37 (#3263) was added on 2026-12-14. Unlike rows 27 and 29 to 36, the maintainer reviewed its specification: he answered its open questions and merged it in PR #3253. Its implementation starts when he says so.

Row 38 (#3312) was added on 2026-12-16. The maintainer reviewed and approved its specification the same day, and approved the later changes in the session chat on 2026-12-23, while PR #3313 was in review; the Background section of the specification lists them.

Row 39 (#3374) was added on 2026-12-25. The maintainer reviewed its draft in PR #3277 and accepted the recommended option of its eight decisions the same day the row was added. Its implementation starts when he says so.

Issue #2982 (a review-round tool) was filed on 2026-11-19 under the child EPIC #2278 and is order 12 of that EPIC's table.

Also linked as GitHub sub-issues, outside the order:

- #2019: the interim project dictionary formatter that Scope permits (DONE, `docs/issues/closed/2019-automatically-format-project-dictionary/ISSUE.md`).
- #2022: the vendored maintainer merge workflow (DONE, `docs/issues/closed/2022-vendor-and-document-maintainer-merge-workflow/ISSUE.md`).
- #2261: the review of the UDP protocol Clippy baseline (DONE, `docs/issues/closed/2261-2003-review-udp-protocol-clippy-baseline/ISSUE.md`).

### Order 12 Close-Out

**Historical plan, as of 2026-09-28; not current work.** The #2347 specification is the current record of this close-out: it logs T7 as done in PR #2367 and AC4 as `DONE`. The unchecked checklist below is kept for history only.

Issue #2347 closes through one close-out PR. PR #2363, which carries the #2347 implementation, merged on 2026-09-28 at 17:00 UTC as `bc90cde1b` after seven review rounds; the last approval (review 5341908562) and its ACK stand on the merged head, whose commit records rounds 4 and 5 in the PR's own audit.

- [ ] Change the 13 rows fixed in PR #2363 from `FOLLOW_UP`/`OPEN` to `FIXED`, citing their commit subjects.
- [ ] Post the final replies, and resolve those 13 threads and the 9 `NO_ACTION` threads.
- [ ] Keep the 9 `FOLLOW_UP` threads open until their owners' fixes merge.
- [ ] Log PR #2363's later review rounds in its PR-review record. That covers the round-4 approval, the ACK, and the stale-approval dismissal after the round-2 audit push. Issue #2949 decided that the audit record stays on the branch, so this dismissal is expected; the ACKs on the earlier head go stale the same way.
- [ ] Record in the PR-review record the findings and rounds it does not yet carry: F14 (review 5340689822, at the head of `docs(pr-reviews): [#2347] record PR #2363 review round 2`: the audit said Copilot gave no severity while review 5338724829's overview rates one item Medium and three Low; fixed in `docs(pr-reviews): [#2347] record Copilot's severity labels in the PR #2363 audit`) and the processing-log entries for rounds 4 to 6 (review 5341713976, F15).
- [ ] Run M2, close AC4, then close #2347 and archive its specification.

### Follow-Up Owners from #2347

| Owner | Home | Finding | Scope |
| ----- | ---- | ------- | ----- |
| #2360 | This EPIC, order 13 | `review-finding:pr-2290-f4` | The crate-level scope of UDP protocol allowance A159 |
| #2361 (bug) | #1347, order 9 | `review-finding:pr-2293-f1` | The report-only coverage summary fails when discovery fails |
| #2301 | #1347, existing coverage rollout review (`docs/issues/open/2301-1347-review-package-coverage-rollout/ISSUE.md`) | `review-finding:pr-2293-f5` | Its specification records hosted run 36305549957, which settles the source-prefix risk |
| #2278 order 8 | #2278 | `review-finding:pr-2300-f10` | Pin the whole audit roster on both sides |
| #2362 | #2278, order 11 | `review-finding:pr-2313-f4`, `-f5`, `-f6`, `-f7`, `-f9` | The remaining audit-contract rules; coordinate its placeholder pin change with #2349 (`docs/issues/open/2349-2278-contract-checker-evidence-boundary/ISSUE.md`) |

### Drafts Awaiting Issues

The Subissues table lists only created issues. These draft specifications on `develop` are placed in the plan; each becomes a row when its issue is created.

- **`docs/issues/drafts/2003-mine-ai-agent-memories/ISSUE.md`** (PR #2388) mines the 110 GitHub Copilot repository memories and 50 local Copilot Chat memories for missing, hard-to-find or contradictory guidance. It falls under the Scope exception: it is evidence and documentation (snapshots, a classification ledger, a report, small approved guidance changes and memory cleanup), it implements no new check, and it selects no architecture. It takes the next order when its issue is created. Its report is input for Proposed Subissue 1 (what agents had to remember instead of finding) and Proposed Subissue 2 (the deterministic checks it proposes become candidates there). Its frontmatter and issue-metadata findings go to #2264. It overlaps the draft `docs/issues/drafts/mine-pr-review-audit-records/ISSUE.md` (PR #2371, parent not yet decided), because Copilot code review writes the memories while reviewing the PRs those audit records cover; shared findings are cross-referenced, not proposed twice.
- **`docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md`** (PR #2385, from #2298) moves the six AI-harness crates under `contrib/dev-tools/` into their own Cargo workspace. It is not a Scope exception: it changes hook and CI invocations, and its first task waits for five decisions this EPIC owns (workspace location, what counts as harness, binary shape, scripts versus Rust, ownership and versioning). Those decisions are inputs to Proposed Subissues 6 and 7, and they are recorded under Decisions Recorded on This EPIC before the issue is created. Until the separation lands, each harness crate needs one line in the interim allow-list block of `.dockerignore` and stays out of `default-members` in `Cargo.toml`, as `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md` records.
- **`docs/issues/drafts/2003-adopt-prose-tests-as-executable-specification/ISSUE.md`** (PR #2437) drafts the ADR that records prose-style tests as the executable specification of behavior, this EPIC's first design principle (maximize determinism) applied, and it settles where a product decision lives (Specifications and rationale, under Decisions Recorded on This EPIC); the EPIC owner accepted its placement under this EPIC in that pull request. It falls under the Scope exception: it is documentation and a convention (a root ADR and updates to the `write-unit-test` and `create-adr` skills and `docs/testing.md`), it implements no new check, and it selects no automation architecture. It becomes a subissue row when its issue is created.
- **`docs/issues/drafts/2003-check-package-catalog-against-workspace-members/ISSUE.md`** (PR #3442) drafts a check that compares the Package Catalog in `docs/packages.md` with the workspace members. The maintainer asked for it on 2026-12-30, in a working session, not in a GitHub comment; it was follow-up F3 of #3386. The catalog is complete today, so it is prevention. It implements a new check, so it is not covered by the Scope exceptions: the maintainer approved it as an exception on 2026-12-30, see Decisions Recorded on This EPIC. He accepted the recommended option of its six decisions the same day. Its priority is `p3` and no implementation is scheduled. It becomes a subissue row when its issue is created.

## Undecided Improvement Candidates

These five candidates come from the #2347 implementation retrospective's "Improvements for Future Work" section, which PR #2363 adds. None is decided. Each either moves into an owner's specification, with a progress-log line here, or is declined with its reason.

1. **A read-only check that lists unresolved review threads on recently merged PRs.** The 32 findings of #2347 were found by chance. Suggested home: this EPIC (a candidate for Proposed Subissue 2) or #2278.
2. **An `AGENT-REVIEW-REPORTS.md` rule to cite commits by subject, never by branch SHA.** Three of the 32 findings were this defect. The hand-off suggests no home; the register's `agent-review-reports-vs-branch-commit-id-rule` covers the same template.
3. **In post-merge triage, search for an existing owner under the affected folder's parent EPIC.** #2347 T2 missed #2301 this way. The candidate touches `process-pr-review`; the hand-off suggests #2362 or "order 5".
4. **Take log and comment stamps from `date -u` or the event's `created_at`, never an estimate, and stamp a batch at its last event.** The hand-off suggests no home.
5. **When disposition replies must precede audit rows, commit the approval line to each existing audit first.** The deviation #2347 made is accepted in [#2347 comment 5869786394](https://github.com/torrust/torrust-tracker/issues/2347#issuecomment-5869786394). The candidate touches `process-pr-review`; the hand-off suggests #2362 or "order 5".

## Proposed Research and Design Subissues

These are proposed planning subissues; none has been created. Titles and boundaries may be adjusted during maintainer review; no GitHub issues should be created from this draft without approval. Proposed Subissues 4 and 5 take [comment 5444339176](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5444339176) as design input. That comment proposes a streaming NDJSON event contract, sketched as a tagged event enum with an input digest, a cache-hit flag, a duration and a cached-skip verdict. It also proposes a content-addressed cache key over rule version, tool version, target content and configuration bytes.

| Order | Proposed Issue | Intent | Expected Output | Verification | Dependencies |
| ----- | -------------- | ------ | --------------- | ------------ | ------------ |
| 1 | Inventory repository automation and guardrails | Validate and complete the initial current-system evidence baseline | Reviewed revision of `initial-inventory.md` and invocation/overlap map covering local, CI, skill, agent, and architecture-policy surfaces | Sample entries traced end to end; catalog cross-checked against repository entry points and reviewed for omissions | Initial inventory in this EPIC; the open questions under Findings Without an Owning Subissue |
| 2 | Assess deterministic automation and guardrail candidates | Separate objective rules that are candidates for automation from judgment-based guidance and estimate benefits | Candidate matrix with determinism, current failure mode, proposed enforcement point, expected benefit, token-impact method, cost, and false-positive risk | Representative skill and instruction rules reviewed by maintainers; rejected candidates retain rationale | Subissue 1; the friction register |
| 3 | Enforce project dictionary integrity | Add the known required guardrail without coupling it to the tracker library | Deterministic test or check proving `project-words.txt` is sorted by a documented rule and has no duplicates; selected execution tier and actionable failure output | Positive test plus mutations for out-of-order and duplicate entries; invocation verified through the selected local and CI profiles | Subissue 2 for placement and interface decision |
| 4 | Research safe check-result reuse | Avoid rerunning equivalent successful pre-commit, pre-push, and agent checks | Cache-key model, invalidation rules, audit record, threat/failure analysis, and measured savings for representative workflows | Mutations to staged content, commit/tree, configuration, tool version, and check version invalidate stale results; exact matches reuse results visibly | Subissues 1 and 2 |
| 5 | Define agent-friendly automation contracts | Standardize non-interactive execution and machine-readable feedback | Contract for JSONL/NDJSON events, stable exit codes, diagnostics, progress/heartbeat, side-effect reporting, and idempotent retries | Fixture or contract tests cover success, failure, progress, cache hit/miss, and malformed invocation | Subissues 1 and 2 |
| 6 | Research and compare architecture options | Evaluate viable organization, execution, feedback, and migration models without preselecting a tool | Options paper with diagrams, decision criteria, trade-offs, migration paths, and bounded proof-of-concept recommendations where evidence is insufficient | Every criterion and design principle applied consistently to each viable option; claims linked to inventory evidence or experiments | Subissues 1, 2, 4, and 5 |
| 7 | Record maintainer decision and implementation roadmap | Convert the reviewed options into an explicit decision or documented request for more evidence | Decision record, disposition of #1843/#1774/#1768, ordered implementation scope, migration plan, and implementation-ready specs | Maintainer review recorded; roadmap items trace to selected option and include independent verification criteria | Subissues 3 and 6 |
| 8 | Implement approved automation foundation | Build only the shared contracts and infrastructure justified by the decision | Tested implementation of the approved operation model, event and exit-code contracts, configuration, and any selected planning or result-reuse infrastructure | Contract, unit, integration, failure, and invalidation tests pass; implementation maps to the decision record without speculative framework features | Subissues 4, 5, and 7 |
| 9 | Implement and migrate approved operations | Deliver the approved actions and checks, then move consumers without losing current guarantees | Dictionary-integrity guardrail plus approved #1843/#1774/#1768 scopes; local, agent, and CI migration; superseded-path removal | Old/new parity or intentional-difference evidence, rollback exercise, consumer migration audit, and selected local/CI policies pass | Subissue 8 |
| 10 | Validate rollout and close the EPIC | Prove the resulting system is usable, maintainable, and no longer depends on superseded paths | Runtime and token-impact results, final ownership map, operating documentation, residual-risk record, and closure dispositions | Representative human and agent workflows pass; required CI guarantees remain enforced; stale references and temporary compatibility paths are removed | Subissue 9 |

## Decisions Recorded on This EPIC

- **Interim dictionary formatter (2026-07-22).** A narrowly scoped interim project dictionary formatter (#2019) may proceed. It may be replaced or refactored after the EPIC design decision.
- **Author-side register items go to #2278 (2026-09-22, [comment 5772662609](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5772662609)).** The `retrospective-improvement-matrix.md` of #2278, which #2288 converted into a child EPIC, dispositions every author-side register item together with the three PR retrospectives:
  - **Already specified, now named in tasks:** F64, F65, F74, F75, and the false-evidence part of F56.
  - **Skill/template contradictions, adopted as one contract reconciliation with no new fields:** F58, F60, F61, F62, F63, F66, F73, F76, F77, F79 and F80. These were verified against `develop` `ffa3528c` before adoption.
  - **Helper-skill alignment, adopted:** F17, F32 and F18.
  - **Tooling, adopted:** F7 (a Rust port of `validate-audit-record.py` with parity fixtures, following #2266's check-crate placement) and F57.
  - **Deferred:** F55. Pre-commit has no pull-request context, so only a self-audit step is in scope; a PR-time check is a CI decision for this EPIC.
  - **Left to other owners:** the reviewer-side `review-pr` items, planning-template items, #2264 items (including the F51 sweep), linter and CI items, and CI invocation of the checkers.
  - **Boundary:** the audit validator validates the audit body only. Frontmatter and `review-finding:` target existence stay with #2264.

  The register's index records where each of these numbers stands now.
- **Frictions are filed under semantic labels (2026-09-26).** The F series is closed at F102, and the index is the register; see Friction Register.
- **Ownership returns to josecelano (2026-11-06).** da2ce7 held the EPIC to reorganize it and file the friction register and is no longer working on it actively. josecelano owns it again and coordinates it with one implementation session per sub-issue, one at a time. The EPIC is the specification of the repository's AI harness, the software factory that builds the tracker, so its decisions are the maintainer's.
- **Ownership (2026-09-28).** This EPIC and #2347 pass to da2ce7, per the [hand-off](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5873655520) and the [acknowledgement](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5874065152); the assignees changed at 16:17 UTC. The #2347 close-out, the follow-up owners and the five improvement candidates are taken as listed and placed from this EPIC.
- **Draft placement (2026-10-01).** The memories draft (`2003-mine-ai-agent-memories`) proceeds under the Scope exception and takes the next order when its issue is created; its report feeds Proposed Subissues 1 and 2. The harness-workspace draft (`2003-separate-ai-harness-cargo-workspace`) is an implementation subissue gated on the five decisions it lists, which are pending and are recorded here before its issue is created. Order 14 (#2375) is scheduled behind a fresh review of its spec against the current tree; see Drafts Awaiting Issues and the Subissues table.
- **Four-aspect frame (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** The four-aspect frame of the goals-and-boundaries discussion is this EPIC's structure for sorting proposals.
- **Gates (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** The gates are not a fifth aspect: they are the shared enforcement layer through which every aspect's contract is expressed, owned by this EPIC's architecture decision. That decision settles where each gate runs, its output contract and how a gate is added, together with the five decisions in `docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md`.
- **Contract or technique (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** A requirement is contract when a gate can check it from tracked bytes or GitHub state without knowing which tool produced the work, and technique otherwise:
  - contract: a recorded independent review of the acceptance criteria, acceptance-criteria evidence in the specification, the pre-commit gate and linters, Conventional Commit subjects, and the PR-review audit record;
  - technique: which named profile performs a step, pair review and model routing; a complexity audit after every step has an objective result and belongs in a gate;
  - follow-up work: reword the issue template's Committer checkpoint, which names a role where the checkable fact is that the specification's progress matches the commit, and the orchestration guide.
- **Coordination claims (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** A claim on work lives in the issue assignee, the only claim GitHub keeps as structured state. Assign the issue before starting, then open a draft pull request that references it as the second, observable signal; the proposed overlap check flags open pull requests that reference the same issue or touch the same files.
- **Copies of GitHub state (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** Identifiers (`github-issue`, `related-pr`) stay, because they do not go stale; a copied state drifts unless it is stamped with its capture time or checked:
  - specification `status` and folder: kept, and checked at archive time;
  - the Status column of EPIC subissue tables: removed or checked;
  - the friction register's stamped state line: the honest form of a copy;
  - the audit record's copied states and `epic-owner`: recorded with the audit-record contract on #2278.
- **Discussions convention (2026-10-03, [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664), [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome)).** The `docs/discussions/` convention holds, with two additions for its guide: once a discussion's Outcome is recorded and links its canonical record, the discussion is edited only to repair links, so that it does not become a second copy of the decision; and the guide says whether discussions are kept permanently or pruned like closed specifications. The semantic-link parts of these outcomes are recorded on #2264 and the audit-record parts on #2278.
- **Specifications and rationale (2026-10-03, [review 5402713128](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5402713128); revised 2026-10-04 in [review 5407197495](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5407197495); [Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-specifications-and-rationale/README.md#outcome)).**
  - The long-term specification of behavior is the tests that drive a public interface: package integration tests under `packages/*/tests/`, application-level tests under `tests/`, and behavior-named handler tests; unit tests of private seams do not count. Its naming contract is the `write-unit-test` skill's `it_should_{expected_behavior}_when_{condition}` rule, with module names carrying the context, and because the tree does not follow it uniformly yet, a naming check comes before any outline is relied on. Marking and indexing are engineering for the implementing specification; a test as a link target needs #2264's `rust-item` kind and its resolver.
  - `AGENTS.md` keeps its subject grouping: rules are looked up by subject, a tier is a property of a rule rather than a place, and a rule whose tier is unclear can say "always", "ask first" or "never".
  - Where a product decision lives is settled by the prose-tests ADR that [`docs/issues/drafts/2003-adopt-prose-tests-as-executable-specification/ISSUE.md`](../../drafts/2003-adopt-prose-tests-as-executable-specification/ISSUE.md) drafts. Until that ADR is accepted, both homes are in use: Rustdoc beside the tests that specify the rule, and an ADR. The decision log and impact maps stay deferred until then, and a capability's goal lives in its EPIC's Goal section.
  - One issue template, with optional and conditional sections marked and no short form, because a second form is another copy to keep in step. The work is this EPIC's planning-template follow-up, not #2278's; the register tracks it as `issue-template-checkpoint-optionality-unmarked` and `create-issue-init-list-omits-conditional-sections`.
- **The issue body is a short pointer, not a mirror (2026-11-16, maintainer, [PR #2887](https://github.com/torrust/torrust-tracker/pull/2887)).** The maintainer decided it in a working session with the EPIC coordinator session, not in a GitHub comment; the pull request that carries this entry, which he merges, is its record on GitHub. The mirror rule asked for the body to be re-derived on every change to this file. It was not followed: on 2026-11-16 the body was about 75,000 characters, had 15 of this file's 22 ordered subissue rows and still named the GitHub user da2ce7, whose ownership ended on 2026-11-06, as the EPIC owner. The rule is replaced: the body must hold only stable content, as Issue Body Pointer states, and this file stays the EPIC's record. Replacing the stale body is a separate edit by the maintainer; the change that records this decision does not make it.
- **Named models in #2904 (2026-11-17, maintainer, [PR #2905](https://github.com/torrust/torrust-tracker/pull/2905)).** Issue #2904 is an approved exception to the Out of Scope item about named models. Its decisions D4 and D13 set Opus 5.5 as the minimum for the role that addresses pull-request reviews and pin three review agents to that model's full ID, so its review-rounds measurement is against one known model; its other agents inherit the session's model. The maintainer settled both in the design session of that issue, not in a GitHub comment; the pull request that carries this entry, which he merges, is its record on GitHub. The exclusion holds for every other subissue.
- **No order of work is fixed ahead, and bugs go first (2026-11-13 and 2026-11-23, maintainer).** On 2026-11-13 the maintainer decided that the order of the open subissues is not planned ahead: the EPIC coordinator proposes the next subissue each time a session is free, and he approves it. On 2026-11-23 he decided, for all scheduling and first for EPIC #2758, that a bug or a security fix goes before other work. He made both decisions in working sessions with coordinator sessions, not in GitHub comments, and neither had a record in the tree; the pull request that carries this entry, which he merges, is their record on GitHub. An earlier version of the paragraph after the Subissues table dated the first decision 2026-11-19, the day rows 27 to 36 were filed; that date was wrong.
- **The specifications in git are the source of truth (2026-12-02, maintainer).** The specifications under `docs/issues/` are the record of this EPIC and of every issue; GitHub issues and comments only publish the work and assign it. A problem, a follow-up or a change of plan is handled in one of three ways: update the EPIC or subissue specification, add a draft specification, or create an issue together with its open specification. A follow-up is not recorded only in a GitHub comment or issue body. The maintainer decided it in a working session with the EPIC coordinator session, not in a GitHub comment; the pull request that carries this entry, which he merges, is its record on GitHub. Rows 27 to 36, filed on 2026-11-19 as issues without specifications, were brought in line by that pull request.
- **Child EPIC issue bodies are short pointers too (2026-12-03, maintainer).** The maintainer replaced the bodies of #2264 and #2278 with the form that Issue Body Pointer describes for this EPIC: the goal, a link to the specification and a pointer to GitHub's sub-issue list.
- **#2360 stays in this EPIC (2026-12-03, maintainer).** Its remaining tasks wait for the maintainer's next review, which checks the status of upstream google/zerocopy#3414 again. The hold is a deferral by the maintainer, not an upstream dependency, as row 13 says. The subissue is not moved out to a standalone issue, so this EPIC stays open until it is closed.
- **The former Committer checkpoint gets no issue (2026-12-03).** The #2904 session listed, as a follow-up with no issue, the draft and open specifications that still carry the template's former checkpoint "Committer verified spec progress is up to date before commit". Issue #2904 already recorded the decision under its AC5 (`review-finding:pr-3105-f1`): the template no longer has the checkpoint, the specifications that carry it are kept as written, and each is reworded when its issue is next worked. No bulk rewrite is planned, so no subissue is created.
- **Follow-ups of #2904 and #3037 are placed (2026-12-03).** The close-out reports of those sessions listed follow-ups that had no home. Each now sits in a specification: the two further flaky pre-push tests in #2972; the hardcoded `gh` in the audit validator and the review-thread scripts in #2973; the two Round Limit definitions in #2977; the Status Values and Completion Rules wording of the audit template in #2980. Two were declined: the head race in the workflow-check wait that a reviewer raised on PR #3044 (the next pass reads the head again, and it has not been seen in practice), and repeating the review-rounds measurement of #2904 on later pull requests (its result is recorded in that issue's evidence).
- **#3374 goes ahead of the architecture decision (2026-12-25, maintainer).** Issue #3374 is an approved exception to two items of this file: the Out of Scope item about implementing checks before the design decision, and the Scope item that keeps the frontmatter validator to pre-commit as its single integration tier and forbids CI integration. The exception covers both steps that #3374 adds, the one in the pre-commit gate and the one in `docs-lint.yaml`, and nothing else: it selects no architecture, and the check stays replaceable by the later decision. The maintainer decided it as D8 of that specification, in a working session with the AI assistant that wrote it, not in a GitHub comment; the pull request that carries this entry, which he merges, is its record on GitHub.
- **The Package Catalog check goes ahead of the architecture decision (2026-12-30, maintainer).** The draft `2003-check-package-catalog-against-workspace-members` is an approved exception to the Out of Scope item about implementing checks before the design decision. The exception covers the three parts that the draft adds, and nothing else: the new crate `contrib/dev-tools/checks/package-catalog-check`, its step in the pre-commit gate and its step in `docs-lint.yaml`. It selects no architecture, and the check stays replaceable by the later decision. The maintainer decided it as D6 of that specification, in a working session with the AI assistant that wrote it, not in a GitHub comment; the pull request that carries this entry (#3442), which he merges, is its record on GitHub.

## Friction Register

A friction is a place where following a repository skill, guide or template literally and doing the work accurately diverged. Each entry records what the text says, what the work met, and the smallest change that would close the gap. The register is kept in five comments on this issue, edited in place; at the index's revision of 2026-10-11 09:08 UTC they hold 13 artifact groups and 255 labels, 253 frictions and two CI findings:

- [Index part 1](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5847229228) holds the first artifact group: the author workflow.
- [Index part 2](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5871784196) holds the next: the planning skills and spec templates.
- [Index part 3](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6001593887) holds the next three (the audit template, the audit tooling and the CI findings), then the former-number map, the counts and the method; it carries the live counts.
- [Index part 4](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6040926242) holds the next six: the link and frontmatter convention, the repository rules, the discussions, the review-thread helper skills, the external linter and the reviewer side.
- [Index part 5](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6107435328) holds the last two: the hooks, linters and maintenance skills, and the archiving skill `cleanup-completed-issues`.

- **Labels.** Each friction has a kebab-case label that starts with the owning artifact and names the defect in about six words, at most eight parts. A label is unique, derivable from the gist, and stable when rows are reordered or merged. Labels replace running numbers because a number carries no meaning, collides with reviewers' finding IDs and with re-raises, and turns deduplication into a separate lookup.
- **The F series is closed at F102.** Each former number maps to exactly one label in the former-number map in part 3. Numbers that re-raised one defect share a label, and F5, F9–F13 and F30 were never filed here. New frictions receive a label only.
- **Dispositions.** Each disposition is recomputed at a stated `develop` head, not copied from an earlier summary, and the precedence is **ADOPTED** > **SUPERSEDED** > **SPECIFIED** > **OPEN**:
  - **ADOPTED:** the fix is on `develop`, cited with file:line and landing commit.
  - **SUPERSEDED:** a later change removed the ground.
  - **SPECIFIED:** an open spec on `develop` names the fix as a task.
  - **OPEN:** none of the above.
- **Filing.** Every filing edits the index in place: a new row linking its filing comment, or a status note on an existing label. A draft that duplicates a label becomes a status note on that label, not a new row. Each filing comment carries the full text of its entries. Once the index carries a filing comment's rows, that comment is minimized; it stays reachable through the index's links.

Counts at the index's revision of 2026-09-28 (the ninth labelled batch), kept as a snapshot: groups and labels have been added and moved between parts since, and part 3 carries the live counts.

| Artifact group | Index part | Labels | ADOPTED | SUPERSEDED | SPECIFIED | OPEN |
| -------------- | ---------- | ------ | ------- | ---------- | --------- | ---- |
| Reviewer side: `review-pr/SKILL.md` and `REVIEW-FINDINGS.md` | 1 | 20 | 1 | 1 | 0 | 18 |
| Author workflow: `process-pr-review/SKILL.md` | 1 | 24 | 5 | 2 | 4 | 13 |
| Audit template: `PR-REVIEW-TEMPLATE.md` | 1 | 11 | 6 | 0 | 1 | 4 |
| Audit tooling: `validate-audit-record.py`, `agent-review-report-contract` | 1 | 6 | 0 | 0 | 3 | 3 |
| Review-thread helper skills: `fetch-review-threads`, `resolve-review-threads` | 1 | 4 | 4 | 0 | 0 | 0 |
| Planning skills and spec templates | 2 | 32 | 1 | 0 | 1 | 30 |
| Link and frontmatter convention | 2 | 8 | 0 | 0 | 2 | 6 |
| Repository rules and git-workflow skills | 2 | 8 | 2 | 0 | 0 | 6 |
| Hooks, linters and maintenance skills | 2 | 11 | 0 | 0 | 1 | 10 |
| External: `torrust-linting` | 2 | 3 | 0 | 0 | 0 | 3 |
| CI findings (filed as not frictions) | 2 | 2 | 0 | 0 | 0 | 2 |
| **Total** | | **129** | **19** | **3** | **12** | **95** |

At that revision the largest open clusters were the planning skills and spec templates (30 open) and the reviewer side (18 open). The #2278 matrix names the reviewer-side items as input for a separate reviewer-side issue, which does not yet exist.

**PR #2484 review retrospective (2026-10-08).** Its six proposals are dispositioned in #2278's improvement matrix. Items 1 to 3 go to #2278: the manual pre-push sweep and anchoring verifications to headings or quoted phrases are adopted for its order 5, the sweep's tool is deferred to its order 8, and deferring non-blocking findings after an approval to its order 10. The parts this EPIC owns enter the register with the next batch: item 4 (one stamp per event in spec progress logs) on `issue-template-log-correction-rule-unstated`, item 5 (a step for restructuring a spec under review) on `create-issue-issue-to-epic-conversion-unstated`, item 6 (one session per pull-request branch) as a new label against `docs/agents/orchestration.md`, and item 1's tree-wide path sweep and line-width check on `linter-path-citations-unchecked` and `write-markdown-docs-line-wrap-rule-unstated`. Item 4 overlaps Undecided Improvement Candidate 4, which stays listed until it is placed.

## Delivery Strategy

Use an evidence-first, progressive delivery strategy because the problem crosses repository workflows, developer tooling, and agent behavior, while the desired architecture is intentionally unsettled. Discovery and candidate analysis can gather evidence independently, but architecture selection and implementation must wait until both are complete.

Research artifacts should be committed as durable documentation under the EPIC or an approved canonical docs location. Architecture-dependent implementation subissues begin only after maintainers review the alternatives and record a decision. The approved subissues in the Subissues table (rows 1 to 26) may proceed now because they are additive, independently verifiable, and do not preselect the shared architecture; rows 27 to 36 may proceed once approved, as the Subissues preamble says. The later decision may keep the current distributed model, approve only targeted improvements, select consolidation, or request a bounded experiment before committing to the remaining implementation.

The EPIC is in Phase 1 (Discovery). None of the ten proposed research subissues exists, AC1–AC17 are `TODO`, and the early-implementation subissues proceed under the Scope exception, once approved (see the Subissues preamble for rows 27 and 29 to 36).

For each completed subissue in this EPIC, the default completion policy is:

1. Run applicable automatic checks (`linter markdown`, `linter cspell`, and any tests for research utilities or prototypes explicitly approved later; `linter all` and relevant tests for implementation subissues).
2. Run the defined manual review scenarios and record evidence.
3. Re-review the subissue and EPIC acceptance criteria against the produced evidence.
4. Complete an evidence-based implementation review. Create or update an issue-local retrospective for reusable lessons, material design changes, or meaningful deviations from the plan; otherwise record why one was unnecessary in the issue progress log.

### Phase 1: Discovery

- Outcome: a validated inventory and overlap map of the current automation and guardrail system.
- Exit criteria: maintainers can trace what runs, where it runs, what it enforces, and where duplication, redundant execution, feedback gaps, or manual-only rules exist. The initial inventory is reviewed, corrected, and accepted as the baseline for later comparisons.

### Phase 2: Candidate and Options Analysis

- Outcome: a ranked candidate matrix and comparison of multiple viable architectures.
- Exit criteria: alternatives use common evaluation criteria, identify unresolved evidence, and avoid assuming a single binary, crate, language, or check category.

### Phase 3: Maintainer Decision and Implementation Planning

- Outcome: maintainers select an option, choose targeted changes, request further research, or explicitly retain the current structure.
- Exit criteria: the decision and rationale are recorded; existing issues have dispositions; only approved implementation work has implementation-ready specs and ordering.

### Phase 4: Foundation Implementation

- Outcome: the minimal shared contracts and infrastructure selected by the decision are implemented and tested without migrating all consumers at once.
- Exit criteria: operation contracts, machine-readable events, failure behavior, and any approved cache or planning behavior pass focused tests; rollback remains possible.

### Phase 5: Operation Implementation and Progressive Migration

- Outcome: approved actions and checks are delivered, including dictionary integrity, and local, agent, and CI consumers move to the selected interfaces in reviewable increments.
- Exit criteria: each migration preserves or intentionally revises documented guarantees; superseded paths are removed only after parity, failure, and rollback evidence is accepted.

### Phase 6: Rollout Validation and Closure

- Outcome: the delivered system has final ownership, usage, performance, and maintenance evidence, with paused issues closed, re-scoped, or completed according to the decision.
- Exit criteria: representative human and agent workflows pass; required CI guarantees remain; stale references and temporary compatibility paths are removed; residual risks are recorded.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [x] Early-implementation subissues created and listed in the Subissues table
- [ ] Research/design subissues approved, created, and linked in this spec
- [ ] Initial inventory reviewed and accepted as the Phase 1 baseline
- [ ] Phase 1 discovery evidence reviewed
- [ ] Phase 2 candidate and options analysis reviewed
- [ ] Phase 3 maintainer decision recorded
- [ ] Phase 4 foundation implementation completed and verified
- [ ] Phase 5 operation implementation and progressive migration completed
- [ ] Phase 6 rollout validation completed
- [ ] Existing issue dispositions recorded for #1843, #1774, and #1768
- [ ] Order 12 (#2347) close-out completed and its specification archived
- [ ] Undecided improvement candidates placed with an owner or declined
- [ ] Subissue statuses kept up to date in the relevant tables
- [ ] For each completed subissue: automatic checks completed and recorded
- [ ] For each completed subissue: manual verification completed and recorded
- [ ] For each completed subissue: acceptance criteria reviewed post-completion
- [ ] For each completed subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-07-20 00:00 UTC - Copilot - Initial epic draft
- 2026-07-20 00:00 UTC - Planner - Refined draft to make discovery and options analysis the immediate scope; removed unrelated and unsupported references; separated existing issues from proposed research and design work - draft updated
- 2026-07-20 00:00 UTC - Copilot - Converted the draft to a folder-type EPIC and recorded an earlier single-runner design discussion as a non-binding supporting artifact
- 2026-07-20 00:00 UTC - Copilot - Distinguished mutating automation actions from read-only guardrail checks and documented the testing workflow as an existing composite CI guardrail
- 2026-07-20 00:00 UTC - Copilot - Added the initial repository inventory, paused existing implementation issues pending the design decision, and extended the EPIC through implementation, progressive migration, rollout validation, and closure
- 2026-07-20 00:00 UTC - josecelano - Approved the draft EPIC and its supporting artifacts
- 2026-07-20 00:00 UTC - GitHub Operator - Created EPIC #2003 and moved the approved local specification to `docs/issues/open/2003-overhaul-guardrails-and-automation/`
- 2026-07-22 00:00 UTC - josecelano - Approved a narrowly scoped interim project dictionary formatter; it may be replaced or refactored after the EPIC design decision
- 2026-09-10 09:51 UTC - da2ce7 - Filed the first frictions on this EPIC, found while aligning EPIC #2190 with the planning guides; the numbered series reached F102 on 2026-09-26 - [comment 5616633026](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5616633026)
- 2026-09-21 20:45 UTC - da2ce7 - General review of the thread: the register F1–F81 summarized by theme - [comment 5767266486](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5767266486)
- 2026-09-22 07:20 UTC - josecelano - Author-side register items dispositioned through #2278's improvement matrix (see Decisions Recorded on This EPIC) - [comment 5772662609](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5772662609)
- 2026-09-24 12:23 UTC - da2ce7 - Inventory input for Proposed Subissue 1: hook-gate descriptions, folder-style leftovers, and skill-link and merge-tool measurements - [comment 5813999181](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5813999181), [comment 5814000222](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5814000222), [comment 5814006328](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5814006328)
- 2026-09-26 12:20 UTC - GitHub Copilot - Maintainer approved subissue #2347 (order 12) to triage 32 review findings posted after PRs #2290, #2293, #2300, #2313, and #2320 merged; created and linked it under this EPIC
- 2026-09-26 14:53 UTC - da2ce7 - Overhauled the friction register: semantic labels replace running numbers, the F series is closed at F102, and every disposition is recomputed at `develop` `4fd1876cc`; the index is edited in place on every later filing - [index](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5847229228), [overhaul](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5847232340)
- 2026-09-28 09:42 UTC - GitHub Copilot - Maintainer approved subissue #2360 (order 13), follow-up FU-A of #2347 for `review-finding:pr-2290-f4`; created and linked it under this EPIC
- 2026-09-28 14:16 UTC - da2ce7 - Split the register index into two comments to keep each under the comment size limit - [index part 2](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5871784196)
- 2026-09-28 15:54 UTC - josecelano - Handed this EPIC and #2347 over: #2347 status, its close-out list, the follow-up owners, and five undecided improvement candidates - [hand-off](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5873655520)
- 2026-09-28 16:18 UTC - da2ce7 - Acknowledged the hand-off; da2ce7 holds #2003 and #2347 (assignees changed 16:17 UTC) - [acknowledgement](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5874065152)
- 2026-09-28 17:03 UTC - da2ce7 - Overhauled this specification to carry what the thread established: the Subissues table through order 13, the order 12 close-out, the follow-up owners, the decisions, the undecided candidates, the friction register's rules and counts, and the findings without an owner; the comments it carries are minimized
- 2026-09-28 17:10 UTC - da2ce7 - Corrected two statements found in the PR #2366 review: #2281 is closed, and the register holds 127 frictions plus two CI findings
- 2026-09-29 16:29 UTC - GitHub Copilot - Maintainer approved subissue #2375 (order 14), unambiguous issue specification directory names; created and linked it under this EPIC
- 2026-10-01 08:26 UTC - da2ce7 - Rebased over the maintainer's #2375 row and owner metadata; placed the two draft specifications from PRs #2388 and #2385; recorded the #2375 scheduling position
- 2026-10-04 19:18 UTC - da2ce7 - Recorded the outcomes of the goals-and-boundaries and specifications-and-rationale discussions (PR #2428, reviews 5400754664, 5402713128 and 5407197495) under Decisions Recorded on This EPIC; the semantic-linking outcome and the per-EPIC parts are recorded on #2264 and #2278
- 2026-10-05 12:40 UTC - da2ce7 - Followed the prose-tests draft's placement under this EPIC (PR #2437): the specifications-and-rationale decision links the draft at its new path, and Drafts Awaiting Issues lists it
- 2026-10-07 16:15 UTC - AI assistant (Copilot SDK in VS Code) - Maintainer approved subissue #2473 (order 15), asynchronous attributed discussion rounds proposed in PR #2467; created and linked it under this EPIC
- 2026-10-08 09:12 UTC - AI assistant (Copilot SDK in VS Code) - Subissue #2473 (order 15) closed by PR #2481; archived its specification to `docs/issues/closed/`
- 2026-10-08 16:50 UTC - da2ce7 - Triaged the six proposals of the PR #2484 review retrospective: items 1 to 3 go to #2278's improvement matrix, and items 4 to 6 with item 1's tree-wide checks to the friction register; see Friction Register
- 2026-10-09 10:25 UTC - da2ce7 - Answered review 5468071770 on PR #2366: the Friction Register describes the index's four comments at v31 and keeps the 2026-09-28 counts as a snapshot, and the order range is dropped from the checkpoint and the Delivery Strategy
- 2026-10-13 14:29 UTC - da2ce7 - Rebased PR #2366 onto `develop` `5d05fefdd` at the maintainer's request after his approval (review 5505015377). The AI-model-provenance discussion now holds two rounds on `develop`: PR #2486 (da2ce7's round on Q1 to Q11, merged 2026-10-13 11:28 UTC) and PR #2502 (josecelano's reply on Q1 and Q11 and a new Q12, merged 12:35 UTC). Its Outcome is pending and the decision round is the decision owner's, so nothing enters Decisions Recorded on This EPIC; no other section changes. The Friction Register names the index revision by its timestamp alone
- 2026-10-13 14:35 UTC - da2ce7 - The Friction Register describes the register's index as batch 32 filed it on 2026-10-11 at 09:08 UTC: five comments holding 13 artifact groups and 255 labels, 253 frictions and two CI findings, with each part's groups re-described and a bullet for index part 5; References links all five parts - [batch 32](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6107435063)
- 2026-11-06 11:00 UTC - josecelano (via the Claude EPIC coordinator session) - Refreshed the spec against GitHub at `develop` `c5a6dbaa6`: josecelano is the owner again; added rows 16 to 19 (#2581 done, #2712 to #2714 open); noted that #2347's close-out PR #2367 merged. The register, the Phase 1 status and the proposed subissues are unchanged
- 2026-11-09 10:50 UTC - AI assistant (Claude Code, issue #2712 session) - Row 17 (#2712) is DONE: PR #2750 merged on 2026-11-06 and its follow-up PR #2756 on 2026-11-09; the spec moved to `docs/issues/closed/` in the close-out pull request.
- 2026-11-09 11:18 UTC - AI assistant (Claude Code, issue #2712 session) - Correction: the entry stamped 2026-11-09 10:50 UTC and the first `last-updated-utc` were already in commit 971f8d847, made at 10:48:59 UTC, so that time is wrong; the entry is kept unchanged. The event is evidenced by that commit time.
- 2026-11-10 16:09 UTC - AI assistant (Claude Code, Claude Sonnet 5.5, issue #2713 session) - Row 18 (#2713) is DONE: PR #2802 merged on 2026-11-10 and `--timeout-seconds` is bounded to 1..=86400; the spec moved to `docs/issues/closed/` in the close-out pull request.
- 2026-11-11 09:34 UTC - AI assistant (Claude Code, Claude Sonnet 5.5, issue #2714 session) - Row 19 (#2714) is DONE: PR #2815 merged on 2026-11-11; the head in a `wait-for-pr-review` result is now fetched after the feedback. The spec moved to `docs/issues/closed/` in the close-out pull request.
- 2026-11-11 11:00 UTC - AI assistant (Claude Code, Claude Sonnet 5.5, issue #2822 session) - Added row 20 (#2822, `--gh-command` option for `wait-for-pr-review`); the spec is in PR #2826.
- 2026-11-12 13:30 UTC - AI assistant (Claude Code, Claude Sonnet 5.5, issue #2822 session) - Row 20 (#2822) is DONE: PR #2835 merged on 2026-11-12 and the poller takes `--gh-command` and reports `gh_command` and `gh_login`; the spec moved to `docs/issues/closed/` in the close-out pull request.
- 2026-11-15 21:30 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2866 session) - Added row 21 (#2866, move the agent skills to `.claude/skills/` so Claude Code discovers them) on 2026-11-15 at 20:14 UTC; the spec is in PR #2869.
- 2026-11-16 08:30 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2873 session) - Added row 22 (#2873, shorten the agent skill descriptions) on 2026-11-16 at 08:26 UTC, as #2866's task T1; the description edits wait for #2866 to merge.
- 2026-11-16 16:11 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Replaced the Issue Body Mirror rule with Issue Body Pointer: the issue body must hold only stable content and point to this file. The body itself is not edited by this change. The decision has no GitHub comment; its record is [PR #2887](https://github.com/torrust/torrust-tracker/pull/2887). Decided by the maintainer on 2026-11-16.
- 2026-11-16 17:35 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2866 session) - Marked row 21 (#2866) DONE and pointed it at `docs/issues/closed/`: PR #2886 merged on 2026-11-16 at 17:34 UTC and closed the issue; the spec is archived by the close-out PR.
- 2026-11-17 12:14 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2904 session) - Two entries in one. Late entry for row 22 (#2873), which was marked DONE on 2026-11-17 at 08:58 UTC without a log line: implemented by PR #2893, specification archived by the close-out PR #2900. Added row 23 (#2904, migrate the custom agents to Claude Code and add an explicit orchestrator), approved by the maintainer; linking it as a GitHub sub-issue is pending.
- 2026-11-17 17:12 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2904 session) - Late entry for a scope change made on 2026-11-17 at 16:07 UTC by pull request #2905, merged at 16:52 UTC: issue #2904 is the one approved exception to the Out of Scope item about named models. The maintainer decided it in the design session of that issue; its record is the entry "Named models in #2904" under Decisions Recorded on This EPIC. A reviewer of pull request #2905 noted the missing line.
- 2026-11-17 17:45 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2904 session) - Marked row 23 (#2904) IN_PROGRESS: its specification pull request #2905 merged on 2026-11-17 at 16:52 UTC and task T2 is in pull request #2920.
- 2026-11-17 18:39 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2360 session) - Late entry for row 13 (#2360), which was marked `BLOCKED` on 2026-11-17 at 18:19 UTC without a log line: on hold by maintainer decision since 2026-11-17. T1 and T2 are done (outcome: Temporary); T3 is deferred until the next maintainer review, when the status of upstream google/zerocopy#3414 is checked again. Recorded by PR #2922.
- 2026-11-18 17:25 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2949 session) - Added row 24 (#2949, keep a reviewer's ACK valid when only the pull request's audit record changed after it); the maintainer approved the draft on 2026-11-18, and the specification is in its spec-only pull request.
- 2026-11-19 07:39 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2949 session) - Row 24 now says the maintainer's decision of 2026-11-18 to adopt the rule was reopened under the specification's D1 after da2ce7 disagreed on PR #2950, so adopting it is still open.
- 2026-11-19 08:20 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2949 session) - Correction: the 2026-11-19 07:39 UTC entry was reworded in place at 2026-11-19 08:06 UTC (commit `docs(issues): [#2949] describe the 2026-11-18 decision one way in the spec and EPIC`) to use the wording "the maintainer's decision of 2026-11-18 to adopt the rule was reopened under D1". When first written it said the rule was proposed, which was the wording of row 24 and Background at that time. da2ce7's F19 on PR #2950 pointed out that a dated entry should not be rewritten in place.
- 2026-11-19 13:49 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #2949 session) - Correction to the 2026-11-19 08:20 UTC entry: it says the first wording of the 07:39 entry "was the wording of row 24 and Background at that time". Only EPIC row 24 said "proposed"; Background already said the maintainer decided on 2026-11-18 and D1 reopened that decision. Pointed out by da2ce7's F22 on PR #2950.
- 2026-11-19 18:34 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2949 session) - Row 24 changed: the maintainer decided the specification's D1 on 2026-11-19. The strict ACK stays, an audit-only commit needs new ACKs, and #2949 now only documents that in the skills. The row's title follows the specification's new title.
- 2026-11-21 13:22 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2949 session) - Row 24 is `IN_PROGRESS`: the specification of #2949 merged with PR #2950 on 2026-11-21, and the implementation branch adds the skill text. The #2363 line of the #2347 close-out plan now names #2949 as the decision about the dismissal it mentions.
- 2026-11-21 15:44 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2949 session) - Reworded the sentence added to the #2363 line of the #2347 close-out plan (da2ce7's F1 on PR #2989): the dismissal comes from the repository's stale-approval setting, and what #2949 decided is that the audit record stays on the branch.
- 2026-11-22 09:36 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #2949 session) - Row 24 is `DONE`: PR #2989 merged on 2026-11-22 and GitHub closed #2949. The row points to the archived specification in `docs/issues/closed/`.
- 2026-11-24 17:38 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #3037 session) - Added row 25 for #3037 (reviewer-neutral PR review, no mandatory Copilot review), `IN_PROGRESS` with its specification PR. The maintainer approved the specification on 2026-11-24 and placed it before #2977.
- 2026-11-25 12:26 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #3037 session) - Row 25 is `DONE`: PR #3044 merged on 2026-11-25 and GitHub closed #3037. The row points to the archived specification in `docs/issues/closed/`.
- 2026-11-26 15:22 UTC - Specification author - Added row 26 for #3073 (the friction register's text-only rows), `TODO` with its specification pull request. The maintainer approved the specification on 2026-11-26.
- 2026-11-26 17:19 UTC - Torrust Contributors - Row 26 is `IN_PROGRESS`: specification PR #3079 is open.
- 2026-11-26 17:34 UTC - Torrust Contributors - Row 26 now states the 32-file base plan and the 33- or 34-file cases for conditional issue-local artifacts.
- 2026-12-01 17:12 UTC - Torrust Contributors - Row 26 now allows one JSON reply file per independent review under `agent-replies/`, or the legacy report when the reviewer agent is absent; the file count depends on the replies made. Correction: the actor of the 2026-11-26 15:22 UTC row-26 entry was Torrust Contributors, not "Specification author".
- 2026-12-01 17:20 UTC - Torrust Contributors - Row 26 now includes required implementer and reviewer reply files in its conditional count, as the artifact-ownership table records both.
- 2026-12-01 19:29 UTC - AI assistant (Claude Code, Claude Sonnet 5.5, issue #2904 session) - Marked row 23 (#2904) DONE and pointed it at `docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md`: the Copilot profiles in `.github/agents/` are replaced by six Claude Code agents led by an `orchestrator`, T5 to T12 merged or in the close-out pull request, the measurement of M6 is recorded and the retrospective is in the issue folder.
- 2026-12-03 13:35 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Brought this file in step with GitHub, at the maintainer's request and by his decision of 2026-12-02 that the specifications are the source of truth: added rows 27 to 36 with their new open specifications (#2969, #2972 to #2974, #2976 to #2981) and noted #2982 under #2278; named #2972 as the owner of `clippy-allow-reasons-cli-test-flake`; recorded five decisions (source of truth, child EPIC bodies, #2360 stays, the former Committer checkpoint, the placed follow-ups); linked the research findings of PR #3155. Late entry: row 25's subissue #3037 was closed out by PR #3077 on 2026-11-26, and GitHub issue #2904 is closed and linked as a sub-issue since 2026-12-02.
- 2026-12-14 12:56 UTC - AI assistant (Claude Code, Claude Fable 5.2, issue #3263 session) - Added row 37 for #3263 (process pull-request reviews only from listed reviewers), `TODO`. The maintainer decided on 2026-12-14 that it is a subissue of this EPIC and linked it on GitHub; its specification was merged in PR #3253.
- 2026-12-14 18:50 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Listed the draft `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md` under Drafts Awaiting Issues, at the maintainer's request of 2026-12-14: a guard against archiving a specification with unticked acceptance criteria, as happened with #3175.
- 2026-12-16 12:28 UTC - AI assistant (Claude Code, Claude Opus 5.5, issue #3312 session) - Added row 38 for #3312 (record working rules that only agent notes hold in the repository guidance), `TODO`. The maintainer approved its specification, with this EPIC as its parent, on 2026-12-16 in the session chat.
- 2026-12-22 18:17 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Updated row 28: the four tests of #2972 are identified and their likely causes are recorded in its specification. The row stays `TODO`; the implementation has not started.
- 2026-12-22 19:03 UTC - AI assistant (Claude Code, Claude Fable 5.2) - Changed the entry of the draft `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md` under Drafts Awaiting Issues: it now waits for eight decisions (D1 to D8); D8 asks whether the work may go ahead of the architecture decision of this EPIC, for the pre-commit step and for the CI step. Changed after da2ce7's reviews of PR #3277.
- 2026-12-22 20:15 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Row 38 (#3312) also names two security skills and its Coordination section. Wrote out the date on which #2982 was filed, because "the same day" pointed to the paragraph about row 38. Changed after da2ce7's review of PR #3313.
- 2026-12-23 07:05 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - The note on row 38 (#3312) says that the maintainer also approved the changes made to its rules after 2026-12-16, and where that is recorded.
- 2026-12-23 08:11 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Row 38 (#3312) names every file its plan edits, and its note says that the later changes were approved in the session chat on 2026-12-23. That approval also covers the changes made on 2026-12-16 after 12:28 UTC, which the entry of 07:05 UTC left out.
- 2026-12-23 09:05 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Marked row 38 (#3312) IN_PROGRESS: its specification was merged in PR #3313, and the first of its three implementation pull requests adds policies 10 and 11 to `AGENTS.md`.
- 2026-12-23 21:14 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Row 38 (#3312) stays IN_PROGRESS: pull request #3343 (group A) was merged on 2026-12-23, and #3349 (group B) is open.
- 2026-12-25 12:06 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Row 38 (#3312) no longer changes `.github/labels.json`, and names three more skills. The maintainer decided it in the session chat on 2026-12-25, after da2ce7's review of #3349.
- 2026-12-25 20:04 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Row 38 (#3312) stays IN_PROGRESS until its last pull request is merged: #3349 (group B) was merged on 2026-12-25, and group C adds five rules to `process-pr-review` and answers decision D6 of #2982.
- 2026-12-25 20:10 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Added row 39 for #3374 (check the acceptance criteria before a specification is archived), `TODO`, and removed its entry from Drafts Awaiting Issues. The maintainer accepted its decisions D1 to D8 on 2026-12-25; D8 is recorded as an approved exception under Decisions Recorded on This EPIC.
- 2026-12-28 08:29 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Row 28 (#2972) is approved and IN_PROGRESS. The maintainer merged its specification in PR #3332 on 2026-12-23 and said on 2026-12-25 to start the implementation. PR #3372 has the fix of F1, F2 and F3; the fix of F4 follows in a second pull request.
- 2026-12-28 10:42 UTC - AI assistant (Claude Code, Claude Fable 5.2) - Pending for row 39 (#3374): on GitHub the issue has no parent and no issue type yet. The account that created it has no push access, so GitHub dropped the type, and the link to this EPIC was not made. A maintainer sets both; until then #3374 is missing from GitHub's sub-issue list of this EPIC.
- 2026-12-29 09:32 UTC - AI assistant (Claude Code, Claude Sonnet 5.6, issue #3312 session) - Row 38 (#3312) is DONE: its last pull request, #3373, was merged on 2026-12-29 at 09:31 UTC. Its specification moved to `docs/issues/closed/`.
- 2026-12-30 13:51 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Added the draft `2003-check-package-catalog-against-workspace-members` to Drafts Awaiting Issues, at the maintainer's request of the same day. It has no GitHub issue, and its decisions D1 to D6 wait for his answers.
- 2026-12-30 13:54 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Row 39 (#3374) now has its issue type `Task` and its parent EPIC #2003 on GitHub, which the entry of 2026-12-28 10:42 UTC says were pending. The maintainer set the type on 2026-12-28 at 17:49 UTC and the parent on 2026-12-30 at 13:44 UTC, as the timeline of the issue shows.
- 2026-12-30 16:57 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer accepted the recommended option of the six decisions of the draft `2003-check-package-catalog-against-workspace-members` on 2026-12-30. D6 is recorded as an approved exception under Decisions Recorded on This EPIC, and the Out of Scope item and the entry under Drafts Awaiting Issues name it.
- 2026-12-30 16:58 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Row 35 (#2980) also covers the conflict between append-only logs and the rule against PR-branch commit ids, found on PR #3298. The maintainer decided this on 2026-12-30, in a working session and not in a GitHub comment; which rule gives way is open (decision D6 of its specification). The row no longer says that it waits for #3073, which was closed on 2026-12-22.
- 2026-12-30 17:46 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Row 35 (#2980): the maintainer decided on 2026-12-30, in the session chat, that a PR-branch commit id in a pushed log entry is replaced in place by the commit subject, with an appended entry that says so (decision D6, part 1). The other parts of D6 are open.
- 2026-12-30 18:00 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Row 26 (#3073) says that the issue was closed on 2026-12-22 and that its specification still waits for its close-out, so that it agrees with row 35.
- 2026-12-30 18:53 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Row 35 (#2980): the maintainer decided the other parts of D6 on 2026-12-30, in the session chat, so D6 is closed. Decisions D1 to D5 of its specification are still open.

## Acceptance Criteria

- [ ] AC1: A reviewed catalog identifies current automation and guardrails, their invocation sites, ownership, inputs/outputs, runtime tier, environment needs, and feedback behavior.
- [ ] AC2: An overlap and gap analysis shows which checks are duplicated, unique, manual-only, or already deterministic, including the guarantees enforced by `.github/workflows/testing.yaml` and existing `deny.toml` dependency enforcement.
- [ ] AC3: A candidate matrix distinguishes repetitive task automation from verification guardrails, records side effects explicitly, and separates mechanically enforceable rules from judgment-based guidance.
- [ ] AC4: Token/context impact claims use a documented measurement or estimation method and state limitations; the EPIC does not assume that deterministic checks are free.
- [ ] AC5: Multiple viable architecture options are compared against the same explicit criteria, including at least one incremental/distributed option and one consolidation option.
- [ ] AC6: Architecture-check research documents current enforcement, candidate gaps, and risks without requiring a framework, crate, binary, or prototype as an EPIC outcome.
- [ ] AC7: #1843, #1774, and #1768 each receive a documented disposition based on the analysis; #1586 is excluded as unrelated shutdown work.
- [ ] AC8: Maintainer review is recorded before a full design is selected or implementation subissues begin; unresolved evidence results in explicit research actions.
- [ ] AC9: Approved implementation subissues have ordered, independently verifiable specs; unapproved implementation ideas remain options rather than commitments.
- [ ] AC10: Each completed research/design subissue records automatic checks, manual review evidence, and a post-completion acceptance-criteria review.
- [ ] AC11: A required deterministic check verifies that `project-words.txt` follows its documented ordering rule and contains no duplicates, with mutation evidence for both failure modes.
- [ ] AC12: The selected automation contract is non-interactive and defines streaming JSONL/NDJSON events, stable exit codes, actionable diagnostics, progress reporting, and explicit side-effect and cache-result reporting.
- [ ] AC13: Reusable check results are keyed and invalidated by all relevant inputs, configuration, tool versions, and check version; cache hits are visible and cannot silently reuse stale results after representative mutations.
- [ ] AC14: The selected design defines distinct contracts for mutating actions, read-only checks, and orchestration policies while identifying the infrastructure they may safely share.
- [ ] AC15: The approved foundation and operations are implemented through independently verifiable subissues, including focused contract, failure, and invalidation tests.
- [ ] AC16: Local hooks, agent workflows, and CI consumers migrate progressively with documented parity or intentional differences, rollback evidence, and no premature removal of the old path.
- [ ] AC17: Rollout evidence records runtime and context/token effects, final ownership, residual risks, and removal of stale references and temporary compatibility paths.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | Inventory artifact and maintainer review |
| AC2 | TODO | Overlap/gap map |
| AC3 | TODO | Candidate matrix |
| AC4 | TODO | Token/context measurement method and results |
| AC5 | TODO | Options paper and comparison matrix |
| AC6 | TODO | Architecture-check feasibility section |
| AC7 | TODO | Existing-issue disposition record |
| AC8 | TODO | Maintainer review record or decision log |
| AC9 | TODO | Approved follow-up specs and dependency order |
| AC10 | TODO | Subissue verification records |
| AC11 | TODO | Dictionary-integrity check and mutation-test evidence |
| AC12 | TODO | Automation interface contract and contract-test evidence |
| AC13 | TODO | Cache-key design, invalidation tests, and measured reuse evidence |
| AC14 | TODO | Action/check/policy contracts and side-effect review |
| AC15 | TODO | Implementation subissue tests and verification records |
| AC16 | TODO | Consumer migration, parity, and rollback evidence |
| AC17 | TODO | Rollout measurements, ownership map, and stale-path audit |

## Verification Plan

### Automatic Checks

- `linter markdown`
- `linter cspell`
- Validate referenced repository paths while producing and reviewing each research artifact.
- Run focused tests only for a bounded research utility or proof of concept approved later.

### Issue Body Pointer

This is the rule for the GitHub issue body; the maintainer applies it by editing the body, which no change to this file does. The body must not mirror this file. It must hold only content that does not change as the EPIC progresses: the goal, a link to this file on `develop`, a pointer to GitHub's sub-issue list, and one line on the friction register. It must carry no subissue table, status, progress log or decision. The body changes only when the goal, this file's path or the place where the register is kept changes. Any other change to this file needs no change to the body.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Steps | Expected Result | Status | Evidence |
| --- | -------- | ----- | --------------- | ------ | -------- |
| M1 | Inventory traceability sample | Select representative local hook, CI, skill, and architecture-policy entries; trace each from source to invocation and output | Catalog entries match repository behavior, distinguish setup/actions from checks, and identify source of truth and duplication | TODO | |
| M2 | Objective-rule classification review | Review representative accepted and rejected automation candidates with maintainers | Mechanical rules have testable pass/fail semantics; judgment-based rules remain guidance with rationale | TODO | |
| M3 | Options comparison review | Walk maintainers through each option using the same decision criteria and evidence links | Trade-offs and unknowns are visible; no option receives unearned preference from the document structure | TODO | |
| M4 | Existing-issue disposition review | Compare #1843, #1774, and #1768 with the reviewed decision | Each issue is retained, re-scoped, split, or superseded with rationale; no unrelated issue is included | TODO | |
| M5 | Dictionary guardrail mutation | Introduce one out-of-order entry and one duplicate in isolated fixtures or temporary copies | The check rejects each mutation with the offending entries and recovery guidance, then passes the unchanged dictionary | TODO | |
| M6 | Check-result reuse invalidation | Repeat an unchanged check, then mutate each cache-key input in turn | Exact inputs produce a visible cache hit; every relevant mutation forces execution and cannot reuse a stale pass | TODO | |
| M7 | Agent interface exercise | Invoke representative success, failure, long-running, and cache-hit paths without a TTY | The process never prompts, streams valid JSONL/NDJSON events, exits predictably, and gives actionable failure data | TODO | |

## Risks and Assumptions

- Risk: inventory work becomes an unbounded catalog. Mitigation: record only artifacts that execute tasks, enforce rules, or materially instruct agent execution, and define completion by traced entry points rather than raw file count.
- Risk: consolidation is treated as inherently simpler. Mitigation: require a distributed, incremental baseline option and compare total ownership and migration cost.
- Risk: deterministic checks encode incomplete policy and create false confidence. Mitigation: document rule semantics, false-positive/false-negative risks, and keep judgment-based review.
- Risk: token savings are overstated or moved into tool execution cost. Mitigation: report the measurement boundary, assumptions, and both context and execution costs.
- Risk: result caching hides failures after relevant inputs change. Mitigation: use content-addressed keys over declared inputs and versions, expose cache decisions, and test invalidation with representative mutations.
- Risk: machine-readable output is technically valid but difficult for humans or agents to act on. Mitigation: define semantic event contracts and actionable fields, not only JSON syntax, and validate representative consumers.
- Risk: existing issue scopes conflict with the selected design. Mitigation: do not implement them through this EPIC until their dispositions are reviewed and recorded.
- Risk: a register disposition graded against text that predates the friction overstates adoption. The 2026-09-21 summary graded F4, F6 and F45 that way ([comment 5866514218](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5866514218)). Mitigation: recompute every disposition at a stated head with the landing commit found by `git log -S`, as the index does; the index records F4 as OPEN.
- Risk: late review findings go unnoticed; #2347's 32 findings were posted after merge and found by chance. Mitigation: undecided improvement candidate 1.
- Risk: the issue body drifts from this specification. Mitigation: the rule under Issue Body Pointer, which limits the body to stable content and a pointer here.
- Risk: the thread outgrows its readers (46 comments, about 300,000 characters on 2026-09-28). Mitigation: this specification carries what the thread established; only the register index and the current ownership record stay visible, and minimized comments remain reachable by link.
- Assumption: maintainers prefer evidence and reversible incremental adoption over a mandatory repository-wide migration. Maintainer review may replace this assumption with an explicit constraint.

## References

- Existing candidate issues: #1843, #1774, #1768
- Unrelated shutdown issue excluded from this EPIC: #1586
- Child EPICs: #2264, #2278; sibling EPICs owning #2347 follow-ups: #1347 (#2301, #2361)
- Current local checks: `contrib/dev-tools/git/hooks/pre-commit.sh`, `contrib/dev-tools/git/hooks/pre-push.sh`
- Current CI checks: `.github/workflows/testing.yaml`
- Current dependency-policy enforcement: `deny.toml`, `docs/packages.md`
- Existing workspace analysis tool: `contrib/dev-tools/analysis/workspace-coupling/`
- Initial inventory: `docs/issues/open/2003-overhaul-guardrails-and-automation/initial-inventory.md`
- Previous candidate architecture: `docs/issues/open/2003-overhaul-guardrails-and-automation/previous-single-runner-proposal.md`
- Strict frontmatter profile: `docs/schemas/frontmatter-v1.schema.json`
- Research findings on how agents use the shell and where they wait (PR #3155, findings only, no proposals): [`docs/research/20261202-agent-bash-command-usage/README.md`](../../../research/20261202-agent-bash-command-usage/README.md). Evidence for Proposed Subissues 1 and 2; no work is derived from it yet.
- Friction register index: [part 1](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5847229228), [part 2](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5871784196), [part 3](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6001593887), [part 4](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6040926242), [part 5](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-6107435328)
- Ownership record: [hand-off](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5873655520), [acknowledgement](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5874065152)
- Design input for AC12–AC14: [comment 5444339176](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5444339176)
- Inventory measurements at `fa698c43` ([comment 5814006328](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5814006328)). No change was requested.
  - Skill links: 30 of 46 skills had no inbound link from another skill; they are reached through root `AGENTS.md`, the agent profiles or their descriptions.
  - Merge tool: 183 of 185 first-parent merges since the merge tool was vendored carry its subject form.
  - Open question for Proposed Subissue 1: does the inventory record how each skill is reached?
- Earlier digests of the thread, superseded by this specification and the index: [general review](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5767266486) (2026-09-21) and [register overhaul](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5847232340) (2026-09-26)
- Filing comments of the register: linked from the index rows
