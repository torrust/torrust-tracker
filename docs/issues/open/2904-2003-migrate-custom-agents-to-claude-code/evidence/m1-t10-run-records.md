# Scenario M1 rerun records (task T10)

Records of the run described in [`manual-verification-evidence.md`](../manual-verification-evidence.md)
section V1, "Rerun with all six agents". The debug log, the transcripts and the JSON result stay
local (they hold the contributor's own settings); the lines below are copied from them.

- Run on: 2026-12-01, from 09:47:45 to 09:48:15 UTC (`date -u` before and after); Claude Code
  2.1.318; session ID `2ca3ea66-155c-4171-9ab5-035914b5e6c3`; branch `2904-t10-end-of-github-agents`.
- Command, from the repository root:

```text
claude -p --model sonnet --debug-file .tmp/m1/debug2.log --output-format json "This is a verification probe; change nothing and run no command that writes. Start each of these six custom agents once, one after the other, with the single task: reply READY, then list the names of every tool you have, one per line: orchestrator, implementer, task-reviewer, pr-review-handler, pr-reviewer, researcher. In your final message give, for each agent, its tool names."
```

## Tools each agent has

The lists are the `state.toolNames` of each agent's request-cache record in the session's `subagents` folder (`jq -r '.state.toolNames[]'`), and each agent also reported the same tools in its READY reply.

| Agent | Tools |
| --- | --- |
| `orchestrator` | Agent, SendMessage, Bash, Read, Edit, Write, SubagentHandback |
| `implementer` | Bash, Read, Edit, Write, SubagentHandback |
| `task-reviewer` | Bash, Read, Edit, Write, SubagentHandback |
| `pr-review-handler` | Bash, Read, Edit, Write, SubagentHandback |
| `pr-reviewer` | Bash, Read, Write, SubagentHandback |
| `researcher` | Bash, Read, Write, WebFetch, WebSearch, SubagentHandback |

`SubagentHandback` is the harness's own tool for returning the report. `Grep` and `Glob`, which
the files list, are not offered by this build (V1, first run).

## Skills preloaded, from the debug log

Printed by `grep -n -i -E "Preloaded skill|frontmatter|ignored|unknown (field|key)" .tmp/m1/debug2.log`:

```text
[Agent: implementer] Preloaded skill 'implement-task'
[Agent: implementer] Preloaded skill 'commit-changes'
[Agent: implementer] Preloaded skill 'write-unit-test'
Registered 2 frontmatter hook(s) from agent 'task-reviewer' for session ...
[Agent: task-reviewer] Preloaded skill 'review-task'
[Agent: pr-review-handler] Preloaded skill 'process-pr-review'
[Agent: pr-review-handler] Preloaded skill 'fetch-review-threads'
[Agent: pr-review-handler] Preloaded skill 'resolve-review-threads'
[Agent: pr-review-handler] Preloaded skill 'commit-changes'
[Agent: pr-reviewer] Preloaded skill 'review-pr'
[Agent: researcher] Preloaded skill 'research-external-evidence'
```

The `orchestrator` preloads no skill (its file has no `skills` key). No line says that a key is
ignored.

## Model each agent ran on, from its transcript

The `message.model` values in each agent's transcript (`jq -r 'select(.message.model!=null)|.message.model'`
over the file named in the session's `subagents` folder, with the agent type from its `.meta.json`):

| Agent | `model` in its file | Model in its transcript |
| --- | --- | --- |
| `orchestrator` | `inherit` | `claude-sonnet-5-5` (the session's) |
| `implementer` | `inherit` | `claude-sonnet-5-5` |
| `researcher` | `inherit` | `claude-sonnet-5-5` |
| `task-reviewer` | `claude-opus-5-5` | `claude-opus-5-5` |
| `pr-reviewer` | `claude-opus-5-5` | `claude-opus-5-5` |
| `pr-review-handler` | `claude-opus-5-5` | `claude-opus-5-5` |
