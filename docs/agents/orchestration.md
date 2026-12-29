---
semantic-links:
  related-artifacts:
    - AGENTS.md
    - .claude/agents/orchestrator.md
    - .claude/agents/implementer.md
    - .claude/agents/task-reviewer.md
    - .claude/agents/pr-review-handler.md
    - .claude/agents/pr-reviewer.md
    - .claude/agents/researcher.md
    - .claude/skills/
    - docs/agents/README.md
    - docs/schemas/agent-reply-v1.schema.json
    - issue #2155
    - issue #2160
    - issue #2904
    - docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md
---

# AI Agent Orchestration

## Purpose

This guide makes the relationships between the repository's custom agents explicit. It is a
portable process model, not a runtime controller. The agent definitions in `.claude/agents/`,
`AGENTS.md`, skills, scripts, tests, and GitHub interfaces remain the authoritative sources for a
particular task. GitHub interfaces are authoritative for live state only (assignment, CI results,
merge state); decisions and scope live in tracked documents, as
[Engineering Policy 9](../../AGENTS.md) in `AGENTS.md` says.

The [`orchestrator`](../../.claude/agents/orchestrator.md) leads the delivery of one issue. It is the
session the contributor talks to, not an agent that another session starts, so it can ask the
contributor what the agents it starts cannot. Its file is plain Markdown and complete on its own, so
a session in any tool can take the role by reading it; the frontmatter is the only part specific to
Claude Code.

Solid arrows in the flowcharts are the handoffs of the delivery path. Dashed arrows are optional or
event-driven paths. An arrow documents intent; it does not prevent an agent from acting when
preceding work is absent. Nothing forces the orchestrator to start the task reviewer: the reply
file of the reviewer is the evidence that it did, and the stop hook of the `task-reviewer` agent
refuses up to 3 times to let the reviewer finish without a valid file, and the orchestrator stops
when the file is still missing.

## Workflow Overview

```mermaid
flowchart TD
  user_request[Contributor request]

  subgraph planning_phase[Planning, in the orchestrator session]
    issue_spec[Issue specification]
    approval{Contributor approval}
  end

  subgraph task_loop[One task, in order]
    implementer[Implementer]
    implementer_reply{Verdict of the implementer}
    task_reviewer[Task Reviewer]
    reviewer_reply{Verdict of the reviewer}
    task_verified[Task verified]
    round_limit{Third round without a pass?}
  end

  subgraph pull_request_phase[Pull request]
    pull_request[Open pull request]
    review_loop[Review loop: poller and checks]
    pr_review_handler[PR Review Handler]
    process_pr_review[process-pr-review]
    pr_review_audit[Pull-request review audit]
    merge_ready[Ready for merge]
    merged[Merged by the maintainer]
  end

  user_request --> issue_spec
  issue_spec --> approval
  approval -. revise .-> issue_spec
  approval -->|approved| implementer
  implementer --> implementer_reply
  implementer_reply -->|DONE| task_reviewer
  implementer_reply -->|QUESTION: ask the contributor, continue the implementer| implementer
  implementer_reply -->|BLOCKED| user_request
  task_reviewer --> reviewer_reply
  reviewer_reply -->|REVIEW_PASSED| task_verified
  reviewer_reply -->|REVIEW_FAILED: findings go back| round_limit
  round_limit -->|no| implementer
  round_limit -->|yes: stop and ask| user_request
  task_verified -->|next task| implementer
  task_verified -->|all tasks verified| pull_request
  pull_request --> review_loop
  review_loop -->|a review or a comment arrived| pr_review_handler
  pr_review_handler --> process_pr_review
  process_pr_review --> pr_review_audit
  pr_review_handler -->|pushed fixes| review_loop
  pr_review_handler -. finding that needs a decision .-> user_request
  review_loop -->|checks pass and every review addressed| merge_ready
  merge_ready -. merged by the maintainer .-> merged

  researcher[Researcher] -. external evidence when needed .-> implementer
  pr_reviewer[PR Reviewer] -. independent review when the contributor asks .-> pull_request
```

## Agents and Artifacts

| Agent | Talks to the contributor | Starts other agents | Writes | Reply |
| --- | --- | --- | --- | --- |
| Orchestrator (the session) | Yes | Yes | The issue specification's progress, including the contributor's answers to returned questions | None |
| Implementer | No; returns questions to the orchestrator | No | Code, tests, documentation, commits | `implementer-<subject>-r<round>.json` |
| Task Reviewer | No | No | Verified checkboxes | `task-reviewer-<subject>-r<round>.json` |
| PR Review Handler | No; returns undecided findings | No | Fixes, commits, the push, replies, thread resolutions, `PR-REVIEW.md` | Its audit record |
| PR Reviewer | No | No | Nothing in the pull request | `pr-reviewer-pr<number>-r<round>.json` |
| Researcher | No | No | Nothing in the repository | `researcher-<subject>-r<round>.json`, when given an issue folder |

The ownership of the artifacts:

| Artifact | Owner | Location | Use |
| --- | --- | --- | --- |
| Issue or EPIC specification | The contributor, with the orchestrator; the Task Reviewer ticks verified checkboxes | `docs/issues/drafts/`, then `docs/issues/open/` or `docs/issues/closed/` | Scope, acceptance criteria, verification, and the progress record |
| Implementation completion review | Implementer | The issue specification folder when a retrospective is required; otherwise the progress log | Records material discoveries and lessons before independent verification |
| Reply files | The agent that writes each | `agent-replies/` in the issue specification's folder | One JSON reply for each call of an agent on a subject; committed with the work it describes |
| Signed commits | Whoever changes the code: the Implementer or the PR Review Handler; the Orchestrator commits the reply files and its own progress-log entries | Git history | A validated, GPG-signed change |
| Pull-request review audit | PR author | `docs/pr-reviews/pr-<number>-review/PR-REVIEW.md` | All review findings, dispositions, replies, and resolution state |
| Review report of a branch without the agents | Reviewer | `agent-review-reports.md` in a folder-style specification | Kept for the specifications and branches made before the reply files |

## The Task Loop

The orchestrator works through one task of the Implementation Plan at a time, in its order. It
hands each agent the path of the specification, the task, the scope, the round, and a line that
names the reply file: `Reply file: <path>`, with the path
`docs/issues/<open|closed>/<specification>/agent-replies/<agent>-<subject>-r<round>.json`. It reads
the `verdict` field of the reply to decide the next step.

| From | To | Condition | Evidence | Failure route |
| --- | --- | --- | --- | --- |
| Contributor | Orchestrator | A task or a problem to work on | The request | The orchestrator asks for what is missing |
| Orchestrator | Implementer | The specification is approved and merged, or an [exception](../../.claude/skills/create-issue/SKILL.md#workflow-overview) applies; one task, with its scope | The implementer's reply file and its commits | `QUESTION` is relayed to the contributor and the same implementer is continued with the answer, after a spec-only pull request when the answer [changes the merged specification](../../.claude/skills/create-issue/SKILL.md#plan-the-work); `BLOCKED` stops and asks the contributor |
| Implementer | Task Reviewer | The reply has the verdict `DONE` | The reviewer's reply file with `REVIEW_PASSED` or `REVIEW_FAILED`, and the ticked checkboxes | `REVIEW_FAILED` returns the findings to the implementer, in a new round |
| Task Reviewer | Next task | The reply has the verdict `REVIEW_PASSED` | The reply file, committed with the work | None |
| Orchestrator | Contributor | Round 3 of an agent on a subject does not end in a pass | The reply files of the three rounds | The orchestrator stops and asks; it never writes a fourth round |

Replies are recorded, not requests. A call of an agent on a subject writes a new file, and earlier
files are never edited. The limit is 3 rounds for each agent and subject, and a round that returns a question counts, which the
[reply validator](../../contrib/dev-tools/checks/agent-reply-validator) enforces on the file name.
The schema of a reply is
[`docs/schemas/agent-reply-v1.schema.json`](../schemas/agent-reply-v1.schema.json).

## Pull-Request Feedback Workflow

After the tasks of the issue are verified, the orchestrator opens the pull request and runs its
review loop. Feedback from any reviewer, person or bot, goes through `process-pr-review` the same
way, and no review from a named reviewer is required before merge
([ADR](../adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md)). Feedback
submitted after merge has a read-only triage path, but no mutating follow-up begins until the
maintainer approves its disposition.

```mermaid
flowchart TD
  existing_pr[Existing pull request]
  review_loop_detail[Review loop: poller and checks]
  handler_detail[PR Review Handler]
  process_pr_review_detail[process-pr-review]
  pr_review_audit_detail[Pull-request review audit]
  action_decision{Action needed?}
  push_update[Push updated branch]
  merge_ready_detail[Ready for merge]
  merged_detail[Merged by the maintainer]
  late_review_detail[Review submitted after merge]
  maintainer_approval_detail{Explicit maintainer approval?}
  follow_up_branch[Branch from current target branch]
  follow_up_pr_detail[Follow-up pull request]

  existing_pr --> review_loop_detail
  review_loop_detail -->|review or comment| handler_detail
  handler_detail --> process_pr_review_detail
  process_pr_review_detail --> pr_review_audit_detail
  process_pr_review_detail -. decide per finding .-> action_decision
  action_decision -. action fix .-> push_update
  push_update --> review_loop_detail
  action_decision -. no action: reply and resolve .-> pr_review_audit_detail
  review_loop_detail -->|checks pass and every review addressed| merge_ready_detail
  merge_ready_detail -. merged by the maintainer .-> merged_detail
  merged_detail -. late review .-> late_review_detail
  late_review_detail -->|read-only triage only| maintainer_approval_detail
  maintainer_approval_detail -. declined or audit-only .-> pr_review_audit_detail
  maintainer_approval_detail -. approved remediation .-> follow_up_branch
  follow_up_branch -. commit and push .-> follow_up_pr_detail
  follow_up_pr_detail -. merged .-> pr_review_audit_detail
```

The orchestrator keeps the poller and the checks of the
[`wait-for-pr-review`](../../.claude/skills/wait-for-pr-review/SKILL.md) skill and starts the
`pr-review-handler` for each round, with the branch at the commit the event is about. A finding that
needs the contributor's decision comes back to the orchestrator, which asks. The orchestrator never
merges, never approves workflow runs, never writes the maintainer's `ACK` and never requests a
reviewer; and it stops and asks the contributor when more than 5 rounds of review fixes have been
pushed or more than 5 head commits have failed their checks.

## Optional and Event-Driven Paths

These paths support the delivery path but are not prerequisites of it.

| Agent | Trigger | Output | Boundary |
| --- | --- | --- | --- |
| Researcher | A focused external-evidence question, from the orchestrator or the contributor | Sourced facts, in a reply file when it was given an issue folder | Research is read-only and does not choose a design; materially invalidating findings send the plan back to the contributor |
| PR Reviewer | The contributor asks for an independent review of an open pull request, or of a merged one | An open pull request: findings and `APPROVE`, `REQUEST_CHANGES` or `COMMENT`; a merged one: `POST_MERGE_FINDINGS`, with the post-merge workflow of `process-pr-review` | The review changes nothing in the pull request; it does not own remediation or thread publication |

Work that was an agent in the Copilot setup is now a skill that the orchestrator or the contributor
follows: creating issues and subissues (`create-issue`, `link-subissue-to-parent-issue`), reading
and resolving review threads (`fetch-review-threads`, `resolve-review-threads`) and fixing Clippy
warnings (`fix-clippy-warnings`).

## Known Gaps and Future Enforcement

The repository does not define a state store, automatic agent selection, or a machine-enforced
transition graph. The orchestrator is an agent that follows instructions, and the one machine
enforcement is the stop hook of the `task-reviewer` agent. A role taken by an instruction to a
session that was not started as the orchestrator depends on that session keeping to it. This guide
must not be used to claim capabilities that do not exist.

Future work may model approved workflow transitions as a state machine, graph, or external tool.
It must first collect evidence from real workflow use, define state ownership, recovery, and
failure paths, compare alternatives, and record a dedicated ADR before selecting an enforcement
mechanism. Issue #2155 deliberately does not make that selection.

## References

- [Orchestrator agent](../../.claude/agents/orchestrator.md)
- [AI agent documentation index](README.md)
- [Issue #2155 specification](../issues/closed/2155-2003-document-ai-agent-orchestration/ISSUE.md)
- [Issue #2160 specification](../issues/closed/2160-2003-persist-independent-agent-review-reports/ISSUE.md)
- [Issue #2904 specification](../issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md)
- [AI agent context, capability, and portability governance ADR](../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md)
