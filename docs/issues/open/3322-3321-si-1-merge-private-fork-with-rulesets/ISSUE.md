---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p1
epic: 3321
github-issue: 3322
spec-path: docs/issues/open/3322-3321-si-1-merge-private-fork-with-rulesets/ISSUE.md
branch: "3321-security-advisory-process-spec"
related-pr: 3306
last-updated-utc: "2026-12-22 20:03"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
    - merge-pull-request
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/3321-security-advisory-process/EPIC.md
    - docs/github-rulesets.md
    - docs/security/vulnerability-remediation.md
---

<!-- skill-link: create-issue -->

# Issue #3322 - Find out how to merge an advisory's private fork with the repository's rulesets

**Parent EPIC:** #3321 - [Handle GitHub Security Advisories with a Documented Process](../3321-security-advisory-process/EPIC.md). Sub-issue SI-1.

## Goal

The maintainer knows, from a tested experiment, which ruleset configuration lets GitHub's advisory page merge a temporary private fork, what that merge produces on the branch, and what it costs in protection. The maintainer's choice is recorded in an ADR.

## Background

A fix for an unpublished vulnerability can be prepared in the temporary private fork of a draft advisory. The only documented way to bring it to the public repository is the "Merge pull request(s)" button on the advisory page. The repository's merge tool does not apply: it works on public pull requests of this repository.

What is known, with its source and how sure it is:

| Statement | Source | Confidence |
| --- | --- | --- |
| With rulesets 87085 (creation, pull request, deletion), 25068452 (force push) and 94133 (signed commits) active and without bypass actors, the page warns that the advisory may be blocked by repository rules and shows no merge button, for an open private pull request that targets `develop`, the fork's default branch, and is reported as `MERGEABLE` and `CLEAN` | Observed in this repository | Observed once |
| With 87085 disabled, the warning lists only the force-push and signed-commit rules, and there is still no button | Observed in this repository | Observed once. It does not show that 87085 is harmless, because the other two stayed active |
| GitHub does not enforce the target branch's protection rules on this merge, runs no status checks in the fork, merges all its open pull requests together, and accepts only one that targets the fork's default branch | [GitHub documentation](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/collaborating-in-a-temporary-private-fork-to-resolve-a-repository-security-vulnerability), read 2026-12-15 | Documented. It speaks of protection rules, not of rulesets, and the observation above does not fit a reading that includes rulesets |
| An Admin bypass limited to pull requests did not enable the button; an Admin bypass in "always" mode did, and was removed after the merge | [Selene-project issue 967](https://github.com/ydafy/Selene-project/issues/967) | One user's report, for a ruleset that also required status checks |
| The pull-request-only bypass did not clearly solve it, and a repository used a public pull request instead | [GitHub community discussion 211176](https://github.com/orgs/community/discussions/211176) | User reports. No answer from GitHub staff |

The two user reports suggest that GitHub performs the merge as a push to the branch, so that a bypass for pull requests does not apply. This is a hypothesis.

[`docs/github-rulesets.md`](../../../github-rulesets.md) forbids disabling a ruleset to merge a pull request, after a disabled ruleset went unnoticed for months (#2507). Its policy does not mention bypass actors, although its table records them: none for the three rulesets above. An "always" bypass for administrators, even a short one, opens the same kind of gap, so it needs an explicit decision.

## Scope

### In Scope

- A throwaway public repository with copies of the three rulesets, and draft advisories with harmless content.
- The scenarios in the table below, and the properties of each merge that succeeds.
- A comparison of the options for this repository, and an ADR with the maintainer's choice.
- The change to `docs/github-rulesets.md` that the choice needs.

### Out of Scope

- Any change to the live rulesets of `torrust/torrust-tracker` as part of the experiment. If the decision calls for one, the maintainer makes it after the ADR is accepted.
- The process document (SI-2). This issue gives it the content of the merge step.
- A tool that adds and removes a bypass. If the decision is a temporary bypass, propose the tool as its own issue.
- Publishing a test advisory.

## Experiment Design

**Who does what.** The experiment needs administration rights and clicks on the advisory page. The contributor prepares the files, the ruleset definitions, the exact commands and the observation sheet, and analyses the results. The maintainer creates the repository, runs the calls, clicks, and deletes the repository at the end.

**The repository.** Public, because temporary private forks exist for advisories of public repositories. Preferably in the same organization, so that organization policies also apply; if the maintainer prefers a personal account, the evidence says so as a limit. It has a `main` and a `develop` branch, `develop` as default, and one text file. Every private pull request targets `develop`, as in this repository, and contains only commits with a signature that GitHub verifies, like the commits of a real fix. Without that, ruleset 94133 could block because of the test commits and not because of the way the advisory page merges. The repository's name and text say that it is a test.

**The advisories.** Each is a draft with an obviously fake title and no real weakness. None is published and no CVE is requested: publishing would send test data to services that read advisories. A draft is closed when its scenarios end.

**Reading and merging are separate.** Changing the rulesets and reloading the page does not use up an advisory, so one advisory serves several readings. Only a merge uses it up. After each ruleset change, read back from the API, with the maintainer's account, the applied rules and the enforcement and bypass list (`bypass_actors`) of each ruleset, wait, and reload the page before recording, so that a delayed update is not mistaken for a result.

| ID | Rulesets | Bypass for the Admin role | Question |
| --- | --- | --- | --- |
| E1 | None | None | Does the merge work at all, and what does it produce? |
| E2 | All three | None | Is the problem reproduced? If not, stop and find the difference first |
| E3 | One at a time: 87085, 25068452, 94133 | None | Which ruleset blocks? |
| E4 | Each pair of rulesets that do not block alone in E3 | None | Does a combination block too? |
| E5 | All three | Pull requests only | Is this narrower bypass enough? |
| E6 | All three | Always | Does the reported workaround work here? |
| E7 | All three | The narrowest tested mode that worked, on every ruleset that blocks alone in E3 and on one member of each pair that blocks in E4, trying each member. If nothing smaller than all three blocks, on one ruleset at a time first | What is the smallest bypass? |
| E8 | 87085 split by rule, only if it blocks, alone or together with other rulesets | The narrowest tested mode that worked, on one rule at a time | Is one rule the cause, so that the others can stay without a bypass? |

If GitHub offers another bypass mode when the experiment runs, add it as a scenario next to E5. E7 and E8 choose among every mode tested, not only those of E5 and E6.

If no tested mode shows the button, no bypass mode qualifies. E7 is then skipped, and the evidence records that no tested bypass works. If 87085 blocks, alone or together with other rulesets, E8 is still read, without a bypass and with those other rulesets active: one rule of 87085 is removed at a time, because option D needs to know whether a single rule is the cause.

The applied rules of a branch do not show a bypass, and E5 to E7 differ only in it, so a reading without the bypass lists is not evidence.

**Record for each reading:** date and time, the applied rules as the API returns them, the enforcement and the bypass list of each ruleset, the text of the page, and whether the button is shown and enabled.

**Record for each merge:** the commits that appear on the branch, their parents, author and committer, whether the original signatures survive and whether GitHub verifies the new commit, the state of the private pull request, the workflows that start in the public repository, and what becomes visible in public before publication.

## Architectural Decisions

- Related ADRs: [`20261013161419_stop_requiring_pull_request_rebases.md`](../../../adrs/20261013161419_stop_requiring_pull_request_rebases.md), for how rulesets and the merge flow fit together.
- ADRs to create: how a fix is merged from an advisory's private fork. Repository-wide, so in `docs/adrs/`.

The options the ADR compares. The experiment may remove some or add others:

| Option | For | Against |
| --- | --- | --- |
| A. Temporary bypass, only on the blocking rulesets, removed right after the merge and read back | Keeps GitHub's private merge. Small window | Relies on a person to remove it, the failure of #2507. Needs a checked procedure |
| B. Permanent "always" bypass for administrators | Nothing to remember | An administrator can push to `develop` by mistake at any time |
| C. Public pull request, merged at once, then publication | No ruleset change. Works with the current rulesets | The fix is public before the advisory, for minutes or longer |
| D. Change the rulesets so that the private merge is allowed without a bypass | No exception to manage | Possible only if the cause is a rule that can be dropped or narrowed |

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. The cause of the missing button is unknown, and the issue delivers a tested explanation and a decision, not a fix.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Prepare the experiment | Ruleset definitions copied from the live ones, with their differences listed; the exact commands; the observation sheet. The maintainer approves it before anything is created |
| T2 | TODO | Create the repository and run E1 and E2 | If E1 shows no button without any ruleset, stop: no later scenario can then name a ruleset as the cause. The evidence records the result, T2 is set to `BLOCKED`, AC1 and AC2 stay open with that reason, and the maintainer decides how the issue goes on. A difference that can be removed in the test repository is removed, and E2 is repeated. Done when E2 reproduces the warning, or the difference is explained and cannot be removed. Depends on T1 |
| T3 | TODO | Run E3 to E8 | Every scenario has a reading, or a reason why it was not needed. If T2 stopped after E1, T3 waits for the maintainer's decision. If E2 never reproduced the block, E3 to E8 are not run and are recorded as not needed. Depends on T2 |
| T4 | TODO | Write the evidence | `manual-verification-evidence.md` with facts separated from conclusions. Depends on T3 |
| T5 | TODO | Write the ADR | The options with the measured costs. The maintainer chooses. Depends on T4 |
| T6 | TODO | Update `docs/github-rulesets.md` | The policy covers bypass actors, and names the decision. Depends on T5 |
| T7 | TODO | Run M2 in the test repository | The chosen path, followed as the ADR words it, is recorded in the evidence. Depends on T5 |
| T8 | TODO | Clean up | The drafts are closed and the maintainer deletes the repository, after the evidence of T4 and T7 is committed. Depends on T7 |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Experiment preparation in this issue's folder | Commit after the maintainer approves it |
| T4 | Evidence | Commit when all scenarios are recorded |
| T5 | ADR and its index entry | Commit after the maintainer's decision |
| T6 | `docs/github-rulesets.md` | Commit with or after the ADR |
| T7 | Evidence of M2 | Commit before T8 deletes the repository |

T2, T3 and T8 change nothing in this repository.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/`
- [x] Spec reviewed and approved by user/maintainer (PR #3306, merged 2026-12-22)
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR #3306)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-15 19:20 UTC - Claude Code (Claude Opus 5.5) - Drafted the specification. Read the GitHub documentation and the two user reports, and read back the three live rulesets and the rules that apply to `develop`: they match `docs/github-rulesets.md`. The bypass lists are not visible without administration rights, so "no bypass actors" comes from that document and the maintainer.
- 2026-12-15 19:30 UTC - Claude Code (Claude Opus 5.5) - Removed a wrong statement and the scenario built on it: the private fork's default branch was `develop`, not `main`. The session that handled the first case read it from the fork itself with `git ls-remote`. The scenarios are renumbered.
- 2026-12-17 09:53 UTC - Claude Code (Claude Opus 5.5) - Processed the review of da2ce7: test commits need verified signatures, E7 also uses a pair found by E4, each reading records the bypass lists, and M2 is now task T7, before the clean-up (T8).
- 2026-12-17 10:19 UTC - Claude Code (Claude Opus 5.5) - Processed the review of CodeRabbit: E4 tests every pair of rulesets that do not block alone, E7 follows from it, and the conditions for a retrospective are stated.
- 2026-12-22 16:28 UTC - Claude Code (Claude Opus 5.6) - The specification pull request #3306 was merged. Created the issue #3322 on the maintainer's instruction of 2026-12-22, and moved this specification to `docs/issues/open/`. The implementation branch is `3322-3321-si-1-merge-private-fork-with-rulesets`.
- 2026-12-22 17:04 UTC - Claude Code (Claude Opus 5.6) - Processed the review of da2ce7 on pull request #3324: E7 and E8 use the narrowest bypass mode that worked in E5 or E6, and AC2 also covers a block that is not reproduced.
- 2026-12-22 17:05 UTC - Claude Code (Claude Opus 5.6) - Processed the review of da2ce7 on pull request #3324: the maintainer gave the instruction of 2026-12-22 to create this issue in the authoring session. The entry of 16:28 UTC does not say where.
- 2026-12-22 17:41 UTC - Claude Code (Claude Fable 5.2) - Processed the second review of CodeRabbit on pull request #3324: the experiment says what E7 and E8 do when neither E5 nor E6 shows the merge button.
- 2026-12-22 17:59 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of CodeRabbit on pull request #3324: E7 and E8 choose among every bypass mode tested, including one added next to E5.
- 2026-12-22 17:59 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of CodeRabbit on pull request #3324: when no bypass mode works, E8 is read only if E3 shows that 87085 blocks, as its row says.
- 2026-12-22 18:00 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of CodeRabbit on pull request #3324: T2 and T3 say what happens when E2 does not reproduce the block.
- 2026-12-22 18:46 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of da2ce7 on pull request #3324: T2 stops when E1 shows no button, and E8 is read when 87085 blocks alone or together with other rulesets.
- 2026-12-22 18:46 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of da2ce7 on pull request #3324: AC2 speaks of the tested bypasses, because the configuration without rulesets may allow the merge.
- 2026-12-22 20:03 UTC - Claude Code (Claude Fable 5.2) - Processed the fourth review of CodeRabbit on pull request #3324: a stop after E1 sets T2 to `BLOCKED`, leaves AC1 and AC2 open with that reason, and goes to the maintainer.

## Acceptance Criteria

- [ ] AC1: The missing merge button is reproduced in the test repository, or the evidence explains which difference prevents it.
- [ ] AC2: The evidence names the ruleset, rule or combination that blocks the merge, and the smallest bypass that allows it, or shows that no tested bypass allows it. If the block was not reproduced with all three rulesets active, it says so and names the difference instead.
- [ ] AC3: For at least one successful merge, the evidence records the commit shape, the signatures, the workflows started and what became public. If no merge succeeded, it says so.
- [ ] AC4: An accepted ADR records the maintainer's choice among the options.
- [ ] AC5: `docs/github-rulesets.md` covers bypass actors in its policy and agrees with the ADR.
- [ ] AC6: The live rulesets were not changed by the experiment: the commands in `docs/github-rulesets.md` give the same output before and after.
- [ ] AC7: No test advisory was published, and the test repository is deleted.
- [ ] `linter all` exits with code `0`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- The pre-commit and pre-push hooks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Experiment scenarios E1 to E8 | Set the rulesets, read them back, open the advisory page, merge where the button allows it | Each scenario answers its question | TODO | `manual-verification-evidence.md` section V1 |
| M2 | The chosen path from start to end in the test repository | Follow the steps as the ADR words them, with a new draft advisory | The fix reaches the branch and the rules read back as before | TODO | `manual-verification-evidence.md` section V2 |
| M3 | The live rulesets are unchanged | Run the two commands of "Checking for Drift" before and after the experiment; the maintainer also compares the bypass lists | Same output and same lists | TODO | `manual-verification-evidence.md` section V3 |

M2 is task T7 and runs before T8 deletes the repository. If the choice is option C, M2 is the public pull request path in the test repository.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | M1, E2 |
| AC2 | TODO | M1, E3 to E8 |
| AC3 | TODO | M1 and M2 |
| AC4 | TODO | ADR |
| AC5 | TODO | Diff of `docs/github-rulesets.md` |
| AC6 | TODO | M3 |
| AC7 | TODO | Maintainer's confirmation in the progress log |

## Risks and Trade-offs

- **The test repository differs from this one** (organization policies, number of branches, history). Mitigation: the same organization if possible, copied rulesets, and E2 as a gate before the other scenarios.
- **The page gives no reason for a missing button.** Mitigation: change one thing at a time and read the rules back before each reading.
- **The test needs the maintainer's time.** Mitigation: T1 prepares everything, readings share one advisory, and the conditional scenarios are skipped when they answer nothing.
- **A draft is published by mistake.** Mitigation: the content is fake and says so, and no step of the plan opens the publication form.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If the work finds something that changes the plan or is worth reusing, create `implementation-retrospective.md` in this folder from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`.
- If not, say in the progress log why no retrospective was needed.

## References

- Parent EPIC: [`EPIC.md`](../3321-security-advisory-process/EPIC.md)
- [GitHub: collaborating in a temporary private fork](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/collaborating-in-a-temporary-private-fork-to-resolve-a-repository-security-vulnerability)
- [GitHub: creating rulesets, with the bypass modes](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository)
- Related issues: #2507, #2639
