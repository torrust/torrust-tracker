---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 3321
spec-path: docs/issues/open/3321-security-advisory-process/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-23 09:08"
semantic-links:
  skill-links:
    - create-issue
    - merge-pull-request
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/security/vulnerability-remediation.md
    - docs/github-rulesets.md
    - SECURITY.md
    - docs/issues/open/3322-3321-si-1-merge-private-fork-with-rulesets/ISSUE.md
    - docs/issues/open/3323-3321-si-2-document-the-process/ISSUE.md
---

<!-- skill-link: create-issue -->

# EPIC #3321 - Handle GitHub Security Advisories with a Documented Process

## Goal

A maintainer and a contributor (human or agent) can take a vulnerability from the private report to the published GitHub security advisory by following this repository's documents, without improvising a step, weakening a branch protection by accident, or disclosing the finding early.

## Why This Is Needed

[`docs/security/vulnerability-remediation.md`](../../../security/vulnerability-remediation.md) defines the confidentiality rules, the triage and the disclosure paths. It names "a draft GitHub security advisory" as a possible case record, but does not say how to work with one. The gaps:

- With this repository's rulesets, the advisory page offers no way to merge the temporary private fork. It warns that repository rules may block the advisory.
- A public pull request, merged at once, works instead, but it makes the fix public before the advisory.
- No document says who pushes, who opens the private pull request, where platform checks run, or what must be saved before publication deletes the fork.

The maintainer wants to keep GitHub's advisory feature, because publishing an advisory there notifies Dependabot and other services. So the process has to fit the feature, and the repository's rulesets have to be understood together with it.

## Roles

The public process uses roles only. How a person or an agent environment fills a role (accounts, tokens, machines) is outside this repository.

| Role | In this process |
| --- | --- |
| Maintainer | Has administration rights. Owns the advisory, its private fork, every merge and the publication |
| Contributor | Has no rights beyond a public fork. Prepares the analysis, the specification, the fix and the tests locally, and the exact commands a maintainer may need |
| Reporter | Reported the finding. Is told about progress and approves the credit |

## Maintainer Decisions

Given by the maintainer in the working sessions of 2026-12-15:

| ID | Decision |
| --- | --- |
| D1 | Keep GitHub's advisory feature. Dropping it to avoid the merge problem is not an option |
| D2 | An external-contributor account is never added to an advisory or to its private fork. The contributor prepares the fix locally; a maintainer pushes it and opens the pull request in the private fork |
| D3 | Every call that needs more than contributor rights is made with a maintainer's account, one approved call at a time |
| D4 | The policy of [`docs/github-rulesets.md`](../../../github-rulesets.md) stays: no ruleset is disabled to merge. SI-1 therefore proposes a throwaway repository for its experiment |
| D5 | An advisory may be published without a release. It then names the fixing commit on `develop` |
| D6 | The public documents describe roles and steps. They contain no detail of a specific advisory |

The reason for D2 is an observed effect: an external account that accepted the invitation to a private fork became an outside collaborator of the organization, and its access token stopped working for the organization's repositories until the account was removed. That the organization's token policy causes it is a reading, not a confirmed fact.

## Scope

### In Scope

- Finding out how, and under which ruleset configuration, an advisory's private fork can be merged.
- One documented process from the report to the close-out, including the fallback when the private merge is not possible.
- Agent skills for the process, where a skill adds something the document does not give.
- Changes to `docs/github-rulesets.md` that follow from the investigation.

### Out of Scope

- The details, the fix or the status of any specific advisory.
- The setup of a person's or an agent's environment.
- Public scanner findings and published CVEs. They keep their own process ([`public-scanner-findings.md`](../../../security/public-scanner-findings.md), [`analysis/README.md`](../../../security/analysis/README.md)).
- A tool that automates the advisory merge. It is proposed as a new issue only if the investigation shows a need.
- The scheduled comparison of live and documented rulesets (#2639).

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue | Local Spec | Status | Notes |
| --- | --- | --- | --- | --- |
| 1 | #3322 - SI-1: Find out how to merge an advisory's private fork with the repository's rulesets | [`3322-3321-si-1-merge-private-fork-with-rulesets/ISSUE.md`](../3322-3321-si-1-merge-private-fork-with-rulesets/ISSUE.md) | TODO | No dependency. Needs a maintainer's account and clicks |
| 2 | #3323 - SI-2: Document the security advisory process from report to close-out | [`3323-3321-si-2-document-the-process/ISSUE.md`](../3323-3321-si-2-document-the-process/ISSUE.md) | TODO | Only its merge step depends on SI-1. Q4 is answered, so every other step can start at once |

More sub-issues are added when a case shows a gap that these two do not cover.

## Delivery Strategy

The order is by risk: SI-1 answers the question nobody can answer from the documentation, and SI-2 writes down the rest. They can run in parallel, because SI-2 documents the known fallback (a public pull request merged at once) until SI-1 has a result.

A real case that arrives before the EPIC is complete does not wait for it. It follows the current `vulnerability-remediation.md`, and uses the fallback, or a publication without a release, under the conditions of decision Q4 of SI-2 (2026-12-22): for an exploitable finding, only when the maintainer decides it for that case, and with the reporter's agreement when the intake date of the report is the day the published document changes, or earlier.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an issue-local retrospective for reusable lessons, material design changes, or meaningful deviations from the plan; otherwise record why one was unnecessary in the issue progress log.

### Phase 1: Understand and document

- Outcome: SI-1 has tested answers and a maintainer decision; SI-2's document covers every step, with the fallback for the merge.
- Exit criteria: both pull requests are merged, and the merge step names a permitted path for every kind of finding, exploitable ones included: the tested private merge, or the fallback where the disclosure rule allows it. If one kind has no path, the phase stays open until the maintainer resolves it.

### Phase 2: Confirm in practice

- Outcome: one real advisory is handled from start to close-out with the document.
- Exit criteria: the gaps found are fixed in the document, without naming the case. If no case is available, the maintainer decides whether the EPIC closes without this phase.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer (PR #3306, merged 2026-12-22)
- [x] GitHub epic issue created and issue number added to this spec
- [x] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-15 19:20 UTC - Claude Code (Claude Opus 5.5) - Drafted the EPIC and the SI-1 and SI-2 specifications from the maintainer's decisions of 2026-12-15 and the experience of the first advisory with a private fork. No GitHub issue is created until the maintainer asks for it.
- 2026-12-17 09:53 UTC - Claude Code (Claude Opus 5.5) - Processed the review of da2ce7 on the specification pull request: the account of one case is removed from the three drafts, and the fallback is limited to what the existing disclosure rule accepts until the maintainer answers Q4 of SI-2.
- 2026-12-17 10:19 UTC - Claude Code (Claude Opus 5.5) - Processed the review of CodeRabbit: phase 1 needs a permitted merge path for every kind of finding, and Q4 of SI-2 also covers a publication without a release.
- 2026-12-22 16:28 UTC - Claude Code (Claude Opus 5.6) - The specification pull request #3306 was merged. On the maintainer's instruction of 2026-12-22, given in the authoring session, created the issues #3321 (this EPIC), #3322 (SI-1) and #3323 (SI-2), and moved the three specifications to `docs/issues/open/`. Q4 of SI-2 is still open.
- 2026-12-22 16:36 UTC - Claude Code (Claude Opus 5.6) - Processed the review of CodeRabbit: unticked the acceptance criterion about created and linked subissues, because the author of the work does not tick a criterion. A reviewer ticks it after checking it.
- 2026-12-22 17:05 UTC - Claude Code (Claude Opus 5.6) - Processed the review of da2ce7 on pull request #3324: the note of SI-2 in the subissues table says that its steps 7 to 10 wait for Q4.
- 2026-12-22 17:25 UTC - Claude Code (Claude Fable 5.2) - The maintainer answered Q4 of SI-2 on 2026-12-22, in the authoring session: exploitable findings may also become public before a release, when the maintainer decides it for that case. No step of SI-2 waits for a question now.
- 2026-12-22 20:05 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided on 2026-12-22, in the authoring session, how a reporter objects under Q4 of SI-2 and which reports the rule covers. A report received before the published document changes still needs the reporter's agreement.
- 2026-12-23 09:08 UTC - Claude Code (Claude Fable 5.2) - Processed the sixth review of da2ce7 on pull request #3324: the sentence on a real case uses the intake date of the report, as SI-2 does.

## Acceptance Criteria

- [ ] AC1: The repository states, with evidence, whether and how an advisory's private fork can be merged with its rulesets, and the maintainer's decision is recorded in an ADR.
- [ ] AC2: `docs/security/vulnerability-remediation.md` covers every step from the report to the close-out, each with the role that does it.
- [ ] AC3: `docs/github-rulesets.md` agrees with the decision of AC1 and with the live rulesets.
- [ ] AC4: One real advisory was handled with the document, or the maintainer decided to close without it, and the gaps found are fixed.
- [ ] AC5: No document of this EPIC identifies a specific advisory, its weakness or its reporter.
- [ ] All required subissues are created and linked.
- [ ] Epic status reflects actual state of linked subissues.
- [ ] Every completed subissue includes automated and manual verification evidence, a post-implementation acceptance criteria review, and an implementation completion review.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | SI-1 evidence file and ADR |
| AC2 | TODO | SI-2 pull request |
| AC3 | TODO | Comparison with the commands in `docs/github-rulesets.md` |
| AC4 | TODO | Progress log entry without case details |
| AC5 | TODO | Read of every changed file before each pull request |

## Risks and Trade-offs

- **These public documents could hint at an open finding.** They state only what is needed to improve the process, and never whether other cases exist. A lesson that would point to an open case waits until that case is disclosed.
- **The answer may be that the private merge needs a weaker ruleset.** Then protection and confidentiality compete. SI-1 brings the options and their costs to the maintainer; it does not choose.
- **GitHub may change the behavior.** The evidence records the date of each observation, and the document says how to notice that it is out of date.

## References

- Process: [`docs/security/vulnerability-remediation.md`](../../../security/vulnerability-remediation.md), [`SECURITY.md`](../../../../SECURITY.md)
- Rulesets: [`docs/github-rulesets.md`](../../../github-rulesets.md)
- Related issues: #2142 (defined the remediation process), #2639 (scheduled ruleset audit), #2507 (a disabled ruleset that went unnoticed)
