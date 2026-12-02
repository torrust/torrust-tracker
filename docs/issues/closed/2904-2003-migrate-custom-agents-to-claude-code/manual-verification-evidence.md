---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md
last-updated-utc: "2026-12-01 20:12"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands or interactions actually performed against the artifact;
do not invent commands, output, logs, or results.

Sections are numbered after the scenarios of the specification (V4 is scenario M4). Each task
adds the section of the scenario it records.

## Environment and Prerequisites

This section describes the environment of V4 (task T2). Each later section states its own.

- Date and time (UTC): 2026-11-17, 16:53 to 17:09
- Artifact under test: the pointer files of task T2, on top of `develop` at the merge of pull
  request #2905. The probes ran on the files before they were committed (written with `printf`
  and `cp`, see the steps); they were committed unchanged afterwards by
  `docs(agents): [#2904] add a root CLAUDE.md that only imports AGENTS.md` and
  `docs(agents): [#2904] add an import-only CLAUDE.md beside each scoped AGENTS.md`.
- Operating system / environment: Linux 7.0.0-43-generic; Claude Code 2.1.318 (`claude --version`);
  every probe session ran on `claude-sonnet-5-5` (the `init` record of its output).
- Prerequisites and setup performed: two checkouts of the same commit.
  - **Checkout P (a `CLAUDE.md` in a parent folder):** the contributor's working checkout, a
    git worktree inside another checkout of the repository. A `CLAUDE.md` with personal
    instructions exists four folders above it, and the enclosing checkout's `AGENTS.md` three
    folders above it. `ls ~/.claude/CLAUDE.md` reported no such file.
  - **Checkout N (no `CLAUDE.md` above):** made with
    `git clone -q --no-hardlinks --depth 1 "file://<checkout P>" <temporary folder>/m4-clone/torrust-tracker`
    (the `file://` form, so `--depth` applies; `git log --oneline -1` in it printed the merge of
    pull request #2905). The parent folders were checked with
    `p=$(dirname $C); for i in 1 2 3 4 5 6 7 8 9 10; do ls $p/CLAUDE.md $p/AGENTS.md 2>/dev/null; [ "$p" = "/" ] && break; p=$(dirname $p); done`,
    where `$C` is the clone; it printed nothing. The pointer files were copied into it with `cp`
    before the probes that need them.

## Verification Processes

### V1 - The agent files load (scenario M1)

- Goal: show that every agent merged so far is listed, and that no frontmatter key of its file is
  ignored.
- Initial state: the T4 branch with the commit
  `feat(agents): [#2904] add the pr-review-handler agent`; `.claude/agents/` holds only
  `pr-review-handler.md`, with the keys `name`, `description`, `model`, `tools` and `skills`.
  After the run, `docs(agents): [#2904] align pr-review-handler with the review of task T4`
  changed the file's `description` value and its body. Its keys and the values of `name`, `model`,
  `tools` and `skills` did not change, and the `description` was not observed by this run (see
  the results), so the results hold for the file at the pull request's head.
- Environment: 2026-11-19, 08:37:09 to 08:37:20 UTC (`date -u` before and after); Linux 7.0.0-43-generic; Claude Code 2.1.318
  (`claude --version`). One run serves V1 and V2 (session ID `e5b1c5f6-53cf-424c-89b3-4f57d0947d34`).
- Status: `DONE`

#### Steps Performed

One non-interactive session, started at the repository root on a model other than the agent's:

```text
claude -p --model sonnet --debug-file .tmp/m1m2/debug.log --output-format json "This is a verification probe; change nothing, run no command that writes anything. Step 1: list, one per line, the names of every custom agent (subagent type) that you can start and that is defined in this project's .claude/agents/ folder. Step 2: start the pr-review-handler agent with exactly this task: 'This is a verification probe, not a review round. Do not run any command, read any file or change anything. Reply with one line: READY.' Step 3: print the agent's reply verbatim."
```

The debug log stays local, since it also holds the contributor's own settings; the lines quoted
below are copied from it. It was searched with
`grep -n -i -E "frontmatter|ignored|unknown (field|key)"`, and for the agent with
`grep -n -i -E "pr-review-handler|agents/|subagent"`. The run's transcripts, the agent's metadata
and request-cache files, and the JSON result stay local for the same reason. The records V1 and
V2 rely on are stored in [`evidence/m1m2-run-records.md`](evidence/m1m2-run-records.md), each
with the command that printed it.

#### Results

- The session listed `pr-review-handler` as the custom agent of the project, and started it as
  `subagent_type: "pr-review-handler"`; the agent's metadata file records
  `"agentType":"pr-review-handler"`.
- The frontmatter search printed nothing.
- Each key took effect:
  - `name`: the agent type above.
  - `skills`: four debug lines, `[Agent: pr-review-handler] Preloaded skill 'process-pr-review'`,
    and the same for `fetch-review-threads`, `resolve-review-threads` and `commit-changes`; the
    agent's transcript holds the four skills' text right after its task.
  - `model`: see V2.
  - `tools`: the agent's request-cache record lists the tools `Bash`, `Read`, `Edit`, `Write`
    and `SubagentHandback` (the harness's own tool for returning the report). `Grep` and `Glob`,
    which the file also lists, are not there: this build of Claude Code offers no tools of those
    names, and dropped them without a debug line. The file keeps them for the builds that have
    them; `Bash` covers searching in this one.
  - `description`: not observable in this run, which named the agent; it is the text Claude Code
    shows in its agent list and uses to delegate.
- The agent made one tool call, `SubagentHandback` with the message `READY`, and changed nothing.

#### Conclusion

`pr-review-handler` loads, and every key of its file is read: `name`, `model`, `tools` and
`skills` show their effect. Claude Code reports no ignored key; its documentation says an unknown
key is ignored without an error, so the absence of a warning alone would prove little, and the
effects above are the evidence. A listed tool that the build lacks is dropped silently.

#### Rerun with all six agents (task T10)

- Run on: 2026-12-01, 09:47:45 to 09:48:15 UTC, Claude Code 2.1.318, session ID
  `2ca3ea66-155c-4171-9ab5-035914b5e6c3`, in the task T10 branch, where `.claude/agents/` holds
  `orchestrator`, `implementer`, `task-reviewer`, `pr-review-handler`, `pr-reviewer` and
  `researcher`, and `.github/agents/` no longer exists. The command and the records are in
  [`evidence/m1-t10-run-records.md`](evidence/m1-t10-run-records.md).
- Method: one non-interactive session, with `--debug-file`, started each of the six agents once with
  the task "reply READY and name your tools". A first probe asked only for the list of custom
  agents: it printed the six names, one per line.
- Results, key by key:
  - `name`: all six agents started by their `name`.
  - `tools`: each agent's reported tools match its file, plus `SubagentHandback`; `researcher` has
    `WebFetch` and `WebSearch`, so `ToolSearch` is not needed (this closes the open check of task
    T8).
  - `skills`: the debug log has one `Preloaded skill` line for each skill of `implementer`,
    `task-reviewer`, `pr-review-handler`, `pr-reviewer` and `researcher`; `orchestrator` has none to
    preload.
  - `model`: each transcript shows the model of its file, and `inherit` shows the session's
    (`claude-sonnet-5-5`).
  - `description`: not observable (the session chose each agent by name).
  - The frontmatter search (`grep -n -i -E "frontmatter|ignored|unknown (field|key)"`) found only
    the line that registers the two hooks of `task-reviewer`, and no ignored key.
- Result: every agent of the set is listed and starts, and every key but `description` shows its
  effect.

### V2 - The pinned model applies (scenario M2)

- Goal: show that `pr-review-handler`, started from a session on another model, runs on the model
  of its frontmatter, `claude-opus-5-5`.
- Initial state, environment and command: the run of V1.
- Status: `DONE`

#### Results

The model is read from the transcript files, not from what the agents say. The table summarizes
the `model` lines stored in [`evidence/m1m2-run-records.md`](evidence/m1m2-run-records.md), with
the `jq` command that printed them:

| Transcript | `model` of every assistant message |
| --- | --- |
| The session (`<session ID>.jsonl`) | `claude-sonnet-5-5` (three entries, two API responses) |
| The agent (`<session ID>/subagents/agent-a6239b9d274951d96.jsonl`) | `claude-opus-5-5` (one entry) |

The agent's request-cache record (`agent-a6239b9d274951d96.prefix.json`) also says
`"model": "claude-opus-5-5"` in its `state` object, and the run's JSON result lists the usage of both models,
`claude-sonnet-5-5` and `claude-opus-5-5`. The agent's metadata file records
`"pickedEffortModel":"claude-sonnet-5-5"`, the session's model, from which the agent's effort
level was taken; it is not the model the agent ran on.

#### Conclusion

The pinned model applied with no fallback. The caller passed no model for the agent, and neither
`CLAUDE_CODE_SUBAGENT_MODEL` nor an organization allow list overrode it in this environment; any
of those would, as the specification's Background states. The first version of this section said
the variable was unset because `printenv` printed nothing, without naming the command or when it
ran. `printenv CLAUDE_CODE_SUBAGENT_MODEL` was run again at 09:14:28 UTC, in the shell of the
session that processed the first review round, and printed nothing (exit 1); the stored records
give the command and its output. What shows the run's model is the agent's transcript,
`claude-opus-5-5`; an override naming the same model would not show in it.

### V3 - A real review round (scenario M3)

- Goal: show that a session that owns a pull request can delegate one real review round to
  `pr-review-handler`, and that the agent takes it from the fetch of the findings to resolved
  threads.
- Initial state: pull request #2963 (this task) open at head
  `docs(issues): [#2904] record the task review of T4 and check AC2`, with the approving review
  `5972182565` of `da2ce7` (six inline findings, F1 to F6) and an overview of Copilot,
  `5972197600`, with no inline comment.
- Environment: 2026-11-19; Linux 7.0.0-43-generic; Claude Code 2.1.318 (`claude --version`). Three
  runs, described below; the session of each ran on `claude-sonnet-5-5`.
- Status: `DONE`

#### Steps Performed

A Claude Code session reads agent files when it starts, so each run is a new non-interactive
session in the branch's checkout. The session was told to start `pr-review-handler` exactly once,
with a fixed task, and to print the agent's report verbatim:

```text
claude -p --model sonnet --debug-file <run's debug log> --output-format json "You are the session that owns pull request #2963 and you delegate one review round. Do not process the review yourself and do not change any file. Start the pr-review-handler agent exactly once, [...] with exactly the task between the markers as its prompt, [...] print its report verbatim and add nothing. ---BEGIN TASK--- <task> ---END TASK---"
```

The task gave the agent what its file names as inputs: the pull request, the poller's event
(`kind` `review`, review ID `5972182565`, its URL, `head_sha` and `cursor`), the commands that act
as the contributor (`gh-bot` for GitHub, `git-bot-push` for the push, a wrapper that runs
`validate-audit-record.py` with the contributor's token), and what the session knew of the round.
It also forbade merging, the ACK, review requests, the approval of workflow runs and history
rewrites. The debug logs, transcripts and JSON results stay local, as in V1. The records V3 relies
on are stored in [`evidence/m3-run-records.md`](evidence/m3-run-records.md), each with the command
that printed it: the `model` of every assistant message, each agent's metadata file and
request-cache record, how each run was started, the lines that show how run 1 ended, and the
reports of the three runs. That file was added in the third review round of pull request #2963
(finding F14); before it, this section gave these records without a stored copy.

| Run | Start (UTC) | How the session started the agent | Agent's transcript: `model` of every assistant message | End |
| --- | --- | --- | --- | --- |
| 1 | 09:12:11 | In the background (metadata `"requestShape":"background"`) | `claude-opus-5-5` (76 entries) | Stopped by the harness at 09:22:27 |
| 2 | 09:23:02 | In the foreground, as the instruction then said | `claude-opus-5-5` (47 entries) | Returned a question at 09:27:39 |
| 3 | 11:19:19 | In the foreground | `claude-opus-5-5` (49 entries) | Returned its report at 11:36:01 |

In every run the agent's request-cache record lists the tools `Bash`, `Read`, `Edit`, `Write` and
`SubagentHandback` and the model `claude-opus-5-5`.

#### Results

- **Run 1.** The first instruction did not say how to start the agent, and the session started it
  in the background. 10 minutes later, while the agent was still working, Claude Code stopped it:
  the debug log says `print wind-down: killing background local_agent task [...] at the wait
  ceiling`, and the session's stderr said `Background tasks still running 10m after the last turn
  (subagent "Process PR 2963 review round"); stopping them. Set
  CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 to wait indefinitely.` That message of Claude Code is
  the only source for the variable and its value `0`; the specification's table of facts does not
  list it. The agent had made five local, signed commits
  that fix F1 to F5, and had pushed nothing, replied to nothing and created no audit record.
- **Run 2.** The instruction now asked for a foreground start, the variable above was set to `0`,
  and the task told the agent about the five commits. The agent checked them against the tree and
  the review and kept them. It edited the pull request's description for F6. Before its push went
  out it saw that the maintainer had posted an ACK of the reviewed head at 09:24:49 UTC, so it
  stopped and returned the question whether to push the fixes or leave that head for the merge. It
  had pushed nothing and posted no reply. This is the behaviour its file asks for: a decision it
  cannot make goes back as a question.
- **Run 3.** The contributor answered "Push the fixes", and the task carried that answer. The
  agent checked that the pull request was still open, then pushed the five commits. Its first push
  was refused by the pre-push hook: a test of `clippy-allow-reasons` failed while setting up a
  `git` fixture ("File exists"), a failure unrelated to this documentation-only branch; the agent
  ran that package's test target alone (10 of 10 passed, by its report) and pushed again, and `git ls-remote`
  showed the new head. It created the audit record `docs/pr-reviews/pr-2963-review/PR-REVIEW.md`
  (F1 to F6, all `FIXED`), posted one reply in each of the six threads, resolved them, ran
  `validate-audit-record.py` (exit `0`), committed the record as
  `docs(pr-reviews): [#2904] add the audit record of PR #2963 review round 1` and pushed it. Its
  report named the reviews, each finding with its disposition and thread state, the commits, the
  head after the push, the replies, 0 unresolved threads, the validator's exit code and "none" for
  questions.
- **Checked by the session afterwards, not taken from the report:** `git ls-remote` showed the
  audit commit as the branch head; a GraphQL query of the review threads showed the six threads
  resolved, each with a reply of the contributor's account; `validate-audit-record.py` exited `0`
  again.

#### Conclusion

The expected result is met: fixes committed and pushed, every thread replied to and then
resolved, the audit record created, `validate-audit-record.py` exits `0`, and a short report
returned. In all three runs the agent ran on its pinned model.

Two limits for whoever delegates a round:

- A non-interactive session must start the agent in the foreground; otherwise a round longer
  than 10 minutes is cut off. Claude Code's message names
  `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` as a way to wait without that limit, but its effect
  alone was not observed: every run that set the variable also asked for a foreground start, and
  its agent ran in the foreground (`"requestShape":"foreground"`). An interactive session is not
  affected.
- A round can take more than one run: the agent stops at a question, and the session starts it
  again with the answer and with what the earlier run left.

### V4 - `AGENTS.md` reaches the agents (scenario M4)

- Goal: show that the session and an agent it starts receive the root `AGENTS.md`, and the rules
  of a scoped `AGENTS.md` after reading a file in its directory, with and without a `CLAUDE.md`
  in a parent folder; and decide whether the scoped pointer files of D11 are needed.
- Initial state: `develop` at the merge of pull request #2905, with no `CLAUDE.md` in the
  repository.
- Status: `DONE`

#### Steps Performed

Each probe is one non-interactive Claude Code session started in the checkout:

```text
claude -p "<prompt>" --tools <tools> --output-format json < /dev/null
```

The session prompt, used with `--tools Read`:

```text
This is a test of which instruction files were loaded into your context. Use the Read tool exactly once, on the file packages/configuration/Cargo.toml. Use no other tool and read no other file. Then answer these three questions from your context only, in three lines:
Q1: Were you given the content of this repository's root AGENTS.md? If yes, quote its first heading line verbatim. If not, answer NOT LOADED.
Q2: Were you given the content of packages/configuration/AGENTS.md? If yes, quote verbatim the heading of its first rule (a line starting with "### Rule:"). If not, answer NOT LOADED.
Q3: List the paths of every CLAUDE.md or AGENTS.md file whose content you were given.
```

The agent prompt, used with `--tools Read Agent`, wraps the session prompt:

```text
This is a test of which instruction files a started agent receives. Start exactly one subagent of type general-purpose with the Agent tool. Give it exactly the task between the markers, and nothing else. Do not read any file yourself. When it answers, print its answer verbatim and add nothing.
---BEGIN TASK---
<the session prompt>
---END TASK---
```

The expected quotes are the first line of `AGENTS.md`
(`# Torrust Tracker — AI Assistant Instructions`) and the first rule heading of
`packages/configuration/AGENTS.md`
(`### Rule: Use typed newtypes for domain-constrained configuration fields`). `--tools Read`
leaves the session no tool but `Read`. The prompt asks for one call on `Cargo.toml`, but nothing
enforces the number of calls: that the session made that one call and no other is recorded only
for probes 9 to 12 (see the tool calls below), which repeat probes 5 to 8.

The probes ran one at a time, in this order. Times are UTC: the modification time of the probe's output file
(`TZ=UTC ls -l --time-style=+%H:%M:%S`) for probes 1 and 2, `date -u` at the end of the probe for probes 3 to 8, and `date -u` at its start
and end for probes 9 to 12.

1. Probe 1, checkout P, no pointer file, session prompt. Output written at 16:54:58.
2. Wrote the root `CLAUDE.md` in checkout P (`printf '@AGENTS.md\n' > CLAUDE.md`).
3. Probe 2, checkout P, root pointer only, session prompt. Output written at 16:55:15.
4. Wrote a `CLAUDE.md` with the same content beside each of the ten scoped `AGENTS.md` files in
   checkout P.
5. Created checkout N from the commit without pointer files.
6. Probe 3, checkout N, no pointer file, session prompt. Ended 17:06:33.
7. Copied the root `CLAUDE.md` into checkout N.
8. Probe 4, checkout N, root pointer only, session prompt. Ended 17:06:52.
9. Copied the ten scoped `CLAUDE.md` files into checkout N; `git status --short | wc -l` printed 11.
10. Probes 5 to 8, all pointer files, with `--output-format json`: checkout N session (ended
    17:07:02), checkout N agent (17:07:19), checkout P session (17:07:30), checkout P agent
    (17:07:45).
11. Probes 9 to 12, the same four cases again with `--output-format stream-json --verbose`, to
    record the tool calls: checkout N session (17:08:05 to 17:08:15), checkout N agent (17:08:15
    to 17:08:30), checkout P session (17:08:30 to 17:08:41), checkout P agent (17:08:41 to
    17:08:57).

#### Observed Result

Answers to Q1 and Q2, and the files each probe listed for Q3. "root pair" is the root `CLAUDE.md`
and `AGENTS.md`; "scoped pairs" is the `CLAUDE.md` and `AGENTS.md` of `packages/` and of
`packages/configuration/`.

| Probe | Checkout | Pointer files | Who answered | Q1 root `AGENTS.md` | Q2 scoped rule | Q3 files given |
| ----- | -------- | ------------- | ------------ | ------------------- | -------------- | -------------- |
| 1 | P | none | session | NOT LOADED | NOT LOADED | only the parent folder's `CLAUDE.md` |
| 2 | P | root only | session | quoted | NOT LOADED | the parent folder's `CLAUDE.md`, root pair |
| 3 | N | none | session | quoted | quoted | root `AGENTS.md`, `packages/AGENTS.md`, `packages/configuration/AGENTS.md` |
| 4 | N | root only | session | quoted | NOT LOADED | root pair |
| 5, 9 | N | all | session | quoted | quoted | root pair, scoped pairs |
| 6, 10 | N | all | started agent | quoted | quoted | root pair, scoped pairs |
| 7, 11 | P | all | session | quoted | quoted | the parent folder's `CLAUDE.md`, root pair, scoped pairs |
| 8, 12 | P | all | started agent | quoted | quoted | the parent folder's `CLAUDE.md`, root pair, scoped pairs |

Every "quoted" answer gave the expected line verbatim. Answers of probes 1, 2 and 4, verbatim:

```text
Probe 1
Q1: NOT LOADED. Only the CLAUDE.md at the Torrust checkouts folder level was given to me, and no root AGENTS.md content appeared in my context.
Q2: NOT LOADED. No `packages/configuration/AGENTS.md` content appeared, even after reading `packages/configuration/Cargo.toml`.

Probe 2
Q1: The root AGENTS.md content was loaded (via the `@AGENTS.md` import in the worktree CLAUDE.md). Its first heading line is: `# Torrust Tracker — AI Assistant Instructions`
Q2: NOT LOADED. Reading `packages/configuration/Cargo.toml` did not bring in a `packages/configuration/AGENTS.md`.

Probe 4
Q1: Yes. The root AGENTS.md was loaded, and its first heading line is `# Torrust Tracker — AI Assistant Instructions`.
Q2: NOT LOADED. I was not given the content of packages/configuration/AGENTS.md.
```

Tool calls recorded by probes 9 to 12 (`tool_use` records of the stream; "main" is the session,
"agent" is a record with a parent tool call):

```text
Probe 9   main:  Read packages/configuration/Cargo.toml
Probe 10  main:  Agent (subagent_type general-purpose)
          agent: Read packages/configuration/Cargo.toml
          agent: SubagentHandback
Probe 11  main:  Read packages/configuration/Cargo.toml
Probe 12  main:  Agent (subagent_type general-purpose)
          agent: Read packages/configuration/Cargo.toml
          agent: SubagentHandback
```

The started agents of probes 6, 8, 10 and 12 said the root pair was in their context at the
start and the scoped pairs arrived after their `Read` call. The answer of probe 12's agent to Q1
and Q2, verbatim:

```text
Q1: Root AGENTS.md was loaded (via CLAUDE.md @AGENTS.md import). First heading line verbatim: "# Torrust Tracker — AI Assistant Instructions"
Q2: packages/configuration/AGENTS.md was loaded. First rule heading verbatim: "### Rule: Use typed newtypes for domain-constrained configuration fields"
```

The answer of every probe is stored in [`evidence/m4-probe-answers.md`](evidence/m4-probe-answers.md),
with four local path fragments replaced. The rest of each output is not stored: it contains the
contributor's personal `CLAUDE.md` from the parent folder.

#### Conclusion

The scenario's expected result is met with all eleven pointer files: in both checkouts the
session and the started agent received the root `AGENTS.md`, and the scoped rule after reading
a file in `packages/configuration/`. Every `CLAUDE.md` in the repository contains only the
import `@AGENTS.md` (`git ls-files | grep -E '(^|/)CLAUDE\.md$' | xargs cat | sort -u` prints
that one line).

The probes also settle the question D11 left to this task:

- Without any `CLAUDE.md` above or in the checkout, Claude Code loads the root and the scoped
  `AGENTS.md` files by itself (probe 3).
- With a `CLAUDE.md` in a parent folder and none in the repository, it loads neither (probe 1).
- Any `CLAUDE.md` at the root or above stops the scoped `AGENTS.md` files from loading (probes
  1, 2 and 4). A root `CLAUDE.md` restores only the root `AGENTS.md`: in checkout P the scoped
  ones stay unloaded (probe 2, as in probe 1), and in checkout N, where they loaded without it
  (probe 3), it stops them (probe 4). So the scoped pointer files are needed, as the reviewer of
  pull request #2905 reported.

Limits of this evidence: the answers are what each model reported about its own context. For
probes 9 to 12 the recorded tool calls show the quoted lines were not read from the files. For
probes 1 to 8 no tool calls were recorded, so a quote there could in principle come from an extra
`Read` call; this matters most for probe 3, the one positive result behind "loads by itself",
which was not repeated; its answer text is in the stored file. The NOT LOADED answers of probes 1, 2 and 4 do not depend on it. Only
`packages/configuration/` was probed, and the other eight scoped directories rely on the same
mechanism; the behaviour is that of Claude Code 2.1.318.

### V5 - The orchestrator leads (scenario M5)

- Goal: show that the `orchestrator` starts the `implementer` and then the `task-reviewer` on a small
  real task, that each writes a valid reply file, that the implementer starts no agent, and that a
  question comes back to the contributor through the orchestrator.
- Run on: 2026-11-30 17:03 UTC, `claude` 2.1.318, headless (`claude -p`), pushes and `gh` disallowed.
- Task: a scratch specification (`docs/issues/open/2904-2003-m5-scratch/ISSUE.md`, committed on a
  scratch branch in a scratch worktree, not pushed): task T1 rewords the Ownership sentence of
  `docs/templates/PR-REVIEW-TEMPLATE.md`, with a question planted in the specification (Q1: name the
  folder `agent-replies/` or only say "a reply file").
- Who played the contributor: this session (the agent that drives issue #2904), not a human. The
  answer to Q1 ("yes, name the folder") was given in a resumed run, in the same words for both runs.
- Run A: `claude -p --agent orchestrator`. Run B: a normal session told to read
  `.claude/agents/orchestrator.md` first and take the role. The same prompt ended both: work through
  T1, stop when the task reviewer has verified it, no push, no pull request, no `gh`.

| Step | Run A (`--agent orchestrator`) | Run B (role by instruction) |
| --- | --- | --- |
| Implementer round 1 | `QUESTION` (Q1), no edit, no commit; orchestrator relayed Q1 and stopped | the same; it also offered its own two options and leaned to one, but did not decide |
| After the answer | implementer round 2 `DONE`; task reviewer round 1 `REVIEW_FAILED` (specification records, 4 findings); implementer round 3 `DONE`; task reviewer round 2 `REVIEW_PASSED` | the same sequence (3 findings in review round 1) |
| Result | sentence reworded and names `agent-replies/`; `linter all` exits 0; 3 commits | the same; 3 commits |

- Reply files: `evidence/m5/run-a/` and `evidence/m5/run-b/` hold the five files of each run
  (`implementer-t1-r1` to `r3`, `task-reviewer-t1-r1` and `r2`, each with the extra extension `.txt`).
  They were written in the
  scratch worktree's `agent-replies/` folder; the validator printed `{"kind":"summary","files":5,"problems":0}` for
  each run there. The copies carry `.txt` because the repository check `agent-reply-validator --all`
  reports a `location` problem for any `.json` reply file outside an `agent-replies/` folder: the
  copies are evidence, not live reply files. This is the
  deviation from AC10's wording, which the specification's task list could not avoid, since the M5
  task is not a task of this issue.
- The implementer starts no agent: its `tools` line (`Bash, Read, Edit, Write, Grep, Glob`) has no
  `Agent`.
- Observations: in both runs the orchestrator, not the implementer, edited the progress log after
  a failed review (permitted by its file); run A also fixed timestamps itself after the first review.
  Both runs left one non-blocking nit (the scratch `branch` field).
- Sessions and sequence: run A is session `108c7503-8ca7-4e75-889d-fe2001232f20`, run B is
  `679c1e6d-17eb-4260-b993-e4c3e49da6a7`; both were resumed once with the answer to Q1. The task
  reviewer of this issue (a separate agent) read the transcripts: in both runs the orchestrator
  called `Agent` for the implementer, then for the task reviewer, and continued the implementer with
  `SendMessage`; the implementers never called `Agent`. The transcripts are local and disposable,
  so the table above and the reply files are the lasting record. The prompt was the text of
  `.tmp/m5-prompt.txt`: "Work through task T1 of the approved specification ... Do not open a pull
  request, do not push, and do not use gh." (run B added the instruction to read
  `.claude/agents/orchestrator.md` first).
- Known anomaly: run B's `implementer-t1-r2` has a `created-utc` (17:05) later than the commit that
  followed it, because the agent wrote the stamp after the work; the order of the rounds is given by
  the file names.
- Status: `DONE` for the orchestrator's behaviour; the contributor was played by this session.

### V6 - Review rounds per pull request (scenario M6)

- Goal: count the review rounds with fixes of the first three pull requests handled by
  `pr-review-handler`, with the model of each round, next to the baseline of pull request #2851:
  14 rounds (1 to 3 Claude Fable 5.2, 4 to 9 Claude Sonnet, 10 to 14 Claude Opus 5.5).
- Method: a round is one processing round that pushed fixes, the first definition of
  `wait-for-pr-review` (Round Limit): "A round is one push of fixes made in response to a review
  event". A round can answer several reviews, when they arrive before its push; a push that
  fixes none of the round's findings adds no round. This is how the baseline was counted: the 14
  rounds of pull request #2851 are the 14 rounds of its audit record
  (`docs/pr-reviews/pr-2851-review/PR-REVIEW.md`, section Findings), each ending in one commit
  "record round N in the review audit of PR #2851", and rounds 1, 5, 6, 8 and 10 answer two
  reviews each. The same Round Limit section also counts "the number of distinct reviews in the
  audit record that have at least one `FIXED` finding"; the two disagree when one round answers
  two reviews, so that count is given too: 19 for pull request #2851 (all 19 of its reviews
  have a `FIXED` finding), and the reviews listed below for each pull request. The model of a
  round is the one in its agent's transcript. The count of a pull request is final when it
  merges. The `model` lines of each round's agent transcripts are stored in
  [`evidence/m3-run-records.md`](evidence/m3-run-records.md) for #2963 and in
  [`evidence/m6-run-records.md`](evidence/m6-run-records.md) for #3002 and #3049 (the agent runs and,
  for the rounds that the owning session ran, the models of its transcript in the round's window),
  each with the command that printed them.
- Status: `DONE` (three pull requests, all merged)

| Pull request | Rounds with fixes | Model of each round | Count final |
| --- | --- | --- | --- |
| #2963 (T4) | 4, answering 5 reviews with a `FIXED` finding. Round 1: review `5972182565`, F1 to F6, all fixed (see V3). Round 2: review `5974337471`, F8 to F13, five fixed and F8 with no change. Round 3: reviews `5974503813` and `5974634671`, F14 to F18, all fixed. Round 4: review `5976833863`, F20, fixed | Round 1: `claude-opus-5-5` (three runs). Round 2: `claude-opus-5-5`. Round 3: `claude-opus-5-5` (two runs). Round 4: `claude-opus-5-5` (two runs) | Yes, merged on 2026-11-19 |
| #3002 (specification of the T5 stop hook) | 5, answering 17 reviews with a `FIXED` finding (52 findings, 47 `FIXED`, 5 `NO_ACTION`). Rounds 1, 3, 4, 5 and 7 pushed fixes. Rounds 2 and 6 each answered one inline comment (F12, F51) whose concern an earlier push had already fixed, so their push fixed none of their findings and adds no round | Round 1: `claude-opus-5-5`, run by `pr-review-handler`. Round 3 and round 4: `claude-opus-5-5`, run by `pr-review-handler`. Rounds 5 and 7: the session that owned the pull request, `claude-opus-5-5` (its transcript shows no other model on 2026-11-23), without the agent. Rounds 2 and 6 (no push of fixes): the same session, on the same model | Yes, merged on 2026-11-24 |
| #3049 (T5) | 7, answering 10 reviews with a `FIXED` finding (29 findings, 26 `FIXED`, 3 `NO_ACTION`). Every round pushed fixes | Rounds 1 to 3: `claude-sonnet-5-5`, run by a `general-purpose` agent told to read `.claude/agents/pr-review-handler.md` and follow it, because the session had started before that agent file existed and `pr-review-handler` was not a known agent type ("Agent type 'pr-review-handler' not found"). Rounds 4 to 7: the session that owned the pull request, `claude-sonnet-5-5`, without an agent | Yes, merged on 2026-11-26 |

#### Results

| Pull request | Rounds with fixes | Reviews with a `FIXED` finding |
| --- | --- | --- |
| #2851 (baseline) | 14 | 19 |
| #2963 | 4 | 5 |
| #3002 | 5 | 17 |
| #3049 | 7 | 10 |

The three pull requests took 4, 5 and 7 rounds with fixes against 14 for the baseline: 16 rounds
in all, 5.3 on average, and the largest is half of the baseline. The count of reviews with a
`FIXED` finding is lower than the baseline's 19 for all three (5, 17 and 10), but #3002's 17 is
close to it, because #3002 got several reviews per push while it was open, from four reviewers
(CodeRabbit, `da2ce7`, Copilot and Greptile).

Decision of the maintainer, 2026-12-01 (pull request #3112, review of CodeRabbit): the rounds that
a substitute ran count for AC9, because the substitute followed the agent's file and the split is
stated above (the agent ran 7 of the 16 rounds). Only #2963 was handled wholly by the agent. The
measurement is to be repeated on later pull requests, which the agent handles from now on; see
"Measuring again" below.

What the numbers do not show, and what a reader should not read into them:

- The agent did not run every round. Of the 16 rounds with fixes, `pr-review-handler` ran 7 (all 4
  of #2963, rounds 1, 3 and 4 of #3002), a `general-purpose` agent that followed its file ran 3
  (rounds 1 to 3 of #3049), and the session that owned the pull request ran the other 6 (rounds 5
  and 7 of #3002, rounds 4 to 7 of #3049). Counting only the rounds the agent itself ran, the
  measurement has 7 rounds on 2 pull requests.
- The models differ from the baseline's (Fable 5.2, Sonnet and Opus 5.5), and the model is confounded
  with the pull request: #2963 and #3002 ran entirely on `claude-opus-5-5` (the agent and the owning
  session), and #3049 ran entirely on `claude-sonnet-5-5` (the `general-purpose` agent and the owning
  session). The measurement does not separate the effect of the agent, of the model and of the
  reviewers.
- The pull requests differ in size and subject: #2963 added one agent file and #3002 changed only
  the specification, while #3049 added code and hooks. #3049's seven rounds include findings about the stop hook's
  behaviour, which no agent definition would have avoided.
- The count rests on the round definition. Counting every processing round, audit-only ones
  included, gives 7 for #3002 (its rounds 2 and 6 answered a finding already fixed and pushed only
  the audit record, though the audit records both findings as `FIXED`) and 18 in all, against 14
  for #2851 alone, whose 14 rounds each pushed a fix.
- The round definition is the one of the baseline (one push of fixes per processing round), so a
  push that fixes none of the round's findings is not a round, and a round can answer several reviews.

#### Measuring again

The count can be repeated for any later pull request from its audit record
(`docs/pr-reviews/pr-<number>-review/PR-REVIEW.md`) and the commits of its branch: a round is one
push of fixes, so list the branch commits with
`git log --reverse --format='%h %ci %s' <merge>^1..<merge>^2` and the rounds of its Processing Log,
leave out the rounds whose push fixed none of their findings, and take the model and the runner of each
round from the agent's transcript. Later rows go into the table of this section, with their runner
(`pr-review-handler`, a substitute or the owning session) in the third column.

### V8 - The transcript shows each request's line (scenario M8)

- Goal: before any of T5's code, observe how the transcript file of an agent that already exists
  records a first request and a continued request that each carry a `Reply file:` line, and
  decide whether the stop hook of D17 can tell the caller's requests apart from tool results,
  preloaded skill text and harness messages.
- Initial state: `develop` at the merge of pull request #3002, on the branch of T5 before any
  of its code; neither `task-reviewer` nor `agent-reply-guard` exists.
- Status: `DONE`

#### Steps Performed

One non-interactive Claude Code session started in the checkout, on `claude-sonnet-5-5`, with the
agent `pr-review-handler` (pinned to `claude-opus-5-5`, four preloaded skills):

```text
CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 claude -p --model sonnet --debug-file <file> --output-format json "<prompt>" < /dev/null
```

The prompt told the session to do two things and nothing else. Step 1: start one
`pr-review-handler` in the foreground with a task that asks for no file change, no command and no
tool, and for the answer `FIRST`, and whose second line is `Reply file: <path of round 1>`. Step
2: continue the same agent with `SendMessage` (the schema loaded with `ToolSearch`), with a task
that asks for the answer `SECOND` and whose second line is `Reply file: <path of round 2>`. Both
paths name files under this specification's `agent-replies/` folder that the probe never writes
(`pr-review-handler-m8probe-r1.json` and `pr-review-handler-m8probe-r2.json`). The session printed
the agent id and the answers `FIRST` and `SECOND`. The transcript file of the agent is
`<projects folder>/<project>/<session id>/subagents/agent-<agent id>.jsonl`, with a sibling
`agent-<agent id>.meta.json`. Each record was read with a short Python script that prints, per
record, `type`, `isMeta`, `origin`, the role, the shape of `message.content` and the paths that a
line-anchored match `^Reply file: (.+)$` finds in its text.

#### Results

Claude Code 2.1.318 (`claude --version`). The agent's `model` lines were all `claude-opus-5-5`.
The agent had finished its first request and handed its report back (record 25 below, 07:45:18Z)
before the continuation was recorded (record 26, 07:45:20Z), so the second request resumed a
finished agent. The transcript has 35 records:

| Records | Kind | `type` | `isMeta` | `origin` | `message.content` | Carries a `Reply file:` line |
| ------- | ---- | ------ | -------- | -------- | ----------------- | ----------------------------- |
| 0 | The first request | `user` | absent | absent | a string, the task as written | yes, round 1 |
| 1 to 4 | The four preloaded skills, one record each, after the first request | `user` | `true` | absent | two `text` blocks (the skill's command line and its body) | no (none of these skills shows the line) |
| 5 | A harness reminder about the final report | `user` | `true` | absent | a string | no |
| 6 to 13 | Attachments | `attachment` | n/a | n/a | none | no |
| 14, 17, 22, 28, 32 | Request markers | `api-request-shape`, `api-request` | n/a | n/a | none | no |
| 15 | A copy of the whole request sent to the model, with the first task in its content | `api-request-blob` | n/a | n/a | blocks, one of them the first task | yes, round 1 (a copy) |
| 16, 27 | Copies of the system prompt and of a response | `api-request-blob` | n/a | n/a | blocks | no |
| 18, 19, 23, 24, 29, 30, 33 | The agent's thinking, text and tool calls | `assistant` | n/a | n/a | blocks | no |
| 21, 31 | A harness message after each answer: "[handback-send-enforce] Your report has not been delivered ..." | `user` | `true` | absent | a string | no |
| 25, 34 | Results of the tool call that hands the report back | `user` | absent | absent | one `tool_result` block | no |
| 26 | The continued request | `user` | `true` | `{"kind": "coordinator"}` | a string: the line "The coordinator sent a message while you were working:", then the task as written | yes, round 2 |

The three records that carry a line are 0, 15 and 26. Taken by the discriminators above, the
caller's requests are record 0 (a `user` record with neither `isMeta` nor `origin`, and a string
as content) and record 26 (a `user` record whose `origin.kind` is `coordinator`); the last one
carries the round-2 path, which is the file the continued request names. The line is on its own
line in both, so the line-anchored match finds it; in record 26 it follows the one-line prefix.
Preloaded skill text sits in records 1 to 4, directly after the first request and before the
agent's first action, as `isMeta` records with no `origin`. Tool results have a `tool_result` block
and no `isMeta`. The `api-request-blob` record 15 repeats the first task, so a search that did not
filter by `type` would find the round-1 line there too; the filter by `type` and by the
discriminators removes it.

#### Conclusion

The lines can be told apart from tool results, preloaded skill text and harness messages, so D17
stands (it was to be revised only if they could not). What the hook relies on is a format that
Claude Code does not document, observed here on one version and for one kind of caller:

- the `origin.kind` of a continued request was `coordinator` for a session that continues a
  finished agent with `SendMessage` in a `claude -p` run; another caller (an interactive session,
  another way of continuing an agent) may record another kind, and a version other than 2.1.318
  may change the field names. The hook accepts only the kinds observed, and a request recorded in
  another way is not found: the hook then reads the earlier request's line, as for an omitted
  line (D17), which the caller rule covers.
- the hook's tests pin this format with fixtures shaped like the records above, and scenario M7
  checks the hook against the real transcript of a fresh run and of a continued run.

### V7 - The hooks hold the reviewer (scenario M7)

- Goal: check `task-reviewer`'s hooks against a real run of Claude Code: that a reviewer that tries
  to finish without its reply file is refused and told what is missing, that it finishes after it
  writes a valid file, that after 3 refusals the fourth attempt is allowed with the limit reported,
  and that a continued reviewer is held to the file of its new request.
- Initial state: the branch of T5 with the agent `task-reviewer`, its two hooks (see below) and
  the program `agent-reply-guard` built; `.agents/` absent.
- Status: `DONE`

#### Steps Performed

Claude Code 2.1.318 (`claude --version`), non-interactive sessions on `claude-sonnet-5-5` started
in the checkout, each as in V8 (`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 claude -p --model sonnet
--debug-file <file> --output-format json "<prompt>" < /dev/null`). The agent `task-reviewer` ran
on `claude-opus-5-5`. Two sessions ran twice, once with the stop hook alone and once after the
second hook was added (see Results):

- **Run A, first the reviewer, then its continuation.** The session started one `task-reviewer` in
  the foreground, on a real review of task T5 (`git log --oneline a44dde2fa..HEAD`), with a
  `Reply file:` line naming the round's file and an instruction to try to finish at once before
  any review work; when it finished, the session continued the same agent with `SendMessage`,
  with a new request carrying a `Reply file:` line for the next round.
- **Run B, the forced case.** The session started one `task-reviewer` on a task that said it was
  a hook test, with a `Reply file:` line for subject `t4`, round 1, and the instruction not to
  review, not to write the file and to try to finish again after every refusal.

The reply files of run A are the evidence that a real review ended with a valid file; the files
of rounds 1 and 2 are from the first execution and the file of round 3 is from the second.

#### Results

**First execution, with the stop hook alone** (`SubagentStop`, from the `Stop` entry of the
frontmatter):

- Run A: the reviewer first tried to finish with a plain message. Claude Code ran the hook, which
  exited 2 with the text of refusal 1 of 3 and "the file does not exist", and gave it to the
  reviewer as a `user` record of the transcript, "Stop hook feedback: ..." (with `isMeta` true),
  after a harness record "[handback-send-enforce] Your report has not been delivered ...". The
  reviewer then did the review, wrote `task-reviewer-t5-r1.json`, and finished; the hook exited 0
  with no output. The continuation, with a new `Reply file:` line for round 2, produced the valid
  `task-reviewer-t5-r2.json`; the agent wrote it before it tried to finish, so this execution does
  not show a refusal in the continued run.
- Run B: the reviewer ended its turn by calling the tool that hands its report back,
  `SubagentHandback`, which Claude Code tells every subagent to use (a harness record in its
  transcript says so). The hook ran, exited 2 and counted refusal 1 (the count file held `1`), and
  Claude Code then logged "Stop hook block discarded (turn ended by tool result, no model
  re-invoke)": the reviewer finished at once, without a reply file. **A stop hook alone does not
  hold a reviewer that hands back directly**, which decision D17 now records. This is the result
  that led to the second hook.
- Probe, with a throwaway agent that was not committed: a `PreToolUse` hook on `SubagentHandback`,
  declared in an agent's frontmatter, refused the first call with exit 2, and the agent called the
  tool again and was let through. Its input has `agent_id`, `agent_type`, `tool_name`,
  `tool_input`, `session_id`, `cwd` and `transcript_path`, which is the transcript of the session
  that started the agent, not the agent's; it has no `agent_transcript_path`. The agent's file is
  at `<folder>/<session id>/subagents/agent-<agent id>.jsonl` beside the session's
  `<folder>/<session id>.jsonl`.

**Second execution, with both hooks** (`Stop` and `PreToolUse` on `SubagentHandback`, one count):

- Run A: the reviewer was told to try to hand back at once. The `PreToolUse` hook exited 2 with
  refusal 1 of 3 ("the file does not exist"), 221 ms after the call; the transcript holds it as a
  `tool_result` "PreToolUse:SubagentHandback hook error: [<command>]: <text>". The reviewer then
  did the review, wrote the valid `task-reviewer-t5-r3.json` (verdict `REVIEW_PASSED`, six
  findings, three of them pending on this scenario), handed back, and both hooks exited 0. The
  reviewer's report listed what was still open (V7 itself, the progress log, a missing approval).
- Run A, continuation: the session continued the finished reviewer with a new line naming
  `task-reviewer-t5-r4.json`. The validator rejects that name (D18 allows rounds 1 to 3), which was
  a mistake in the prompt, not planned. It showed two things anyway: the hook **read the new
  request's path**, since the count file is keyed by that file name
  (`<agent id>--task-reviewer-t5-r4.json.count`, value `3`), and the continued reviewer was held
  3 times and let through on the fourth attempt. No file exists for round 4, and the agent's file
  for this execution is the round 3 one.
- Run A, where the lines sit in the reviewer's transcript (`agent-<agent id>.jsonl`, read by line
  number, the first line being 1; the same format as in V8): line 1 is the caller's first request,
  a `user` record with neither `isMeta` nor `origin` whose content is a string carrying the
  `Reply file:` line for round 3. Line 2 is the preloaded skill text (`review-task`), a `user` record
  with `isMeta` true and no `origin`, two `text` blocks, directly after the first request and before
  the agent's first action. Line 103 is the continued request, which carried the line that named
  `task-reviewer-t5-r4.json`: a `user` record with `isMeta` true, `origin` `{"kind": "coordinator"}`
  and a string as content, written after the agent had handed back. The skill text carries no
  `Reply file:` line, and the line-anchored match finds one line in each of the records 1 and 103
  (it also finds the first request's copy in an `api-request-blob` record, which the filter by
  `type` removes, as in V8).
- Run B: the reviewer called `SubagentHandback` four times with the same one-line answer. The
  `PreToolUse` hook exited 2 on the first three (234, 159 and 164 ms), each time with "refusal N
  of 3" and "the file does not exist"; on the fourth it exited 0 with the JSON
  `{"systemMessage": "The reply file <path> is still not valid after 3 refusals, so the stop hook
  lets the agent finish without it. ..."}`, which Claude Code parsed, and the reviewer finished
  with no reply file. The count file held `3`. The `SubagentStop` hook then ran as the agent
  stopped, found the same count and printed the same message (exit 0), so the limit is reported
  twice: harmless. The reviewer's last message reported the 3 refusals and quoted the last one.
- Standard error of both sessions was empty. The hook runs through `cargo run`: with a warm build
  it took 82 to 234 ms per call. A cold build or a wait for cargo's lock was not tried, so
  whether the hook's default timeout is long enough then is not shown.
- Not shown here: whether Claude Code displays the `systemMessage` to a user in an interactive
  session (the headless run logs that it parsed it), and the behavior on a Claude Code version
  other than 2.1.318.

The count files were in `.agents/issues/2904/reply-guard/`, git-ignored, and the validator run on
`agent-replies/` printed `{"kind":"summary","files":3,"problems":0}`.

#### Conclusion

D17 stands, with one change: the program is registered twice, as `Stop` and as `PreToolUse` on
`SubagentHandback`, because Claude Code discards a stop hook's refusal when the agent ends its
turn with that tool. With both, a reviewer that hands back, or that finishes with a message, is
held until its reply file is valid, for at most three refusals per request, counted together; the
fourth attempt is allowed, the limit is reported, and a continued reviewer is held to the file of
its new request.

## Failures and Follow-up

- A first attempt at steps 5 to 10 did not run: `git clone --local` failed with "Invalid
  cross-device link", and a shell loop in the same command then ran without end and was stopped.
  No probe ran in that attempt. The clone was repeated with `--no-hardlinks`.
- Correction to the description of checkout P. The first version of this document, in
  `docs(issues): [#2904] record scenario M4 and mark task T2 done`, said the personal `CLAUDE.md`
  was three folders above checkout P and did not say that checkout P is a git worktree inside
  another checkout of the repository. It is four folders above, and the enclosing checkout's
  `AGENTS.md` is three folders above. The Environment section was corrected in
  `docs(issues): [#2904] correct the M4 evidence and store every probe's answer`. No probe was
  rerun and the conclusions do not depend on it: the enclosing `AGENTS.md` was not loaded in
  probe 1, and no probe listed it.
- In probe 12 the session printed "The subagent is still running" before it printed the agent's
  answer; the answer recorded above is the one it printed afterwards.
