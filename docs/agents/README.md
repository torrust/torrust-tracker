---
semantic-links:
  related-artifacts:
    - .claude/agents/orchestrator.md
    - docs/agents/orchestration.md
    - docs/index.md
---

# AI Agent Documentation

This collection documents the repository's current AI-agent workflows in a portable, tracked
format. It complements the custom agent definitions in `.claude/agents/` and the repository instructions
and skills they reference. The skills are listed by area in
[`.claude/skills/README.md`](../../.claude/skills/README.md).

## Documents

| Document                             | Description                                                                                                     |
| ------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| [orchestration.md](orchestration.md) | The orchestrator-led delivery flow, agent handoffs, reply files, artifacts, feedback loops, and limits of the documented process model. |

## Agents

Each agent's file under [`.claude/agents/`](../../.claude/agents/) is the authoritative definition
of its purpose, tools and reply format. This list is a navigation catalog only; do not duplicate
agent metadata here. When you add, remove or rename an agent, update it in the same change.

- [Orchestrator](../../.claude/agents/orchestrator.md): leads the delivery of an issue.
- [Implementer](../../.claude/agents/implementer.md): implements one task.
- [Task reviewer](../../.claude/agents/task-reviewer.md): verifies the criteria of one task.
- [PR review handler](../../.claude/agents/pr-review-handler.md): processes one round of pull-request review feedback.
- [PR reviewer](../../.claude/agents/pr-reviewer.md): reviews an open pull request independently.
- [Researcher](../../.claude/agents/researcher.md): gathers evidence from outside the repository.

Agents are optional adapters, as the governance ADR below defines them: the repository's workflows
are held by `AGENTS.md`, the skills, scripts and tests.

## Authority

This documentation describes observed and declared workflows. It does not replace `AGENTS.md`,
repository skills, scripts, tests, or profile definitions, and it does not technically enforce
agent selection or transition order. See the [AI agent context, capability, and portability
governance ADR](../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md).
