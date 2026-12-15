---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md
branch: "chore/coderabbit-audit-record-scope-spec"
related-pr: null
last-updated-utc: "2026-12-15 19:09"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - wait-for-pr-review
  related-artifacts:
    - .github/skills/dev/planning/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - docs/issues/closed/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md
    - docs/pr-reviews/pr-3275-review/PR-REVIEW.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Stop CodeRabbit From Flagging PR Audit Records as Out of Scope

## Goal

Stop the repeated CodeRabbit "Out of Scope Changes" warning on every pull request that carries a
review audit record, without losing CodeRabbit's review of those records if the configuration
allows it.

## Background

CodeRabbit runs a pre-merge check that compares a pull request's files with the linked issue and
EPIC. Every pull request of this repository that gets review findings carries an audit record,
`docs/pr-reviews/pr-<N>-review/PR-REVIEW.md`, which the `process-pr-review` skill requires. An audit
record is never in the scope of an issue, so the check fails on it. On PR 3275 CodeRabbit flagged it
three times (reviews 6336837590, 6336908212 and 6336985729; see finding F7 in
[`docs/pr-reviews/pr-3275-review/PR-REVIEW.md`](../../../pr-reviews/pr-3275-review/PR-REVIEW.md)).
The maintainer decided on 2026-12-14 to keep the file and ignore the check (progress log of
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
CodeRabbit reviews are a scarce resource while experiments run.

**What the CodeRabbit documentation offers** (read on 2026-12-15 from `docs.coderabbit.ai`; "doc"
marks an explicit statement, "inferred" marks a conclusion that must be tested):

| Setting | What it does | Fit for this problem |
| --- | --- | --- |
| `reviews.pre_merge_checks.issue_assessment.mode` (`off`, `warning`, `error`) | The built-in check "Verify PRs address linked issues without containing out-of-scope changes". The doc lists only `mode` for it: no `instructions` key and no path exclusion. The out-of-scope part is not a separate check (inferred). | Can only be switched off for every pull request. |
| `reviews.pre_merge_checks.custom_checks[]` (`name`, `mode`, `instructions`, `uses_linked_issues`) | Additional checks with free-text instructions. Custom checks are additive; the doc does not say one replaces a built-in. Needs a Team plan or above, or up to 10 custom checks on a public repository of an Essentials plan (doc). | Could re-implement a scope check that names the exemption, if the plan allows it, with `issue_assessment` off. |
| `reviews.path_filters` with `!docs/pr-reviews/**` | An excluded file is not reviewed and "doesn't appear in the walkthrough" (doc). The doc does not say whether pre-merge checks still see the file; they probably use the pull request diff (inferred). | Maybe silences the check, but the audit records leave the review altogether. |
| `reviews.path_instructions` | Per-path guidance for the reviewer. It does not skip files, and the doc does not say it reaches the pre-merge checks. | Improves the review of audit records; does not silence the check. |

So the answer to the central question is: **no documented setting makes the out-of-scope check ignore
`docs/pr-reviews/**` while the files are still reviewed.** The documented choices are to switch the
check off, to replace it with a custom check, or to exclude the files from the whole review (and
possibly from the check, which is undocumented and must be tested).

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

The process docs that mention CodeRabbit need no change for a configuration file alone: `wait-for-pr-review`
and `watch-pull-request-checks` say only that a review service's check run does not gate readiness and
that an agent never triggers a review; the ADR and `process-pr-review` name `coderabbitai[bot]` as an
example reviewer. They go stale only if the chosen option changes how an agent answers a finding
(Option E) or removes a review (Option C), and the implementation must then update them in the same
pull request. The EPIC-less issue #3263 lists "configuring CodeRabbit or Greptile" as out of scope, so
nothing there conflicts. Both `.github/skills/` and `.claude/skills/` hold copies of skills during
the migration of #2904; the implementation edits whichever one the repository treats as canonical at
that time.

## Options

| Option | What changes | Gain | Loss |
| --- | --- | --- | --- |
| A. Do nothing | Keep the decision of 2026-12-14: answer the warning once per pull request. | No configuration to maintain. | The agent spends a round on a known false positive each time. |
| B. `issue_assessment.mode: off` in `.coderabbit.yaml` | Switches off the linked-issue check for all pull requests. | Silences the warning for sure. | Loses the linked-issue and real out-of-scope assessment, which has caught genuine scope creep (not measured here). |
| C. `path_filters: ["!docs/pr-reviews/**"]` | Audit records leave the review. | Possibly silences the warning (untested). | Loses the review of reply text and verification commands (F5, F6 of PR 3275); the filter may not silence the check at all. |
| D. `issue_assessment` off plus a custom check | A custom check re-implements the scope check with the instruction "a file under `docs/pr-reviews/pr-<N>-review/` is the review audit required by the repository process; never out of scope". | Keeps the scope check and the review of audit records. | Needs a plan that allows custom checks; instructions in prose can be ignored or drift from the built-in; one more thing to maintain. |
| E. A standard sentence in the pull request description | The `open-pull-request` skill gives a sentence for PRs with an audit record; the F7 reply on PR 3275 already did this by hand. | No configuration, nothing lost. | Unproven: the check was edited after round 3 of PR 3275 and the recorded outcome of the next run is not in the audit. It may need the sentence in every PR. |

**Recommendation (to be confirmed by the experiments of M1 to M3):**

1. First test E, because it costs nothing and loses nothing; make it the documented default if the
   check passes with it.
2. If E does not silence the check and the plan allows custom checks, take D.
3. Do not take C: the records hold prose and commands that CodeRabbit demonstrably corrected, and the
   filter is not documented to silence the check.
4. Take B only if the maintainer judges that the linked-issue assessment is worth less than the noise.
5. Whatever is chosen, add a `.coderabbit.yaml` only if it carries a decision (D, B or C); do not add
   an empty file. If it is added, also record the previously invisible web-interface settings in it
   or in a short document, so the configuration is reproducible from Git.

## Scope

### In Scope

- The experiments M1 to M3 and a recorded decision among the options.
- The configuration or the process text of the chosen option, and the documentation of who changes it.
- Updating the process docs the choice makes stale.

### Out of Scope

- Changing which reviewers are trusted or waited for (ADR 20261124182709, #3263).
- Configuring Greptile or any other review service.
- Changing the audit record requirement of `process-pr-review`.
- Any change to the web-interface settings of the organization; the maintainer makes those.

## Open Decisions for the Maintainer

1. Which option, after the experiments (recommended order: E, then D, never C).
2. Whether the plan of the organization allows custom checks (needed for D). CodeRabbit reports the plan "Advanced" on PR 3305; the documentation read for this draft names "Team or above" for custom checks, so M3 must confirm it.
3. Whether the unseen web-interface settings may be captured in a tracked file.

## Architectural Decisions

- Related ADRs: [20261124182709](../../../adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md).
- ADRs to create: None known. If the result is a repository-wide rule that an agent must follow (Option E or D), the rule belongs in the owning skill, not a new ADR.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable: a false-positive review warning is a tooling noise problem, not a defect of the product.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Maintainer approves this draft and the process | Decide whether a GitHub issue is wanted; a draft needs none. |
| T2 | TODO | Run M1 to M3 and record the results | Evidence file with the pull request links and the text of each check result. |
| T3 | TODO | Decide the option with the maintainer | Update the progress log with the decision. |
| T4 | TODO | Implement the option | `.coderabbit.yaml` and/or skill text; update the stale docs. |
| T5 | TODO | Verify on a docs-only pull request carrying an audit record | M4. Only possible after T4 merges (fork pull requests read the base configuration). |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T2 | The evidence file of the experiments. | Commit after the evidence is complete. |
| T4 | The configuration file or the skill text, with its documentation. | One commit per concern, GPG-signed, after `linter all`. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec (not needed for a draft)
- [ ] Experiments M1 to M3 executed and the option decided
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-15 19:01 UTC - Claude Code (Sonnet 5.5) - Drafted from the follow-up of the maintainer's decision of 2026-12-14 on PR 3275. Verified: no CodeRabbit configuration file in the repository; the CodeRabbit documentation has no instruction or path exclusion for the out-of-scope check. Nothing is implemented. - [PR 3275 audit](../../../pr-reviews/pr-3275-review/PR-REVIEW.md)

## Acceptance Criteria

- [ ] AC1: A pull request that carries `docs/pr-reviews/pr-<N>-review/PR-REVIEW.md` and no other out-of-scope file no longer gets a failed or warned "Out of Scope Changes" check, or the maintainer records that no option achieves it at an acceptable cost and keeps Option A.
- [ ] AC2: The decision, its reason and the measured results of M1 to M3 are recorded in this issue.
- [ ] AC3: If Option C is chosen, the loss of the audit record review is accepted in writing by the maintainer; otherwise CodeRabbit still reviews audit records (M4 shows a finding on a seeded error in an audit record).
- [ ] AC4: The place of the configuration, who changes it, and how to read the effective configuration (`@coderabbitai configuration`, run by the maintainer) are documented in one place.
- [ ] AC5: The process docs the choice makes stale are updated in the same pull request.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all` (yamllint covers `.coderabbit.yaml`; markdown, cspell and frontmatter covers the docs)
- The configuration validates against the schema `https://coderabbit.ai/integrations/schema.v2.json`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

An agent never triggers a CodeRabbit review (ADR 20261124182709). The scenarios rely on the reviews
CodeRabbit posts by itself after a push; any command such as `@coderabbitai review --preview-config` or
`@coderabbitai configuration` is run by the maintainer. The test pull requests are docs-only and are
closed without merging, except the one of M4, which carries the real change.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Does `path_filters` silence the check? | The maintainer runs `@coderabbitai review --preview-config` on a same-repository draft pull request that adds the filter and an audit record (fork pull requests cannot preview). | The result states whether "Out of Scope Changes" still lists the audit record. | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Does the description sentence (E) silence the check? | A docs-only pull request from the fork with an audit record and the sentence in the description; read the next CodeRabbit run. | The check passes, or the record shows it did not. | TODO | section V2 |
| M3 | Does a custom check (D) keep the scope check and exempt audit records? | Preview a draft pull request with `issue_assessment` off and the custom check, with an audit record and one real out-of-scope file. | The audit record passes; the real file is flagged. Also records the plan limit if custom checks are refused. | TODO | section V3 |
| M4 | The chosen option on `develop` | After T4 merges, open a docs-only pull request from the fork with an audit record containing a seeded wrong verification command. | No out-of-scope finding for the record; for AC3, CodeRabbit reviews the seeded error. | TODO | section V4 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | M4 |
| AC2 | TODO | Progress log and `manual-verification-evidence.md` |
| AC3 | TODO | M4 |
| AC4 | TODO | The pull request that implements T4 |
| AC5 | TODO | The pull request that implements T4 |

## Risks and Trade-offs

- CodeRabbit's free review limit for the public repository (4 included reviews, then a wait) can stall an experiment: each of M1 to M4 spends reviews, so run them one at a time and record a rate-limited run as inconclusive, not as a pass.
- The documentation gaps (does `path_filters` reach the check; does a custom check replace a built-in) are why the experiments come before the decision. A decision taken from the documentation alone could silence nothing.
- CodeRabbit can change the check or its keys; the configuration validates against the published schema and the experiments are repeatable.
- A configuration file in the repository overrides the organization defaults for this repository unless `inheritance: true` is set; a file that sets only one key silently resets the others to schema defaults. The implementation must either set `inheritance: true` or record the settings it replaces.
- The web-interface settings in force today are not visible in Git; the maintainer must read them (`@coderabbitai configuration`) before a file is written.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3268, #3263
- Related PRs: 3270, 3275
- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`
- CodeRabbit documentation (read 2026-12-15): `docs.coderabbit.ai` pages "Pre-merge checks", "Which files are reviewed", "Configuration file", "Inheritance and merging", "Configuration resolution".
