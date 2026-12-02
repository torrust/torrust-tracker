---
doc-type: research
status: draft
last-updated-utc: 2026-12-02
semantic-links:
  related-artifacts:
    - docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
    - .github/skills/dev/pr-reviews/wait-for-pr-review/SKILL.md
---

# How Agents Use the Shell: Findings From Session Transcripts

## Status

Draft — data collected on 2026-12-02. Findings only: this document contains no proposals, options
or recommendations. What to do with the findings is decided elsewhere (EPIC #2003 coordination).

## Question

What do the agent sessions run through the `Bash` tool, in particular when they wait for something
to happen, and where do that time, CPU, GitHub API calls and tokens go?

The trigger was one observed hand-rolled loop,
`for i in $(seq 1 50); do s=$(gh-bot pr view <N> ...); [ "$s" != OPEN ] && break; sleep 10; done`,
used although a poller (`wait-for-pr-review`) exists.

## 1. Method

Claude Code stores each session's tool calls in `~/.claude/projects/*/*.jsonl`. For every
`tool_use` of the `Bash` tool the command text, the `run_in_background` flag and the timestamp were
extracted. They were joined by tool-use id to the `tool_result` (its timestamp and size in
characters). Classification is by regular expressions on the command text.

Only aggregates are published here. No transcript text, prompts, tokens or credentials are quoted.

## 2. Dataset and Caveats

| Item                                    | Value                                  |
| --------------------------------------- | -------------------------------------- |
| Period covered (timestamps in the data) | 2026-10-30 to 2026-12-02               |
| Sessions with at least one tool call    | 247 (219 with `Bash`)                  |
| Unique `Bash` calls                     | 33,634 (3,275 with `run_in_background`) |
| Median / maximum `Bash` calls per session | 66 / 2,338                           |
| Total `Bash` result size                | 60.9 million characters                |

Caveats that apply to every number below:

- **Durations are wall-clock between call and result.** They include time spent waiting for a
  permission prompt and, for compound commands, every part of the command. They are not a
  measure of the work itself. A foreground call can detach work (a trailing `&`, or `&` in the
  middle of a command) and return before that work ends; 6 foreground calls end in `&`, and the
  dataset does not show how many detach work elsewhere in the command. For background calls see
  the last caveat below. Single outliers exist (for example `git show` sums to 79 hours although
  its median is 0.2 s).
- **Classification is heuristic.** A command that mixes several tools is counted once, by the first
  rule that matches. Waiting commands longer than 700 characters are not classified as waits.
- **Iteration counts of loops are not recorded**, only the command and its total duration. The
  number of `gh` calls a loop made is therefore not measured.
- **Characters, not tokens.** Result size is a proxy for token use.
- **Only the `Bash` tool and a few others were examined.** Subagent transcripts and non-shell
  tools are mostly out of scope.
- **Background calls** are included in call counts, but their duration is the time until the
  result of the launch, not the time the process ran. Hours reported for background launches therefore exclude the work that continued afterwards.

## 3. What the Agents Run

### 3.1 Tool mix

| Tool         | Calls  | Result characters |
| ------------ | ------ | ----------------- |
| `Bash`       | 33,634 | 60,926,956        |
| `Read`       | 644    | 6,760,978         |
| `Edit`       | 1,049  | 248,815           |
| `Monitor`    | 330    | 117,703           |

`Bash` calls outnumber `Read` and `Edit` calls combined by about 20 to 1.

### 3.2 Bash calls by purpose (first matching rule)

| Purpose                              | Calls | Result chars | Wall-clock hours |
| ------------------------------------ | ----- | ------------ | ---------------- |
| Read a file (`cat`, `sed -n`, `head`, `tail`) | 6,087 | 19,516,134 | 6.1   |
| Other / not classified               | 7,398 | 11,471,313   | 74.3             |
| Search (`grep`, `rg`, `find`, `ls`, `wc`) | 3,248 | 8,082,821 | 2.6             |
| `git` (any subcommand)               | 3,202 | 7,065,810    | 98.8             |
| `gh-bot` / `gh`                      | 3,472 | 5,958,214    | 4.2              |
| `cargo`                              | 3,698 | 3,057,231    | 13.3             |
| Inline `python3`                     | 2,446 | 1,835,901    | 19.1             |
| `git-bot-push`                       | 2,051 | 1,623,151    | 34.4             |
| Sleep / loop waits                   | 902   | 1,206,586    | 11.5             |
| `session-registry`                   | 537   | 570,888      | 0.4              |
| Heredoc file write (`cat > file`)    | 415   | 314,533      | 5.7              |
| `docker` / `podman`                  | 178   | 224,374      | 1.0              |

### 3.3 Output size

- Median result: 547 characters. 90th percentile: 4,920. 99th percentile: 16,785.
- The largest 10% of results hold 54% of all characters; the largest 1% hold 12%.
- Reading files through the shell is the largest single source of characters (about 19.5 million,
  32% of the total).

### 3.4 File editing through the shell

- 4,892 calls read a file and write it back from inline Python (`open(...).write`, `write_text`).
- 1,820 calls use `sed -i`.
- 1,563 calls write files with a heredoc (`cat > file <<EOF` or `tee`).
- Against that, `Edit` was called 1,049 times and `Write` 488 times.

### 3.5 Command shape

- 5,693 calls (17%) start with `cd <dir>`.
- `gh-bot api` is the most used GitHub entry point (9,661 mentions in 33,634 calls). Of the calls
  that use it, 4,744 of 5,524 (86%) pass `--jq`.
- Most used `gh-bot api` areas: `pulls` (5,044), `graphql` (2,272), `issues` (1,128),
  `actions` (428).
- Other `gh-bot` subcommands: `pr view` 2,206, `pr checks` 773, `issue view` 438, `pr create` 431,
  `pr edit` 284, `run list` 143, `run view` 118.

## 4. Waiting

### 4.1 Overview

About 3,100 calls wait for something. Rows for hand-rolled waits match loop or `sleep` commands
shorter than 700 characters.

| Waiting on                                  | Calls | Hours | Result chars | Background | Foreground > 60 s |
| ------------------------------------------- | ----- | ----- | ------------ | ---------- | ----------------- |
| `wait-for-pr-review` poller (launches) | 1,918 | 1.7 | 1,143,293    | 1,747      | 6                 |
| Local file or process (`.done`/`.log` file, `pgrep`, `kill -0`) | 581 | 9.5 | 400,731 | 91 | 134 |
| Other loops                                 | 188   | 1.4   | 232,603      | 9          | 20                |
| PR state (`pr view`, `pulls/N`)             | 90    | 1.5   | 62,054       | 10         | 23                |
| CI state (`pr checks`, `check-runs`, runs)  | 84    | 1.0   | 46,267       | 30         | 7                 |
| Remote branch (`git ls-remote`)             | 47    | 1.7   | 25,058       | 6          | 29                |

### 4.2 The poller

- `wait-for-pr-review` was launched 1,918 times from 107 sessions; 1,747 launches (91%) were in the
  background.
- 1,646 launches pass `--gh-command`; 512 pass `--reviewer`; 113 pass `--poll-interval-seconds`.
  The default interval is 120 s.
- The poller watches reviews, comments and head changes of a pull request. The skill describes
  no mode for "pull request merged or closed", "checks finished" or "branch reached a commit".

### 4.3 Hand-rolled waits on GitHub state

- 221 hand-rolled loops wait for a PR state change (90), CI (84) or a remote branch head (47).
  The categories are exclusive (each loop is counted once, by the first rule that matches). Of the
  221, 201 call `gh-bot` or `git ls-remote` directly; they ran in 67 sessions.
- `gh-bot pr checks --watch` appears in 47 of the 773 `pr checks` calls.
- Across all 715 hand-rolled loops that carry a `sleep N`, the interval is distributed as:

| Sleep (s) | Loops | Sleep (s) | Loops |
| --------- | ----- | --------- | ----- |
| 0–1       | 135   | 15–20     | 88    |
| 2–5       | 224   | 25–60     | 97    |
| 6–10      | 101   | 90 or more | 70   |

  460 of the 715 (64%) use 10 s or less. Each iteration of a GitHub loop is a full `gh-bot`
  process (token read, login check, then `gh`).

- 174 commands start with a plain `sleep N` followed by a check; their sleeps add up to 10,728 s
  (about 3 hours).

### 4.4 Waiting on local work

- 2,713 background launches of `cargo` or `git-bot-push` were recorded. In 381 of them (14%), one
  of the next three `Bash` calls was a foreground `sleep`, `until` or `pgrep` poll on the launched
  process or its log.
- `git-bot-push` ran 2,051 times: 1,081 in the background and 970 in the foreground. The
  foreground median is 124 s and the 90th percentile 245 s; 646 of those calls took more than
  60 s. Their total is 33.7 hours.
- Foreground `cargo` calls: 2,066, median 4.6 s, 90th percentile 46 s, total 11.9 hours.
- Foreground wait loops (`sleep`, `until`, `while`): 870 calls, 14.3 hours, 213 of them over
  60 s.

### 4.5 Waiting and tokens

All waiting commands together return about 2 million characters, about 3% of the `Bash` total.
Waiting costs wall-clock time and process or API calls; it is not where most characters go (see
section 3.3).

## 5. Other Observations

- Compound `git add … && git commit …` commands take a median of about 36 s (616 `git add` calls
  with a 90th percentile of 77 s) and `git commit` about 33 s, consistent with git hooks running
  inside the call. The hook content was not examined.
- `git fetch` (471 calls) and `git status` (515 calls) return 1.3 and 0.8 million characters.
- `Monitor` was called 330 times against 1,918 poller launches and 581 local-file waits.
- Per-day `Bash` volume ranges from about 360 to 2,660 calls on active days.

## 6. Cross-References

Open or recent issues that touch the behaviors above (named here only as pointers; their specs
were not compared line by line):

- #2581 — the poller (`wait-for-pr-review`).
- #2976 — poller reports workflow runs waiting for approval.
- #2977 — poller deadline and hand-over report.
- #2979 — freeing build and worktree resources.
- #2981 — maintainer tools.
- #3073 — review friction register.

## 7. Limits and Open Points

- The data does not show why an agent chose a loop over the poller. Agents may not have known the
  poller's scope, or it may not cover the case (section 4.2). The transcripts were not read for
  intent.
- CPU use of the loops was not measured, and neither was the number of API calls they made or the
  rate-limit headroom.
- Sessions of subagents, other machines and the bot VM are not in the data.
- The extraction scripts were run ad hoc and are not part of the repository.
