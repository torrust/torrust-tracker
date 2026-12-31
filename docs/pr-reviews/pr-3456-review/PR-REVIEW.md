---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3456 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3456>.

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

The line numbers in the `Current-tree verification` fields are historical: each one is the line when
the finding was answered, and later commits move the text. To find a fix now, search for its text or
read the commit that the `Resolution reference` names.

| Finding ID | Review finding reference   | Reviewer           | Severity         | Category      | Relationship | Disposition | Thread state |
| ---------- | -------------------------- | ------------------ | ---------------- | ------------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3456-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3456-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3456-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3456-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3456-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3456-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3456-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3456-f8 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3456-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3456-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3456-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3456-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3456-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3456-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3456-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3456-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3456-f17 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F18 | review-finding:pr-3456-f18 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3456-f19 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3456-f20 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3456-f21 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3456-f22 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3456-f23 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3456-f24 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3456-f25 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3456-f26 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F27 | review-finding:pr-3456-f27 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3456-f28 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F29 | review-finding:pr-3456-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F30 | review-finding:pr-3456-f30 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F31 | review-finding:pr-3456-f31 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3456-f32 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3456-f33 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The guardrail row asks for a `BREAKING CHANGE` footer in the pull request title

- PR number: 3456
- Source review ID: 6564362331
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5101376388>
- Concern: The review-step row for `commit-changes` and `open-pull-request` in the Guardrails section of the EPIC specification asks for a `BREAKING CHANGE` footer in the pull request title, while `open-pull-request` requires a single-line title. The author of subissue 6 would carry conflicting instructions into the skills. The reviewer marked it `P2`; the severity here is inferred from that mark.
- Solution: The row now separates the two rules: `!` goes in the commit subject and in the pull request title, which stays a single line, and the `BREAKING CHANGE` footer goes in the commit message only.
- Current-tree verification: `grep -n 'BREAKING CHANGE' docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md` prints the row at line 212 with the new wording, and line 61, which only reports how many commits have the footer.
- Resolution reference: docs(issues): [#3455] keep the breaking-change footer out of the pull request title
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5101422684>

### F2 - The changelog row says every merged change, D1 leaves types out

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802726>
- Concern: Goal 3 and the changelog row of the placement rule send every merged change to the changelog, while D1 leaves out `docs`, `test`, `ci`, `chore` and `style`.
- Solution: Goal 3 and the row now name the types of D1 and every breaking change. The note on D1 says that a dependency update titled `chore:` is not in the changelog.
- Current-tree verification: I read the changed text at line 86, line 34 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] close the gaps of the placement rule
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108021884>

### F3 - A user of `tracker_client` has no place in the rule

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802731>
- Concern: A visible change of the console client affects a person who is none of the users the rule names, so the rule gives it no place, and the backfill does not list its README.
- Solution: A visible change of the tool goes in `console/tracker-client/README.md`, and the tracker's notes have one fragment that links to it. The backfill lists the README as a source.
- Current-tree verification: I read the changed text at line 91, line 357 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] close the gaps of the placement rule; docs(issues): [#3455] read more sources in the release-notes backfill
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108022096>

### F4 - The error-texts ADR loses half of its rule

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802737>
- Concern: The specification quotes one sentence of the error-texts ADR and leaves out that the release notes summarize the changed texts. It does not say whether the list in the pull request description stays, nor whether a changed text is a visible change.
- Solution: The list stays in the description, before and after the fragments exist. A changed text is a visible change and gets a short note, which does not make the text a contract. Subissue 1 keeps both halves of the ADR's rule.
- Current-tree verification: I read the changed text at line 100, line 273 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] close the gaps of the placement rule
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108022339>

### F5 - A visible change without an issue cannot have a valid fragment

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802742>
- Concern: The file name and G6 require an issue number, and some visible changes have no issue, such as #3294 or a raise of the MSRV in a routine dependency update.
- Solution: A fragment takes the number of its issue, or of its pull request when it has no issue, in D2, in G6 and in the form of a fragment.
- Current-tree verification: I read the changed text at line 148, line 169 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] make the release-note fragments fit every visible change
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108022543>

### F6 - G1 rejects the `undecided` rows

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802749>
- Concern: G1 asks every row for the date and the reason of a decision, which an `undecided` row does not have.
- Solution: D5 and G1 now say that an `undecided` row holds the date it was listed and what the decision waits for.
- Current-tree verification: I read the changed text at line 151, line 210 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] define what the roadmap checks can and cannot see
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108022736>

### F7 - G3 cannot find every parent and misses a differing subissue

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802756>
- Concern: G3 reads the `epic` field: it cannot find the parent of a draft subissue of a draft EPIC, it passes a subissue whose release differs from its EPIC's, and it does not see an open issue without a specification, although AC2 says every open issue.
- Solution: The specification says how G3 finds the EPIC of a draft, from its folder name. It states the other two limits next to the checks, AC2 refers to them, and `review-pr` asks about a subissue whose release differs.
- Current-tree verification: I read the changed text at line 222, line 226, line 239, line 471 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] define what the roadmap checks can and cannot see
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108022978>

### F8 - G4 and G5 miss a specification without the section

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802760>
- Concern: A specification does not record its template version, so G4 cannot tell an old one from one that omits the section, and G5 passes a specification without it, including the ones open today.
- Solution: G4 reads the specifications that a change adds or renames into the drafts or the open folder. G5 also fails when an archived specification has no section. AC4 says the same.
- Current-tree verification: I read the changed text at line 213, line 214, line 473 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] tie the release-note checks to what a change adds
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108023183>

### F9 - The table, the sections and the phases disagree

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802765>
- Concern: Five small mismatches: the counts of templates and skills in rows 2 and 4, the dependency of subissue 7 on G6, the order of subissues 6 and 7 against the phases, the first fragment of the unmerged #3295, and the claim that the other documents are checked against the roadmap.
- Solution: The counts match the sections. Subissue 7 does not wait for subissue 5. Phase 2 holds subissues 4 to 7. #3295 adds its own fragment if it is not merged when subissue 4 lands. The text says that no check compares the other documents with the roadmap.
- Current-tree verification: I read the changed text at line 258, line 260, line 396, line 416, line 318, line 387 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108023419>

### F10 - The kinds have no value for a fix, a security fix or an addition

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802769>
- Concern: The placement rule makes fixes and additions visible, but the form of a fragment has no kind for them.
- Solution: The form now has the kinds addition, fix and security fix.
- Current-tree verification: I read the changed text at line 310 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] make the release-note fragments fit every visible change
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108023631>

### F11 - Documents that already tell operators about 4.0.0 have no role

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5107802774>
- Concern: The `structured-runtime-logging` skill, section 8 of the logging ADR and `docs/security/operator-guide.md` already tell operators about 4.0.0, and the specification does not name them.
- Solution: A visible log change keeps its entry in the guide, and the fragment only links to it; the skill gets that step. The operator guide links to the roadmap for the release scope, keeps its advice, and is a source of the backfill.
- Current-tree verification: I read the changed text at line 330, line 241, line 291 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] make the release-note fragments fit every visible change; docs(issues): [#3455] define what the roadmap checks can and cannot see; docs(issues): [#3455] read more sources in the release-notes backfill
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108023841>

### F12 - Step 1 of the tracker release also mentions the release notes

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: The research findings say that step 7 is the only step of `docs/release-process/tracker.md` that mentions the release notes, and step 1 does too.
- Solution: The finding now says that step 7 writes them, from the list that step 1 keeps.
- Current-tree verification: I read the changed text at line 72 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F13 - Not every counted file has one of the three phrases

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: 53 of the 82 files have one of the three phrases on a line, and some of the others mean the version of a package.
- Solution: The finding now says most of them, and that some mean the version of a package.
- Current-tree verification: I read the changed text at line 49 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F14 - #2583 does not publish about 20 crates at 4.0.0

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: #2583 gives version 4.0.0 to three crates, and the others start at 0.1.0.
- Solution: D4 now says two or three crates at 4.0.0, because the table of #2583 marks the third as probable, and the others at 0.1.0.
- Current-tree verification: I read the changed text at line 150 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F15 - #3442 holds a draft specification, not a check

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: The specification calls pull request #3442 a check in two sections, and it holds a draft specification.
- Solution: The two sections and the references now call it the draft specification of a check.
- Current-tree verification: I read the changed text at line 200, line 305, line 525 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F16 - No subissue owns moving the roadmap to the next release

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: The review-step table has the step, but no subissue section owns it.
- Solution: Subissue 2 owns it, with the step of the release process and the `release-new-version` skill. AC6 includes it.
- Current-tree verification: I read the changed text at line 289, line 294, line 475 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] define what the roadmap checks can and cannot see
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F17 - Read the descriptions of `feat` and `fix` pull requests in the backfill

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: A title does not always show a visible change: #3425 reads as a dependency migration, and its description lists what a user notices.
- Solution: D7 and subissue 7 read the titles and the descriptions.
- Current-tree verification: I read the changed text at line 153, line 361 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] read more sources in the release-notes backfill
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F18 - Say which text leads once the notes are assembled

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: The fragments are copied to `release-notes.md` and to the GitHub release, and the specification does not say which text leads.
- Solution: The fragments lead until the release is cut, and then `release-notes.md` leads and the GitHub release is a copy.
- Current-tree verification: I read the changed text at line 320 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] make the release-note fragments fit every visible change
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F19 - Subissue 8 has to come before #2583 publishes crates

- PR number: 3456
- Source review ID: 6572498099
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6572498099>
- Concern: #2583 publishes crates before the tracker release, so the design of the package notes has to be ready before that.
- Solution: Row 8, the section of subissue 8 and the delivery strategy now say so.
- Current-tree verification: I read the changed text at line 264, line 373, line 397 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the subissue table, the sections and the facts
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>

### F20 - G5 also selects EPIC specifications, which have no section

- PR number: 3456
- Source review ID: 6572783018
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108037892>
- Concern: G5 rejects any archived specification without a "Release notes" section, and subissue 4 adds that section only to the issue template, so an EPIC that follows its template would fail. The reviewer marked it `P2`; the severity here is inferred from that mark.
- Solution: G5 now names issue specifications only, and the text below the table says that G4 and G5 do not read EPIC specifications, because their subissues carry the notes.
- Current-tree verification: I read the changed text at line 215, line 221 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] limit the release-note archive check to issue specifications
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108133462>

### F21 - The changelog example promises every change with a release note

- PR number: 3456
- Source review ID: 6572783018
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108037901>
- Concern: The changelog row filters by type and still says that every change with a release note is listed. A raise of the MSRV in a dependency update titled `chore:` needs a note and is not listed. The reviewer marked it `P2`; the severity here is inferred from that mark.
- Solution: The example now says that a change with a release note is listed only when its type is listed or it is breaking, and the note on D1 names the raise of the MSRV.
- Current-tree verification: I read the changed text at line 86, line 163 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] align the changelog example with the filter by type
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108134015>

### F22 - The Decisions section presents later text as accepted on 2026-12-30

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108338641>
- Concern: The section says that the maintainer accepted each answer on 2026-12-30, while D2, D5, D7 and, through the guardrail tables, D6 decide something else since 2026-12-31. The progress log names neither D6 nor the two new parts of the placement rule.
- Solution: A dated paragraph below the first sentence of "Decisions" lists what changed on 2026-12-31 and waits for the maintainer: D2, D5, D6, D7, the two parts of the placement rule and the order of subissue 8. It tells the author of the ADR to ask before copying them. The pull request description points to it.
- Current-tree verification: I read the changed text at line 146, line 152 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] list the decisions changed on 2026-12-31 that wait for confirmation
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108390268>

### F23 - No step tells the author of a dependency update to write the fragment

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108338647>
- Concern: The `update-dependencies` skill and its description template are not in the list of subissue 4, no check or review question sees such a change, and the backfill misses the raises of the MSRV because they have `chore` titles.
- Solution: Subissue 4 includes the skill and the template. `open-pull-request` says when to add a fragment that takes the number of the pull request. The command in step 1 of the tracker release is a source of the backfill, and the release confirms that each raise has its fragment.
- Current-tree verification: I read the changed text at line 267, line 343, line 268, line 392, line 272 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] give an owner to the release-note steps that had none
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108390624>

### F24 - A draft of a visible change cannot fill either form of the section

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108338655>
- Concern: G4 reads drafts, and a draft can lack the issue number and the release that the path of a fragment needs, so its author invents a path or writes "not needed". The path also states the release in the specification.
- Solution: The section has a third form, "needed, not written yet", which G4 accepts and G5 rejects. A fragment is named by its file name without the folder, so only the roadmap states the release.
- Current-tree verification: I read the changed text at line 196, line 198, line 237, line 238 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] let the release-notes section say that a note is still to be written
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108390947>

### F25 - The archive step does not say who writes the section of an older specification

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108338659>
- Concern: The step of `cleanup-completed-issues` only confirms that a fragment exists, and an older specification has no section that names one. The row of G5 says "moved", while a specification can also be added directly to `docs/issues/closed/`.
- Solution: The step now says to write the missing section from the diff of the merged change and, for a visible change, to name its fragment or add it in the same pull request. G5 says moved or added.
- Current-tree verification: I read the changed text at line 270, line 238 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] let the release-notes section say that a note is still to be written
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108391277>

### F26 - The progress log stops before three commits that changed the text

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573148832>
- Concern: The log ends at 09:47 UTC, and three later commits changed AC3, G5 and the changelog example.
- Solution: A new entry names the three changes and the changes of this round.
- Current-tree verification: I read the changed text at line 499 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] list the decisions changed on 2026-12-31 that wait for confirmation
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>

### F27 - Subissues 2 and 4 also both edit `review-pr`

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573148832>
- Concern: The delivery strategy lists the skills that subissues share and leaves out `review-pr`.
- Solution: The delivery strategy names it.
- Current-tree verification: I read the changed text at line 423 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] give an owner to the release-note steps that had none
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>

### F28 - The fragment of the console client has no number

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573148832>
- Concern: G6 requires a number, and the placement rule does not say which one the fragment of the console client takes.
- Solution: It takes the number of EPIC #2758, which owns the breaking changes of the tool.
- Current-tree verification: I read the changed text at line 95 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] give an owner to the release-note steps that had none
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>

### F29 - Rows F3 and F11 of the audit name one commit each

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573148832>
- Concern: Part of the fixes of F3 and F11 is in the commits on the roadmap checks and on the backfill sources, and the rows do not name them.
- Solution: The detail entries of F3 and F11 name every commit that fixes them.
- Current-tree verification: `git show` of the commit prints the two changed `Resolution reference` lines of `docs/pr-reviews/pr-3456-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): [#3455] name every commit that fixes findings F3 and F11
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>

### F30 - The specification of #2583 does not say that subissue 8 comes first

- PR number: 3456
- Source review ID: 6573148832
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573148832>
- Concern: Whoever starts the publication of the crates reads the specification of #2583, which does not have the new order.
- Solution: Subissue 1 adds the order to the specification of #2583 as a prerequisite. This pull request does not edit that file, because pull request #3459 is changing the same section and the maintainer has not confirmed the order yet.
- Current-tree verification: I read the changed text at line 301 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] give an owner to the release-note steps that had none
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>

### F31 - An EPIC that stays open loses its roadmap row when a release is cut

- PR number: 3456
- Source review ID: 6573275301
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108445672>
- Concern: The step that moves the roadmap removes the rows of the released version, so an EPIC with subissues left for a later release has no row, and G3 fails.
- Solution: Only the rows of finished work leave the table. Work that is still open keeps a row, which becomes `undecided` until the maintainer decides it.
- Current-tree verification: I read the changed text at line 318 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] keep a roadmap row for open work when a release is cut
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108494279>

### F32 - The EPIC has no manual verification scenarios of its own

- PR number: 3456
- Source review ID: 6573275301
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108445678>
- Concern: The verification table tracks the acceptance criteria, and the specification has no manual scenarios with steps, expected results, status and evidence, which `create-issue` requires for issue and EPIC specifications.
- Solution: The specification has a section with four scenarios for the EPIC as a whole, each with steps, expected result, status and evidence.
- Current-tree verification: I read the changed text at line 532, line 543 of `docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md`.
- Resolution reference: docs(issues): [#3455] add manual verification scenarios for the whole EPIC
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5108494772>

### F33 - The line numbers of the audit no longer locate the fixes

- PR number: 3456
- Source review ID: 6573275301
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6573275301>
- Concern: Later commits moved the text, so the line numbers in several `Current-tree verification` fields, for example those of F1 and F10, do not point to the fixes.
- Solution: The introduction of the findings says that the line numbers are historical and how to find a fix now. The numbers are not updated, because the next commit would move them again.
- Current-tree verification: The new paragraph is at the start of the section `Findings` of `docs/pr-reviews/pr-3456-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): [#3455] say that the line numbers of the audit are historical
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251999372>

## Processing Log

- 2026-12-30 18:07 UTC - Review 6564362331 by `greptile-apps[bot]` on the commit `docs(issues): add issue specification for #3455`: one inline finding (F1). Its conversation comment <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8230037760> repeats F1 and holds no other request.
- 2026-12-30 18:09 UTC - Committed the fix of F1.
- 2026-12-30 18:12 UTC - Replied to F1 on its thread, after the fix was pushed, and resolved the thread `PRRT_kwDOGp2yqc7KkUyO` as the pull request author; a GraphQL read after it shows the thread resolved and no other thread.
- 2026-12-30 18:13 UTC - Started audit. Late start: the reply to F1 was posted before this record was created from the template.
- 2026-12-30 18:13 UTC - No finding in the other two items on the pull request: review 6564329448 by `claude[bot]` (<https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6564329448>) only says that automated review is disabled for a pull request from a fork, and the comment <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8229960632> by `coderabbitai[bot]` only says that its review limit was reached.
- 2026-12-31 09:20 UTC - Review 6572498099 by `da2ce7` (`APPROVED`) on the commit `docs(pr-reviews): [#3455] add the review audit of PR 3456 with finding F1`: ten inline findings (F2 to F11), and five nits and three suggestions in its body (F12 to F19). The statement that the approval does not stand for the maintainer's confirmation of D1 to D10 asks for no change, so it has no row.
- 2026-12-31 09:46 UTC - Committed the last of the six fix commits for F2 to F19.
- 2026-12-31 09:52 UTC - Posted the first of the ten replies on the threads of F2 to F11, after the fixes were pushed. The `ACK` comments of `da2ce7` and `josecelano` name the head before that push, so they are stale.
- 2026-12-31 09:52 UTC - Answered F12 to F19 in one conversation comment, <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8250621961>.
- 2026-12-31 09:53 UTC - Recorded F2 to F19. The ten threads were resolved as the pull request author after the replies, and a GraphQL read after that shows no unresolved thread.
- 2026-12-31 09:54 UTC - Review 6572783018 by `greptile-apps[bot]` on the commit `docs(issues): [#3455] log the changes made after the review of da2ce7`: two inline findings (F20 and F21), both about text that the fixes of F2, F5 and F8 introduced.
- 2026-12-31 10:03 UTC - Committed the second of the two fixes, for F21.
- 2026-12-31 10:06 UTC - Replied to F20 and F21 on their threads, after the fixes were pushed, and resolved both threads as the pull request author.
- 2026-12-31 10:35 UTC - Review 6573148832 by `da2ce7` (`APPROVED`) on the commit `docs(pr-reviews): [#3455] record the Greptile findings F20 and F21`: four inline findings (F22 to F25), and four nits and one suggestion in its body (F26 to F30).
- 2026-12-31 10:39 UTC - Committed the correction of rows F3 and F11 (F29), after the three commits that fix F22 to F28 and F30.
- 2026-12-31 10:43 UTC - Replied to F22 to F25 on their threads, after the fixes were pushed, and resolved the four threads as the pull request author. The `ACK` of `da2ce7` names the head before that push, so it is stale.
- 2026-12-31 10:43 UTC - Answered F26 to F30 in one conversation comment, <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251711305>.
- 2026-12-31 10:50 UTC - Review 6573275301 by `coderabbitai[bot]` on the commit `docs(pr-reviews): [#3455] record the second review of da2ce7 as findings F22 to F30`: two inline findings (F31 and F32) and one in its body (F33).
- 2026-12-31 10:53 UTC - Committed the last of the three fixes, for F33.
- 2026-12-31 10:56 UTC - Replied to F31 and F32 on their threads, after the fixes were pushed, and resolved both threads as the pull request author.
- 2026-12-31 10:56 UTC - Answered F33 in a conversation comment, <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8251999372>.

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
