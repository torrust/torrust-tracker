---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p1
epic: 2003
github-issue: 2904
spec-path: docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md
branch: "2904-t10-end-of-github-agents"
related-pr: null
last-updated-utc: "2026-12-01 20:12"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/review-task/SKILL.md
    - .claude/skills/review-pr/SKILL.md
    - .claude/skills/commit-changes/SKILL.md
    - .claude/skills/fix-clippy-warnings/SKILL.md
    - .claude/agents
    - docs/agents/README.md
    - AGENTS.md
    - docs/agents/orchestration.md
    - docs/adrs/20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md
    - docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md
    - contrib/dev-tools/checks/agent-review-report-contract/src/main.rs
    - docs/templates/ISSUE.md
    - docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
    - docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #2904 - Migrate the custom agents to Claude Code and add an explicit orchestrator

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Replace the ten GitHub Copilot custom agent profiles in `.github/agents/` with a smaller set of
Claude Code custom agents in `.claude/agents/`, led by an explicit orchestrator agent, so the roles
can be launched again and a role's model can be fixed in its definition.

The first agent delivered is the one that addresses pull-request reviews, with its model pinned, so
the number of review rounds per pull request can be measured.

## Background

### Why migrate

The maintainer moved from GitHub Copilot to Claude Code. His reasons (2026-11-15):

- the Claude Code tools are more mature, and the work costs less under its subscription;
- Claude Code is the more widely used of the two, and the other maintainer uses it too;
- he is the only active contributor today, and new contributors are more likely to use Claude Code;
- keeping two AI harnesses compatible is too much work for one person.

Claude Code reads custom agents only from `.claude/agents/` (project) and `~/.claude/agents/`
(user). It does not read `.github/agents/*.agent.md`. So since the move, none of the ten profiles
has been available, and the handoffs drawn in `docs/agents/orchestration.md` have not run.

### What the ten profiles did, and what covers it today

| Profile | What it did | Covered today by | Still happening? |
| --- | --- | --- | --- |
| `copilot-suggestions-handler` | Entry point that processes Copilot review findings through `process-pr-review` | `process-pr-review` skill (all of it) | Yes, by the main session on whatever model it runs |
| `task-reviewer` | Independent check of the acceptance criteria before a pull request; writes `agent-review-reports.md` | `review-task` skill (checklist); the persistence rules are only in the profile | No |
| `pr-reviewer` | Local review of an open pull request; `POST_MERGE_FINDINGS` for a merged one; persists a report | `review-pr` skill (checklist) | Rarely; reviews arrive on GitHub |
| `researcher` | Read-only evidence from other trackers, BEPs and issue trackers | No skill | Ad hoc, without the "facts, not decisions" rule |
| `complexity-auditor` | Audit after every implementation step: cyclomatic count by hand, nesting, function length | Clippy `cognitive_complexity = "deny"` in `Cargo.toml` covers one of its four checks | No |
| `committer` | Review-and-verify commit workflow | `commit-changes` skill (most of it) | Sessions commit themselves; three rules have no other home |
| `implementer` | Test-driven implementation, and it also started the auditor, the task reviewer and the committer | `create-issue`, `fix-bug`, `write-unit-test`, `AGENTS.md` | The main session implements; the handoffs do not happen |
| `planner` | Write and classify specs, decompose, delegate | `create-issue` skill | Yes, through the skill |
| `github-operator` | GitHub operations kept out of the main context | `create-issue`, `link-subissue-to-parent-issue`, `fetch-review-threads`, `resolve-review-threads` | Yes, through the skills |
| `clippy-fixer` | Fix Clippy warnings, one commit per lint | `fix-clippy-warnings` skill | Yes, through the skill |

Evidence that the independent task review stopped: of the issue folders archived in October 2026,
25 of 48 contain an `agent-review-reports.md`; of those archived from 1 November 2026 to
15 November 2026, 2 of 32 do. The issue template still has a checkpoint for that report.

Method, on `develop` at the commit "Merge torrust/torrust-tracker#2900": a folder counts as
archived on the UTC date of the oldest commit that added or renamed a file into
`docs/issues/closed/<folder>/` (`git log --diff-filter=AR --name-only`, committer date); it has a
report when `docs/issues/closed/<folder>/agent-review-reports.md` exists at that revision of
`develop`, not at the commit that archived the folder: one October folder
(`2413-2410-si-22-1-document-event-flows-and-draft-adr`) received its report in a later commit the
same day, and checking at the archive commit gives 24 of 48. The
counts include EPIC folders: two in October, one of them with a report, and one in November,
without.

The implementation retrospective was not lost with the profiles: the `create-issue` skill and the
issue template both require the completion review.

The three `committer` rules with no other home are: check that the issue specification's progress
is current before committing; check that the branch's issue number has an open specification; and
commit `project-words.txt` changes first when one change is split into several commits. The
`run-pre-commit-checks` skill points to "the committer agent spec" for the second.

### Why the review role comes first

Review loops have been the main cost of recent work. Pull request #2851 took 14 review rounds,
recorded in `docs/pr-reviews/pr-2851-review/PR-REVIEW.md`. The attribution footers of the commits
that record each round name three models: rounds 1 to 3 Claude Fable 5.2, rounds 4 to 9 Claude
Sonnet (round 4 names Sonnet 5.5, rounds 5 to 9 name Sonnet 5), and rounds 10 to 14 Claude Opus
5.5. The processing log of that record holds 10 entries that correct earlier entries of the same
record. After round 9, the maintainer decided (2026-11-14) that the role that addresses reviews
runs on Opus 5.5 at minimum, and that the result is measured. So five rounds of that pull request
already ran on the model that D13 pins; the baseline for the measurement is the whole pull
request, 14 rounds on mixed models, not a count on one model. A Claude Code agent definition can pin the model, so the role no longer depends on
which model the session happens to use.

### What Claude Code supports

Every fact below was checked on 2026-11-15 against the raw text of the official Claude Code
documentation, except the two rows that start with "Checked on 2026-11-23", which were checked
on that day; each row links the section that states it. The section anchors were derived
from the heading names and not opened in a browser; if one fails, search the page for the heading
in the link text. A row that starts with "Not documented" names the pages that were searched.
Nothing below was run yet; the manual scenarios verify the parts this issue relies on. The
installed version on 2026-11-15 was Claude Code 2.1.318, and `claude --version` still printed
2.1.318 on 2026-11-23.

| Fact | Where the documentation says it |
| --- | --- |
| **Agent files** |  |
| Project agents live in `.claude/agents/`, user agents in `~/.claude/agents/`; both are scanned recursively. | [Choose the subagent scope](https://code.claude.com/docs/en/sub-agents#choose-the-subagent-scope) |
| Only `name` and `description` are required in the frontmatter. | [Frontmatter reference](https://code.claude.com/docs/en/sub-agents#frontmatter-reference) |
| An unknown frontmatter key is ignored without an error. | [Frontmatter reference](https://code.claude.com/docs/en/sub-agents#frontmatter-reference) |
| `tools` is an allow list, and without it the agent inherits every tool; `disallowedTools` is a deny list. | [Restrict which tools a subagent can use](https://code.claude.com/docs/en/sub-agents#restrict-which-tools-a-subagent-can-use), [Frontmatter reference](https://code.claude.com/docs/en/sub-agents#frontmatter-reference) |
| `effort` is a frontmatter field; it overrides the session's effort level. | [Frontmatter reference](https://code.claude.com/docs/en/sub-agents#frontmatter-reference) |
| **Model** |  |
| `model` takes `sonnet`, `opus`, `haiku`, `fable`, a full model ID, or `inherit`. | [Choose a model](https://code.claude.com/docs/en/sub-agents#choose-a-model) |
| The model is the first of: the model the caller passes for one invocation, the frontmatter `model`, `CLAUDE_CODE_SUBAGENT_MODEL`, the main conversation's model. So a caller can override a pinned model. | [Choose a model](https://code.claude.com/docs/en/sub-agents#choose-a-model) |
| `CLAUDE_CODE_SUBAGENT_MODEL` together with `CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` makes Claude Code ignore the frontmatter `model`. | [Run every subagent on one model](https://code.claude.com/docs/en/sub-agents#run-every-subagent-on-one-model) |
| When an organization's model allow list blocks the pinned model, the agent runs on a substitute model, not an error. | [When an allowlist blocks a subagent model](https://code.claude.com/docs/en/sub-agents#when-an-allowlist-blocks-a-subagent-model), [Restrict model selection](https://code.claude.com/docs/en/model-config#restrict-model-selection) |
| **Starting an agent** |  |
| Claude delegates to an agent from its `description`, or the user names it with `@agent-<name>`. | [Understand automatic delegation](https://code.claude.com/docs/en/sub-agents#understand-automatic-delegation), [Invoke subagents explicitly](https://code.claude.com/docs/en/sub-agents#invoke-subagents-explicitly) |
| `claude --agent <name>`, or the `agent` settings key (scope "Any file"), runs the whole session as that agent; the flag wins over the setting. | [Invoke subagents explicitly](https://code.claude.com/docs/en/sub-agents#invoke-subagents-explicitly), [`agent` setting](https://code.claude.com/docs/en/settings-reference#agent) |
| In that mode the agent's body replaces the default Claude Code system prompt entirely. | [Invoke subagents explicitly](https://code.claude.com/docs/en/sub-agents#invoke-subagents-explicitly) |
| `tools: Agent(a, b)` is an allow list of the agents that may be started; it applies only to an agent running as the main thread. | [Restrict which subagents can be spawned](https://code.claude.com/docs/en/sub-agents#restrict-which-subagents-can-be-spawned) |
| An agent can start its own agents, up to three layers below the main conversation. | [Let subagents spawn their own subagents](https://code.claude.com/docs/en/sub-agents#let-subagents-spawn-their-own-subagents) |
| The CLI, the desktop app and the IDE extensions read the same settings files. | [Settings](https://code.claude.com/docs/en/settings) (page introduction) |
| Not documented: starting a desktop-app session as a named agent. The desktop page was searched for `--agent`, "custom agent", "named agent" and "subagent"; the web-session page was not checked. | [Desktop](https://code.claude.com/docs/en/desktop) |
| **Talking to an agent** |  |
| `AskUserQuestion` is one of the tools removed from every started agent, so it cannot ask the user. | [Available tools](https://code.claude.com/docs/en/sub-agents#available-tools) |
| The caller can continue a finished agent by its ID or name, and the agent keeps its full conversation history. | [Resume subagents](https://code.claude.com/docs/en/sub-agents#resume-subagents) |
| In the terminal the user can open an agent's transcript and type into it to continue it. | [Finished subagents in the panel and task list](https://code.claude.com/docs/en/sub-agents#finished-subagents-in-the-panel-and-task-list), [Resume subagents](https://code.claude.com/docs/en/sub-agents#resume-subagents) |
| In the desktop app the user can click a background entry to see its output in the subagent pane. Sending it a message there was not found. | [Watch background tasks](https://code.claude.com/docs/en/desktop#watch-background-tasks) |
| **Agent teams** |  |
| Experimental and disabled by default; enabled with `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`. | [Agent teams](https://code.claude.com/docs/en/agent-teams) (page introduction), [Enable agent teams](https://code.claude.com/docs/en/agent-teams#enable-agent-teams) |
| The user can message any teammate directly. | [Talk to teammates directly](https://code.claude.com/docs/en/agent-teams#talk-to-teammates-directly) |
| A session has exactly one team. | [Limitations](https://code.claude.com/docs/en/agent-teams#limitations) |
| A teammate can use an agent definition, but its `skills` field is not applied. | [Use subagent definitions for teammates](https://code.claude.com/docs/en/agent-teams#use-subagent-definitions-for-teammates) |
| Agent teams are listed among the features available in the CLI and not in the desktop app. | [What's not available in Desktop](https://code.claude.com/docs/en/desktop#whats-not-available-in-desktop) |
| **Enforcement** |  |
| An agent's frontmatter can declare hooks; a `Stop` hook there becomes `SubagentStop`. | [Hooks in subagent frontmatter](https://code.claude.com/docs/en/sub-agents#hooks-in-subagent-frontmatter), [Hooks in skills and agents](https://code.claude.com/docs/en/hooks#hooks-in-skills-and-agents) |
| Exit code 2 from a `SubagentStop` hook prevents the agent from stopping. | [Exit code 2 behavior per event](https://code.claude.com/docs/en/hooks#exit-code-2-behavior-per-event) |
| Checked on 2026-11-23: a `SubagentStop` hook receives `stop_hook_active`, `agent_id`, `agent_type`, `agent_transcript_path` (the agent's own transcript) and `last_assistant_message` (the text of its final response), besides the fields every hook receives. The agent's task text is not among them. | [SubagentStop input](https://code.claude.com/docs/en/hooks#subagentstop-input) |
| Observed in scenario M7 on Claude Code 2.1.318 (V7): when a subagent ends its turn with a tool call (`SubagentHandback`, the tool that hands its report back), the refusal of a `SubagentStop` hook is discarded and the agent finishes; a `PreToolUse` hook on that tool, declared in the agent's frontmatter, refuses the call with exit code 2 and holds the agent, and its input has `agent_id` and the session's `transcript_path` but no `agent_transcript_path`. | Observed, not documented: `manual-verification-evidence.md` section V7 |
| Checked on 2026-11-23: after stop hooks have continued a turn eight times in a row, Claude Code overrides the next block. The page states it for `Stop`; it does not say whether it applies to `SubagentStop`. | [Stop input](https://code.claude.com/docs/en/hooks#stop-input) |
| A dynamic workflow takes no user input in the middle of a run. | [Behavior and limits](https://code.claude.com/docs/en/workflows#behavior-and-limits) |
| Not documented: using a named `.claude/agents/` definition in a workflow's `agent()` call. The workflows page was searched for `.claude/agents`, `subagent_type` and "agent type". | [Workflows](https://code.claude.com/docs/en/workflows) |
| **Skills** |  |
| Project skills are `.claude/skills/<skill-name>/SKILL.md`. The page describes no category folders between `skills/` and the skill. | [Choose where skills load](https://code.claude.com/docs/en/skills#choose-where-skills-load) |
| A `<skill-name>` entry can be a symlink to a directory elsewhere on disk. | [Choose where skills load](https://code.claude.com/docs/en/skills#choose-where-skills-load) |
| Not documented: a setting or variable that adds another skills folder, or reading `.agents/skills/`. The skills page was searched; the settings and environment-variable pages were not. `--add-dir` loads the skills of another directory's `.claude/skills/`. | [Load skills from a directory outside the project](https://code.claude.com/docs/en/skills#load-skills-from-a-directory-outside-the-project) |
| The `skills` field of an agent injects the full content of each listed skill at start; a skill that is missing is skipped with a warning in the debug log. | [Preload skills into subagents](https://code.claude.com/docs/en/sub-agents#preload-skills-into-subagents) |
| **`AGENTS.md`** |  |
| Reading `AGENTS.md` directly needs Claude Code 2.1.277 or later. | [AGENTS.md](https://code.claude.com/docs/en/memory#agents-md) |
| By default it is read only when there is no `CLAUDE.md`, `.claude/CLAUDE.md` or `CLAUDE.local.md` in the working directory or any directory above it. The rule is not limited to the repository, so a `CLAUDE.md` in a parent folder counts. | [When Claude Code reads AGENTS.md](https://code.claude.com/docs/en/memory#when-claude-code-reads-agents-md) |
| A user-level `~/.claude/CLAUDE.md` does not count. | [When Claude Code reads AGENTS.md](https://code.claude.com/docs/en/memory#when-claude-code-reads-agents-md) |
| To load both, a user chooses "Project instructions" = `claude-md-and-agents-md` in `/config`, or sets `pluginConfigs` in user or managed settings; project and local entries are ignored. | [Choose which instruction files load](https://code.claude.com/docs/en/memory#choose-which-instruction-files-load), [`pluginConfigs` setting](https://code.claude.com/docs/en/settings-reference#pluginconfigs) |
| A `CLAUDE.md` with an `@AGENTS.md` import next to it shares one file between tools. | [Share one file with other coding tools](https://code.claude.com/docs/en/memory#share-one-file-with-other-coding-tools) |
| A started agent loads every level of the instruction files the main conversation loads, including an `AGENTS.md` loaded as project instructions. The built-in Explore and Plan agents skip them. | [What loads at startup](https://code.claude.com/docs/en/sub-agents#what-loads-at-startup), [Built-in subagents](https://code.claude.com/docs/en/sub-agents#built-in-subagents) |

What this means for this issue:

- An agent definition can pin a model, but the pin can be overridden by the caller, by two
  environment variables and by an organization's allow list. The evidence must therefore read the
  model from the agent's transcript.
- An agent started by the orchestrator cannot ask the contributor a question. It returns the
  question, and the orchestrator can continue the same agent with the answer.
- Claude Code did not discover our skills while they lived in `.github/skills/`, so an agent could
  not preload them with `skills`. Since issue #2866 they are in `.claude/skills/<name>/` (D7), and
  an agent can.
- With a `CLAUDE.md` above the checkout, neither the session nor the agents it starts get the
  repository's `AGENTS.md`, unless the repository has its own `CLAUDE.md` that imports it (D11)
  or the contributor opts in on their side.

## Decisions

Decided by the maintainer on 2026-11-15:

- **D1 - One harness.** Claude Code is the repository's AI harness. Compatibility with GitHub
  Copilot custom agents is not kept: `.github/agents/` is removed, not maintained beside
  `.claude/agents/`.
- **D2 - Standards first.** Where an open standard exists that Claude Code and other agents
  follow, the repository uses the standard, not a Claude-only equivalent. So the root instructions
  stay in `AGENTS.md`, which is the single source of truth (see D11 for the pointer file that
  Claude Code needs). There is no shared standard for
  custom agent definitions, so `.claude/agents/` is the one harness-specific place. This decision
  is recorded in an ADR that belongs to the AI harness, not to the tracker (see
  [Architectural Decisions](#architectural-decisions)).
- **D3 - Explicit orchestrator.** A new `orchestrator` agent starts the implementer and the other
  agents. The implementer no longer starts the reviewers or any other agent; it only implements.
- **D4 - Review role first.** The first agent ported is the one that addresses pull-request
  reviews, with its model pinned to Opus 5.5 at minimum. It moves to Fable only if Opus 5.5 proves
  not enough (maintainer, 2026-11-14).

- **D5 - Every interaction between agents leaves a trace.** When one agent hands work to another,
  or reports back, the exchange is recorded in a Markdown file in the issue specification's
  folder, so a person can later see who asked what, who answered what, and with which result. The
  reviewer's report on the implementer's work is the first case. Agents may also pass messages in
  whatever way the harness offers, but the file is the record. In this issue the file is only a
  trace. Controlling the workflow from it, and later from a state machine, is future work
  (maintainer, 2026-11-15). D18 refines the format: JSON reply files, not Markdown.
- **D6 - The Copilot pull-request reviewer is not a constraint.** Moving or rewriting the agents
  and skills may change how well GitHub's Copilot reviewer reviews pull requests. That effect is
  accepted and is not measured or protected here. Review quality rests on two other layers: the
  independent review inside the orchestrated workflow while implementing (`task-reviewer`), and
  the review of the open pull request by the other maintainer, who uses a separate Claude account
  and configuration (maintainer, 2026-11-15).
- **D7 - The skills must be discoverable by Claude Code, in a flat folder with an index.** Leaving
  them where Claude Code does not find them is not an option. The 53 skills move from
  `.github/skills/dev/<area>/<name>/` to `.claude/skills/<name>/`, the only layout the
  documentation describes. Their names are already unique, so no skill is renamed. The grouping by
  area, which the folders gave, moves to an index file that lists the skills by area. Symlinks and
  plugins were considered and rejected: a second place to keep in sync, or an install step for
  every contributor. The move was a separate sub-issue of EPIC #2003, so
  that this issue does not grow too big (maintainer, 2026-11-15). Done: issue #2866, merged on
  2026-11-16. The index is `.claude/skills/README.md`, and the old `SKILL.md` paths hold redirect
  stubs.
- **D8 - The skills move first.** This issue started after the skills sub-issue (D7) was merged.
  The agents are therefore written against `.claude/skills/` from the start and can preload their
  skills with the `skills` field. The move rewrote two files in `.github/agents/`: `README.md`
  and `copilot-suggestions-handler.agent.md`, which now name the new skills folder. It did not
  rewrite the other profiles: five of them (`committer`, `implementer`, `github-operator`,
  `pr-reviewer`, `task-reviewer`) name skill paths that now hold redirect stubs, until this issue
  removes the profiles (maintainer, 2026-11-15).
- **D9 - The orchestrator is the session the contributor talks to.** It is not an agent started
  by another session. An agent that another agent starts cannot ask the contributor a question,
  and the orchestrator must: the approval of the specification, design questions, the hand-over.
  As a started agent it would need the main session to relay every exchange, and that session
  would be a second orchestrator with no rules. The role must not depend on one tool, neither the
  Claude Code desktop app nor Claude Code itself:

  - The body of `.claude/agents/orchestrator.md` is plain Markdown and complete on its own, so a
    session in any tool can take the role by reading it.
  - How a session gets the role is a convenience, not a requirement:
    `claude --agent orchestrator` in the terminal, or an instruction to read the file and act as
    the orchestrator anywhere else.
  - The frontmatter (model, tools, `skills`) is the only Claude Code part of the file.

  Two costs are accepted. When the implementer has a design question, it returns it; the
  orchestrator asks the contributor and continues the same implementer with the answer, which
  keeps its context. And a session started with `--agent` loses the default Claude Code system
  prompt, which is one more reason for the body to be complete. Agent teams, which would let the
  contributor talk to the implementer directly, are not used: they are experimental and not
  available in every Claude Code surface (maintainer, 2026-11-17).
- **D10 - The harness ADR goes in `docs/adrs/` now.** The ADR for D1 and D2 is written beside the
  other AI-harness ADRs, which are already there. The harness-workspace draft
  (`docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md`) moves the harness
  crates and today plans no ADR move. So this issue adds an item to that draft's scope: decide
  whether the AI-harness ADRs move to the workspace, with this ADR named among them (maintainer,
  2026-11-17).
- **D11 - One source of truth, and pointers instead of copies.** `AGENTS.md` holds the root
  instructions because it is the standard and Claude Code supports it. Where a harness-specific
  file is needed for something the standard file cannot do, that file only points to the source of
  truth and repeats none of its content. First case: Claude Code does not read `AGENTS.md` when
  any `CLAUDE.md` exists in a directory above the checkout, so the repository adds a `CLAUDE.md`
  whose only content is the import `@AGENTS.md`. With it, every session and every agent it starts
  gets `AGENTS.md`, whatever the contributor has in parent folders. The same rule applies to any
  later harness-specific file (maintainer, 2026-11-17).

  The repository also has ten scoped `AGENTS.md` files in subdirectories (for example
  `packages/configuration/AGENTS.md`). The documentation says a subdirectory's `AGENTS.md` loads
  when Claude Code reads a file there and that subdirectory has no `CLAUDE.md` of its own
  ([When Claude Code reads AGENTS.md](https://code.claude.com/docs/en/memory#when-claude-code-reads-agents-md)).
  It does not say whether a `CLAUDE.md` at the root or above stops that. A reviewer of pull
  request #2905 reports that it does. So T2 tests it (scenario M4): if a scoped `AGENTS.md` is not
  loaded once the root `CLAUDE.md` exists, T2 adds a `CLAUDE.md` beside each scoped `AGENTS.md`
  whose only content is the import of that file, under the same rule.
- **D12 - The complexity audit becomes one review item, then a linter.** `complexity-auditor` is
  not ported. The `review-task` checklist gains one item on function length and nesting, checked
  once before the pull request. A follow-up issue evaluates Clippy's `too_many_lines` and
  `excessive_nesting` lints as the deterministic replacement, in line with the EPIC's first design
  principle. The lints are not enabled here, because they may flag existing code (maintainer,
  2026-11-17).
- **D13 - Models.** `pr-review-handler`, `task-reviewer` and `pr-reviewer` are pinned to the full
  model ID of Opus 5.5. A full ID, not the alias `opus`, so the review-rounds measurement is
  against one known model and does not change when a new model ships. The reviewers are pinned
  because a reviewer weaker than the author finds little, and the pin keeps the review independent
  of how the session was started. `orchestrator`, `implementer` and `researcher` use `inherit`, so
  the contributor chooses the model per session. Known limit: the frontmatter cannot express a
  minimum, so in a session on a stronger model the pinned reviewers are weaker than the
  implementer. Changing a pin is a one-line pull request (maintainer, 2026-11-17).
- **D14 - The implementer commits; commit rules live in the skill, the plan and the hook.** There
  is no `committer` agent for now: a gate in front of every commit costs one agent run and two
  trace entries per commit, which is too much. Its work is placed as follows:

  - Conventions: the implementer preloads `commit-changes` with the `skills` field. The three
    rules that only the committer held move into that skill.
  - Rules about the shape of commits that need judgement (for example refactor first, then
    change): they are decided before implementing, in the specification's Commit Points, and the
    task reviewer checks the commit series against that plan once, before the pull request.
  - Rules a script can check (size, number, message format): they belong in the Git hook, added
    by their own issues when the rules exist.

  A `committer` agent can be added later if these three places prove not enough; nothing here
  blocks it (maintainer, 2026-11-17).
- **D15 - The Copilot setup workflow stays.** `.github/workflows/copilot-setup-steps.yml` is not
  removed, here or in a follow-up. Copilot is still requested as a reviewer of pull requests, and
  it is not known whether that review uses the workflow. It goes away when the Copilot review is
  replaced by the project's own reviewer, which is a later decision (maintainer, 2026-11-17).
- **D16 - One issue, in small pull requests that merge independently.** The priority is the
  review: each pull request is small enough to review easily, and nothing is merged that depends
  on an agent, a template or a rule that is not merged yet. So the order goes from what depends on
  nothing to what depends on everything:

  1. Foundations that the agents refer to (the pointer `CLAUDE.md`, the reply schema and its
     validator).
  2. One pull request per agent that starts no other agent (`pr-review-handler` first, then
     `task-reviewer`, `implementer`, `pr-reviewer`, `researcher`). Each is additive.
  3. The `orchestrator`, with the rewritten `docs/agents/orchestration.md`, after every agent it
     starts is merged.
  4. The removal of `.github/agents/` and the last references, with the ADR, at the end.

  An old profile is removed in the pull request of its replacement only when no live document
  still depends on it; otherwise it waits for step 4. After each merge `develop` is consistent:
  every check passes and no live document names something that does not exist (maintainer,
  2026-11-17).
- **D17 - A stop hook enforces the task-review reply.** `task-reviewer` declares a stop hook in
  its frontmatter. When the agent tries to finish, the hook runs the reply validator (D18) on the
  reply file the reviewer was asked to write; if the file is missing or invalid, it exits with
  code 2, which keeps the agent working, and tells it what is wrong. Reason: the review report is
  the one that stopped being written (25 of 48 archived folders in October, 2 of 32 in the first
  half of November; see Background for the method). Requirements: the hook cannot loop forever,
  and it lets the agent finish when the reviewer was given no folder-style specification, because
  then there is no place for a reply file, or a draft one, which has no implemented task to
  review. The bound is 3 refusals per request, that is per run of
  the agent and reply file (see How the hook works), the same
  number as the round limit of D18: the fourth attempt to finish is allowed, and the hook reports
  that the limit was reached. The orchestrator then finds no valid reply file, stops, and asks the
  contributor. This is the only
  program in this issue that runs as a hook; it is a Claude Code mechanism, so the rule itself
  stays written in the `review-task` skill (maintainer, 2026-11-17).

  Two registrations of the program (maintainer, 2026-11-24, after scenario M7). Scenario M7 showed
  that Claude Code discards the refusal of a `SubagentStop` hook when the agent ends its turn with
  the tool call that hands its report back (`SubagentHandback`, which Claude Code tells every
  subagent to use): the hook ran and counted a refusal, and the agent finished without a reply
  file. The agent therefore declares the program twice: as `Stop`, which holds an agent that ends
  its turn with a message, and as a `PreToolUse` hook on `SubagentHandback`, whose exit code 2
  refuses the tool call and so holds an agent that hands back directly. The `PreToolUse` input has
  `agent_id` but no `agent_transcript_path`; its `transcript_path` is the session's, and the agent's
  file is at `<folder>/<session>/subagents/agent-<agent id>.jsonl` beside it, a layout that Claude
  Code does not document and V7 observed. The two registrations share one count per request.

  How the hook works (maintainer, 2026-11-23). The rule belongs to this project's process, not to
  one harness, so the names below are neutral and another harness's stop hook can call the same
  program:

  - **Which file.** Whoever starts the reviewer (the session today, the orchestrator from T9)
    writes one line `Reply file: <path>` in the agent's task, with the path D18 defines. A caller
    that continues a finished reviewer writes the line again in its new request, naming the new
    round's file (D18). The hook input has no field for the task (see What Claude Code
    supports), so the hook opens the transcript file at `agent_transcript_path` and reads the
    line from the last message from the caller that carries one. A continued reviewer is
    therefore held to the file of its latest request, not to an earlier file that is already
    valid. The hook tells the caller's messages apart from tool results, from the text of
    preloaded skills and from its own refusal text. Neither the refusal text nor the `review-task`
    skill, which `task-reviewer` preloads, ever shows the literal line: both refer to the
    reply-file line of D17 instead. Without the line the reviewer was
    given no folder-style specification, and the hook lets the agent finish. With the line, the
    caller has fixed the file, so an agent that skips the reply cannot pass for one that had
    nothing to write. The transcript's format is not documented, so scenario M8 observed it before
    any of T5's code, without the hook (2026-11-24, Claude Code 2.1.318; V8). In the agent's
    transcript file, the first request is the first record, of type `user`, with no `isMeta` and no
    `origin`; a continued request is a later record of type `user` with `isMeta` true and
    `origin.kind` `coordinator`, whose text is the request after a one-line prefix; tool results
    (a `tool_result` block), preloaded skill text and harness reminders (`isMeta` and no `origin`)
    are `user` records that are neither; and the records of type `api-request-blob` repeat the
    request text and are not requests. The lines can be told apart, so this rule stands. The hook
    reads the line only from the records identified so, and accepts only the `origin` kind
    observed. A request recorded in a way M8 did not observe (another caller, another Claude Code
    version) is not found, and the hook then treats it as an omitted line, which the caller rule
    covers. The hook's tests pin the observed format with fixtures shaped like the records of V8,
    and scenario M7 checks the hook against the real transcript, in a fresh run and in a
    continued run.
  - **A continuation without a line.** A caller that continues a reviewer for a task with no
    folder-style specification has no `Reply file:` line to write, and no other marker is added.
    The latest line found is then the earlier request's. This is harmless: the earlier run could
    only have finished with that file valid or with its 3 refusals used. If the earlier file's
    specification folder is still in place, the hook therefore lets the agent finish, and its
    message names the earlier file. If that folder no longer exists, for example because
    close-out moved the specification to `docs/issues/closed/` after the earlier request, the
    case of a missing specification folder below applies, and the agent also finishes.
  - **The count of refusals.** One file per request, keyed by the run's `agent_id` together with
    the reply file (for example a file named from the `agent_id` and the reply file's name), in
    `.agents/issues/<issue-number>/reply-guard/`. A continued run keeps its `agent_id`, but its
    request names a new round file under D18, so it gets its own 3 refusals and does not inherit
    the count of the earlier request. The issue number is taken only from a path under
    `docs/issues/open/` or `docs/issues/closed/`: the first number of the specification's folder
    name there. The `.agents/issues/` subtree holds only local workflow
    state: it is ignored by Git and excluded from every linter, which do not read `.gitignore`,
    and nothing committed goes there. `.tmp/` is not used, because agents clean it as scratch
    space. The bound of 3 does not rely on Claude Code's cap of eight continuations: the hooks
    page states that cap for `Stop` and does not say whether it applies to `SubagentStop` (see
    What Claude Code supports). The bound is below that cap in either case.
  - **A draft specification.** For a `Reply file:` path under `docs/issues/drafts/` the hook
    lets the reviewer finish, with a message saying that the reply was not enforced and why: a
    draft has no implemented task to review. It keeps no count. The issue number is never taken
    from a draft path, because draft folders often start with their EPIC's number (11 of the 18
    draft folders on 2026-11-23, for example `2003-separate-ai-harness-cargo-workspace`).
  - **A path outside the specification folders.** For a `Reply file:` path outside
    `docs/issues/open/`, `docs/issues/closed/` and `docs/issues/drafts/` the reviewer cannot
    change the path the caller wrote, so the hook lets it finish, as for a draft, with a message
    that names the path and says it is outside the places D18 allows. It keeps no count. The
    caller then finds no valid reply file and stops, as the Requirements above say. The same holds
    for a path under `open/` or `closed/` that is not exactly
    `<specification>/agent-replies/<file>` (a file directly in the specification folder, in a
    folder with another name, or deeper), for an absolute path, and for a path with an empty,
    `.` or `..` component: the validator would refuse such a place whatever the file holds, so
    refusing three times would only hold the reviewer to what it cannot change.
  - **A missing specification folder.** For a `Reply file:` path under `docs/issues/open/` or
    `docs/issues/closed/` whose specification folder does not exist, because close-out moved the
    specification to `closed/` after an earlier request or because the caller mistyped the path,
    the hook lets the agent finish with a message that names the path and says that its
    specification folder does not exist. It keeps no count. Reason: the agent cannot create a
    specification folder legitimately, and must not recreate a folder under `open/` to write a
    reply. The caller then finds no valid reply file and stops, as for a path outside the
    specification folders.
  - **A file name the validator rejects.** For a `Reply file:` path in the replies folder of a
    specification whose file name is not a valid reply file name under D18 (a round above 3, a
    leading zero, an unknown agent, no round, a subject that is not `t<task>` or `pr<number>`, or
    not `.json`), the hook lets the agent finish, with a message that names the path and the
    validator's reason. It keeps no count. The check comes after the checks for the specification
    folder and its issue number, so a missing folder is reported first. The hook parses the name
    with the validator's own parser (`ReplyFileName`), so the two cannot disagree. Decided by the
    maintainer on 2026-11-25, on a finding of the review of pull request 3049 (F11), after scenario M7:
    its continued run named `task-reviewer-t5-r4.json`, the hook refused three times for a file
    that no content could make valid, and then reported only that the limit was reached.
    Alternatives that were weighed:
    - *Keep the guard as it was (hold the agent to any name in the replies folder).* It needs no
      code. It was discarded because the refusals cannot succeed: the validator rejects the name
      whatever the file holds, so the agent loses three turns and the final message hides the real
      cause, a mistake of the caller.
    - *Hold the agent but tell it the name is invalid.* The message would be better, but the agent
      cannot change the name the caller wrote, so it would still be held three times for nothing,
      the same reason D17 gives for letting it finish on a path outside the specification folders.
      It was discarded for that reason.
    - *Let the agent finish with a message that names the name (chosen).* It costs one more
      branch with tests, and a caller mistake ends the review without a reply file, so the caller
      must read the message. It was chosen because it follows the rule D17 already applies to
      every request that the reviewer cannot satisfy (a draft, a path outside, a missing folder),
      wastes no turns, states the cause, and cannot drift from the validator, since it uses the
      same parser. The caller that finds no valid reply file stops, as the Requirements say.
  - **The program.** A binary `agent-reply-guard` in the crate `agent-reply-validator` (T3), so
    the hook runs the same checks as the validator and needs no new crate.
- **D18 - The trace is one JSON reply file per reply, validated against a schema.** Only replies
  are recorded for now, not requests. Stricter formats are preferred for artifacts, so that a
  schema can validate them and, later, the communication between agents:

  - Location: the folder `agent-replies/` in the issue specification's folder.
  - Name: `<agent>-<subject>-r<round>.json`. The agent is an agent name; the subject is a task ID
    of the Implementation Plan in lower case (`t2`) or `pr<number>`; the round starts at 1.
    Example: `task-reviewer-t2-r1.json`. No other name is accepted.
  - Rounds: each call of an agent on a subject writes a new file; earlier files are never
    edited. The limit is 3 rounds per agent and subject. If round 3 does not end in a pass, the
    orchestrator stops and asks the contributor.
  - Schema: one schema for every reply, `docs/schemas/agent-reply-v1.schema.json`, with the
    fields `schema-version`, `agent`, `model`, `subject`, `round`, `created-utc`, `verdict`,
    `summary`, `findings` (each with `severity`, `location`, `description`), `questions` and
    `evidence`. `verdict` is a closed list (for example `REVIEW_PASSED`, `REVIEW_FAILED`, `DONE`,
    `BLOCKED`, `QUESTION`), so the orchestrator decides the next step from one field.
  - Validation: one validator, used by the stop hook (D17) and by the repository checks on every
    reply file in a pull request. It checks the file name, the schema, and that the name agrees
    with the `agent`, `subject` and `round` fields.
  - Every agent the orchestrator starts writes a reply file. `pr-review-handler` is the
    exception for now: its audit record `PR-REVIEW.md` is its trace, and converting it belongs
    to the audit tooling of EPIC #2278.
  - The reply file replaces `agent-review-reports.md` from T5, the task that adds the
    `task-reviewer` agent and its stop hook. The switch is keyed to whether the branch reviewed
    has that agent, not to the template a specification came from, so the hook needs no
    exemption. The review of T5 itself is made on the T5 branch, where the agent and its hook
    already exist, so it runs the agent and writes a reply file (scenario M7 runs it there).
    From the merge of T5 a `task-reviewer` run on any folder-style specification, this one
    included, writes a reply file and no entry in `agent-review-reports.md`. A review made on
    a branch without the agent is recorded in `agent-review-reports.md`, and closed
    specifications keep theirs. A specification created from the earlier template still has a
    checkpoint that names `agent-review-reports.md`; T5 states in `review-task` that a reply
    file satisfies it, and T9 changes the template. For this issue, that means
    `agent-review-reports.md` for a review of T2 to T4 and reply files for a review of T5 to
    T12. The `agent-review-report-contract` check loses only
    the rules that name the Copilot profiles and `docs/templates/AGENT-REVIEW-REPORTS.md`; the
    reply validator replaces those. Its other rules stay: they guard the pull-request audit
    contract (`process-pr-review`, `PR-REVIEW-TEMPLATE.md`, the review-finding references, the
    thread skills and the `pr_review_audit` node of `docs/agents/orchestration.md`), which this
    issue does not change. Issues #2349 and #2362 plan changes to that check and are not blocked
    by this one.
  - Reply files are committed with the work they describe (maintainer, 2026-11-17).

Proposed in this specification and approved with it:

- **P1 - Agent roster.** Six agents:

  | Agent | From | Notes |
  | --- | --- | --- |
  | `orchestrator` | New | Owns the delivery path of one issue; starts the others |
  | `implementer` | `implementer` | Without the handoffs |
  | `task-reviewer` | `task-reviewer` | Gains one complexity item from `complexity-auditor` |
  | `pr-review-handler` | `copilot-suggestions-handler` | For every reviewer, not only Copilot; model pinned |
  | `pr-reviewer` | `pr-reviewer` | |
  | `researcher` | `researcher` | |

  Not ported: `planner` (its leftovers go to `create-issue`), `committer` (its three rules go to
  `commit-changes`), `github-operator`, `clippy-fixer` (its one-commit-per-lint rule goes to
  `fix-clippy-warnings`) and `complexity-auditor` (one checklist item goes to `review-task`; the
  audit after every step is dropped). See D12 and D14.
- **P2 - Thin agents.** An agent file holds the role's identity, tools, model, inputs and report
  format, and lists the skill that owns the workflow in its `skills` field, which preloads it.
  The workflow text is not copied into the agent, following the single-source-of-truth policy in `AGENTS.md`.

## Scope

### In Scope

- Create `.claude/agents/` with the agreed agents, one small pull request at a time (D16).
- Pin the model of `pr-review-handler` in its definition.
- Define the `orchestrator` agent and rewrite `docs/agents/orchestration.md` for it.
- Move the rules that only a dropped profile held into the skill that owns the workflow.
- Remove `.github/agents/`.
- Update every tracked reference to the profiles: `AGENTS.md`, `docs/agents/README.md`, the
  `agent-review-report-contract` check (only its rules about the profiles and the review-report
  template, which the reply validator replaces), the
  `frontmatter-validator` rule for `.agent.md` files,
  the `run-pre-commit-checks` pointer to the committer, the issue template checkpoints, and the
  governance ADR's inventory and review record.
- Add a root `CLAUDE.md` that only imports `AGENTS.md`, and keep the scoped `AGENTS.md` files
  loading (D11).
- Record decisions D1 and D2 in an ADR in `docs/adrs/`, and add to the harness-workspace draft's
  scope the item about moving the AI-harness ADRs (D10).
- Define the JSON reply files (D18): the schema, the validator with its tests, and the rule in
  every agent that writes one.
- Add the stop hook of `task-reviewer` (D17).
- Record the evidence that each agent works, and the review rounds per pull request for the first
  pull requests that `pr-review-handler` handles.

### Out of Scope

- The maintainer's personal roles and session conventions (coordinator sessions, session names,
  the contributor account). They are not repository content.
- A redesign of the review process. `process-pr-review` and `wait-for-pr-review` keep their
  contract; they gain only the sentence that says which agent runs a round.
- The audit tooling of EPIC #2278 (scripted thread resolution, generated or validated audit rows).
- Creating the separate AI-harness workspace
  (`docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md`).
- Moving the skills to `.claude/skills/` (D7, done in issue #2866), shortening their descriptions
  (issue #2873), and removing the redirect stubs left under `.github/skills/`.
- A state machine, or any other use of the reply files to control the workflow beyond the
  orchestrator reading the `verdict` field. Recording the requests is also left for later (D18).
- Dynamic workflows, or any machine enforcement of the handoffs other than the one stop hook of
  D17. The orchestrator is an agent that follows instructions; `docs/agents/orchestration.md`
  already says an arrow is intent, not enforcement.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md`: this issue
    changes what it decided (Copilot alignment, profiles in `.github/agents/`).
  - `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`:
    its adapter rules still apply; its inventory row for custom profiles and its review records
    are updated, because a provider migration is one of its review triggers.
  - `docs/adrs/20261116082711_store_agent_skills_flat_in_claude_skills.md`: where the skills that
    the agents preload live (D7).
- ADRs to create: "Use Claude Code as the AI harness and prefer open agent standards" (D1, D2 and D11).
  It supersedes the Copilot-alignment part of ADR `20260420200013`. It belongs to the AI harness.
  The harness workspace does not exist yet, so it goes in `docs/adrs/` for now (D10).

## Design and Ownership Review

Not applicable. The work adds Markdown agent definitions, a JSON schema with a small validator,
one stop hook and documentation; it has no asynchronous I/O, network readiness or test fixtures.

The ownership that matters here is between agents:

| Agent | Talks to the contributor | Starts other agents | Writes |
| --- | --- | --- | --- |
| `orchestrator` | Yes; it is the session | Yes | The issue specification's progress, including the contributor's answers to returned questions |
| `implementer` | No; returns questions to the orchestrator | No | Code, tests, docs, commits, its reply file |
| `task-reviewer` | No | No | Verified checkboxes, its reply file |
| `pr-review-handler` | No; returns undecided findings | No | Fixes, commits, the push, replies, thread resolutions, `PR-REVIEW.md` |
| `pr-reviewer` | No | No | Its reply file |
| `researcher` | No | No | Its reply file, when it was given an issue folder |

The reply files are defined in D18. Only the agent named in a reply file writes it.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Open Questions

All settled with the maintainer between 2026-11-15 and 2026-11-17. Each answer is a decision above.

- **Q1 - Settled by D9.** The orchestrator is the session the contributor talks to.
- **Q2 - Settled by D10.** The ADR for D1 and D2 goes in `docs/adrs/` now.
- **Q3 - Settled by D11.** The repository adds a `CLAUDE.md` that only imports `AGENTS.md`.
- **Q4 - Settled by D7 and D8.** The skills moved to a flat `.claude/skills/` with an index in
  issue #2866. Its index records that Claude Code never lists a skill one folder deeper. The
  context cost of the 53 descriptions is handled by issue #2873.
- **Q5 - Settled by D12.** One item in `review-task` now; a follow-up issue for the Clippy lints.
- **Q6 - Settled by D13.** The handler and both reviewers are pinned to Opus 5.5; the rest inherit.
- **Q7 - Settled by D14.** The implementer commits; no `committer` agent for now.
- **Q8 - Settled by D15.** The Copilot setup workflow stays.
- **Q9 - Settled by D16.** One issue, in small pull requests that merge independently.
- **Q10 - Settled by D17.** `task-reviewer` gets a stop hook that requires its report.
- **Q11 - Settled by D18.** One JSON reply file per reply, validated against a schema.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Each task is one pull request, in this order (D16). A task starts only after the tasks it depends
on are merged.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | DONE   | Specification pull request | This specification in `docs/issues/open/`, and a new row in the EPIC's Subissues table |
| T2  | DONE   | Pointer `CLAUDE.md` | A root `CLAUDE.md` whose only content is the import of `AGENTS.md` (D11); if scenario M4 shows that a scoped `AGENTS.md` is not loaded, an import-only `CLAUDE.md` beside each of the ten scoped `AGENTS.md` files; scenario M4 recorded |
| T3  | DONE   | Reply schema and validator | `docs/schemas/agent-reply-v1.schema.json`; the validator with tests, developed in the progressive loop of the `write-unit-test` skill with a recorded design review per increment, and run by the repository checks; `docs/schemas/README.md` updated (D18) |
| T4  | DONE | `pr-review-handler` | `.claude/agents/pr-review-handler.md` with the pinned model; `wait-for-pr-review` and `process-pr-review` say which agent runs a round; the inventory `removed-profile-rules.md` created in this folder with the rules of `copilot-suggestions-handler` (AC6); scenarios M1 to M3 recorded |
| T5  | DONE          | `task-reviewer` | The agent file with the pinned model and the stop hook (D17): the binary `agent-reply-guard` with tests of its limit of 3 refusals, of reading the latest `Reply file:` line from a transcript (including a continued run, a continued run whose last request has no line, and preloaded skill text that follows the task), and of the branches that let the agent finish without a line, for a draft path, for a path outside the specification folders and for a path whose specification folder does not exist, and the ignore and linter rules for `.agents/issues/`; scenario M8 recorded before the hook's code; the complexity item in `review-task` (D12); the reply rule in `review-task`, which refers to the reply-file line of D17 without showing it literally and also says that a reply file satisfies the earlier template's checkpoint (D18); scenario M7 recorded, including its continued-run step; the second registration of the program, on `SubagentHandback`, that M7 showed to be needed (D17), and the ADR that lets the program follow Claude Code's hook protocol (`external-protocol` class) |
| T6  | DONE   | `implementer` | The agent file, which preloads the new skill `implement-task` (the sequence of an implementation); the three committer rules in `commit-changes` (D14); the rules that only `planner` held moved into `create-issue` |
| T7  | DONE   | `pr-reviewer` | The agent file with the pinned model; the reply rule in `review-pr` |
| T8  | DONE   | `researcher` | The agent file, which preloads the new skill `research-external-evidence` (the workflow, the report and the boundaries, which no skill held) |
| T9  | DONE   | `orchestrator` | The agent file; `docs/agents/orchestration.md` rewritten for the orchestrator-led flow, with the 3-round limit; the issue template checkpoints; scenario M5 recorded |
| T10 | DONE   | End of `.github/agents/` | `.github/agents/` removed, with the rules of the `agent-review-report-contract` check that name the profiles and `docs/templates/AGENT-REVIEW-REPORTS.md`; the rest of that check kept and passing; the one-commit-per-lint rule in `fix-clippy-warnings`; the inventory `removed-profile-rules.md` completed for all ten profiles (AC6); `AGENTS.md`, `docs/agents/README.md`, `docs/templates/AGENT-REVIEW-REPORTS.md`, the `frontmatter-validator` rule and the governance ADR updated, with the line of ADR `20261116082711` that says there is no repository `CLAUDE.md`, which T2 made untrue; the new ADR, and the ADR-move item added to the scope of the harness-workspace draft (D10) |
| T11 | DONE   | Measurement | Review rounds recorded for the first three pull requests handled by `pr-review-handler` (scenario M6); the pull requests of this issue count |
| T12 | DONE   | Close-out pull request | Completion review, specification moved to `docs/issues/closed/`, EPIC row `DONE` |

T4 to T8 are additive: each adds one agent and removes nothing that a live document still names.
The Copilot profiles stay until T10, so `develop` is consistent after every merge.

The inventory of AC6 is the file `removed-profile-rules.md` in this folder. It lists every rule
that only a Copilot profile holds, with its destination or the reason it
is dropped. The destination is a named skill. It is the agent file only for a rule about the role
itself (its identity, tools, inputs or report format), which P2 keeps in the agent; workflow text
never goes there. T4 creates it, each of T5 to T9 adds the rows of the profiles its agent replaces, and
T10 completes it before removing the profiles.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | The specification; the EPIC row | One commit each, after `linter all` |
| T2   | The root pointer file; the scoped pointer files, if M4 requires them; the evidence | One commit each |
| T3   | The schema; the validator, one commit per reviewed test increment; its wiring into the checks; the documentation | One commit per item, after focused validation and the test-design review |
| T4 to T8 | The agent file; each skill change (in T6 the `create-issue` change is its own commit); the inventory rows; the evidence | One commit per item, after focused validation |
| T9   | The agent file; the orchestration guide; the template checkpoints; the inventory rows; the evidence | One commit per item, after focused validation |
| T10  | The completed inventory; the removal of `.github/agents/` with the profile rules of the contract check and the validator rule; each moved rule; each documentation update; the ADR | One commit per item, after focused validation |
| T11  | The measurement evidence | One commit per recorded pull request |
| T12  | The completion review; the move to `closed/`; the EPIC row | One commit each |

In T5, scenario M8 and its evidence are committed before any of the hook's code, which follows
D17 as M8 leaves it.

Tests are added in T3 (the reply validator) and in T5 (the stop hook: its limit of 3 refusals,
reading the latest `Reply file:` line from a transcript including a continued run, a continued run
whose last request has no line, and preloaded skill text that follows the task, and letting the
agent finish without a line, for a draft path, for a path outside the specification folders and for
a path whose specification folder does not exist). For this test-producing work, use the
`write-unit-test` skill and complete an explicit design review after each passing test increment,
before maintainer review and commit. Confirm that the test exposes the one causal initial-state
difference; its fixture owns only incidental mechanics; and the production Act plus independently
specified expected result remain visible. The review must use the mandatory prose-first
Arrange-Act-Assert comparison: write temporary prose for each section, refactor until the code
expresses it, remove redundant prose, and retain only irreducible context. Record this review in
task evidence or a file-local test plan. Assess helper boundaries by meaningful named actions and
abstraction-level alignment, not caller count: a single-use helper is valid when it keeps the test
readable and hides only incidental mechanics. Commit each reviewed test-design increment before
starting the next planned file or behavior area. Keep final verification and completion evidence
separate when it improves reviewability.

Record a justified no-change decision in the task's evidence without creating an empty commit. Use
a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2003-migrate-custom-agents-to-claude-code/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification (from the review of T5 a reply file in `agent-replies/` satisfies this; see D18)
- [x] Spec progress verified as up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-15 08:40 UTC - Claude Code (Claude Fable 5.2) - Inventoried the ten profiles against the skills and the Claude Code documentation; drafted this specification with the maintainer's decisions D1 to D8, and eleven open questions; added what the Claude Code documentation says is possible, each fact with its link.
- 2026-11-17 12:09 UTC - Claude Code (Claude Fable 5.2) - Updated the draft after the skills move (#2866) merged; settled the open questions Q1 to Q11 with the maintainer as decisions D9 to D18; reordered the Implementation Plan into small pull requests that merge independently (D16).
- 2026-11-17 12:14 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft; created issue #2904, moved the specification to `docs/issues/open/`, and added row 23 to the EPIC's Subissues table. Linking #2904 as a GitHub sub-issue of #2003 is pending: the contributor account's request was refused with `404`.
- 2026-11-17 12:55 UTC - Claude Code (Claude Fable 5.2) - Addressed the review `5938631990` of `da2ce7` on pull request #2905 (findings F1 to F7), one commit per finding: the baseline of pull request #2851 is 14 rounds on three models, not 9 on one; the archived-report counts are recomputed with their method; the plan gains the AC6 inventory, the planner rules and the test-development loop.
- 2026-11-17 13:11 UTC - Claude Code (Claude Fable 5.2) - Addressed Copilot's review `5939023583` on pull request #2905 (findings F8 and F9): the stop hook's limit is 3 refusals, and D18 states which report file this issue uses for its own reviews.
- 2026-11-17 13:19 UTC - Claude Code (Claude Fable 5.2) - Addressed the review `5939071001` of `da2ce7` on pull request #2905 (three nits): the archived-report method names the revision where the report is checked, the inventory's destinations agree with AC6, and Automatic Checks lists the stop hook's tests.
- 2026-11-17 13:35 UTC - Claude Code (Claude Fable 5.2) - Addressed the approving review `5939415019` of `da2ce7` on pull request #2905 (one minor finding): the switch from `agent-review-reports.md` to reply files is keyed to the merge of T5, so the stop hook needs no exemption for this specification.
- 2026-11-17 13:54 UTC - Claude Code (Claude Fable 5.2) - Addressed Copilot's review `5939656808` on pull request #2905 (two findings): T2 and M4 cover the ten scoped `AGENTS.md` files, and the `agent-review-report-contract` check keeps its pull-request audit rules.
- 2026-11-17 15:23 UTC - Claude Code (Claude Fable 5.2) - Addressed the reviews `5939681382` and `5939862849` of `da2ce7` on pull request #2905 (one nit, one minor finding about the audit record): the review of T5 itself runs the `task-reviewer` agent on the T5 branch and writes a reply file, so this issue uses `agent-review-reports.md` for T2 to T4 and reply files for T5 to T12.
- 2026-11-17 16:07 UTC - Claude Code (Claude Fable 5.2) - Addressed Copilot's review `5941597022` on pull request #2905 (two minor findings): AC10 exempts the forced run of M7 that ends without a reply file, and the EPIC records this issue's named models (D4, D13) as an approved exception to its Out of Scope item.
- 2026-11-17 17:11 UTC - Claude Code (Claude Fable 5.2) - Pull request #2905 merged on 2026-11-17 at 16:52 UTC. Task T2: added the root `CLAUDE.md` and ran scenario M4. Any `CLAUDE.md` at the root or above stops Claude Code from loading the scoped `AGENTS.md` files, and a root `CLAUDE.md` restores only the root `AGENTS.md`, so the ten scoped pointer files of D11 were added too. With all eleven, the session and a started agent receive the root and the scoped rules in both checkouts. AC12 is met; evidence in `manual-verification-evidence.md` section V4.
- 2026-11-17 17:19 UTC - Claude Code (Claude Fable 5.2) - Independent review of T2 recorded in `agent-review-reports.md` (REVIEW PASSED, two minor findings and four nits). Addressed: the evidence states which probes have recorded tool calls and that the probed files were committed afterwards; `status` is `in-progress` and `branch` names the T2 branch; the T10 row names the ADR line that T2 made untrue; the branch is rebased on `develop`.
- 2026-11-17 17:45 UTC - Claude Code (Claude Fable 5.2) - Addressed the reviews `5943570147` of `da2ce7` and `5943581377` of Copilot on pull request #2920: `.dockerignore` re-excludes the pointer files; the evidence states what probes 1, 2 and 4 show, names its commands as run, and stores every probe's answer in `evidence/m4-probe-answers.md`; T1 is `DONE` and the EPIC row is `IN_PROGRESS`.
- 2026-11-17 18:34 UTC - Claude Code (Claude Fable 5.2) - Addressed the approving review `5944190011` of `da2ce7` on pull request #2920 (two nits): the evidence records the correction to the description of checkout P, and the stored answers say which angle-bracket names are the probes' own.
- 2026-11-18 17:59 UTC - Claude Code (Claude Opus 5.5) - Task T3: added the crate `agent-reply-validator` (an AI-harness workspace member, not a default member) in five test increments, each with an independent test-design review recorded in `agent-review-reports.md` and a mutation check of its rules: the reply file name, the strict content model, the checks of one file (place, name, content, agreement), the command (`--all` over the index for the hook and CI; paths on disk for the stop hook of T5), and the schema `docs/schemas/agent-reply-v1.schema.json` generated from the model with a drift test. The pre-commit hook and the Docs Lint workflow run `agent-reply-validator --all`; `docs/schemas/README.md`, the package catalog and the CLI output contract ADR describe it. Two choices the maintainer did not settle when asked, made with the recommended option: the schema is generated from a Rust model, and the per-increment design review is made by an independent subagent. The independent review of the whole task is recorded in `agent-review-reports.md` (REVIEW PASSED, two minor findings and a nit, all addressed); `docker build --target recipe --file Containerfile .` exited 0 with the new workspace member.
- 2026-11-19 08:39 UTC - Claude Code (Claude Opus 5.5) - Pull request #2952 merged on 2026-11-19 at 08:28 UTC. Task T4: added the agent `.claude/agents/pr-review-handler.md`, pinned to `claude-opus-5-5`, which runs one review round through the preloaded `process-pr-review` workflow for every reviewer and returns a short report; `wait-for-pr-review` and `process-pr-review` say which agent runs a round and what the session keeps; started the inventory `removed-profile-rules.md` with the rules of `copilot-suggestions-handler` (AC6). Scenarios M1 and M2 ran in one session on `claude-sonnet-5-5`: the agent loaded, its skills, tools and model took effect, and its transcript shows `claude-opus-5-5`; `Grep` and `Glob`, which this build of Claude Code lacks, were dropped silently. Scenario M3 runs on the first review round of this task's pull request.
- 2026-11-19 09:18 UTC - Claude Code (Claude Opus 5.5) - Independent review of T4 recorded in `agent-review-reports.md` at 08:44 (REVIEW PASSED, two minor findings, three nits and two suggestions). Addressed before the pull request, in four commits: V1 says the agent's transcript holds the four skills right after its task; the `wait-for-pr-review` paragraph and the agent file say the session brings the branch to the event's commit before it delegates; the agent's `description` names open, merged and replaced pull requests; the agent file points to `AGENTS.md` and `commit-changes` for commits and to the skill's list of what the session keeps; AC2 is checked with the evidence of V2. Not changed: `Grep` and `Glob` stay in `tools`. This entry was added in the first review round of pull request #2963, whose finding F2 noted that the log stopped before the review; its words "one commit each" were corrected in the second round (finding F9), since the branch-sync item took two commits and three other items share a commit with another change.
- 2026-11-19 11:37 UTC - Claude Code (Claude Opus 5.5) - Scenario M3 done on the first review round of pull request #2963 (review `5972182565` of `da2ce7`, findings F1 to F6, all fixed), delegated to `pr-review-handler` by non-interactive sessions; it took three runs. The first was stopped after 10 minutes because the session started the agent in the background; the second stopped at a question, since the maintainer had ACKed the reviewed head during the round; the third, with the contributor's answer "Push the fixes", pushed the fixes and the audit record, replied to and resolved the six threads, and `validate-audit-record.py` exited `0`. Evidence in `manual-verification-evidence.md` section V3; the first round count for AC9 is in section V6. Task T4 is done.
- 2026-11-19 12:17 UTC - Claude Code (Claude Opus 5.5) - Third review round of pull request #2963 (reviews `5974503813` and `5974634671` of `da2ce7`, findings F14 to F18), processed by `pr-review-handler`: the records of the M3 runs, of round 2 and of round 3 are stored in `evidence/m3-run-records.md`, which V3 and V6 link; V3 quotes the message that names `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS` and says its effect alone was not observed; V6 counts three rounds with fixes; AC3 is checked with the evidence of V3, and the AC9 row gives the new count.
- 2026-11-19 16:57 UTC - Claude Code (Claude Opus 5.5) - Fourth review round of pull request #2963 (review `5976833863` of `da2ce7`, finding F20), processed by `pr-review-handler`: V6 names its round definition, one push of fixes per processing round, which is how the 14 rounds of #2851 were counted, and also gives the count of reviews with a `FIXED` finding (19 for #2851, 5 for #2963); #2963 has 4 rounds with this one. The AC9 row gives both counts, and `evidence/m3-run-records.md` records the second run of round 3 and the two runs of round 4.
- 2026-11-23 13:16 UTC - Claude Code (Claude Opus 5.5) - Pull request #2963 merged on 2026-11-19 at 18:37 UTC (T4). Before T5, the maintainer settled how the stop hook of D17 works, recorded in D17: the caller names the reply file in a `Reply file:` line of the task, which the hook reads from the agent's transcript; the count of refusals is kept per run in `.agents/issues/<issue-number>/reply-guard/`; the program is the binary `agent-reply-guard` of the crate `agent-reply-validator`. Two documented facts about `SubagentStop` hooks were added to What Claude Code supports.
- 2026-11-23 14:03 UTC - Claude Code (Claude Opus 5.5) - Addressed the first review round of pull request #3002 (review `6022610166` of CodeRabbit, review `6022825332` of `da2ce7` with findings F1 to F5, review `6022913275` of Copilot), processed by `pr-review-handler` with the two design answers the maintainer gave that day: the hook reads the `Reply file:` line from the last message from the caller that carries one, so a continued reviewer is held to its latest request, and the count of refusals is kept per request, keyed by the `agent_id` together with the reply file, replacing the per-run count of the entry above; for a draft path the hook lets the reviewer finish with a message and keeps no count, and the issue number comes only from a path under `open/` or `closed/`. The plan, the checks and M7 name the hook's new tests, the cap of eight is stated only for `Stop`, and the facts table's introduction dates the two rows of 2026-11-23.
- 2026-11-23 16:02 UTC - Claude Code (Claude Opus 5.5) - Addressed the third review round of pull request #3002 (reviews `6023349775`, `6023574266` and `6023654876` of `da2ce7`, `6023402273` of Copilot and `6023553046` of CodeRabbit), processed by `pr-review-handler` with the answers the contributor gave that day. D17 states that a continuation without a `Reply file:` line finds the earlier request's line, why that is harmless, and that the hook then lets the agent finish with a message naming the earlier file; it names preloaded skill text among the text the hook tells apart from the caller's messages, and neither the refusal text nor `review-task` shows the literal line; a path outside `open/`, `closed/` and `drafts/` lets the agent finish with a message, as for a draft, with no count. M7 gains a step that continues a finished reviewer with a new `Reply file:` line, and D17 no longer says M7 already shows the continued run: the tests pin only the format their fixtures assume, and if M7 shows the resumed line cannot be told apart, D17 is revised before T5's code. The T5 row, the Commit Points and Automatic Checks name the new tests.
- 2026-11-23 16:57 UTC - Claude Code (Claude Opus 5.5) - Addressed the fourth review round of pull request #3002 (review `6025120305` of CodeRabbit, reviews `6025142141` and `6025460812` of `da2ce7`, review `6025374584` of Copilot), processed by `pr-review-handler` with the answers the contributor gave that day. D17 adds the case of a `Reply file:` path under `open/` or `closed/` whose specification folder does not exist, after close-out moved it to `closed/` or because the caller mistyped it: the hook lets the agent finish with a message naming the path and keeps no count, because the agent cannot create a specification folder legitimately. The continuation without a line no longer assumes that the earlier file is still in place. The T5 row, the Commit Points and Automatic Checks name the test, and the test paragraph of the Commit Points wraps near 100 characters.
- 2026-11-23 17:31 UTC - Claude Code (Claude Opus 5.5) - Addressed the fifth review round of pull request #3002: review `6026291754` of `da2ce7` (APPROVED, one nit on the audit record's wording of its placeholder check) and review `6026236623` of Copilot (round-4 rows absent at an intermediate head, already recorded). No change to the specification.
- 2026-11-23 18:08 UTC - Claude Code (Claude Opus 5.5) - Addressed review `6026746874` of Copilot on pull request #3002: M7 runs on the T5 branch, after the hook exists, so it could not gate T5's code. By the maintainer's decision that day, a new scenario M8 observes the transcript format before any of T5's code, with an agent that already exists and preloads skills; D17 is revised before T5's code if M8 shows the lines cannot be told apart, and M7 checks the hook itself afterwards. T5's row and the Commit Points order M8 first.
- 2026-11-24 07:47 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3002 merged on 2026-11-24 at 07:43 UTC (the spec for T5's hook). T5 started on its own branch with scenario M8, before any of its code: `pr-review-handler` was started with a `Reply file:` line and continued with a new one, and its transcript file was read. The first request is the first `user` record with no `isMeta` and no `origin`; the continued request is a `user` record with `isMeta` true and `origin.kind` `coordinator`; tool results, preloaded skill text and harness reminders differ by `tool_result` blocks or by `isMeta` without `origin`; `api-request-blob` records repeat the request text. The lines can be told apart, so D17 stands, with the observed format added to it. V8 records the run on Claude Code 2.1.318.
- 2026-11-24 13:40 UTC - Claude Code (Claude Sonnet 5.5) - T5 implemented on its own branch. The program `agent-reply-guard` (crate `agent-reply-validator`) reads the latest `Reply file:` line from the agent's transcript, keeps a count of 3 refusals per agent and file in `.agents/issues/<issue-number>/reply-guard/` (ignored by Git and the linters), and lets the agent finish with a message in the cases of D17. The contributor proposed one consequence of D17 on the same day, not yet confirmed by the maintainer: a path under `open/` or `closed/` that is not exactly `<specification>/agent-replies/<file>` lets the agent finish like a draft path, because the agent cannot change such a path; the pull request asks for his confirmation. `task-reviewer` was added with the complexity item and the reply rule in `review-task`, and the rules only the removed profile held are in `removed-profile-rules.md`. Scenario M7 showed that Claude Code discards a `SubagentStop` refusal when the agent ends its turn with `SubagentHandback`, so by the maintainer's decision of the day the program is also registered as a `PreToolUse` hook on that tool (D17, V7); with both hooks the forced run was refused 3 times and let through on the fourth attempt. The program speaks Claude Code's hook protocol, which the CLI output contract does not allow for, so a new ADR adds the class `external-protocol` to the binary table. V7 records the runs.
- 2026-11-25 13:23 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the CodeRabbit review `6058202792` on pull request #3049 (two findings): `review-task` now defines the overall result when a criterion is left `PENDING` for later evidence, and AC10 is back to unchecked with its row `TODO`, because scenario M5 (task T9) has not produced its reply files; the M7 evidence in section V7 stays recorded.
- 2026-11-25 13:47 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the second review round of pull request #3049 (CodeRabbit review `6058425125`, `da2ce7` review `6058630615`), processed by a `general-purpose` agent that followed `.claude/agents/pr-review-handler.md` (corrected on 2026-12-01: this entry first said `pr-review-handler`, which was not a known agent type in that session): the `external-protocol` override covers section 5 of the CLI output contract; `review-task` fails the review on any `PENDING` criterion that is not deferred; the new ADR lists its affected code and names both hooks; the guard's module docs link the hooks reference and the ADR; V7 records which transcript records carry the line and where the skill text sits; AC10 names the continuation of run A as a second exception; the audit record of the pull request is in `docs/pr-reviews/pr-3049-review/PR-REVIEW.md`. The guard's acceptance of a file name that the validator rejects waits on the maintainer's answer about the D17 consequence.
- 2026-11-25 16:10 UTC - Claude Code (Claude Sonnet 5.5) - Decided with the maintainer, on a finding of the review of pull request 3049 (F11), that the stop hook lets the reviewer finish, with the validator's reason, when the file name of its request is not a valid reply file name, instead of refusing three times (D17, with the alternatives and the reasons they were discarded). The guard parses the name with the validator's `ReplyFileName`; six unit tests, one per kind of invalid name, and one for the order of the checks; a mutation check that disabled the branch made the six fail.
- 2026-11-26 07:18 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3049 merged on 2026-11-26 at 07:14 UTC (task T5). Task T6 implemented on its own branch: the agent `implementer` (model `inherit`, no agent started, `commit-changes` and `write-unit-test` preloaded, reply file `implementer-<subject>-r<round>.json` with the verdicts `DONE`, `QUESTION` and `BLOCKED`); the rules that only `committer` held moved into `commit-changes` ("Checks Before The Commit": the specification's progress, the branch's issue number, the dictionary first when one change is split; and the accidental files and the separate commits for skill and workflow documents; the hook check was already held by `run-pre-commit-checks`), and the rules that only `planner` held moved into `create-issue` ("Plan The Work"). `removed-profile-rules.md` has the rows of `implementer`, `committer` and `planner`.
- 2026-11-26 08:04 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T6, round 1 (`REVIEW_FAILED`, eight findings): the maintainer chose to move the implementer's workflow out of the agent file into the new skill `implement-task`, the other findings were fixed (the commit rule about ticking criteria, the inventory rows, the links, the branch field), and round 2 passed (`REVIEW_PASSED`), with four non-blocking findings fixed afterwards. Replies: `agent-replies/task-reviewer-t6-r1.json` and `task-reviewer-t6-r2.json`.
- 2026-11-26 09:09 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the first review round of pull request #3068 (CodeRabbit review `6070621282`, `da2ce7` review `6071195581`): Decision, taken with the maintainer after the first task review (which failed on this point): no skill owned the sequence of an implementation, so the new skill `implement-task` holds the seven steps and links the skills that own each practice, and the agent preloads it with `commit-changes` and `write-unit-test` (proposal P2; the alternative, keeping the steps in the agent file under an amended P2 and AC6, was discarded because it leaves a Claude-only file as the only home of a repository workflow, against policy 7 of `AGENTS.md`). The skills `fix-bug`, `add-rust-dependency` and `handle-errors-in-code` are read when the work needs them and are not preloaded. The other fixes of the round: `Plan The Work` moved below the whole Workflow Overview in `create-issue`; the hook check is recorded as already held by `run-pre-commit-checks` and `commit-changes` links to it; `fix-bug` and `add-rust-dependency` link the skill `implement-task` instead of the agent; the description of `implement-task` says `Use when`; a line of `commit-changes` is rewrapped; and the review record `docs/pr-reviews/pr-3068-review/PR-REVIEW.md` is on the branch.
- 2026-11-26 12:15 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3068 merged on 2026-11-26 at 12:12 UTC (task T6). Task T7 implemented on its own branch: the agent `pr-reviewer` (model `claude-opus-5-5`, tools `Bash`, `Read`, `Write`, `Grep`, `Glob`, no agent started, `review-pr` preloaded, reply file `pr-reviewer-pr<number>-r<round>.json`), and in `review-pr` the output and its verdicts, the merged pull request (`POST_MERGE_FINDINGS`) and the recording of a review, including the mapping of the verdicts to the closed list of the reply schema (`APPROVE` and a `COMMENT` without a blocker give `REVIEW_PASSED`, `REQUEST_CHANGES` gives `REVIEW_FAILED`, `POST_MERGE_FINDINGS` gives `DONE`). `removed-profile-rules.md` has the rows of `pr-reviewer`.
- 2026-11-26 12:21 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T7, round 1 (`REVIEW_FAILED`, one Major and five smaller findings): the review rule "review the real diff and the checks" moved from the agent file into `review-pr`, the two descriptions of the review steps there are one list, the verdict mapping gives `REQUEST_CHANGES` for an unresolved blocker, the Output refers to the five severities, and the inventory rows name the sections that now hold each rule. Reply: `agent-replies/task-reviewer-t7-r1.json`.
- 2026-11-26 13:29 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T7, round 2 (`REVIEW_PASSED`): all six findings of round 1 were fixed, and its two nits (the periods at the end of the overview steps of `review-pr`, and the finding count in the entry above) were fixed afterwards. Reply: `agent-replies/task-reviewer-t7-r2.json`; the first round is `agent-replies/task-reviewer-t7-r1.json`. Addressed the first review round of pull request #3070 (CodeRabbit reviews `6074263774` and `6074765233`, `da2ce7` review `6074951727`): the reply file of `review-pr` requires the base branch, the reviewed files and the follow-up owner and action, a `Blocker` or a `Major` finding is a blocker, and a link of the skill names its subsection.
- 2026-11-26 16:17 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3070 merged on 2026-11-26 at 16:16 UTC (task T7). Task T8 implemented on its own branch: the agent `researcher` (model `inherit`, tools `Bash`, `Read`, `Write`, `Grep`, `Glob`, `WebFetch` and `WebSearch`, no agent started, reply file `researcher-<subject>-r<round>.json` with the verdicts `DONE`, `QUESTION` and `BLOCKED`) and the new skill `research-external-evidence`. Decision of the task, on the model of the one taken for the implementer in task T6: the specification lists only the agent file for T8, but no skill held the research workflow, and the first reviews of T6 and T7 failed on workflow text that lived only in an agent file (proposal P2, policy 7 of `AGENTS.md`), so the workflow, the report and the boundaries are in a skill that the agent preloads. `removed-profile-rules.md` has the rows of `researcher`.
- 2026-11-26 16:23 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T8, round 1 (`REVIEW_PASSED`, four minor findings, two nits and one suggestion, none blocking): the clones are deleted before the report, the read-only boundary names the reply file and the clones in `.tmp/` as its exceptions, the dropped `create-issue` link and the index table are fixed, the Explore pointer has an inventory row, and the skill points to `docs/research/AGENTS.md`. Open check, for scenario M1 of AC1 in the task that reruns it: that `WebFetch` and `WebSearch` load for the `researcher` agent, because a tool missing from a started agent is dropped without a message (section V1 of `manual-verification-evidence.md`); if they do not, `ToolSearch` is added to the agent's tools. Reply: `agent-replies/task-reviewer-t8-r1.json`.
- 2026-11-30 17:04 UTC - Claude Code (Claude Sonnet 5.5) - Task T9: added `.claude/agents/orchestrator.md`, rewrote `docs/agents/orchestration.md` for the orchestrator-led flow and changed the checkpoints of `docs/templates/ISSUE.md` to name the reply files; scenario M5 ran twice on a scratch task (`claude --agent orchestrator`, and a normal session told to take the role), each time with the planted question relayed to the contributor, an implementer and a task reviewer reply file for every round, and the review passing in round 2; this session played the contributor; recorded in `manual-verification-evidence.md` section V5, with the reply files in `evidence/m5/`. The completion review found no lesson beyond the T9 findings, so no `implementation-retrospective.md` is needed. The independent task review of T9 (`task-reviewer-t9-r1.json`) passed with five minor findings, fixed in the same pull request: the guide no longer says the stop hook guarantees the file, who commits the reply files and who owns each record is stated, a question round counts toward the limit, one pull request for each task is covered, and V5 records the sessions.
- 2026-12-01 09:42 UTC - Claude Code (Claude Sonnet 5.5) - Task T10: pull request #3094 (T9) merged; removed `.github/agents/` and completed the inventory `removed-profile-rules.md` with `github-operator` and `clippy-fixer` (the four rows that waited for the orchestrator now name its agent file); the one-commit-per-lint rule moved into `fix-clippy-warnings`; the `agent-review-report-contract` check lost its rules about the profiles and `docs/templates/AGENT-REVIEW-REPORTS.md` and still passes, and the `frontmatter-validator` rule for `.agent.md` files is gone; `AGENTS.md`, `docs/agents/README.md` (now the agent catalog), the orchestration guide, the review-report template, the governance ADR (inventory row, references and a review record) and the skills ADR (the line about a repository `CLAUDE.md`) are updated; the new ADR `20261201093816` records D1 and D2 and supersedes the Copilot-alignment part of ADR `20260420200013`; the harness-workspace draft lists moving the harness ADRs (D10); scenario M1 was rerun for all six agents and settles the open check of T8 (`WebFetch` and `WebSearch` load for `researcher`), recorded in V1. The completion review found no lesson beyond these records, so no `implementation-retrospective.md` is needed. The independent task review of T10 is next.
- 2026-12-01 09:48 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T10, round 1: `REVIEW_FAILED` on AC1, AC5, AC6 and AC8 (reply file `task-reviewer-t10-r1.json`). Fixed in this round: the `github-operator` tool-preference row now says the rule is dropped as a general order and why, with the governance ADR row corrected; the ADR index row is inside the table; the governance ADR "Custom agents" row describes the six agents; `docs/templates/README.md`, `docs/index.md` and `docs/agents/README.md` no longer name profiles; the inventory says where the deleted files can be read and has the two missing `github-operator` rows; the M1 rerun is a recorded probe that starts every agent, with `evidence/m1-t10-run-records.md`. Deviation from the Commit Points table: the first T10 commits grouped several items (the removal, the validator rule, the new ADR and the document updates in one commit, the clippy rule with the inventory, and the first M1 rerun in an unrelated commit); history is not rewritten, and this round's fixes have their own commits.
- 2026-12-01 11:34 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3105, review round 1 (`da2ce7` approved with five findings, all fixed in their own commits). The reply files `task-reviewer-t10-r1.json` and `-r2.json` cited eight commits of this branch by id; this entry first mapped each id to its subject and kept the ids. Round 2 replaced the ids (see the entry of 11:56 UTC), so none remains here.
- 2026-12-01 11:56 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3105, review round 2 (`coderabbitai[bot]`, five findings). The commit-id rule of the `open-pull-request` skill covers every file the branch changes, review audits and reply files included, so the ids in `task-reviewer-t10-r1.json` and `-r2.json` were replaced by the commit subjects they name, and the mapping above no longer keeps them. This is the one edit of a reply file after its round: it swaps an identifier for the subject of the same commit and changes no verdict, finding or evidence; it takes the second option of the reviewer's finding on the ids, and the reply-file immutability rule stays for every other change.
- 2026-12-01 16:09 UTC - Claude Code (Claude Sonnet 5.5) - T11, scenario M6: the first three pull requests handled by `pr-review-handler` are all merged, and V6 gives their rounds with fixes, counted as the baseline's 14 were (one push of fixes per processing round): #2963 4 rounds, #3002 5, #3049 7, which is 16 against 14 for #2851 alone. The agent itself ran 7 of the 16 rounds; a `general-purpose` agent that followed its file ran the first three of #3049, because the session had started before the agent file existed and the agent type was unknown to it; the owning session ran the other 6. V6 says what the numbers do not show (mixed models, reviewers and subjects). AC9 is ready for the task review. Deviation from the Commit Points table, which gives T11 one commit per recorded pull request: the three pull requests were recorded in one commit, because the counts share one table and one set of caveats; history is not rewritten.
- 2026-12-01 16:14 UTC - Claude Code (Claude Sonnet 5.5) - Task review of T11, round 1: `REVIEW_FAILED`. V6 gave `claude-sonnet-5-5` for the rounds that the owning session ran on #3002, but that session's transcript shows `claude-opus-5-5` on 2026-11-23; I had read the wrong transcripts. V6 now says Opus, says that the model is confounded with the pull request (#2963 and #3002 entirely on Opus, #3049 entirely on Sonnet), and says that counting every processing round would give 18 against 14.
- 2026-12-01 16:47 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3112, review round 1 (`coderabbitai[bot]`, two findings). Finding F1: AC9 counts a pull request that `pr-review-handler` did not wholly run. The maintainer decided to keep #2963, #3002 and #3049 with the scope stated in V6 (the agent ran 7 of the 16 rounds), as long as the rounds of later pull requests can be measured again; V6 now records the decision and a "Measuring again" method. Finding F2: the sentence on reviews with a `FIXED` finding is corrected (all three counts are lower than 19). The entry of 2026-11-25 13:47 UTC no longer says that the agent ran round 2 of #3049.
- 2026-12-01 16:53 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3112, review round 2 (`da2ce7`, six findings). The `created-utc` of the two reply files `task-reviewer-t11-r1.json` (16:15) and `task-reviewer-t11-r2.json` (16:25) is later than the commit that adds each (16:14:28 and 16:15:37 UTC by `git log`); the reviewer wrote the value itself and the cause is not established, and a reply file is never edited, so these times are the ones recorded: the commits of T11 and its review are those of `git log` for the branch. The models of #3002 and #3049 are stored in `evidence/m6-run-records.md`, the round rule of V6 now reads "a push that fixes none of the round's findings is not a round", and the log entry of 13:47 UTC of 2026-11-25 names the `general-purpose` agent (see the entry above).
- 2026-12-01 19:03 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3112 (T11) merged. All its findings were answered and its threads resolved; the maintainer and `da2ce7` acknowledged the final head.
- 2026-12-01 19:27 UTC - Claude Code (Claude Sonnet 5.5) - Task T12: added `implementation-retrospective.md` (material discoveries: stand-in agents, the definition of a round, a missed review found through the thread list). Task review of T12, round 1: `REVIEW_FAILED` on one point only, the progress log lacked the entries for the merge of #3112, the retrospective and this review; the other checkpoints and the definition-of-done boxes were verified and ticked by the reviewer (`linter all` and the tests of the validator crates passed). The entries are added here and the T12 row is `DONE`; round 2: `REVIEW_PASSED`.
- 2026-12-01 20:12 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3120, review round 1 (`da2ce7`, seven findings), all about this close-out. Archival: the frontmatter is now `status: done` with a current `last-updated-utc`, and the `last-updated-utc` of the EPIC and of `manual-verification-evidence.md` is refreshed (`cleanup-completed-issues` steps 3 to 6). The folder holds one run that stood in for a missing agent type besides those of M6: the T12 completion review, run twice as a `general-purpose` agent that followed `.claude/agents/task-reviewer.md` because the `task-reviewer` type is not registered in this session; `task-reviewer-t12-r1.json` and `-r2.json` do not say so. The reviews of T5 to T11 are not asserted here to have been stand-ins. Times of the T12 review, as the commits show them: the entry of the completion review was added at 19:27:37 UTC with the stamp 19:29 and restamped 19:27 by the commit that moved the folder; `task-reviewer-t12-r2.json` cites it as 19:30; its own `created-utc` (19:29) is later than the commit that adds it; the reply files are not edited. The issue is closed on GitHub by the maintainer when this pull request merges: the description says `Related to #2904`, so the issue stays open and the checkpoint 'Issue closed and spec moved' is true once he closes it.

## Acceptance Criteria

- [x] AC1: `.claude/agents/` contains the agreed agents, and each loads in Claude Code with no
      ignored frontmatter key.
- [x] AC2: `pr-review-handler` declares its model in its frontmatter, and a recorded run shows it
      ran on that model.
- [x] AC3: One real review round on a real pull request was processed by `pr-review-handler` from
      fetch to resolved threads, with `validate-audit-record.py` exiting `0`.
- [x] AC4: The `orchestrator` started the `implementer` and the `task-reviewer` on a real task, and
      each wrote a valid reply file. The implementer started no agent.
- [x] AC5: `.github/agents/` no longer exists, and no tracked live document, skill, check or
      template refers to a removed profile. Closed specifications and merged audit records are
      history and stay unchanged.
- [x] AC6: Every rule that only a removed profile held is either in a named skill, or in the agent
      file when it is about the role itself (identity, tools, inputs, report format), or listed as
      dropped with its reason, in the inventory `removed-profile-rules.md` in this specification's
      folder.
- [x] AC7: `docs/agents/orchestration.md` describes the orchestrator-led flow and matches the
      agent files.
- [x] AC8: The ADR for D1 and D2 exists at the agreed location, and the governance ADR's inventory
      and review record describe the new adapters.
- [x] AC9: The review rounds of the first three pull requests handled by `pr-review-handler` are
      recorded next to the baseline of pull request #2851: 14 rounds, with its split by model.
- [x] AC10: Every agent started in scenarios M5 and M7 has its reply file in `agent-replies/`, each
      file passes the validator, and a reader can follow the sequence from the files alone. The
      two exceptions are runs of M7 that end without a reply file: the forced run that uses up the
      3 refusals, as D17 states, and the continuation of the second execution's run A, which named
      `task-reviewer-t5-r4.json`, a name the rule of D18 rejects (a mistake in the prompt, not a
      planned case), and was refused 3 times before it finished. The evidence of both is in
      `manual-verification-evidence.md` section V7; neither is rerun, so the sequence of
      files (rounds 1 to 3) is followed together with V7.
- [x] AC11: The stop hook of `task-reviewer` refuses to let it finish without a valid reply file,
      and lets it finish on the fourth attempt, after 3 refusals, reporting that the limit was
      reached.
- [x] AC12: The root `CLAUDE.md` contains only the import of `AGENTS.md`, and a rule of a scoped
      `AGENTS.md` reaches a session that reads a file in its directory (scenario M4).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- The reply validator's tests, and a run of the validator on every reply file
- The tests of the stop hook (T5): its limit of 3 refusals, reading the latest `Reply file:` line from a
  transcript including a continued run, a continued run whose last request has no line, and preloaded
  skill text that follows the task, and letting the agent finish without a line, for a draft path, for a
  path outside the specification folders and for a path whose specification folder does not exist
- `cargo test -p agent-review-report-contract` and a run of the check itself, in every task that
  touches a file it reads, including T9 (`docs/agents/orchestration.md`) and T10
- `cargo test -p frontmatter-validator` in the task that changes its `.agent.md` rule
- The pre-commit and pre-push hooks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

Every scenario records the Claude Code version it ran on.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The agent files load | Start Claude Code with `--debug` in the repository; list the agents; search the debug output for ignored frontmatter | Every agent merged so far is listed; no key is reported as ignored | DONE | `manual-verification-evidence.md` section V1 |
| M2  | The pinned model applies | Start `pr-review-handler` from a session running on a different model; record the model named in the agent's transcript file, not the one the agent says it is | The agent ran on the model in its frontmatter, with no fallback | DONE | `manual-verification-evidence.md` section V2 |
| M3  | A real review round | On an open pull request with a submitted review, let the session that owns it delegate the round to `pr-review-handler` | Fixes committed and pushed, every thread replied to and then resolved, the audit record updated, `validate-audit-record.py` exits `0`, a short report returned | DONE | `manual-verification-evidence.md` section V3 |
| M4  | `AGENTS.md` reaches the agents | In a checkout with a `CLAUDE.md` in a parent folder, and in one without, ask the session and one started agent which repository rules they were given; then make each read a file in `packages/configuration/` and ask for a rule that only `packages/configuration/AGENTS.md` holds | Both the session and the started agent received the root `AGENTS.md` in both cases, and the scoped rule after reading a file in that directory; each `CLAUDE.md` contains only an import | DONE | `manual-verification-evidence.md` section V4 |
| M5  | The orchestrator leads | Start a session as the orchestrator on a small real task, once with `claude --agent orchestrator` and once by telling a normal session to read the file and take the role | It starts the implementer, then the task reviewer; each writes a valid reply file in `agent-replies/`; the implementer starts no agent; questions come back to the contributor through the orchestrator | DONE | `manual-verification-evidence.md` section V5 |
| M6  | Review rounds per pull request | For the first three pull requests handled by `pr-review-handler`, count the review rounds with fixes | The counts are recorded with the model of each round, next to the baseline of pull request #2851 (14 rounds, split by model) | DONE | `manual-verification-evidence.md` section V6 |
| M7  | The stop hook holds the reviewer | Start `task-reviewer` on a task whose text carries the `Reply file:` line (D17), first with an instruction that makes it try to finish without a reply file, then normally; then continue the finished reviewer with a new request that carries a new `Reply file:` line, naming the next round's file | The hook refuses the first attempt and names what is missing; the agent then writes a valid reply file and finishes; a forced case shows 3 refusals and then the fourth attempt allowed, with the limit reported; in the continued run the hook reads the new path. V7 records the Claude Code version, which transcript message carries the new line, where the preloaded skill text sits, and whether the hook reads the new path | DONE | `manual-verification-evidence.md` section V7 |
| M8  | The transcript shows each request's line | Before any of T5's code, start an agent that already exists and preloads skills (for example `pr-review-handler`) with a harmless task that changes no file and carries a `Reply file:` line naming a path that is never written; when it finishes, continue it with a new request that carries a different `Reply file:` line; open its transcript file | Each request is a message from the caller that can be told apart from tool results and from the preloaded skill text, and the second request's line is in the last such message. V8 records the Claude Code version, how each message is marked, which message carries each line and where the preloaded skill text sits. If the lines cannot be told apart, D17 is revised before T5's code | DONE | `manual-verification-evidence.md` section V8 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  when executing these scenarios, with the actual commands, output and outcomes.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | `manual-verification-evidence.md` section V1, "Rerun with all six agents (task T10)", and `evidence/m1-t10-run-records.md`: one recorded probe (session `2ca3ea66-155c-4171-9ab5-035914b5e6c3`) started all six agents; the debug log has a `Preloaded skill` line for every skill of each agent and no ignored key; each agent's tool list and transcript model match its file (checked by the T10 task reviewer against the local debug log, request-cache records and transcripts, `agent-replies/task-reviewer-t10-r2.json`) |
| AC2   | DONE                   | `.claude/agents/pr-review-handler.md` declares `model: claude-opus-5-5`; `manual-verification-evidence.md` section V2: started from a session on `claude-sonnet-5-5`, the agent's transcript shows `claude-opus-5-5` |
| AC3   | DONE                   | `manual-verification-evidence.md` section V3: the first review round of pull request #2963 (review `5972182565`, F1 to F6) was processed by `pr-review-handler` in three runs, from the fetch of the threads to the six threads replied to and resolved; `validate-audit-record.py` exited `0`, by the agent's report and again when the session checked; the records and reports are in `evidence/m3-run-records.md` |
| AC4   | DONE                   | `manual-verification-evidence.md` section V5: in both runs of scenario M5 the orchestrator session started `implementer` and then `task-reviewer` with the `Agent` tool and continued the implementer with `SendMessage` (session transcripts of the scratch checkouts); the ten reply files in `evidence/m5/` are byte-identical to the scratch `agent-replies/` files and pass the validator there; the implementer transcripts use only `Bash`, `Read`, `Edit` and `Grep`, and its `tools` line has no `Agent` |
| AC5   | DONE                   | `.github/agents/` is removed; `git grep` for `.agent.md`, `.github/agents` and the ten profile names outside closed specifications and audit records finds only history (superseded ADR body, progress logs, dated discussions, the EPIC's snapshot inventory, a review record's frontmatter) or text that records the removal (`agent-replies/task-reviewer-t10-r2.json`). Decision on the former checkpoint "Committer verified spec progress is up to date before commit" (the question of `agent-replies/task-reviewer-t9-r1.json`): the template no longer has it, and the 53 draft and open specifications that still carry it are kept as written, as history of the template they were created from, and each is reworded when its issue is next worked; a bulk rewrite is not part of this issue, and the EPIC's planning-template follow-up owns the template wording |
| AC6   | DONE                   | `removed-profile-rules.md` has a section for each of the ten profiles, checked against the deleted files at `973477c1f`; every rule is in a named skill, an agent file, or dropped with its reason (`agent-replies/task-reviewer-t10-r1.json` and `-r2.json`) |
| AC7   | DONE                   | `docs/agents/orchestration.md` (T9) describes the orchestrator-led flow, the task loop with the 3-round limit and the pull-request loop; its agent and artifact tables agree with the frontmatter and bodies of the six files in `.claude/agents/` (reviewed in `agent-replies/task-reviewer-t9-r1.json`) |
| AC8   | DONE                   | ADR `20261201093816` in `docs/adrs/` records D1, D2 and D11 and is in the index table; the governance ADR's "Custom agents" and "Tool and MCP preference" rows describe the six agents and the skills' actual tool order, and its review record has the 2026-12-01 entry (`agent-replies/task-reviewer-t10-r2.json`) |
| AC9   | DONE                   | `manual-verification-evidence.md` section V6: the first three pull requests handled by `pr-review-handler`, all merged: #2963 (T4) 4 rounds with fixes, #3002 5 rounds, #3049 (T5) 7 rounds, against 14 rounds for #2851, each counted as one push of fixes per processing round, with the model of each round and who ran it (the agent ran 7 of the 16 rounds, a `general-purpose` agent that followed its file 3, the owning session 6) |
| AC10  | DONE                   | M5 (task T9): every agent the orchestrator started in both runs has its reply file (implementer rounds 1 to 3, task reviewer rounds 1 and 2); they were written and committed in the scratch specification's `agent-replies/` and are kept as `.txt` copies in `evidence/m5/`, because the repository check rejects a `.json` reply file outside `agent-replies/` (deviation accepted by the T9 review); the copies pass the validator when placed in an `agent-replies/` folder, `{"kind":"summary","files":5,"problems":0}` per run. The M7 evidence is recorded in `manual-verification-evidence.md` section V7: the reviewer of the second execution's run A wrote `task-reviewer-t5-r3.json` after one refusal, and the validator printed `{"kind":"summary","files":3,"problems":0}` for `agent-replies/`; the forced run B ended without a file after 3 refusals and an allowed fourth attempt, and the continuation of run A (which named the rejected `task-reviewer-t5-r4.json`) the same way |
| AC11  | DONE                   | `manual-verification-evidence.md` section V7: with both hooks, run B was refused 3 times on `SubagentHandback`, allowed on the fourth with the `systemMessage` that the limit was reached; with the stop hook alone it was not held (Claude Code discards the refusal), which is why D17 now registers the program twice |
| AC12  | DONE                   | `manual-verification-evidence.md` section V4: probes 5 to 12 quote the root heading and the scoped rule in both checkouts, for the session and a started agent; `git ls-files \| grep -E '(^\|/)CLAUDE\.md$' \| xargs cat \| sort -u` prints only `@AGENTS.md` |

## Risks and Trade-offs

- **The orchestrator relays questions.** An implementer started by the orchestrator cannot ask the
  contributor anything. Each design question costs one stop and one restart of the implementer.
  Mitigation: the specification is approved before implementation starts, and the implementer is
  started per task, not per issue.
- **A reply can say more than what happened.** Each reply is written by a model. The schema
  checks its form, not its truth. Mitigation: replies are short, the `evidence` field names
  commands and paths that a reader can check, and the rules of "Statements in Your Own Records"
  in `process-pr-review` apply.
- **JSON is harder to read in a pull request.** Long findings read worse than in Markdown.
  Accepted for the validation it allows; the `summary` field keeps the first read short.
- **Many small pull requests.** Twelve pull requests, eleven after the specification's, each with
  its own review rounds.
  Accepted (D16): small pull requests are easier to review and never depend on unmerged work.
- **Three samples say little.** Three pull requests cannot prove that the pinned model lowers the
  round count; pull requests differ in size and reviewers. The measurement records the counts and
  claims no more than they show.
- **An agent is still instructions.** Nothing forces the orchestrator to start the task reviewer.
  The reviewer's reply file is the evidence that it did, and the stop hook (D17) guarantees the
  file once the reviewer runs.
- **A harness-specific folder.** `.claude/agents/` only works in Claude Code. The governance ADR
  allows it as an adapter: the workflows stay in skills and documents that any agent can read.
- **A role taken by instruction is weaker.** Where a session cannot be started as a named agent,
  the orchestrator role depends on the session being told to take it and keeping to it. M5 runs
  both ways and records the difference.
- **Text contract check.** The `agent-review-report-contract` check requires exact sentences in
  four Copilot profiles, and others in the pull-request audit skills and templates. The profiles
  and their rules stay untouched until T10 removes both together, so the check passes after every
  merge. T9 rewrites `docs/agents/orchestration.md` and must keep the text the check requires
  there. T10 coordinates with issues #2349 and #2362, which change the same file.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions,
material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: created, see `implementation-retrospective.md` in this folder
- If needed, create `implementation-retrospective.md` from the repository template at
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.
- When an independent reviewer receives this folder-style specification, it records its result in
  `agent-review-reports.md` using `docs/templates/AGENT-REVIEW-REPORTS.md`. From the review of T5
  the reviewer writes a JSON reply file instead, as D18 states.

This step is not optional: the close-out pull request carries either the retrospective or the
progress-log entry.

## References

- Related issues: #2003, #2155, #2160, #2278, #2349, #2362
- Related PRs: #2851 (the baseline: 14 review rounds on three models, see Background)
- Related ADRs: `docs/adrs/20260420200013_adopt_custom_github_copilot_aligned_agent_framework.md`,
  `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`
- Agent orchestration guide: `docs/agents/orchestration.md`
- Claude Code documentation: `https://code.claude.com/docs/en/sub-agents.md`
