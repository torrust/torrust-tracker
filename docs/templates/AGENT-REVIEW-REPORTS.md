---
semantic-links:
  related-artifacts:
    - .claude/agents/task-reviewer.md
    - .claude/agents/pr-reviewer.md
    - docs/agents/orchestration.md
---

# Agent Review Reports - {Issue Title}

> Append one completed independent-review entry at a time. Do not modify, reorder, or remove
> earlier entries. A correction is a new entry that names the earlier conclusion.
> Name PR-branch commits by their Conventional Commit subject, never by branch commit id: a rebase
> onto `develop` rewrites the ids, and an earlier entry cannot be edited to follow it. Commit ids
> are durable only for commits already on `develop`, tags, or external repositories
> (the commit-id rule of `.claude/skills/open-pull-request/SKILL.md`).

## Reports

### {YYYY-MM-DD HH:MM UTC} - {Reviewer}

- Invocation scope: {Changed functions, acceptance criteria, or PR number and files reviewed.}
- Inputs: {Issue specification, diff, PR metadata, tests, or other reviewed inputs.}
- Evidence: {Commands, relevant paths, CI state, or observable results. Do not include raw logs, secrets, or tokens.}
- Findings:
  - {Finding with severity, or `None`.}
- Verdict: {REVIEW PASSED|REVIEW FAILED|APPROVE|REQUEST_CHANGES|COMMENT|POST_MERGE_FINDINGS}
- Follow-up actions:
  - {Required owner/action, or `None`.}
