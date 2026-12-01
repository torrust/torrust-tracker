---
semantic-links:
  related-artifacts:
    - .github/agents/README.md
    - docs/agents/orchestration.md
    - docs/index.md
---

# AI Agent Documentation

This collection documents the repository's current AI-agent workflows in a portable, tracked
format. It complements the custom agent definitions in `.claude/agents/` and the profiles still in `.github/agents/` and
the repository instructions and skills they reference. The skills are listed by area in
[`.claude/skills/README.md`](../../.claude/skills/README.md).

## Documents

| Document                             | Description                                                                                                     |
| ------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| [orchestration.md](orchestration.md) | The orchestrator-led delivery flow, agent handoffs, reply files, artifacts, feedback loops, and limits of the documented process model. |

## Authority

This documentation describes observed and declared workflows. It does not replace `AGENTS.md`,
repository skills, scripts, tests, or profile definitions, and it does not technically enforce
agent selection or transition order. See the [AI agent context, capability, and portability
governance ADR](../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md).
