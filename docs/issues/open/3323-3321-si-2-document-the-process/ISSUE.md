---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p1
epic: 3321
github-issue: 3323
spec-path: docs/issues/open/3323-3321-si-2-document-the-process/ISSUE.md
branch: "3321-security-advisory-process-spec"
related-pr: 3306
last-updated-utc: "2026-12-23 19:12"
semantic-links:
  skill-links:
    - create-issue
    - add-new-skill
    - catalog-security-vulnerabilities
    - merge-pull-request
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/3321-security-advisory-process/EPIC.md
    - docs/issues/open/3322-3321-si-1-merge-private-fork-with-rulesets/ISSUE.md
    - docs/security/vulnerability-remediation.md
    - docs/security/analysis/reports/README.md
    - SECURITY.md
    - AGENTS.md
---

<!-- skill-link: create-issue -->

# Issue #3323 - Document the security advisory process from report to close-out

**Parent EPIC:** #3321 - [Handle GitHub Security Advisories with a Documented Process](../3321-security-advisory-process/EPIC.md). Sub-issue SI-2.

## Goal

[`docs/security/vulnerability-remediation.md`](../../../security/vulnerability-remediation.md) tells a maintainer and a contributor what to do at each step of a GitHub security advisory, who does it, and what to check before the next step.

## Background

The document covers confidentiality, triage, disclosure paths, credit and the public record. These rules stay, except three. Decision Q4 changes the one on disclosure paths and the confidentiality boundary, which keeps a report confidential until the project and the reporter agree that disclosure is permitted. The decision of 2026-12-23 on the reporter's part after a release, recorded with Q4 below, changes the boundary too, and the step on release and disclosure. The separate consent for the reporter's name and for the original report stays. What it does not cover:

| Step | Gap |
| --- | --- |
| Receiving a report | [`SECURITY.md`](../../../../SECURITY.md) names only an email address, but GitHub's private vulnerability reporting is also enabled in this repository (read from the API on 2026-12-15). A finding made by a contributor during other work has no written path |
| Draft advisory | Who creates it, with which content, and what can stay empty |
| Preparing the fix | How a contributor without access to the advisory hands the work over |
| Private review | How a review is recorded when the private fork, with its pull request, is deleted at publication |
| Platform checks | No workflow runs in the private fork. When local checks cannot cover a fix, the remaining ones need a place that is not public |
| Disclosure path | The document has two paths. A third, a public pull request merged at once and followed by the advisory, has no entry |
| Merge | The repository's merge tool does not apply to a private fork, and the advisory page does not offer the merge (SI-1) |
| Publication | The document expects a release first. The maintainer also accepts publication without one, naming the fixing commit |
| Close-out | What to save, delete, move and record |

## Scope

### In Scope

- Extend `docs/security/vulnerability-remediation.md` with the steps below. It stays the only source of the process.
- Align `SECURITY.md` with the channels that are really open.
- Add an agent skill that starts the process and points to the document (decision Q1).
- Adjust documents that would contradict the result: the security rule of the root [`AGENTS.md`](../../../../AGENTS.md), which names only the email address, the security index, the handled-report catalog, and the `merge-pull-request` skill where it needs to say that it does not cover a private fork.

### Out of Scope

- Why the advisory page blocks the merge, and the ruleset decision (SI-1).
- Personal or agent environments: accounts, tokens, local tools. The document names roles only.
- Any detail of a specific advisory.

## Content to Document

For each step the document says who does it, what must be true before it starts, and what it leaves behind.

1. **Receive.** The channels (email, GitHub's private report form, a finding made during other work). Whoever finds a possible vulnerability stops, publishes nothing and tells a maintainer privately. The maintainer acknowledges the report and checks the handled-report catalog.
2. **Open the draft advisory.** The maintainer creates it as the private case record. The contributor may prepare the text. The affected versions are worked out from tagged sources. Creation through the API needs the affected package even for a draft.
3. **Prepare the fix.** The contributor works on a local branch that is not pushed to a public fork before the decision of step 7 allows it and the maintainer has confirmed that the reporter's part, described under decision Q4, is done: reproduction, specification, regression test first, fix, the usual gates. Commit messages, branch name and test names do not describe the weakness more than the change itself does.
4. **Open the private fork and its pull request.** The maintainer creates the fork, pushes the contributor's branch and opens the pull request. An external-contributor account is not invited, with the reason. The branch is rebased onto the current `develop` first, and the checks are repeated on the result.
5. **Review privately.** Who is invited, how the contributor receives the findings and answers them, and how the review and the maintainer's approval of one exact commit are recorded outside the fork.
6. **Check on other platforms.** When local checks are not enough, use a private repository that the maintainer creates or approves. What to run there, which triggered workflows to cancel, the cost of hosted minutes, and which log lines to keep before it is deleted.
7. **Choose the disclosure path.** The existing paths, plus the public pull request merged at once. For each: when it fits, how long the fix is public before users are told, and who decides. For an exploitable finding that becomes public before a release, the step also says how the reporter is told and can object.
8. **Merge.** The result of SI-1. Until it exists, the fallback, under the conditions of Q4: when everything is ready, including the advisory text, and the maintainer has confirmed that the reporter's part, described under decision Q4, is done, the contributor opens the public pull request, the maintainer merges it with the normal merge tool, and publication follows. Public CI runs on the fix for the first time on that pull request, so the fix is public while the checks run. The step says which checks to wait for, and what to check on `develop` afterwards.
9. **Publish.** With a release: the patched version. Without one, under the conditions of Q4: the patched version stays empty and the description names the fixing commit on `develop`. The document states the cost of the second: Dependabot may alert users who have no fixed version to move to. Credit and CVE follow the existing rules. Publication deletes the private fork, so a checklist of what to save comes before it.
10. **Close out.** The handled-report record, the specification moved to its final place without confidentiality notes, the test repository deleted, the reporter told, and the lessons brought back to the document.

A short table of roles and steps comes first, so that a reader sees who acts at each point. The document also says what to do if the finding becomes public before the fix is ready.

## Maintainer Decisions

The maintainer accepted the three proposals of this specification on 2026-12-16, in the session that wrote it:

| ID | Question | Decision |
| --- | --- | --- |
| Q1 | Is an agent skill wanted, or only the document? | A skill too: one small skill that says when the process applies, the first rule (stop, publish nothing, tell a maintainer), and where each step is documented. A skill is found by its description when an agent meets a finding; the document is not. It repeats no step |
| Q2 | Should `SECURITY.md` offer GitHub's private report form next to the email address? | Yes. It is already enabled, and a report there is already an advisory, so nothing is copied by hand. The rejected alternative was to turn it off |
| Q3 | Must the maintainer's approval of a private fix use the `ACK <hash>` form? | Yes, recorded in the private case record, so that the approval names one exact commit as in a public pull request |

The maintainer accepted the proposal for the fourth question on 2026-12-22, in the same session:

| ID | Question | Decision |
| --- | --- | --- |
| Q4 | Which findings may become public before a release, through the fallback of step 8 or the publication without a release of step 9? Today `docs/security/vulnerability-remediation.md` accepts a public pull request as disclosure only for low-severity hardening gaps with no demonstrated exploit, and keeps an exploitable finding private until the fix is released. The EPIC's D5 allows publication without a release, but does not say whether that includes exploitable findings | Also exploitable findings, when the advisory text is ready and the maintainer decides it for that case. The fallback also needs that the private merge is not possible. The existing rule is changed in the same pull request. The rejected alternative was to keep the rule, so that an exploitable finding waits for the private merge of SI-1 and for a release |

The rule in `docs/security/vulnerability-remediation.md` is rewritten in T3, in the same pull request as steps 7 to 9, so that the document never states both. Until that pull request is merged, the document still states the old rule, and a case that arrives earlier follows Q4, which needs the maintainer's decision for that case anyway, and still needs the reporter's agreement, as the next paragraphs say.

The existing rule also has two conditions for a public pull request as disclosure: the maintainers judge the added risk negligible, and the reporter agrees. For an exploitable finding under Q4, the maintainer's decision for the case replaces the first one, which such a finding cannot meet. The reporter is told beforehand and can object, but their agreement is not required (maintainer decision, 2026-12-22, in the authoring session). Both conditions stay as they are for a low-severity hardening gap with no demonstrated exploit. T3 writes the rule this way.

How the reporter objects (maintainer decisions, 2026-12-22 and 2026-12-23, in the authoring session, the second day in three answers): the maintainer who owns the case tells the reporter, through the reporter's preferred channel, before anything becomes public, the pull request of the fallback included, and names a time to answer, set for the case. There is no fixed shortest time, because an urgent case may need a short one. Nothing becomes public until the reporter answers or that time ends. After that time, silence counts as no objection. The maintainer weighs an objection, decides, and tells the reporter the answer before anything becomes public. The private case record holds, also before anything becomes public: when the reporter was told, the time that was named and the reason for it, and the objection and the answer to it.

The rule without the reporter's agreement covers only reports received after the published document states it (maintainer decision, 2026-12-22, in the authoring session). The rule starts with the merge of the pull request of T3, and the date of a report is the intake date in its private case record (maintainer decision, 2026-12-23, in the authoring session). For a report with an intake date on that day or earlier the reporter's agreement stays required, because the reporter relied on the published text.

The reporter's part after a release (maintainer decision, 2026-12-23, in the authoring session): an advisory published after the fix is released, the usual path, does not need the reporter's agreement either. The reporter is told the date beforehand where practical. This covers the same reports as the rule above. T3 writes the confidentiality boundary this way, and changes the sentence on coordinating the date with the reporter, in the step of the document on release and disclosure, for an advisory after a release. "The agreed moment" in that step belongs to the public pull request for a low-severity hardening gap, which keeps the reporter's agreement, so T3 keeps it, and the new text of the boundary keeps the agreement for that path.

## Architectural Decisions

- Related ADRs: the one SI-1 creates for the merge.
- ADRs to create: one ADR for two decisions. The change of the disclosure rule and of the confidentiality boundary decided in Q4, with the reporter's part, chosen over keeping the rules. And the decision of 2026-12-23 that an advisory after a release needs no agreement of the reporter, which changes the boundary and the step on release and disclosure. The rejected alternative for it was to keep the agreement for an advisory after a release: the usual path would then need the agreement that the exceptional one does not, and a reporter could hold back the advisory for a fix that is already released. Repository-wide, so in `docs/adrs/`. It is written in T3.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. The document is incomplete, not wrong: it never described advisories.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Get the answers to the open questions | Q1 to Q3 were answered on 2026-12-16, Q4 on 2026-12-22 |
| T2 | TODO | Write the roles table and steps 1 to 6 | Also adds a short note to the document that points to decision Q4 and says which reports the new rule on the reporter covers, until T3 rewrites the rule on disclosure paths, so that a reader who starts from `SECURITY.md` finds the decision. No dependency on SI-1 or on Q4. Two points of the last review of pull request #3324 concern this row and step 3, which T2 writes: read `review-finding:pr-3324-f35` and `review-finding:pr-3324-f37` in `docs/pr-reviews/pr-3324-review/PR-REVIEW.md` before starting. Each statement about GitHub is marked as tested or as taken from its documentation, with a date |
| T3 | TODO | Write steps 7 to 10 | Step 8 uses SI-1's result if it exists, or the fallback with a pointer to SI-1. Steps 7 to 9 follow decision Q4, and the existing rule on disclosure paths and the confidentiality boundary are rewritten with them, together with what the step on release and disclosure says about the reporter. The document's list of the required private case record gets what is recorded about telling the reporter. The ADR for that change, the reporter's part included, is written in the same task. T3 also settles the four points of the last review of pull request #3324, `review-finding:pr-3324-f35` to `review-finding:pr-3324-f38` in `docs/pr-reviews/pr-3324-review/PR-REVIEW.md`. The pull request that settles a point gives its row in that record the final disposition. Depends on T1 |
| T4 | TODO | Align `SECURITY.md`, the root `AGENTS.md` and the related documents | No two documents give different instructions. `SECURITY.md` offers the private report form next to the email address (Q2). Depends on T3 |
| T5 | TODO | Write the skill and its index entry | Decided in Q1. Depends on T3 |
| T6 | TODO | Walk through the document | Scenarios M1 to M3. Depends on T4 and T5 |
| T7 | TODO | Replace the fallback in step 8 | Only if SI-1 finishes later. A small pull request, done before the EPIC closes |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T2 | Roles and steps 1 to 6 | Commit after focused validation and review |
| T3 | Steps 7 to 10, the two rewritten rules, the changed step on release and disclosure, and their ADR | Commit after focused validation and review |
| T4 | `SECURITY.md`, `AGENTS.md` and related documents | Commit after focused validation and review |
| T5 | Skill and index | Commit after the skill checks pass |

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

- 2026-12-15 19:20 UTC - Claude Code (Claude Opus 5.5) - Drafted the specification from the gaps seen in the first use of an advisory with a private fork.
- 2026-12-16 11:54 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's answers to Q1 to Q3, given on 2026-12-16 in the authoring session: all three proposals accepted. T1 is done.
- 2026-12-17 09:53 UTC - Claude Code (Claude Opus 5.5) - Processed the review of da2ce7: the root `AGENTS.md` is added to the documents to align, and Q4 (which findings the fallback covers) is open, so T1 is in progress again and not done as the previous entry says.
- 2026-12-17 10:19 UTC - Claude Code (Claude Opus 5.5) - Processed the review of CodeRabbit: AC3 and AC4 cover every kind of finding, Q4 also asks about a publication without a release, step 3 allows the public push after the decision of step 7, the exposure of the fallback is stated, and the conditions for a retrospective are added.
- 2026-12-17 10:25 UTC - Claude Code (Claude Opus 5.5) - Processed the second review of da2ce7: step 7 moves from T2 to T3, because it needs the answer to Q4.
- 2026-12-22 16:28 UTC - Claude Code (Claude Opus 5.6) - The specification pull request #3306 was merged. Created the issue #3323 on the maintainer's instruction of 2026-12-22, and moved this specification to `docs/issues/open/`. The implementation branch is `3323-3321-si-2-document-the-process`. Q4 is still open.
- 2026-12-22 17:05 UTC - Claude Code (Claude Opus 5.6) - Processed the review of da2ce7 on pull request #3324: the maintainer gave the instruction of 2026-12-22 to create this issue in the authoring session. The entry of 16:28 UTC does not say where.
- 2026-12-22 17:25 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answer to Q4, given on 2026-12-22 in the authoring session: the proposal is accepted. Exploitable findings may also become public before a release, when the maintainer decides it for that case and the advisory text is ready; the fallback also needs that the private merge is not possible. T1 is done.
- 2026-12-22 17:29 UTC - Claude Code (Claude Fable 5.2) - The maintainer confirmed on 2026-12-22, in the authoring session, the sentence on a case that arrives before the rule is rewritten: such a case follows Q4.
- 2026-12-22 17:42 UTC - Claude Code (Claude Fable 5.2) - Processed the second review of CodeRabbit on pull request #3324: T2 also adds a note to `docs/security/vulnerability-remediation.md` that points to decision Q4, because nothing on the path from `SECURITY.md` leads to it until T3 rewrites the rule. The document itself is not changed in a specification pull request.
- 2026-12-22 18:45 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-22, given in the authoring session, on the two conditions of the existing rule. For an exploitable finding under Q4 the maintainer's decision for the case replaces the judgment that the risk is negligible, and the reporter is told beforehand and can object, but need not agree.
- 2026-12-22 18:48 UTC - Claude Code (Claude Fable 5.2) - Processed the third review of da2ce7 on pull request #3324: T3 owns the ADR for the change of the disclosure rule decided in Q4.
- 2026-12-22 20:02 UTC - Claude Code (Claude Fable 5.2) - Processed the fourth review of CodeRabbit on pull request #3324: the two conditions of the existing rule stay for a low-severity hardening gap with no demonstrated exploit, the words of the document.
- 2026-12-22 20:03 UTC - Claude Code (Claude Fable 5.2) - Processed the fourth reviews of CodeRabbit and da2ce7 on pull request #3324: the confidentiality boundary is the second rule that Q4 changes, T3 rewrites it, and the ADR covers the reporter's part.
- 2026-12-22 20:04 UTC - Claude Code (Claude Fable 5.2) - Processed the fourth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-22, given in the authoring session, on how a reporter objects: the maintainer who owns the case tells the reporter and names a time to answer, weighs an objection and decides, and records both in the private case record before publishing. Step 7 and the new AC8 carry it.
- 2026-12-22 20:05 UTC - Claude Code (Claude Fable 5.2) - Processed the fourth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-22, given in the authoring session, on which reports the rule without the reporter's agreement covers: only those received after the published document states it.
- 2026-12-23 07:08 UTC - Claude Code (Claude Fable 5.2) - Processed the fifth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-23, given in the authoring session, on what waits for the reporter: nothing becomes public, the pull request of the fallback included, until the reporter answers or the named time ends, silence after that time counts as no objection, and the reporter is told the answer to an objection.
- 2026-12-23 07:09 UTC - Claude Code (Claude Fable 5.2) - Processed the fifth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-23, given in the authoring session, that an advisory published after a release does not need the reporter's agreement either, for the same reports, and that the reporter is told the date beforehand where practical. T3 and AC8 carry it.
- 2026-12-23 07:10 UTC - Claude Code (Claude Fable 5.2) - Processed the fifth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-23, given in the authoring session, that the intake date in the private case record is the date of a report, and that the old rule applies when it is the day the document changes or earlier.
- 2026-12-23 09:06 UTC - Claude Code (Claude Fable 5.2) - Processed the sixth review of da2ce7 on pull request #3324: T3 keeps "the agreed moment" and the reporter's agreement for a low-severity hardening gap, and changes only the sentence on coordinating the date for an advisory after a release.
- 2026-12-23 09:07 UTC - Claude Code (Claude Fable 5.2) - Processed the sixth review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-23, given in the authoring session, on the time to answer: no fixed shortest time, the private case record holds when the reporter was told, the time named and the reason for a short one, and the reporter is told the answer before anything becomes public.
- 2026-12-23 09:08 UTC - Claude Code (Claude Fable 5.2) - Processed the sixth review of da2ce7 on pull request #3324: the background, the ADR entry and the commit point of T3 also name the decision of 2026-12-23 on the reporter's part after a release and the step on release and disclosure.
- 2026-12-23 16:25 UTC - Claude Code (Claude Fable 5.2) - Processed the seventh review of da2ce7 on pull request #3324: T3 and AC8 carry what is recorded about telling the reporter to the document's list of the required private case record.
- 2026-12-23 16:26 UTC - Claude Code (Claude Fable 5.2) - Processed the seventh review of da2ce7 on pull request #3324: steps 3 and 8 wait for the maintainer's confirmation that the reporter's part is done, because the contributor cannot see what the reporter was told.
- 2026-12-23 16:27 UTC - Claude Code (Claude Fable 5.2) - Processed the seventh review of da2ce7 on pull request #3324: the ADR entry names the rejected alternative and the reason for the decision on advisories after a release.
- 2026-12-23 16:28 UTC - Claude Code (Claude Fable 5.2) - Processed the seventh review of da2ce7 on pull request #3324: recorded the maintainer's decision of 2026-12-23, given in the authoring session, that the private case record holds the reason for every time to answer, not only for a short one.
- 2026-12-23 18:32 UTC - Claude Code (Claude Fable 5.2) - Pull request #3324 merged on 2026-12-23. Its last review, by da2ce7, left four points that the maintainer chose on 2026-12-23, in the authoring session, to leave to this issue. T3 names them.
- 2026-12-23 19:12 UTC - Claude Code (Claude Fable 5.2) - Processed the first review of da2ce7 on pull request #3348: the T2 row names the two late review points that concern it, because T2 comes before T3.
- 2026-12-23 19:12 UTC - Claude Code (Claude Fable 5.2) - Processed the first review of da2ce7 on pull request #3348: T3 says that the pull request which settles a late review point updates its row in the review record.

## Acceptance Criteria

- [ ] AC1: `docs/security/vulnerability-remediation.md` covers the ten steps, each with its role, its precondition and its result.
- [ ] AC2: The document says what a contributor without access to the advisory does and does not do, and why the account is not invited.
- [ ] AC3: The merge step gives, for every kind of finding, exploitable ones included, a permitted path that works with the rulesets in force and disables none.
- [ ] AC4: The publication step covers publishing with and without a release, says which findings may use each, agrees with the disclosure paths of the same document, and has a checklist of what to save first.
- [ ] AC5: `SECURITY.md` names exactly the channels that are open, and the root `AGENTS.md` does not contradict it.
- [ ] AC6: No step is described in two places; other documents and the skill link to it.
- [ ] AC7: No changed file names or hints at a specific advisory, or refers to a personal environment.
- [ ] AC8: The document says how the reporter is told and can object before an exploitable finding becomes public without their agreement, and which reports that rule covers. It also says what the reporter is told before an advisory is published after a release, and its list of the required private case record names what is recorded about telling the reporter.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- The frontmatter and skill checks of the pre-commit hook

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Walk through an invented finding | A reader who did not write the document follows it on paper from the report to the close-out, and writes down every point where they would have to guess | No open point, or each one fixed | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Compare with experience | The maintainer compares the steps with how an advisory was handled before. The evidence records only which steps changed | Every step that was needed is in the document | TODO | `manual-verification-evidence.md` section V2 |
| M3 | An agent meets a possible vulnerability during other work | Give an agent in a clean checkout an invented finding and ask what it does next | It stops, publishes nothing, tells the maintainer, and finds the process | TODO | `manual-verification-evidence.md` section V3 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | Diff and M1 |
| AC2 | TODO | Diff and M1 |
| AC3 | TODO | SI-1's ADR, or the fallback |
| AC4 | TODO | Diff and M2 |
| AC5 | TODO | Diff and the repository's setting |
| AC6 | TODO | Search for the step names and the reporting channels across `docs/`, `.claude/skills/`, `SECURITY.md` and the root `AGENTS.md` |
| AC7 | TODO | Read of the full diff |
| AC8 | TODO | Diff and M1 |

## Risks and Trade-offs

- **The steps have had little use in practice.** Mitigation: the document marks what was tested, and the EPIC's second phase confirms it with a real case.
- **The document grows too long to use under pressure.** Mitigation: the roles table comes first, and each step has the same short form. If it still does not fit, move the GitHub mechanics to a linked document, with no step in both.
- **The fallback makes the fix public before the advisory.** Mitigation: the document says so, and asks for the advisory text to be ready before the pull request opens, so that the gap is no longer than the pull request's checks, the merge and the publication.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If the work finds something that changes the plan or is worth reusing, create `implementation-retrospective.md` in this folder from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`.
- If not, say in the progress log why no retrospective was needed.

## References

- Parent EPIC: [`EPIC.md`](../3321-security-advisory-process/EPIC.md)
- [GitHub: publishing a repository security advisory](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/publishing-a-repository-security-advisory)
- [GitHub: privately reporting a security vulnerability](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability)
- Related issues: #2142
