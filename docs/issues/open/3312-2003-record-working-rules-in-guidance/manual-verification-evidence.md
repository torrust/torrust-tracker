---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md
last-updated-utc: "2026-12-23 18:21"
---

# Manual Verification Evidence

## Purpose

Evidence for the manual scenarios of the [specification](ISSUE.md). Each implementation pull request adds the part of its group.

## How AC1 is read

AC1 asks for each rule in the passages that its row or its group heading says to change. A supporting file, such as `.github/labels.json` for B3, gets its change but states no rule, so AC1 is checked in the skills that the row names.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-23 16:48
- Artifact under test: `AGENTS.md` at the commit `docs(agents): [#3312] build policy 11 on the right-option principle`, on `develop` at `a6c2f4374`
- Operating system / environment: Linux, `git grep` on the tracked files
- Prerequisites and setup performed: none

## Verification Processes

### V1 - Find each rule from its document (M1)

- Goal: each rule is stated as AC1 says, and nothing near it says the opposite.
- Initial state: the two policies of group A are in `AGENTS.md`. Groups B and C are not implemented.
- Status: `IN_PROGRESS` (group A done)

#### Group A: steps performed

1. Read the sections "Collaboration Principles" and "Engineering Policies" of `AGENTS.md` in full.
2. Searched the instructions, skills, agents and templates for text about the same subjects. The first searches, on the first wording, missed `fix-bug`, `implement-task` and some `ACK` passages, as da2ce7's review 6476853628 of #3343 found. The searches below are wider. They ran again on the present wording, after the rebase that brought in the principle of #3300. The output shows the file and line of each match; each matching passage was read.

```console
$ git grep -nE '^1[01]\. \*\*|^- Choose the right option' -- AGENTS.md
AGENTS.md:84:- Choose the right option before the fast one. First decide which option leaves the repository
AGENTS.md:146:10. **Bugs and security fixes first**: when you order work, including the sub-issues of an EPIC, a
AGENTS.md:150:11. **The right design over the quick one**: the Collaboration Principles above say to choose the
```

```console
$ git grep -nEi '(bugs?|security).{0,60}(first|before|priority)|priority.{0,60}(bug|security)|overlap|same files' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/create-issue/SKILL.md:114
.claude/skills/create-issue/SKILL.md:220
.claude/skills/implement-task/SKILL.md:55
.claude/skills/triage-github-security-findings/SKILL.md:49
.claude/skills/triage-github-security-findings/SKILL.md:56
.claude/skills/triage-github-security-findings/SKILL.md:61
.claude/skills/wait-for-pr-review/SKILL.md:234
AGENTS.md:146
AGENTS.md:147
AGENTS.md:148
AGENTS.md:149
```

```console
$ git grep -nEi '\beffort\b|right option|urgent|urgency|quick(est|er)? (fix|option)|\bsmallest\b|\bsimplest\b|minimal (fix|change|code)|scope creep' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/agents/implementer.md:16
.claude/skills/create-issue/SKILL.md:223
.claude/skills/create-refactor-plan/SKILL.md:3
.claude/skills/create-refactor-plan/SKILL.md:34
.claude/skills/create-refactor-plan/SKILL.md:65
.claude/skills/create-refactor-plan/SKILL.md:73
.claude/skills/create-refactor-plan/SKILL.md:85
.claude/skills/create-refactor-plan/SKILL.md:105
.claude/skills/create-refactor-plan/SKILL.md:108
.claude/skills/create-refactor-plan/SKILL.md:157
.claude/skills/fix-bug/SKILL.md:38
.claude/skills/fix-bug/SKILL.md:48
.claude/skills/fix-bug/SKILL.md:75
.claude/skills/implement-task/SKILL.md:37
.claude/skills/implement-task/SKILL.md:40
.claude/skills/implement-task/SKILL.md:69
.claude/skills/review-task/SKILL.md:51
.claude/skills/triage-github-security-findings/SKILL.md:42
.claude/skills/triage-github-security-findings/SKILL.md:62
.claude/skills/update-dependencies/SKILL.md:213
AGENTS.md:84
AGENTS.md:88
AGENTS.md:151
AGENTS.md:152
docs/templates/ISSUE.md:90
docs/templates/REFACTOR-PLAN.md:29
docs/templates/REFACTOR-PLAN.md:30
docs/templates/REFACTOR-PLAN.md:32
docs/templates/REFACTOR-PLAN.md:46
docs/templates/REFACTOR-PLAN.md:60
docs/templates/REFACTOR-PLAN.md:66
```

```console
$ git grep -nE '\bACK' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/agents/orchestrator.md:91
.claude/skills/merge-pull-request/SKILL.md:57
.claude/skills/merge-pull-request/SKILL.md:69
.claude/skills/merge-pull-request/SKILL.md:71
.claude/skills/merge-pull-request/SKILL.md:72
.claude/skills/merge-pull-request/SKILL.md:78
.claude/skills/merge-pull-request/SKILL.md:80
.claude/skills/merge-pull-request/SKILL.md:82
.claude/skills/merge-pull-request/SKILL.md:83
.claude/skills/merge-pull-request/SKILL.md:85
.claude/skills/merge-pull-request/SKILL.md:86
.claude/skills/merge-pull-request/SKILL.md:98
.claude/skills/merge-pull-request/SKILL.md:208
.claude/skills/open-pull-request/SKILL.md:299
.claude/skills/open-pull-request/SKILL.md:300
.claude/skills/process-pr-review/SKILL.md:137
.claude/skills/process-pr-review/SKILL.md:138
.claude/skills/process-pr-review/SKILL.md:139
.claude/skills/process-pr-review/SKILL.md:140
.claude/skills/review-pr/SKILL.md:183
.claude/skills/review-pr/SKILL.md:184
.claude/skills/review-pr/SKILL.md:185
.claude/skills/review-pr/SKILL.md:186
.claude/skills/wait-for-pr-review/SKILL.md:113
.claude/skills/wait-for-pr-review/SKILL.md:205
.claude/skills/wait-for-pr-review/SKILL.md:208
.claude/skills/wait-for-pr-review/SKILL.md:209
.claude/skills/wait-for-pr-review/SKILL.md:211
AGENTS.md:85
AGENTS.md:144
AGENTS.md:155
docs/agents/orchestration.md:193
```

#### Group A: result

- A1 is policy 10. A2 is policy 11. A3 is the principle of #3300 and the last sentence of policy 11. Policies 1 to 9 keep their numbers.
- A1: policy 10 asks the maintainer when a known bug concerns the files and has no fix in progress, or when the overlap is unclear. No result gives another order of work. `triage-github-security-findings` sets the priority of a security finding by impact. That orders findings among themselves and does not put other work before them.
- A2, design: `create-refactor-plan` and its template order the items of a plan by impact and then effort. They do not choose a smaller design. `update-dependencies` moves a large rework to its own issue and pull request, which is the split that policy 11 asks for.
- A2, size of a change: `fix-bug` asks for "the smallest production change that addresses the root cause", and `implement-task` and `review-task` reject scope creep. These set how much one change holds once the design is chosen. Policy 11 is about which design to recommend, and a change that does not address the root cause meets neither.
- A2 and A3, the principle "Choose the right option before the fast one" (#3300): it holds the rule on CI runs, another `ACK`, agent work and urgency. Policy 11 points to it. It does not repeat the rules on CI runs, another `ACK` and urgency. It applies the one on effort to a design, and adds that the maintainer chooses. It also adds the measure of a design, the split into an EPIC and the word about a stale `ACK`. Both say to recommend the better option when only effort speaks against it.
- A3: `merge-pull-request`, `process-pr-review` and `review-pr` say that an `ACK` names one commit, and `process-pr-review` asks to tell the maintainer that a new one is needed. Policy 11 agrees.

### V2 - Run the `ACK` check of C4 (M2)

- Goal: the documented command lists each `ACK` with its author and commit, from comments and review bodies.
- Status: `TODO` (group C)
