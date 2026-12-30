---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3312-2003-record-working-rules-in-guidance/ISSUE.md
last-updated-utc: "2026-12-29 09:32"
---

# Manual Verification Evidence

## Purpose

Evidence for the manual scenarios of the [specification](ISSUE.md). Each implementation pull request adds the part of its group.

## How AC1 is read

AC1 asks for each rule in the passages that its row or its group heading says to change. A supporting file, such as `docs/issues/drafts/README.md` for B2, gets its change but states no rule, so AC1 is checked in the skills that the row names.

## Environment and Prerequisites

These values are those of group A. Group B gives its own in its section.

- Date and time (UTC): 2026-12-23 16:48
- Artifact under test: `AGENTS.md` at the commit `docs(agents): [#3312] build policy 11 on the right-option principle`, on `develop` at `a6c2f4374`
- Operating system / environment: Linux, `git grep` on the tracked files
- Prerequisites and setup performed: none

## Research: how an issue type is set (T2)

- **Types offered**: `Task`, `Bug` and `Feature`, all enabled, read with the GraphQL field `issueTypes` of the repository. There is no type for an EPIC.
- **REST field**: `type`, on `POST /repos/{owner}/{repo}/issues` and on `PATCH /repos/{owner}/{repo}/issues/{number}`. The [REST documentation](https://docs.github.com/en/rest/issues/issues#create-an-issue), read on 2026-12-23, says that only users with push access can set the type and the labels of a new issue, and that both are silently dropped otherwise.
- **`gh`**: `gh issue create` and `gh issue edit` of version 2.76.2 have no option for the type, so `create-issue` uses `gh api`.
- **Account without push access**: #3312 was created with `"type": "Task"` by an account with the `READ` permission. GitHub answered without an error and left the type empty. The maintainer then set it with a `PATCH` and `type=Task`.
- **Output of the new command**: its `--jq` filter was run on two existing issues, because a test issue would be public. The `POST` call of the skill has not been run in this form.

```console
$ gh api repos/torrust/torrust-tracker/issues/3312 --jq '"#\(.number) type: \(.type.name // "none"), labels: \([.labels[].name] | join(", "))"'
#3312 type: Task, labels:
$ gh api repos/torrust/torrust-tracker/issues/2912 --jq '"#\(.number) type: \(.type.name // "none"), labels: \([.labels[].name] | join(", "))"'
#2912 type: none, labels: EPIC
```

## Verification Processes

### V1 - Find each rule from its document (M1)

- Goal: each rule is stated as AC1 says, and nothing near it says the opposite.
- Initial state: each group is checked after its own edits.
- Status: `DONE`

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

#### Group B: steps performed

Date and time (UTC): 2026-12-28 10:39, after the fixes for da2ce7's post-merge review 6514393413 of #3349, which pull request #3373 holds. Artifact under test: the tree at the commit `docs(skills): [#3312] do not ask a spec-only branch for a specification in open`, on `develop` at `315649381`. The searches now cover `docs/security/` too, and a fifth one looks for documents that ask only for an approved specification.

1. Read `create-issue`, `docs/templates/ISSUE.md` and `docs/templates/EPIC.md` in full, and in `open-pull-request`, the two security skills, `cleanup-completed-issues`, `reopen-issue`, `create-feature-branch`, `review-pr` and `implement-task` the passages that change and the ones around them.
2. Searched the instructions, skills, agents and templates for text about the same subjects, after the edits. The output shows the file and line of each match; each matching line was read.

```console
$ git grep -nEi 'spec-only|spec-first|really simple' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents docs/security | grep -v '/tool/' | cut -d: -f1,2
.claude/agents/orchestrator.md:44
.claude/agents/orchestrator.md:61
.claude/skills/create-feature-branch/SKILL.md:27
.claude/skills/create-feature-branch/SKILL.md:80
.claude/skills/create-feature-branch/SKILL.md:93
.claude/skills/create-issue/SKILL.md:42
.claude/skills/create-issue/SKILL.md:55
.claude/skills/create-issue/SKILL.md:59
.claude/skills/create-issue/SKILL.md:61
.claude/skills/create-issue/SKILL.md:63
.claude/skills/create-issue/SKILL.md:64
.claude/skills/create-issue/SKILL.md:67
.claude/skills/create-issue/SKILL.md:72
.claude/skills/create-issue/SKILL.md:77
.claude/skills/create-issue/SKILL.md:95
.claude/skills/create-issue/SKILL.md:121
.claude/skills/create-issue/SKILL.md:271
.claude/skills/create-issue/SKILL.md:349
.claude/skills/create-issue/SKILL.md:351
.claude/skills/create-issue/SKILL.md:353
.claude/skills/create-issue/SKILL.md:356
.claude/skills/create-issue/SKILL.md:358
.claude/skills/create-issue/SKILL.md:411
.claude/skills/create-issue/SKILL.md:417
.claude/skills/create-issue/SKILL.md:425
.claude/skills/create-issue/SKILL.md:430
.claude/skills/create-issue/SKILL.md:435
.claude/skills/implement-task/SKILL.md:28
.claude/skills/open-pull-request/SKILL.md:205
.claude/skills/open-pull-request/SKILL.md:213
.claude/skills/open-pull-request/SKILL.md:214
.claude/skills/open-pull-request/SKILL.md:267
.claude/skills/open-pull-request/SKILL.md:330
.claude/skills/review-pr/SKILL.md:42
.claude/skills/triage-github-security-findings/SKILL.md:58
AGENTS.md:196
docs/agents/orchestration.md:135
docs/templates/ISSUE.md:139
```

```console
$ git grep -nEi 'gh issue create|issue type|--label|`(security|bug|EPIC)`' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents docs/security | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/catalog-security-vulnerabilities/SKILL.md:77
.claude/skills/create-issue/SKILL.md:21
.claude/skills/create-issue/SKILL.md:25
.claude/skills/create-issue/SKILL.md:26
.claude/skills/create-issue/SKILL.md:27
.claude/skills/create-issue/SKILL.md:28
.claude/skills/create-issue/SKILL.md:30
.claude/skills/create-issue/SKILL.md:31
.claude/skills/create-issue/SKILL.md:36
.claude/skills/create-issue/SKILL.md:50
.claude/skills/create-issue/SKILL.md:104
.claude/skills/create-issue/SKILL.md:174
.claude/skills/create-issue/SKILL.md:182
.claude/skills/create-issue/SKILL.md:325
.claude/skills/fix-bug/SKILL.md:21
.claude/skills/fix-bug/SKILL.md:22
.claude/skills/process-pr-review/SKILL.md:109
.claude/skills/process-pr-review/SKILL.md:343
.claude/skills/triage-github-security-findings/SKILL.md:61
docs/security/public-scanner-findings.md:129
docs/templates/ISSUE.md:75
docs/templates/PR-REVIEW-TEMPLATE.md:40
```

```console
$ git grep -nEi 'fully resolve|closing keyword' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents docs/security | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/create-issue/SKILL.md:78
.claude/skills/create-issue/SKILL.md:432
.claude/skills/open-pull-request/SKILL.md:209
.claude/skills/open-pull-request/SKILL.md:227
.claude/skills/open-pull-request/SKILL.md:271
.claude/skills/process-pr-review/SKILL.md:247
.claude/skills/reopen-issue/SKILL.md:141
.claude/skills/review-pr/SKILL.md:43
.claude/skills/review-pr/SKILL.md:44
```

```console
$ git grep -nEi 'append-only|date -u|current (date|time)|last-updated-utc' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents docs/security | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/cleanup-completed-issues/SKILL.md:187
.claude/skills/cleanup-completed-issues/SKILL.md:193
.claude/skills/cleanup-completed-issues/SKILL.md:194
.claude/skills/cleanup-completed-issues/SKILL.md:221
.claude/skills/cleanup-completed-issues/SKILL.md:257
.claude/skills/cleanup-completed-issues/SKILL.md:263
.claude/skills/cleanup-completed-issues/SKILL.md:300
.claude/skills/create-adr/SKILL.md:18
.claude/skills/create-adr/SKILL.md:59
.claude/skills/create-adr/SKILL.md:120
.claude/skills/create-adr/SKILL.md:130
.claude/skills/create-adr/SKILL.md:216
.claude/skills/create-issue/SKILL.md:182
.claude/skills/process-pr-review/SKILL.md:234
.claude/skills/reopen-issue/SKILL.md:88
.claude/skills/reopen-issue/SKILL.md:89
.claude/skills/review-pr/SKILL.md:116
.claude/skills/review-task/SKILL.md:145
.claude/skills/write-unit-test/SKILL.md:420
.claude/skills/write-unit-test/SKILL.md:470
docs/templates/ADR.md:41
docs/templates/EPIC.md:9
docs/templates/EPIC.md:97
docs/templates/EPIC.md:104
docs/templates/EPIC.md:106
docs/templates/ISSUE.md:12
docs/templates/ISSUE.md:158
docs/templates/ISSUE.md:165
docs/templates/ISSUE.md:167
docs/templates/MANUAL-VERIFICATION-EVIDENCE.md:4
docs/templates/MANUAL-VERIFICATION-EVIDENCE.md:53
docs/templates/README.md:21
docs/templates/REFACTOR-PLAN.md:6
```

```console
$ git grep -nEi 'specification (is )?approved|approved (issue )?spec|has approved the issue' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents docs/security | grep -v '/tool/' | cut -d: -f1,2
.claude/agents/implementer.md:3
.claude/agents/implementer.md:15
.claude/agents/orchestrator.md:3
.claude/agents/orchestrator.md:37
.claude/skills/README.md:71
.claude/skills/implement-task/SKILL.md:3
.claude/skills/implement-task/SKILL.md:21
docs/agents/orchestration.md:135
```

#### Group B: result

- B1: the default and its exception are in the Workflow Overview of `create-issue`, in "Decide the Spec-Only PR and Name the Branch", in Step 6 (no longer called optional) and in the checkpoint of `docs/templates/ISSUE.md`. `implement-task` says that the merged specification comes first and that a merged draft without an issue is not enough. The three exceptions are in the Workflow Overview of `create-issue`: a really simple task, an urgent security patch, and a vulnerability that is not public yet, whose specification `docs/security/vulnerability-remediation.md` keeps on a local branch. The `orchestrator` and `implementer` agents and `docs/agents/orchestration.md` ask for a merged specification, and send an answer that changes it to "Plan The Work". The changes to a merged specification are in "Plan The Work" and in the paragraph about ADRs. The checkpoints of existing specifications keep their old text, which Out of Scope says.
- B2: "Keep an Approved Draft Without an Issue" in `create-issue`. `docs/issues/drafts/README.md` lists the case too. Three skills asked for something else and now agree: `create-feature-branch` gave every spec-only branch an issue number and asked each branch for a specification in `open/`, `open-pull-request` asked for an issue link in every pull request, and `review-pr` asked for `Related to` in every spec-only one. The exception of the last two is for all work without an issue, because `update-dependencies` allows a trivial update without one.
- B3: "Issue Types" and "Create the Issue" in `create-issue`, and one step in each security skill. `fix-bug`, `implement-task` and `docs/templates/ISSUE.md` say that work can be a bug whatever its labels or type say, which still holds. `docs/security/public-scanner-findings.md` asks for the `Security` label and a priority, which agrees.
- B3, label file: not changed. On 2026-12-25, `.github/labels.json` has no entry for 21 labels that GitHub has: `EPIC` and 20 others, such as `p1`, `ADR` and `refactor`. A run of the label workflow would delete them. Its push trigger names the file as `/.github/labels.json`. The leading slash probably keeps the trigger from matching, but this was not tested. The specification leaves the file and the workflow to a bug specification of its own.
- B4: the rule under the table of `open-pull-request` and the paragraph after the diff check. `review-pr` and `process-pr-review` ask that a pull request fully resolves the issue; `review-pr` links to the rule for what that means.
- B5 and B6: the Progress Log section of both templates. `cleanup-completed-issues` and `reopen-issue` take the date and the time from `date -u`. `create-adr` takes only the date for an ADR, which has no `last-updated-utc`.

#### Group C: steps performed

Date and time (UTC): 2026-12-28 10:27, after the fixes for da2ce7's review 6514332254 of #3373. Artifact under test: the tree at the commit `docs(issues): [#3312] leave the acceptance criteria for a reviewer to tick`, on `develop` at `315649381`. It holds every group C commit, from `docs(skills): [#3312] add five working rules to process-pr-review` to that one.

1. Read `process-pr-review` in full, and in `wait-for-pr-review`, `merge-pull-request`, `review-pr`, `open-pull-request`, `watch-pull-request-checks`, the `pr-review-handler` agent and `docs/templates/PR-REVIEW-TEMPLATE.md` the passages about the same subjects.
2. Searched the instructions, skills, agents and templates for text about the same subjects, after the edits. The output shows the file and line of each match; each matching line was read.

```console
$ git grep -nEi 'each review body|review bod(y|ies)|inline comment' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/process-pr-review/SKILL.md:54
.claude/skills/process-pr-review/SKILL.md:83
.claude/skills/process-pr-review/SKILL.md:84
.claude/skills/process-pr-review/SKILL.md:85
.claude/skills/process-pr-review/SKILL.md:86
.claude/skills/process-pr-review/SKILL.md:87
.claude/skills/process-pr-review/SKILL.md:124
.claude/skills/process-pr-review/SKILL.md:170
.claude/skills/process-pr-review/SKILL.md:221
.claude/skills/process-pr-review/SKILL.md:407
.claude/skills/process-pr-review/SKILL.md:448
.claude/skills/review-pr/SKILL.md:169
.claude/skills/wait-for-pr-review/SKILL.md:107
.claude/skills/wait-for-pr-review/SKILL.md:115
.claude/skills/wait-for-pr-review/SKILL.md:176
.claude/skills/wait-for-pr-review/SKILL.md:177
.claude/skills/wait-for-pr-review/SKILL.md:222
docs/templates/PR-REVIEW-TEMPLATE.md:57
docs/templates/PR-REVIEW-TEMPLATE.md:115
docs/templates/REVIEW-FINDINGS.md:28
docs/templates/REVIEW-FINDINGS.md:29
```

```console
$ git grep -nEi 'placeholder|read (it )?back' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/skills/create-issue/SKILL.md:132
.claude/skills/create-issue/SKILL.md:269
.claude/skills/create-issue/SKILL.md:390
.claude/skills/create-markdown-template/SKILL.md:51
.claude/skills/handle-errors-in-code/SKILL.md:170
.claude/skills/process-pr-review/SKILL.md:144
.claude/skills/process-pr-review/SKILL.md:207
.claude/skills/update-dependencies/SKILL.md:91
.claude/skills/update-dependencies/SKILL.md:278
.claude/skills/update-github-workflow-actions/SKILL.md:70
.claude/skills/update-github-workflow-actions/SKILL.md:86
.claude/skills/use-rest-api/SKILL.md:51
docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md:33
docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md:41
docs/templates/GITHUB-WORKFLOW-ACTIONS-UPDATE-PR.md:31
docs/templates/GITHUB-WORKFLOW-ACTIONS-UPDATE-PR.md:37
docs/templates/PACKAGE-README.md:4
docs/templates/PR-REVIEW-TEMPLATE.md:17
docs/templates/README.md:14
docs/templates/RUNNER-HEALTH-REPORT.md:17
```

```console
$ git grep -nEi 'after each push|every later push|audit.{0,40}(push|commit)|(push|commit).{0,40}audit|once the fixes are pushed|same push|one push' -- AGENTS.md .claude/skills .claude/agents docs/templates docs/agents | grep -v '/tool/' | cut -d: -f1,2
.claude/agents/orchestrator.md:27
.claude/skills/open-pull-request/SKILL.md:81
.claude/skills/open-pull-request/SKILL.md:143
.claude/skills/process-pr-review/SKILL.md:140
.claude/skills/process-pr-review/SKILL.md:145
.claude/skills/process-pr-review/SKILL.md:177
.claude/skills/process-pr-review/SKILL.md:179
.claude/skills/process-pr-review/SKILL.md:183
.claude/skills/process-pr-review/SKILL.md:186
.claude/skills/process-pr-review/SKILL.md:245
.claude/skills/process-pr-review/SKILL.md:356
.claude/skills/process-pr-review/SKILL.md:373
.claude/skills/process-pr-review/SKILL.md:453
.claude/skills/process-pr-review/SKILL.md:455
.claude/skills/process-pr-review/SKILL.md:462
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:2
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:56
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:58
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:60
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:70
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:81
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:83
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:89
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:104
.claude/skills/process-pr-review/scripts/test_validate_audit_record.py:108
.claude/skills/process-pr-review/scripts/validate-audit-record.py:18
.claude/skills/process-pr-review/scripts/validate-audit-record.py:210
.claude/skills/update-github-workflow-actions/SKILL.md:86
.claude/skills/wait-for-pr-review/SKILL.md:83
.claude/skills/wait-for-pr-review/SKILL.md:190
.claude/skills/wait-for-pr-review/SKILL.md:209
.claude/skills/wait-for-pr-review/SKILL.md:229
.claude/skills/wait-for-pr-review/SKILL.md:249
.claude/skills/wait-for-pr-review/SKILL.md:253
.claude/skills/watch-pull-request-checks/SKILL.md:120
.claude/skills/watch-pull-request-checks/SKILL.md:165
docs/templates/PR-REVIEW-RETROSPECTIVE.md:35
```

A fourth search, `git grep -nEi 'git grep|finds nothing|prints? nothing|no match'` on the same paths, has no match.

#### Group C: result

- C1: step 2 of `process-pr-review`, step 7 for a thread that holds several findings, and the Completion Checklist. The template of the audit record asks for one row for every independent concern, which agrees.
- C2 and C3: "Statements in Your Own Records". The part of C3 about the pull request body is in step 6.
- C4: step 6, before the push, and step 9 for the push of the audit record. `merge-pull-request` and `review-pr` say that every later commit makes an `ACK` stale, which agrees. The push is not held back.
- C5: step 9. `watch-pull-request-checks` asks to batch fixes into one push, and `wait-for-pr-review` counts a push of fixes as a round. The second push holds the audit record and no fix, so it is not a round, and neither rule changes. The threads are resolved before the audit commit, which agrees with the order of steps 7 and 9 and with the Validation Script section. The specification of #2982 records the decision D6.
- `cargo run --quiet --package agent-review-report-contract` printed `Agent review report contract check passed.` and exited 0.

### V2 - Run the `ACK` check of C4 (M2)

- Goal: the documented command lists each `ACK` with its author and commit, from comments and review bodies.
- Date and time (UTC): 2026-12-28 10:27, with the present form of the command
- Steps performed: took the command from the text of step 6 of `process-pr-review`, replaced `<PR_NUMBER>`, and ran it on merged pull requests. The account that ran it uses a wrapper command in the place of `gh`; nothing else changed. Then listed the source of each `ACK` of #2731.
- #2731 has an `ACK` in a review body:

```console
josecelano: ACK be42c34d042afe33d8abddec7eda4b3829554caf
```

```console
issues/2731/comments:
pulls/2731/reviews:
5787754934 josecelano ACK be42c34d042afe33d8abddec7eda4b3829554caf
```

- #3343 has two `ACK`s of its head in comments (the first line is cut after the commit):

```console
da2ce7: ACK fe892273954bc666349353c77a5fd13b416afe4a
josecelano: ACK fe892273954bc666349353c77a5fd13b416afe4a
```

- Result: the command lists each `ACK` of the head commit with its author and the commit, from both places. It leaves out an `ACK` of an earlier commit, which is stale already: #3221 has eight `ACK`s in its comments, and the command lists the 2 that name the head.
- Status: `DONE`
