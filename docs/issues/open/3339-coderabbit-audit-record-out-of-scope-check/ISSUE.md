---
schema-version: 1
doc-type: issue
issue-type: task
status: in-progress
priority: p3
epic: null
github-issue: 3339
spec-path: docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md
branch: "3339-coderabbit-audit-record-out-of-scope-check"
related-pr: 3340
last-updated-utc: "2026-12-23 18:16"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - wait-for-pr-review
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - docs/issues/closed/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md
    - docs/pr-reviews/pr-3275-review/PR-REVIEW.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
---

<!-- skill-link: create-issue -->

# Issue #3339 - Stop CodeRabbit From Flagging PR Audit Records as Out of Scope

## Goal

Stop the repeated CodeRabbit "Out of Scope Changes" warning that a review audit record can cause
on a pull request, at the lowest cost: a standard sentence in the pull request description, with
no CodeRabbit configuration, because the maintainer plans to replace CodeRabbit with an own review
agent (decision of 2026-12-15, see "Decisions").

## Background

CodeRabbit runs a pre-merge check that compares a pull request's files with the linked issue and
EPIC. Every pull request of this repository that gets review findings carries an audit record,
`docs/pr-reviews/pr-<N>-review/PR-REVIEW.md`, which the `process-pr-review` skill requires. No issue
covers an audit record, so the check can fail on it. It does not always: on `develop` on 2026-12-22,
90 audit records have a row by CodeRabbit and five mention this check (PRs 3041, 3061, 3078, 3245
and 3275). Some flags may go unrecorded. On PR 3275 CodeRabbit flagged it
three times (reviews 6336837590, 6336908212 and 6336985729; see finding F7 in
[`docs/pr-reviews/pr-3275-review/PR-REVIEW.md`](../../../pr-reviews/pr-3275-review/PR-REVIEW.md)).
The maintainer decided on 2026-12-14 that the file stays in PR 3275 although the check asked to remove
it (progress log of
[#3268](../../closed/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md)). This draft is the
follow-up.

The warning costs review rounds, not readiness: a review-service check run does not gate readiness
([ADR 20261124182709](../../../adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md),
agreement 6), and the agent must still read and answer each repeated finding.

### Facts verified for this draft

**The repository has no CodeRabbit configuration file.** `git ls-tree -r torrust/develop` finds no
`.coderabbit.yaml`, `.coderabbit.yml` or `.coderabbit.config.ts`; the run information of PR 3275 said
no configuration file applied. CodeRabbit therefore runs with the organization defaults or the
repository settings of its web interface, which this repository cannot see. No tracked document
records them. The run information CodeRabbit posted on this draft's own pull request (3305) says:
configuration source "Auto", no configuration file applied, layers "defaults", review profile
"CHILL", plan "Advanced". The same comment reports that the free review limit for the public
repository was used up (4 included reviews, the next one available after about 33 minutes), so
a verification run can be skipped for that reason.

**What the CodeRabbit documentation offers** (read on 2026-12-15 from `docs.coderabbit.ai`; "doc"
marks an explicit statement, "inferred" marks an untested conclusion):

| Setting | What it does | Fit for this problem |
| --- | --- | --- |
| `reviews.pre_merge_checks.issue_assessment.mode` (`off`, `warning`, `error`) | The built-in check "Verify PRs address linked issues without containing out-of-scope changes". The doc lists only `mode` for it: no `instructions` key and no path exclusion. CodeRabbit reports the out-of-scope part as its own check, but the doc names no separate setting for it. | Can only be switched off for every pull request. |
| `reviews.pre_merge_checks.custom_checks[]` (`name`, `mode`, `instructions`, `uses_linked_issues`) | Additional checks with free-text instructions. Custom checks are additive; the doc does not say one replaces a built-in. Needs a Team plan or above, or up to 10 custom checks on a public repository of an Essentials plan (doc). | Could re-implement a scope check that names the exemption, if the plan allows it, with `issue_assessment` off. |
| `reviews.path_filters` with `!docs/pr-reviews/**` | An excluded file is not reviewed and "doesn't appear in the walkthrough" (doc). The doc does not say whether pre-merge checks still see the file; they probably use the pull request diff (inferred). | Maybe silences the check, but the audit records leave the review altogether. |
| `reviews.path_instructions` | Per-path guidance for the reviewer. It does not skip files, and the doc does not say it reaches the pre-merge checks. | Improves the review of audit records; does not silence the check. |

So the answer to the central question is: **no documented setting makes the out-of-scope check ignore
`docs/pr-reviews/**` while the files are still reviewed.** The documented choices are to switch the
check off, to replace it with a custom check, or to exclude the files from the whole review (and
possibly from the check, which is undocumented and was not tested).

**What the review of audit records is worth.** An audit record holds reply text and verification
commands. CodeRabbit found real errors in the record of PR 3275: F5 (a wrong reason for leaving the
`claude[bot]` review out) and F6 (a verification command that did not prove its claim). The
deterministic `validate-audit-record.py` checks a record against GitHub data, not the prose of its
replies or the correctness of its commands, so excluding the records from review loses a check
nothing else replaces.

**Where configuration lives and who changes it** (doc): a `.coderabbit.yaml` in the repository root,
or a central `coderabbit` repository of the organization, or the web interface (organization
defaults, then repository settings). Precedence, highest first: organization and workspace global
overrides, the repository file, the central repository, the repository web settings, organization
defaults, schema defaults; layers merge only with `inheritance: true`. Only organization admins
change the configuration source. A repository file is a normal pull request to this repository, so
it is versioned and reviewed, which fits the project rule that Git holds the sources of truth.
Pull requests from a fork, as the contributor account's are, read the configuration of the base
commit, not of the head (doc): a configuration change cannot test itself in a fork pull request, and
only takes effect after it merges. `@coderabbitai configuration` prints the effective configuration
and where each setting comes from.

### Stale-text check of the process docs

Option E made one process doc stale: when this was drafted, `process-pr-review` had no step that edits
the pull request description when it creates the record. T1 adds it. `wait-for-pr-review` and
`watch-pull-request-checks` say only that a review service's check run does not gate readiness and
that an agent never triggers a review, so they stay correct. ADR 20261124182709 names the service and
one of its commands; the bot's login is an example reviewer in `process-pr-review` and the review
audit template. Issue #3263, a sub-issue of EPIC #2003, lists "configuring CodeRabbit or Greptile" as
out of scope, so nothing there conflicts. Skills live in `.claude/skills/`; `.github/skills/` holds
only redirect stubs since #2866.

## Options

| Option | What changes | Gain | Loss |
| --- | --- | --- | --- |
| A. Do nothing | The process as it stands: `process-pr-review` gives every re-raise its own row and detail entry. | No configuration to maintain. | The agent spends effort on a known false positive each time it is raised. |
| B. `issue_assessment.mode: off` in `.coderabbit.yaml` | Switches off the linked-issue check for all pull requests. | Silences the warning for sure. | Loses the linked-issue and real out-of-scope assessment. |
| C. `path_filters: ["!docs/pr-reviews/**"]` | Audit records leave the review. | Possibly silences the warning (untested). | Loses the review of reply text and verification commands (F5, F6 of PR 3275); the filter may not silence the check at all. |
| D. `issue_assessment` off plus a custom check | A custom check exempts audit records in prose. | Keeps the scope check and the review of audit records. | Needs a plan that allows custom checks, which a free open-source plan may not; prose can be ignored; one more thing to maintain. |
| E. A standard sentence in the pull request description | `process-pr-review` gives a sentence that the author adds to the description when the audit record is created. | No configuration, nothing lost. Only the text that T1 added to the skill has to go when CodeRabbit is replaced. | A first wording, added by hand on PR 3275, did not pass the next run (see "The trial on PR 3275"). |

## The trial on PR 3275

A sentence was added to the description of PR 3275 by hand. The audit logs the edit at 18:19 UTC on
2026-12-14, and review 6336985729, submitted at 18:23:56Z, still carries the failed check. The
description kept in merge commit `4b51fb4aa` says the record "is the review audit that
`process-pr-review` requires" and "is not part of the requirement of #3268 or #2387".

That run read the added sentence. The edit history of CodeRabbit's summary comment (read on
2026-12-23) has a version of 18:23:53Z whose explanation repeats both statements: the file is not part
of the requirement of either issue, and it is kept only because the workflow requires an audit for
every pull request. It concludes that the file "therefore has no concrete connection to the linked
issue". So the check knew the workflow reason and did not accept it. One run is not proof.

The proposed sentence gives the same reason, so it can fail in the same way. It differs in two points:
it no longer says that the file is outside the requirement of the issue, and it claims that the file is
in scope. The trial measures whether that is enough:

> The review audit `docs/pr-reviews/pr-<N>-review/PR-REVIEW.md` is in scope of this pull request: the repository's `process-pr-review` workflow requires it on every pull request with review findings, whatever issue the pull request links.

## Decisions

Decided by the maintainer on 2026-12-15, in the chat of the Claude Code session that drafted this
specification:

1. **Option E, then Option A as the fallback.** Options B, C and D are ruled out: B and C lose
   something real, and D needs a plan the free open-source subscription may not include.
2. **No CodeRabbit configuration file** is added, and no experiment that needs a preview of one
   is run.
3. **No capture of the web-interface settings.** CodeRabbit's run information reports layers
   "defaults", so nothing custom needs recording.
4. **Option E stays first after the trial on PR 3275** (decided on 2026-12-22, in the same session
   chat, once the failed run was pointed out in review), with a new wording and this rule: three
   completed runs with no failure mean success, and the first failure means Option A. How a run and a
   failure are counted (see "How the trial is counted") was the author's proposal, not part of that
   decision; the maintainer confirmed it later (decision 6).
5. **Reason for the narrow scope:** the maintainer is using the free open-source subscription and
   plans to stop using CodeRabbit for an own review agent on an own server with own rules. A
   configuration would be work to remove later, and CodeRabbit's free review limit makes
   experiments costly.
6. **The counting rules are confirmed, and the implementation starts** (decided on 2026-12-22, in the
   same session chat, after pull request 3305 merged). The session listed the rules (what counts as a
   run, three runs as success, the first failure as the end of the trial, a new count after a changed
   wording) and the implementation steps; the maintainer answered "Confirm and start".

### Carried to the future review agent

The future review agent must not treat `docs/pr-reviews/pr-<N>-review/PR-REVIEW.md` as an out of
scope change: `process-pr-review` requires it on every pull request that gets review findings, and
no issue ever covers it. This is a requirement for that project, not work of this issue.

## Scope

### In Scope

- Document the proposed sentence in the `process-pr-review` skill, at the point where it creates the audit record: the author edits the pull request description before pushing the record, so the next run sees both. `open-pull-request` is not the owner: only a follow-up after a merge, or a pull request that replaces another, opens with a record, and `process-pr-review` covers both; every other pull request opens without one, and `open-pull-request` forbids describing changes that are not in the diff.
- Try the sentence as "How the trial is counted" says and record the outcome. At the end, remove from the skill what T2 names; on a failure, that includes the sentence, and Option A stays.

### Out of Scope

- Any CodeRabbit configuration (`.coderabbit.yaml`, `path_filters`, custom checks, switching the check off).
- Changing which reviewers are trusted or waited for (ADR 20261124182709, #3263), configuring Greptile, and changing the audit record requirement of `process-pr-review`.
- The future review agent itself; only its requirement above is recorded here.

## Architectural Decisions

- Related ADRs: [20261124182709](../../../adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md).
- ADRs to create: None. The rule belongs in the owning skill.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable: this repository has no defect to fix. The false positive is behavior of an external
service, and the issue only tries a text that may avoid it.

## Regression Test Strategy

Not applicable, for the same reason: no maintained test of this repository can reproduce the judgment
of an external service. M1 checks the result by hand.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Add the sentence to `process-pr-review` | The sentence, and when to add it: after creating the record, before pushing it. |
| T2 | TODO | Use it on later pull requests that get an audit record and record each outcome | One evidence entry per run, counted as "How the trial is counted" says; stop at three passes or the first failure. Whoever works on this issue collects the evidence, at the time that section names, and changes `process-pr-review` at the end. After three passes, remove only the words "on trial" with the issue number, and "because that flag can end the trial"; the agent still tells the maintainer about a flag. On a failure, remove the sentence, the text about when to add it, its checklist item, and the part of the flag paragraph about a description with or without the sentence, up to "because that flag can end the trial". Keep the instruction to keep the file, give the flag its own row and answer `NO_ACTION`, and the rule for findings about what the record says. Record that Option A stays. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | The skill text. | Commit after `linter all`, GPG-signed. |
| T2 | The evidence of each run in `manual-verification-evidence.md` and the removal from `process-pr-review` that T2 describes. | Commit with the progress-log entry on a branch of this issue, never on the pull request under test: the evidence file is outside the issue linked there and could itself fail the check. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/`
- [x] Decisions taken by the maintainer (2026-12-15 and 2026-12-22, session chat; see "Decisions")
- [x] Spec merged (pull request 3305, 2026-12-22)
- [x] GitHub issue created and spec moved to `docs/issues/open/`, after the maintainer approves and before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`)
- [ ] Manual verification scenario M1 executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Implementation completion review recorded
- [ ] Issue closed and spec moved to `docs/issues/closed/`

### Progress Log

- 2026-12-15 19:01 UTC - Claude Code (Sonnet 5.5) - Drafted from the follow-up of the maintainer's decision of 2026-12-14 on PR 3275. Verified: no CodeRabbit configuration file in the repository; the CodeRabbit documentation has no instruction or path exclusion for the out-of-scope check. Nothing is implemented. - [PR 3275 audit](../../../pr-reviews/pr-3275-review/PR-REVIEW.md)
- 2026-12-15 19:59 UTC - Claude Code (Sonnet 5.5) - The maintainer decided: Option E then Option A, no CodeRabbit configuration, no capture of web settings, because the free open-source subscription may be dropped for an own review agent. Narrowed the spec: removed the experiments that need a configuration preview and the open decisions; added the requirement for the future review agent.
- 2026-12-22 17:51 UTC - Claude Code (Sonnet 5.6) - Review 6388660976 of PR 3305: recorded the failed trial of the description sentence, which the earlier text called unrecorded; the maintainer kept Option E with new wording (session chat); moved its owner to `process-pr-review`; added the success rule; restored the `create-issue` parts (evidence file, retrospective condition, issue before implementation) that the narrowing of 2026-12-15 removed without saying so.
- 2026-12-22 18:43 UTC - Claude Code (Opus 5.6) - Correction of the entry of 17:51 UTC, after review 6466300708 of PR 3305: the success rule is part of the maintainer's decision of 2026-12-22, not only an addition of the author. The question put to the maintainer in the session chat proposed Option E with a new wording, "3 completed runs with no failure" as success and Option A at the first failure, and the maintainer chose it.
- 2026-12-22 19:00 UTC - Claude Code (Opus 5.6) - Review 6466581877 of PR 3305 (CodeRabbit): a run must be a review of a commit that contains the audit record. The same run listed the out-of-scope check as passed although it was skipped, so the evidence of a pass now needs the explanation text; it also showed that the out-of-scope part is reported as its own check, which the settings table denied.
- 2026-12-22 19:38 UTC - Claude Code (Opus 5.6) - Review 6467132555 of PR 3305: rewrote how the trial is counted. A skipped check is not a run, an inconclusive review uses nothing up, any flag that names the audit record ends the trial, the evidence names the reviewed commit, and a changed sentence restarts the count. The bug-fix sections say plainly that the workflow does not apply. These rules are the author's proposal.
- 2026-12-22 20:28 UTC - Claude Code (Opus 5.6) - The draft merged with pull request 3305. The maintainer confirmed the counting rules and the start of the implementation in the session chat (decision 6). Created issue #3339 and moved the spec to `docs/issues/open/`.
- 2026-12-22 20:29 UTC - Claude Code (Opus 5.6) - T1: added the sentence to `process-pr-review` (version 1.14), after the creation of the record and before its push, with an item in the completion checklist. T2 starts when T1 merges.
- 2026-12-22 21:00 UTC - Claude Code (Opus 5.6) - Review 6468313403 of PR 3340: `process-pr-review` now says which description gets the sentence, what to do when the record is already pushed or is flagged anyway, and who saves the evidence of a run (a comment on issue #3339, which T2 copies into the evidence file). Updated the stale-text section, which described the skill before T1.
- 2026-12-22 21:29 UTC - Claude Code (Opus 5.6) - Review 6468743906 of PR 3340: the flag rule of `process-pr-review` covers a description with and without the sentence and only a failed check; the agent reads the summary comment to find passing runs, and a comment on issue #3339 announces the end of the trial. T2 now names what is removed from the skill at the end and what stays.
- 2026-12-22 21:57 UTC - Claude Code (Opus 5.6) - Review 6469209138 of PR 3340: removed the request to save the evidence as comments on issue #3339, which the entries of 21:00 and 21:29 UTC describe. GitHub keeps every version of the summary comment, so T2 reads the evidence there. T2 names what leaves the skill after three passes and after a failure.
- 2026-12-23 10:31 UTC - Claude Code (Opus 5.6) - Review 6474968479 of PR 3340: the edit history shows that the failed run on PR 3275 read the added sentence and did not accept the workflow as a reason, so the new sentence can fail in the same way; recorded in "The trial on PR 3275" and in the risks. Added when to look for passing runs (the date is the author's proposal), completed what T2 removes after a failure, and named the follow-up that opens with a record.
- 2026-12-23 16:51 UTC - Claude Code (Opus 5.6) - Review 6477591929 of PR 3340 (CodeRabbit): a run also counts on a pull request that closes without merging, so T2 looks for runs in every pull request opened after T1 merged, not only in the folders of `docs/pr-reviews/`.
- 2026-12-23 18:16 UTC - Claude Code (Opus 5.6) - Review 6484250672 of PR 3340: T2 finds the runs by searching the descriptions for the sentence; the example search, run on 2026-12-23 without the date, returned pull requests 3305 and 3340. Named the replacement as the second kind of pull request that opens with a record, and filled in `related-pr`. Correction of the entry of 2026-12-22 20:29 UTC: `develop` also raised `process-pr-review` to 1.14, with another text, so the version that has the sentence is 1.15.

## Acceptance Criteria

- [ ] AC1: T1 added the sentence to `process-pr-review`, with the instruction to add it to the description before pushing the audit record.
- [ ] AC2: The outcome is recorded, counted as "How the trial is counted" says: "not flagged in three runs", or, at the first failure, the sentence is removed from `process-pr-review` as T2 says and the issue records that Option A stays.
- [ ] `linter all` exits with code `0`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

An agent never triggers a CodeRabbit review (ADR 20261124182709); the scenario relies on the review CodeRabbit posts by itself, which its free limit may skip.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Does the sentence silence the check? | On a pull request with a closing keyword that gets review findings: create the audit record, add the sentence to the description, push the record, read the run. Repeat on later pull requests. | No failure in three runs, counted as below. | TODO | `manual-verification-evidence.md` |

#### How the trial is counted

- **A run** is a completed CodeRabbit review that meets all of these conditions:
  - the pull request was opened after T1 merged, and its description carries the sentence;
  - the reviewed commit contains the audit record;
  - the "Out of Scope Changes" check really ran, and its explanation shows the result.
- **A skipped check is not a run**, although CodeRabbit can list it as passed: on PR 3305 the
  explanation says "Check skipped because no linked issues were found for this pull request". That
  description says `Related to #3268`; the five flagged pull requests say `Closes #N`. So expect runs
  only on pull requests with a closing keyword.
- **Each pull request gives at most one run**, the first review that meets the conditions. A review
  that does not meet them, for example a rate-limited or inconclusive one, uses nothing up: a later
  review of the same pull request can still be the run.
- **A failure** is any completed review whose "Out of Scope Changes" check fails and names the audit
  record while the description carries the sentence, whether or not that review counts as a run. The
  first one ends the trial. Another failed check, or this check failing only because of another file,
  is not a failure of the trial.
- **Evidence of a run** is the URL of the review or comment, the subject of the reviewed commit and the
  quoted explanation of the check. CodeRabbit edits its summary comment in place, but GitHub keeps every
  version with its time, so T2 collects the evidence afterwards and nobody saves anything on the pull
  request under test. The GraphQL field `userContentEdits` returns the versions of the comment, and those
  of the pull request description, which show when the sentence was there. Checked on 2026-12-22: it
  returned the failed results of PR 3275 of 2026-12-14. Match a version with the review it belongs to:
  after a rate-limited push the comment still shows the result of an earlier commit.
- **When to look for passing runs:** a failure is reported to the maintainer, but nothing announces a
  pass. Look when three pull requests that were opened after T1 merged, each with a closing keyword and
  an audit record, have been merged or closed, or on 2027-01-31, whichever comes first. A run also
  counts on a pull request that is closed without merging, and the record of such a pull request never
  reaches `docs/pr-reviews/` on `develop`. So do not rely on those folders: search the descriptions, in
  any state, for the fixed part of the sentence, for example
  `is:pr in:body "is in scope of this pull request" created:>=<date of the T1 merge>`, and check the
  conditions of a run on each result. The search reads only the current description, so it misses a
  sentence that was removed later. If the trial has not ended by then, record the runs found so far and
  the next date to look in the progress log.
- **If the wording of the sentence changes** during the trial, the count starts again. This does not
  apply after a failure, which means Option A.
- **What three passes mean:** "not flagged in three runs", not proof that the sentence works. Few audit
  records mention the check, so most runs may pass without it. A later flag that names the audit
  record reopens the question.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | The pull request that implements T1 |
| AC2 | TODO | M1, `manual-verification-evidence.md` |

## Risks and Trade-offs

- The sentence may not silence the check, which already rejected the same reason in another wording (see "The trial on PR 3275"); Option A is the accepted fallback.
- CodeRabbit may skip a review on the free limit, so M1 can stay inconclusive for several pull requests.
- CodeRabbit may be replaced before the sentence proves anything; then everything T1 added to `process-pr-review` is removed, and the requirement for the future review agent is the only lasting result.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- Create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` for a
  reusable lesson, a material design change or a deviation from the plan; otherwise add a progress-log
  entry that says why none is needed.

## References

- Related issues: #3268, #3263
- Related PRs: 3270, 3275
- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`
- CodeRabbit documentation (read 2026-12-15): `docs.coderabbit.ai` pages "Pre-merge checks", "Which files are reviewed", "Configuration file", "Inheritance and merging", "Configuration resolution".
