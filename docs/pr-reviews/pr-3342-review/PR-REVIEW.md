---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3342 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3342.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3342-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3342-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3342-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3342-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3342-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3342-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3342-f7 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The EPIC departs from the advisory on the classical groups without saying who decided it

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044650
- Concern: The text answered the advisory's action to leave no classical defaults with "Finding 02 keeps that fallback", with a reason but no owner. Finding 02 lists the fallback only as idea 5, and the maintainer decided findings 01, 03, 07 and 10 individually, not 02. The reviewer also asked what "the approved profile" is.
- Solution: The bullet now says that keeping the fallback is the author's proposal, not a decision, and that the maintainer decides it when the specification for finding 02 is written. It also says that the advisory defines the approved profile only through its appendix (CNSA 2.0, and CNSA 1.0 as an interim choice), and that the hybrid group does not meet CNSA 2.0 either.
- Current-tree verification: Read the action 5 bullet of `Why This Is Needed` in the EPIC: it holds the sentence "Keeping that fallback is the author's proposal, not a decision" and the sentence on the appendix. `grep -n 'Finding 02 keeps that fallback'` on the EPIC returns nothing.
- Resolution reference: docs(issues): [#3286] mark keeping the classical groups as the author's proposal
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024176013

### F2 - Neither linked finding covers removing weaker curves and deprecated Diffie-Hellman groups

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044659
- Concern: The EPIC paired the advisory's step to remove weaker curves and deprecated Diffie-Hellman groups with findings 02 and 03, but neither mentions it, and finding 02 keeps the classical groups.
- Solution: Finding 02 now has idea 6, an open point: the advisory asks to remove weaker curves and groups, the current classical defaults are X25519, P-256 and P-384, and the specification decides which stay. The EPIC bullet says that no finding removes curves or groups yet and that finding 02 records it as an open point.
- Current-tree verification: Read idea 6 of `Ideas for the fix` in finding 02 and the action 2 bullet of the EPIC.
- Resolution reference: docs(issues): [#3286] record removing weaker groups as an open point of finding 02
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024176333

### F3 - The matched finding still says there is no source for a replacement key type

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044665
- Concern: Finding 06 said there is no source for a key type to recommend instead of RSA-2048, while the EPIC now cites the advisory, which names RSA 3072 and P-384. The reviewer asked to cite S3 there, to say whether advice about root certificates applies to a self-signed test certificate, and to check the watch-list row.
- Solution: Finding 06 now cites S3 in `Ideas for the fix`, `Evidence` and `Not verified`, and says that the documentation example is a self-signed certificate for local testing, not a root, so the advisory is a source for key types and not a rule for the example; the specification decides. The watch-list row now says to recommend no post-quantum key type yet.
- Current-tree verification: `grep -n 'S3' findings/06-documentation-recommends-rsa-2048-certificates.md` returns three lines. `grep -n 'No source yet' findings/06-documentation-recommends-rsa-2048-certificates.md` returns nothing. Read the `Post-quantum TLS certificates` row of the watch list.
- Resolution reference: docs(issues): [#3286] cite the NSA advisory in finding 06
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024176679

### F4 - Two statements written while the advisory was unread no longer fit the new text

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044672
- Concern: `Risks and Trade-offs` said that the advisory names no algorithm, while the new text lists several. `Out of Scope` said that its description of CNSA 2.0 was not checked against the primary documents, while the advisory now confirms part of it.
- Solution: The risk now says that the advisory does not name the affected algorithms. The CNSA 2.0 point in `Out of Scope` now says what S3 confirms (CNSA 2.0 is the post-quantum suite for national security systems; ML-KEM-1024 for key establishment) and that "military and classified networks" is the author's gloss. FIPS 140 is still unchecked.
- Current-tree verification: Read the first point of `Risks and Trade-offs` and the CNSA 2.0 point of `Out of Scope` in the EPIC.
- Resolution reference: docs(issues): [#3286] align the risks and out-of-scope text with the NSA advisory
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024177005

### F5 - The text announces six actions, but four bullets follow

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044681
- Concern: The EPIC said the advisory orders six actions and listed four, without naming the others.
- Solution: A paragraph now names the actions left out and why: the certificate authorities of action 3 and action 6 are for organizations that run infrastructure; action 4's certificates are finding 06 and re-signing software does not apply because the tracker signs nothing (finding 10); action 5's software updates are keeping `rustls` and `aws-lc-rs` current. The first version of that paragraph said that action 3 does not apply while a bullet took the root sizes from it; a second commit numbered each bullet with its action and fixed the paragraph.
- Current-tree verification: Read the bullets and the paragraph after them in `Why This Is Needed`: the bullets name actions 1, 2, 3 and 5, and the paragraph names actions 3, 4, 5 and 6.
- Resolution reference: docs(issues): [#3286] name the NSA advisory actions that the EPIC leaves out; docs(issues): [#3286] number the NSA advisory actions in the EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024177329

### F6 - Say whether the wider audience changes the release plan

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044687
- Concern: The release plan of 2026-12-10 was decided while the EPIC described the advisory as addressed to national security systems. The reviewer suggested a line saying whether the maintainer keeps the plan.
- Solution: The maintainer has not answered, so the EPIC now asks it as open question 3, marked open, with the plan's reason and the note that it does not depend on the audience.
- Current-tree verification: Read open question 3 in `Open Questions` of the EPIC.
- Resolution reference: docs(issues): [#3286] ask whether the NSA advisory's audience changes the release plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024177701

### F7 - The pull request description names no validation and does not use the usual issue link

- PR number: 3342
- Source review ID: 6468605256
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024044694
- Concern: The description said "Part of #3286" and named no check, while the `open-pull-request` skill asks for `Related to` on a specification-only change and for the validation performed.
- Solution: The pull request description now starts with `Related to #3286` and has a `Validation` section that names the checks that ran.
- Current-tree verification: `gh-bot pr view 3342 --repo torrust/torrust-tracker --json body` shows `Related to #3286` and the `Validation` section.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024179492
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3342#discussion_r5024179492

## Processing Log

- 2026-12-22 21:18 UTC - Started audit. Review 6468605256 by `da2ce7` (approved) holds seven inline findings, F1 to F7.
  Comment 7967279960 by `coderabbitai[bot]` only reports its review limit; review 6468257902 by
  `claude[bot]` only says that automated review is disabled for forks. Neither holds a finding.
- 2026-12-22 21:30 UTC - Pushed the fixes of F1 to F6, edited the pull request description for F7, replied
  on the seven threads, recorded the reply URLs and resolved the threads.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
