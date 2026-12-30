---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 3286
github-issue: 3353
spec-path: docs/issues/closed/3353-3286-security-guide-for-operators/ISSUE.md
branch: "3353-3286-security-guide-for-operators"
related-pr: 3381
last-updated-utc: "2026-12-29 16:39"
semantic-links:
  skill-links:
    - create-issue
    - write-markdown-docs
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-markdown-docs/SKILL.md
    - docs/security/README.md
    - docs/security/operator-guide.md
    - docs/index.md
    - docs/containers.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
---

<!-- skill-link: create-issue -->

# Issue #3353 - Add a security guide for operators to the documentation

**Parent EPIC:** #3286 - Audit the tracker's cryptography and prepare it for post-quantum
migration. Its spec is
[cryptography audit and post-quantum readiness](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md).
The parent was proposed by the session that wrote the audit on 2026-12-14. The maintainer
confirms it, with the rest of this specification, in the review of the spec-only pull request.

## Goal

The documentation has one short page that tells an operator what the tracker protects with
cryptography, what it does not, how to set it up securely, and which gaps are known and
postponed. The page exists before the next major tracker release (4.0.0).

## Background

The cryptography audit was merged as a draft EPIC on 2026-12-11 (pull request #3217). Its
[Release Plan](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md#release-plan) records
the maintainer's decision of 2026-12-10: most findings wait until after the release, and before
the release the documentation gets "a short security section in the documentation, which says
what is secure, what is not, and how to set the tracker up".

Today that information is spread over the audit's eleven finding files, `docs/containers.md`,
the README and module documentation. `docs/security/` describes processes for maintainers
(triage, scanning, disclosure), not how to run a tracker.

Classification: `task`. It adds documentation and changes no behaviour.

## Scope

### In Scope

- A new page, `docs/security/operator-guide.md`, with these parts:
  - what the tracker protects (TLS for the HTTP tracker and the REST API, the REST API token,
    the UDP connection ID, the keys of a private tracker, secrets in request logs);
  - what it does not protect (announces over plain HTTP and UDP, the health check API,
    database connections, stored keys, unsigned releases);
  - how to set it up securely with what exists (TLS in the tracker or in a reverse proxy, the
    API token, private interfaces for the API and the health check, the database, UDP
    connection ID validation);
  - the changes planned before 4.0.0 in other issues (findings 01, 03, 07 and the installer
    pin of finding 10), marked as planned until each is merged;
  - the known gaps that are postponed, each with a link to its finding file;
  - the post-quantum position.
- Links to the page from `docs/index.md`, `docs/security/README.md` and the "SSL Certificates"
  section of `docs/containers.md`.
- A line in the progress log of the audit EPIC with the link to this work.

### Out of Scope

- Any change of behaviour, configuration or code.
- Fixing a finding. Each finding gets its own issue.
- Changing the token recipe in the README (part of finding 07) and the certificate example
  (finding 06).
- Recommendations that the audit marks as lacking a source (findings 06, 08 and 09). The page
  only repeats what those finding files say.
- Server-side database settings (for example, making the database server refuse connections
  without TLS). They would help today, but the audit lists no source for them.
- The maintained cryptography inventory in `docs/security/` and the cryptographic-agility ADR.
  The EPIC plans them for later.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none known. The page records no decision; it reports decisions that the
  audit EPIC already records.

Decisions of this specification, for the maintainer to confirm:

1. **Place: `docs/security/operator-guide.md`.** The EPIC names `docs/security/` as the future
   home of security documentation. `SECURITY.md` stays the disclosure policy.
   `docs/containers.md` keeps its how-to steps, and the new page links to them instead of
   repeating them.
2. **Evidence rule.** Every statement links to code, to a finding file or to a source of the
   EPIC's sources list (cited by ID). Code is linked by file, without line numbers, because
   line numbers go stale.
3. **Merged versus planned.** The page states the commit of `develop` it describes. A change
   that is decided and not merged is marked "Planned before 4.0.0". The pull request that
   merges such a change updates the page (see [Risks and Trade-offs](#risks-and-trade-offs)).

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                      | Notes / Expected Output                                                                                                            |
| --- | ------ | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Write `docs/security/operator-guide.md`   | The page has the parts listed in scope. Verified by M1 and M2                                                                      |
| T2  | DONE   | Link the page                             | `docs/index.md`, `docs/security/README.md` and `docs/containers.md` link to it. Depends on T1                                    |
| T3  | DONE   | Re-check `develop` before the pull request | Findings 01, 03 and 07 and the installer pin of finding 10: what is merged is described as it is, the rest stays marked as planned. The stated commit is updated |
| T4  | DONE   | Update the audit EPIC's progress log      | One line with the link to the issue and the pull request. Depends on T1                                                            |

Strategy: a spec-only pull request first (maintainer's decision of 2026-12-25, given in the
working session of this issue), then one documentation pull request from the branch
`3353-3286-security-guide-for-operators`. The work is small and has no coupling with code. The
spec-only pull request contains this file and the audit record of its own reviews,
`docs/pr-reviews/pr-3360-review/PR-REVIEW.md`, which the `process-pr-review` workflow requires
on a pull request with review findings. The page arrives with the documentation pull
request, which also adds `docs/security/operator-guide.md` to the related artifacts of this
file: the frontmatter validator refuses an artifact that is not tracked yet.

## Commit Points

| Task   | Coherent change set                              | Commit policy                         |
| ------ | ------------------------------------------------ | ------------------------------------- |
| T1, T2 | The page and the links to it                     | Commit after `linter all` passes      |
| T3     | Corrections after re-checking `develop`, if any  | Commit with T1 if done before it      |
| T4     | The EPIC progress log line and this spec's state | Commit after the pull request is open |

Use a Conventional Commit message with the `docs` type, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/3286-security-guide-for-operators/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

- 2026-12-11 12:23 UTC - Claude Code (Claude Fable 5.2) - Drafted this specification and a first
  version of the page from `develop` at commit `f7a20180c`. At that commit none of the changes
  of findings 01, 03 and 07 is merged. - `docs/security/operator-guide.md`
- 2026-12-14 20:12 UTC - Claude Code (Claude Fable 5.2) - The audit EPIC got its GitHub issue, #3286, on
  2026-12-14. Made this draft a subissue of it (`epic: 3286`, folder prefix `3286-`), pending
  the maintainer's confirmation. Pull request #3287, which moves the EPIC folder to
  `docs/issues/open/`, is open and not merged. - #3286
- 2026-12-22 17:39 UTC - Claude Code (Claude Fable 5.2) - Pull request #3287 was merged (commit `1d1933c71`).
  Rebased this work on `develop` and pointed the links of the page and of this specification
  at `docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/`. Re-checked
  `develop` at that commit: none of the changes of findings 01, 03 and 07 is merged, so the
  page still marks them as planned. - #3287
- 2026-12-25 12:56 UTC - Claude Code (Claude Fable 5.2) - The maintainer chose a spec-only pull request
  first (2026-12-25, in the working session of this issue). Created issue #3353 and moved this
  specification to `docs/issues/open/3353-3286-security-guide-for-operators/`. The first version
  of the page stays on a local branch and is not part of the spec-only pull request, so the link
  of the first entry of this log became plain text until the page is merged. The contributor
  account could not link #3353 as a sub-issue of #3286 (the API answered 404) nor set the issue
  type; both are left to a maintainer. - #3353
- 2026-12-25 13:09 UTC - Claude Code (Claude Fable 5.2) - A review of the spec-only pull request found
  that T3, AC5 and M3 checked only findings 01, 03 and 07, although the scope also lists the
  installer pin of finding 10 as planned before 4.0.0. Added the installer pin to the three of
  them and to the first risk. - `review-finding:pr-3360-f1`
- 2026-12-25 19:56 UTC - Claude Code (Claude Fable 5.2) - A review of the spec-only pull request found
  that the strategy said the pull request contains only this file, although it also carries the
  audit record of its reviews. The strategy now names both files. - `review-finding:pr-3360-f5`
- 2026-12-25 20:55 UTC - Claude Code (Claude Fable 5.2) - The spec-only pull request #3360 was merged; the
  maintainer approved the specification there. Added the page and the links to it (T1, T2) from
  the branch `3353-3286-security-guide-for-operators`. Re-checked `develop` at commit `c56dcdcf5`
  (T3): none of the four planned changes is merged, so the page marks the four as planned. Two
  statements of the first version were out of date and were corrected: since issue #3326 updated
  `rustls` to 0.23.49 the server prefers the hybrid key exchange group, and finding 06 now cites
  a source for certificate key types. Ran M1, M2 and M3. Completion review: the result matches
  the specification; no retrospective was needed, because the only discovery, the two outdated
  statements, is what T3 exists to find. - `manual-verification-evidence.md`
- 2026-12-25 20:59 UTC - Claude Code (Claude Fable 5.2) - The task review of round 1 failed: the page
  named a reverse proxy setting that schema 3.0.0 removed, called every private tracker key
  random, gave two pieces of advice under finding 08 that its file does not give, and stated
  three points more strongly than the audit files. Corrected the page, repeated M1 for the
  changed statements and recorded the failure in the evidence. Also corrected the same setting
  name in the note of the Caddy example of `docs/containers.md`, which the page links. The
  documentation of `src/lib.rs` has the same outdated setting and is left for a follow-up. -
  `agent-replies/task-reviewer-t1-r1.json`
- 2026-12-25 21:03 UTC - Claude Code (Claude Fable 5.2) - The task review of round 2 passed, with four
  minor findings, all applied: the page names the certificate that finding 06 leaves open, the
  evidence names the correction commits and the repeated M2, the completion review gives a
  reason that covers the failed first review, and the Caddy note is rewrapped. -
  `agent-replies/task-reviewer-t1-r2.json`
- 2026-12-25 21:12 UTC - Claude Code (Claude Fable 5.2) - Opened pull request #3381 and added the line
  to the progress log of the audit EPIC (T4). AC7 is left for a reviewer to tick. - #3381
- 2026-12-28 11:52 UTC - Claude Code (Claude Fable 5.2) - A review of pull request #3381 found that
  the page and the note of the Caddy example tell the operator to enable `on_reverse_proxy`
  without saying that the listener must then be reachable only from the proxy. Both now state
  that prerequisite. - `review-finding:pr-3381-f1`
- 2026-12-29 12:24 UTC - Claude Code (Claude Sonnet 5.6) - Rebased the branch of pull request #3381.
  `develop` had merged the installer pin of finding 10 (pull request #3391), so the page now
  describes it as merged and marks three changes as planned. Repeated M3 at `51cbcb139`. -
  `manual-verification-evidence.md` section V3
- 2026-12-29 14:29 UTC - Claude Code (Claude Sonnet 5.6) - Pull request #3381 merged on 2026-12-29 and the issue
  closed. AC7 holds: the progress log of the audit EPIC has the entry of 2026-12-25 21:12. Moved
  the specification to `docs/issues/closed/`. - #3353
- 2026-12-29 16:39 UTC - Claude Code (Claude Sonnet 5.6) - Filled the acceptance verification table, which still
  said `TODO`. Found by CodeRabbit on pull request #3434. - `review-finding:pr-3434-f1`

## Acceptance Criteria

- [x] AC1: `docs/security/operator-guide.md` exists and has the six parts listed in scope.
- [x] AC2: Every statement of the page about the tracker's behaviour links to code, to a
      finding file, or to a source of the EPIC's sources list.
- [x] AC3: The page recommends nothing for findings 06, 08 and 09 beyond what their files say.
- [x] AC4: Each of the eleven findings is linked from the page at least once.
- [x] AC5: The page states the commit of `develop` it describes. The changes of findings 01, 03
      and 07 and the installer pin of finding 10 are described as merged only if they are
      merged at that commit; otherwise they are marked as planned.
- [x] AC6: `docs/index.md` and `docs/security/README.md` link to the page.
- [x] AC7: The progress log of the audit EPIC has a line with the link to this work.
- [x] `linter all` exits with code `0`
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`

No tests apply: no code changes.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                 | Human-oriented command/steps                                                                                                                             | Expected Result                                                                 | Status | Evidence                                     |
| --- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Every claim has evidence                 | Read the page statement by statement. For each one, open the linked file or source and check that it says what the page says                             | No statement without a link, and no link that does not support its statement    | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Links resolve                            | List every relative link of the page and check that its target exists at the head of the branch                                                          | Every target exists                                                             | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | Merged versus planned matches `develop`  | At the head of `develop`, check the four places: a TLS field in `[core.database]`, a TLS version setting in `tls_config`, the `token` query parameter in the REST API authentication middleware, and the lines of the `Containerfile` that download the `cargo-binstall` installer (pinned to a release or not) | The page describes each as it is at that commit | DONE   | `manual-verification-evidence.md` section V3 |

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                                    |
| ----- | ---------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| AC1   | DONE                   | The page has six sections: what is protected, what is not, secure setup, planned changes, known gaps, post-quantum position |
| AC2   | DONE                   | `manual-verification-evidence.md` section V1, with the limit stated there for external sources                              |
| AC3   | DONE                   | Section "Failures and Follow-up" of the evidence file; task review `agent-replies/task-reviewer-t1-r2.json`                 |
| AC4   | DONE                   | The page links the eleven finding files, `01` to `11` (checked on 2026-12-29)                                               |
| AC5   | DONE                   | `manual-verification-evidence.md` section V3, repeated at `51cbcb139`                                                       |
| AC6   | DONE                   | `docs/index.md` and `docs/security/README.md` both link `operator-guide.md` (checked on 2026-12-29)                         |
| AC7   | DONE                   | The progress log of the audit EPIC, entry of 2026-12-25 21:12                                                               |

## Risks and Trade-offs

- **The page goes stale when the changes of findings 01, 03 and 07, or the installer pin of
  finding 10, merge.** Work on them is in progress. Mitigation: the page states its commit and
  marks those changes as planned, and each of those pull requests should update the page when
  it merges. If one merges before this pull
  request, this pull request describes it as merged (T3).
- **Links to the finding files break if the audit EPIC folder moves again**, for example to
  `docs/issues/closed/` when the EPIC is closed. Whoever moves it fixes the links of the page in
  the same change. The local link checker of `linter all` fails until they are fixed.
- **The page inherits the audit's limits.** The audit read the code and tested nothing at
  runtime. The page says where a statement was observed on a running tracker (the TLS key
  exchange, in issue #3326).
- **A security page can read as a guarantee.** The page lists what is not protected before it
  says how to set the tracker up, and it links to every known gap.

## Implementation Completion Review

- Retrospective: none needed. The implementation followed the plan. The lesson of the failed first task review, that a check of a setting must find where the configuration puts it and not only that its name exists, is recorded in "Failures and Follow-up" of `manual-verification-evidence.md`.

## References

- Parent EPIC: #3286, `docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md`
- Related PRs: #3217 (the audit draft), #3287 (the move of the EPIC to `docs/issues/open/`)
