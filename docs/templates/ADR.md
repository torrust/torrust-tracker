---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
---

<!-- skill-link: create-adr -->

# [Title]

## Scope

State whether this is a repository-level or package-local decision and why that scope determines
its ADR collection. Use `docs/adrs/` for repository-wide, multi-package, and inter-package
decisions. Use `packages/<package>/docs/adrs/` only for a decision owned solely by that extractable
package; implementation-file paths alone do not determine scope.

## Description

What is the issue motivating this decision? Provide enough context for future
readers who have no prior background.

## Agreement

What was decided and why? Be concrete. Include code examples if the decision
involves specific patterns.

Optional sub-sections:

- **Alternatives Considered** — other options explored and why they were rejected
- **Consequences** — positive and negative effects of the decision

## Date

YYYY-MM-DD

## Decision history

Optional. Add it only when the decision was answered several times: an append-only table with one
row per answer (date, where it was decided, the answer, why it was given, why it replaced the
earlier one). Place it immediately before `## Amendments`.

## Amendments

Optional. Add it the first time the ADR is patched in place, with a banner under the title:
`> Amended: see [Amendments](#amendments).` (after the `Status` line when there is one). One entry per patch, oldest first: UTC date, issue or
PR, what changed, why. Place it immediately before `## References`, or last when the ADR has no
`## References`. See the [`create-adr` skill](../../.claude/skills/create-adr/SKILL.md#maintaining-an-adr).

## References

Links to related issues, PRs, ADRs, and external documentation.
