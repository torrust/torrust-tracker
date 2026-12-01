---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/agents/orchestrator.md
    - docs/agents/orchestration.md
    - docs/adrs/20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md
    - docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md
    - docs/adrs/20261116082711_store_agent_skills_flat_in_claude_skills.md
    - docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md
    - "issue #2904"
---

<!-- skill-link: create-adr -->

# Use Claude Code as the AI Harness and Prefer Open Agent Standards

## Scope

Repository-level. It governs where the repository keeps the definitions of its custom AI agents and
its agent instructions. It belongs to the AI harness, not to the tracker, and sits in this
collection until the harness has its own workspace (decision D10 of issue #2904).

## Description

The repository defined its custom agents as GitHub Copilot profiles in `.github/agents/`, aligned
with Copilot's format (ADR `20260420200013`). Since then the work moved to Claude Code: the skills
moved to `.claude/skills/` (ADR `20261116082711`), the maintainer's sessions run Claude Code, and
the profiles were not maintained with the same care. Two harnesses meant two copies of every rule,
and a rule fixed in one drifted from the other.

## Agreement

1. **Claude Code is the repository's one AI harness.** Compatibility with GitHub Copilot custom
   agents is not kept: `.github/agents/` is removed, not maintained beside `.claude/agents/`.
2. **Standards first.** Where an open standard exists that Claude Code and other agents follow, the
   repository uses the standard, not a Claude-only equivalent. The root instructions stay in
   `AGENTS.md`, the single source of truth, and the skills stay Agent Skills. There is no shared
   standard for custom agent definitions, so `.claude/agents/` is the one harness-specific place.
3. **A harness-specific file only points.** Where Claude Code needs a file that the standard cannot
   replace, that file repeats none of the content of the source of truth. The root `CLAUDE.md` only
   imports `AGENTS.md`, so every session and every agent it starts receives `AGENTS.md` whatever
   the contributor keeps in parent folders.
4. **Agents stay thin, and workflow text lives in skills.** An agent file holds the role (identity,
   tools, inputs, reply format); the workflow is in a skill that the agent preloads, so a session in
   another tool can follow the same Markdown. The `orchestrator` is the exception: its body is
   complete on its own, so any session can take the role by reading it.

### Alternatives Considered

| Alternative | Why it was rejected |
| --- | --- |
| Keep `.github/agents/` and `.claude/agents/` side by side | Two copies of every rule drift apart; nobody maintains the Copilot ones. |
| Generate one format from the other | A generator is code to maintain for a format that nobody uses now. |
| Move the root instructions to `CLAUDE.md` | `AGENTS.md` is the open standard that several agents read; `CLAUDE.md` would make it a copy. |
| Wait for a standard for custom agents | None exists, and the work should not wait for one. |

### Consequences

- A contributor who uses another agent tool reads `AGENTS.md`, the skills and the agent files as
  plain Markdown; the frontmatter of an agent file is the only Claude Code-specific part.
- Copilot custom agents no longer load in this repository. The rules the profiles held are in the
  skills and the agent files, with the inventory of each rule in the specification of issue #2904.
- A future change of harness repeats this migration for `.claude/agents/` only.

## Affected Code

- `.claude/agents/`: the agent files.
- `CLAUDE.md`: the pointer to `AGENTS.md`.
- `.github/agents/`: removed.
- `contrib/dev-tools/checks/agent-review-report-contract/src/main.rs` and
  `contrib/dev-tools/checks/frontmatter-validator/src/repository.rs`: the rules that named the
  profiles are removed.

## Date

2026-12-01

## References

- EPIC #2003 - Overhaul: Automation Tools and AI Agent Guardrails
- Issue #2904 - Migrate the custom agents to Claude Code agents
- [`20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md`](20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md)
  (this ADR supersedes its Copilot-alignment part)
- [`20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`](20260821172000_establish_ai_agent_context_capability_and_portability_governance.md)
- [`20261116082711_store_agent_skills_flat_in_claude_skills.md`](20261116082711_store_agent_skills_flat_in_claude_skills.md)
