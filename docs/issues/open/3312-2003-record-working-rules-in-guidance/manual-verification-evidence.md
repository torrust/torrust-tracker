---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md
last-updated-utc: "2026-12-23 09:05"
---

# Manual Verification Evidence

## Purpose

Evidence for the manual scenarios of the [specification](ISSUE.md). Each implementation pull request adds the part of its group.

## How AC1 is read

AC1 asks for each rule in the passages that its row or its group heading says to change. A supporting file, such as `.github/labels.json` for B3, gets its change but states no rule, so AC1 is checked in the skills that the row names.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-23 09:05
- Artifact under test: `AGENTS.md` at the commit `docs(agents): [#3312] put bugs first and the right design over the quick one`, on `develop` at `e35aab53a`
- Operating system / environment: Linux, `git grep` on the tracked files
- Prerequisites and setup performed: none

## Verification Processes

### V1 - Find each rule from its document (M1)

- Goal: each rule is stated as AC1 says, and nothing near it says the opposite.
- Initial state: the two policies of group A are in `AGENTS.md`. Groups B and C are not implemented.
- Status: `IN_PROGRESS` (group A done)

#### Group A: steps performed

1. Read the section "Engineering Policies" of `AGENTS.md` in full.
2. Searched the instructions, skills, agents and templates for text about the same subjects. The output shows the file and line of each match; each matching passage was read.

```console
$ git grep -nE '^1[01]\. \*\*' -- AGENTS.md
AGENTS.md:140:10. **Bugs and security fixes first**: when you order work, including the sub-issues of an EPIC, a
AGENTS.md:143:11. **The right design over the quick one**: recommend the option that leaves the repository in the
```

```console
$ git grep -nEi '(bugs?|security).{0,60}(first|before|priority)|priority.{0,60}(bug|security)' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | cut -d: -f1,2
.claude/skills/create-issue/SKILL.md:220
.claude/skills/implement-task/SKILL.md:55
.claude/skills/triage-github-security-findings/SKILL.md:49
.claude/skills/triage-github-security-findings/SKILL.md:56
.claude/skills/triage-github-security-findings/SKILL.md:61
AGENTS.md:140
AGENTS.md:141
```

```console
$ git grep -nEi '\beffort\b|quick(est|er)? (fix|option)|smallest (fix|change|option)|minimal (fix|change)' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/src/' | cut -d: -f1,2
.claude/skills/create-refactor-plan/SKILL.md:3
.claude/skills/create-refactor-plan/SKILL.md:34
.claude/skills/create-refactor-plan/SKILL.md:65
.claude/skills/create-refactor-plan/SKILL.md:73
.claude/skills/create-refactor-plan/SKILL.md:85
.claude/skills/create-refactor-plan/SKILL.md:105
.claude/skills/create-refactor-plan/SKILL.md:108
.claude/skills/create-refactor-plan/SKILL.md:157
.claude/skills/triage-github-security-findings/SKILL.md:42
.claude/skills/update-dependencies/SKILL.md:213
AGENTS.md:144
docs/templates/REFACTOR-PLAN.md:29
docs/templates/REFACTOR-PLAN.md:30
docs/templates/REFACTOR-PLAN.md:32
docs/templates/REFACTOR-PLAN.md:46
docs/templates/REFACTOR-PLAN.md:60
docs/templates/REFACTOR-PLAN.md:66
```

```console
$ git grep -nE 'ACK' -- AGENTS.md .claude/skills/merge-pull-request/SKILL.md .claude/skills/process-pr-review/SKILL.md .claude/skills/open-pull-request/SKILL.md | cut -d: -f1,2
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
.claude/skills/process-pr-review/SKILL.md:137
.claude/skills/process-pr-review/SKILL.md:138
.claude/skills/process-pr-review/SKILL.md:139
.claude/skills/process-pr-review/SKILL.md:140
AGENTS.md:138
AGENTS.md:146
```

#### Group A: result

- A1 is policy 10. A2 and A3 are policy 11. Policies 1 to 9 keep their numbers.
- A1: no result gives another order of work. `triage-github-security-findings` sets the priority of a security finding by impact. That orders findings among themselves and does not put other work before them.
- A2: `create-refactor-plan` and its template order the items of a plan by impact and then effort. They do not choose a smaller design. `update-dependencies` moves a large rework to its own issue and pull request, which is the split that policy 11 asks for.
- A3: `merge-pull-request` and `process-pr-review` already say that an `ACK` names one commit and that an audit commit is not held back to protect an `ACK`. Policy 11 agrees.

### V2 - Run the `ACK` check of C4 (M2)

- Goal: the documented command lists each `ACK` with its author and commit, from comments and review bodies.
- Status: `TODO` (group C)
