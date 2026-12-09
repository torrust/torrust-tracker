---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - AGENTS.md
    - .claude/agents/
    - .claude/skills
    - .github/skills/
    - .github/workflows/copilot-setup-steps.yml
    - .vscode/
    - docs/adrs/20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md
---

<!-- skill-link: create-adr -->

# Establish AI Agent Context, Capability, and Portability Governance

> **Amended on 2026-12-09.** The decision stands. See [Amendments](#amendments).

## Description

ADR `20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md` established the
repository-owned agent framework: `AGENTS.md`, Agent Skills, custom agent profiles, and Copilot
cloud-agent setup. Those artifacts are intentionally Markdown-oriented and portable, but modern
agent environments can also retain project state or provide proprietary profiles, prompts, tools,
indexes, cloud setup, and instruction-discovery behavior outside the Git repository.

If shared repository knowledge or a required workflow exists only in such a facility, contributors
using another agent, model, IDE, or vendor runtime cannot reliably inspect or reproduce it. At the
same time, the repository cannot claim external-runtime behavior that its tracked configuration
does not prove.

## Agreement

This ADR extends ADR `20260420200013` with the following governance rules.

### Authority and terminology

For repository conventions and project decisions, authority is ordered as follows:

1. **Tracked repository knowledge** — Git-tracked documentation, configuration, scripts, tests,
   and standard interfaces are authoritative. "Standard interfaces" means the interface definitions
   through which a workflow is reproduced (a command line, an API, a file format), not the content
   served through them. Content that exists only on a hosting platform (issue bodies,
   pull-request descriptions, comments) is not tracked repository knowledge and ranks below it. The
   platform is authoritative only for live state, which
   [Engineering Policy 9 in `AGENTS.md`](../../AGENTS.md) lists.
2. **Retained agent state** — session task state, user-local preferences, and runtime-managed
   retained project state are optional, non-authoritative, and disposable.
3. **Vendor/runtime implementation details** — provider-specific behavior is not a repository
   requirement unless its purpose, portability limitation, and practical alternative are tracked.

This hierarchy governs repository-controlled guidance only. It does not override system, security,
legal, platform, or user instructions that govern an agent's execution environment.

A reusable repository convention, decision, workflow, verified project fact, or command that exists
only in retained agent state is undocumented. Promote it to the appropriate tracked artifact before
using retained state as a concise pointer or convenience cache.

### Retained-state rules

| Information type                                                                                       | Required handling                                                                                                                                   |
| ------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Shared policy, workflow, convention, architecture decision, verified project fact, or reusable command | Capture or update the appropriate tracked artifact first. Retained state may store only a concise pointer.                                          |
| Temporary task state                                                                                   | Keep it session-scoped or do not persist it.                                                                                                        |
| User-specific working preference                                                                       | Retain it only in user-local state when the runtime supports that state and the preference is safe to retain.                                       |
| Secret, credential, passphrase, token, sensitive personal data, speculation, or unverified fact        | Never retain it in agent memory.                                                                                                                    |
| Temporary environment fact                                                                             | Keep it task-scoped unless it becomes reusable by contributors or relevant beyond the task; then promote a sanitized fact to tracked documentation. |

Existing secret-handling guidance remains authoritative for application secrets and security
reporting. This ADR adds the agent-context retention boundary; it does not duplicate the existing
secret taxonomy.

### Provider-specific adapters

Agent profiles, instruction adapters, skills or custom commands, tool and MCP integrations,
retained context, session histories, semantic indexes, cloud-agent setup, and IDE settings are
optional adapters. They must not be the sole record of a repository workflow, decision, validation
requirement, or project fact.

When a provider-specific adapter is used, document its purpose, canonical tracked workflow or
source, portability risk, practical alternative, review evidence, and limitation. The absence of an
adapter in another runtime must not make repository knowledge or required validation impossible to
discover and reproduce with tracked Markdown, scripts, tests, or documented standard interfaces.

### Capability inventory and evidence

Maintain an evidence-based inventory of the repository's agent-related adapters. Use these states:

- **Tracked**: a repository definition or configuration exists and passes repository documentation
  checks.
- **Reviewed**: a tracked workflow was assessed against a named public runtime or documentation
  source on a stated date.
- **Verified**: a concrete scenario was manually exercised with source/version evidence, result,
  and limitations recorded.

Do not infer an external capability from a profile, prompt, or workflow reference. Record missing or
inaccessible external capability evidence as unavailable or unverified.

The tracked inventory is:

| Capability                   | Purpose                                                               | Canonical source                                                                                                                              | Portability risk                                                                              | Practical alternative                                                    | Review evidence                                                                                            | Limitation                                                                                   |
| ---------------------------- | --------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Root and scoped instructions | Provide repository and scoped guidance.                               | Root and scoped `AGENTS.md` files; linked repository docs, scripts, and tests.                                                                | An external runtime may not discover every instruction file or apply the intended precedence. | Navigate the tracked instruction files and linked sources directly.      | Tracked: repository files present on 2026-08-21.                                                           | External discovery and precedence behavior is unverified.                                    |
| Custom agents                | Package specialised workflows for supported agent runtimes.           | `.claude/agents/*.md`; agent bodies point to `AGENTS.md`, skills, scripts, tests, and Git/GitHub interfaces.                          | A runtime may not load agent frontmatter, declared tools, or subagent behavior.               | Follow the linked Markdown workflows and standard Git/GitHub interfaces. | Tracked: six agent files in `.claude/agents/`, listed in `docs/agents/README.md` (the ten Copilot profiles cataloged on 2026-08-21 were removed in issue #2904).                                                  | Fixed model, tools and skill preloading are verified in Claude Code 2.1.318 (issue #2904, V1 and V2); cross-runtime behavior is unverified.                   |
| Skills                        | Provide repeatable repository procedures.                             | `.claude/skills/<name>/SKILL.md`, indexed in `.claude/skills/README.md`; `.github/skills/` holds only redirect stubs.                         | A runtime may not discover or automatically invoke skills.                                    | Read `SKILL.md` and run its referenced repository commands.              | Tracked: skill files are version controlled; moved to `.claude/skills/` on 2026-11-16 (#2866).             | Discovery is verified for Claude Code only; other runtimes are unverified.                    |
| Tool and MCP preference      | Select a structured interface for GitHub operations.                  | Each GitHub skill states its own order: `open-pull-request` prefers the GitHub CLI for the inner loop and MCP tools for cross-system work; `link-subissue-to-parent-issue` prefers the dedicated sub-issue tool over the raw API.                                                                   | MCP availability or authentication may differ by runtime.                                     | Use GitHub CLI, then documented raw API when necessary.                  | Tracked: preference chain reviewed on 2026-08-21, and re-checked against the skills on 2026-12-01 (issue #2904).                                                          | No tracked MCP server, authentication, or capability configuration exists.                   |
| Cloud-agent setup            | Prepare a cloud-agent build and validation environment.               | `.github/workflows/copilot-setup-steps.yml`; its tool installation and checks are tracked commands.                                           | Another provider may not consume the workflow or supply equivalent environment access.        | Reproduce the documented Cargo/tool installation and git-hook commands.  | Tracked: workflow reviewed on 2026-08-21.                                                                  | Cloud-agent consumption, token scope, network, cache, and execution behavior are unverified. |
| IDE settings                 | Provide editor formatting and Rust-check defaults.                    | Tracked `.vscode/settings.json` and `.vscode/extensions.json`; `cargo fmt`, `cargo clippy`, and `linter all` are portable validation sources. | Contributor user settings or another IDE may not apply the same defaults.                     | Run the tracked formatter, linter, and Cargo commands.                   | Tracked: workspace settings reviewed on 2026-08-21.                                                        | User settings and agent-skill discovery behavior are not repository requirements.            |
| Retained state and indexes   | Optionally accelerate an agent without becoming repository knowledge. | Git-tracked documentation, ADRs, skills, tests, and scripts.                                                                                  | Hidden retained state can become an undocumented workflow dependency.                         | Promote reusable knowledge to the appropriate tracked artifact.          | Reviewed: no tracked runtime-memory, session-history, or semantic-index configuration found on 2026-08-21. | Absence of a tracked configuration does not prove a runtime has no retained state.           |

### Review cadence

Review this inventory **each August** and when any of these events occurs:

- a tracked profile, skill, prompt, cloud setup workflow, or repository IDE setting is added, removed,
  or materially changed;
- a provider or runtime migration occurs;
- a portability failure is documented; or
- an adapter's capability, permission, or authentication boundary materially changes.

A review record must include the configuration checked, source/version evidence where available,
scenario, result, limitations, date, and evidence state. Record unavailable evidence explicitly;
do not replace it with a guess.

### Review records

| Date       | Configuration                     | Evidence state | Source/version evidence                                                                         | Scenario                                                                                                                             | Result                                                                                                                                                                                                                          | Limitation                                                                                                                                             |
| ---------- | --------------------------------- | -------------- | ----------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 2026-08-21 | Tracked repository agent adapters | Reviewed       | Repository files listed in the initial inventory; no external runtime/version source available. | Inspect tracked profiles, skills, prompts, cloud setup, IDE settings, and configuration for retained state, indexes, or MCP servers. | The inventory records all observed adapters and their portable sources; no tracked runtime-memory, semantic-index, MCP-server, or external compatibility configuration was found.                                               | This does not verify external instruction discovery, model availability, retained-state behavior, MCP capability, or cloud-agent execution.            |
| 2026-10-08 | `.github/prompts/`                | Tracked        | Repository files at the PR #2488 head; no external runtime/version source used.                 | Removal of both prompt adapters, `process-copilot-suggestions.prompt.md` and `update-dependencies.prompt.md`, which were unused.     | The Prompt adapter inventory row is removed. Dependency updates go through the `update-dependencies` skill, and Copilot review findings go through the `Copilot Suggestions Handler` profile and the `process-pr-review` skill. | No prompt adapter remains tracked. The prompts' argument conveniences, defaulting to the active PR and passing a dependency-update scope, are dropped. |
| 2026-11-16  | Agent Skills                      | Tracked        | Repository files at the #2866 branch head; Claude Code 2.1.318.                                 | Move of the 53 skills from `.github/skills/` to `.claude/skills/<name>/`, the only place Claude Code discovers project skills.       | The Skills row names the new canonical source, the index, and the redirect stubs; ADR `20261116082711` records the decision and partly supersedes ADR `20260420200013`.                                                         | GitHub Copilot compatibility is not kept. `linter lychee` does not check links inside `.claude/skills/` yet.                                            |
| 2026-11-16 | Agent Skills | Tracked | Repository files at the #2873 branch head (`docs(skills): [#2873] word every skill description to the Use when shape`); Claude Code 2.1.318, `claude-sonnet-5-5`, 1M window. | Rewrite of all 53 skill descriptions to 200 characters or less, and the `--skill-descriptions` check in the pre-commit hook and Docs Lint. | `/context`: the 53 project rows cost 3,270 tokens, down from 6,980; Skills is 7.9k (0.8%), below its 1% cap. Eight sample prompts load the same skill as before. | Skill choice depends on the model and Claude Code version, so the eight prompts are a sample, not a guarantee. On a 200k window the budget is about 2k tokens, less than the 3,270 the entries cost. |
| 2026-12-01 | Custom agents | Tracked | Repository files at the #2904 branch head; Claude Code 2.1.318. | Removal of the ten Copilot profiles in `.github/agents/`; the six agents of `.claude/agents/` and the skills they preload replace them, and the inventory of each rule is in the specification of issue #2904. | The six agents of `.claude/agents/` loaded in Claude Code with no ignored frontmatter key, and scenario M5 ran the `orchestrator` end to end on a scratch task (specification of issue #2904, sections V1 and V5). | The agents are Claude Code adapters: another tool reads the same Markdown but does not load the frontmatter, and the M5 runs were headless, with the contributor played by the session. |

## Alternatives Considered

### Let agent-local memory define project conventions

Not adopted. It hides reusable knowledge in provider-specific retained state and prevents other
contributors from reviewing or reproducing it.

### Require a provider-neutral replacement for every adapter immediately

Not adopted. Profiles, skills, and cloud setup provide value today. This ADR requires a documented
portable source or practical alternative and creates follow-up work for high-risk dependencies
instead of mandating a speculative replacement project.

### Add a dedicated memory-maintenance skill now

Not adopted. The current policy is an always-on repository invariant. No concrete recurring,
fragile, on-demand procedure has been demonstrated beyond normal documentation maintenance.
Reconsider a skill only when such a workflow is evidenced.

## Consequences

- Contributors can inspect the canonical record of repository knowledge and workflows in Git.
- New provider-specific adapters require explicit portability documentation rather than becoming
  hidden dependencies.
- Compatibility claims remain evidence-bounded and may include unavailable/unverified states.
- Maintaining the inventory adds documentation work during the annual and event-driven reviews.
- This ADR does not guarantee behavior of any external agent, model, IDE, MCP implementation, or
  memory backend.

## Date

2026-08-21

## Amendments

- 2026-12-09, PR [torrust/torrust-tracker#3166](https://github.com/torrust/torrust-tracker/pull/3166)
  (spec): clarified tier 1 of "Authority and terminology". "Standard interfaces" means interface
  definitions, not the content served through them, and content that exists only on a hosting
  platform ranks below tracked repository knowledge. Why: the GitHub API is a standard interface,
  so the sentence could be read as ranking issue bodies and comments with tracked documents, which
  contradicts the rule that tracked records win over GitHub. The decision (tracked repository
  knowledge over retained agent state), its date and its alternatives are unchanged.

## References

- Issue: #2075
- ADR: `20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md`
- Root instructions: `AGENTS.md`
- Agent catalog: `docs/agents/README.md`
- Custom agents: `.claude/agents/`
- Skills: `.claude/skills/` (index `.claude/skills/README.md`); redirect stubs in `.github/skills/`
- ADR: `20261116082711_store_agent_skills_flat_in_claude_skills.md`
- ADR: `20261201093816_use_claude_code_as_the_ai_harness_and_prefer_open_agent_standards.md`
- Cloud setup: `.github/workflows/copilot-setup-steps.yml`
- IDE settings: `.vscode/`
- Secret handling: `.claude/skills/handle-secrets/SKILL.md`
