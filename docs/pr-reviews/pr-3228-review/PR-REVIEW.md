---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3228-review/PR-REVIEW.md. -->

# PR #3228 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3228.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

One row for each independent concern, from the reviews of coderabbitai[bot] (review 6302476277) and da2ce7 (review 6302819192). `claude[bot]` review 6302397378 is not from a listed reviewer and is not processed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3228-f1 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3228-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3228-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3228-f4 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3228-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3228-f6 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3228-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3228-f8 | da2ce7 | Minor | correctness | RE_RAISE_OF:F5 | FIXED | RESOLVED |
| F9 | review-finding:pr-3228-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3228-f10 | da2ce7 | Minor | correctness | RE_RAISE_OF:F3 | FIXED | RESOLVED |
| F11 | review-finding:pr-3228-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3228-f12 | da2ce7 | Minor | correctness | RE_RAISE_OF:F7 | FIXED | RESOLVED |
| F13 | review-finding:pr-3228-f13 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3228-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3228-f15 | da2ce7 | Nit | metadata | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F16 | review-finding:pr-3228-f16 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3228-f17 | da2ce7 | Nit | metadata | RE_RAISE_OF:F4 | FIXED | RESOLVED |
| F18 | review-finding:pr-3228-f18 | da2ce7 | Nit | formatting | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - The create-adr description names only creating an ADR

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696847
- Concern: A task to amend or supersede an ADR does not match the description, so skill selection can miss the new procedure.
- Solution: The description now reads "Create, amend or supersede an Architectural Decision Record: its place, name, index entry, patch log and status. Use when recording, changing or replacing an architectural or design decision." (191 characters); the row in `.claude/skills/README.md` says the same.
- Current-tree verification: Read the `description` line of `.claude/skills/create-adr/SKILL.md` and its row in `.claude/skills/README.md`; `python3 -c` length check printed 191.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891501755

### F2 - The skill puts the banner and a partly superseded ADR's Status line in the same place

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696857
- Concern: If an author patches the still-valid part of a partly superseded ADR, the Status line and the banner both claim the first line under the title.
- Solution: Step 1 of "Logging a patch" now puts the banner after the `Status` line when there is one, and "ADR Status" says an amendment banner follows the Status line.
- Current-tree verification: Read steps 1 and 2 of "Logging a patch" and the "ADR Status" section of the skill.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891502194

### F3 - The skill does not collect older amendment notes into the new section

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696867
- Concern: Decision 6 says an existing ADR gets its older notes collected into `Amendments` the next time it is patched; the skill's steps create a log with only the new patch.
- Solution: Step 2 of "Logging a patch" says to collect older notes in other forms (banners, inline notes, an `### Amendment` section) into the section with their original dates, oldest first, and never to rewrite or remove a logged entry.
- Current-tree verification: Read step 2 of "Logging a patch" in the skill.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891502585

### F4 - The ADR frontmatter links the spec by its open/ path

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696873
- Concern: The path changes when the spec is archived to closed/; the convention is `issue #NNNN`.
- Solution: The path is removed from `related-artifacts`; the entry `"issue #3186"` stays, and the spec link in `## References` is removed too (F6).
- Current-tree verification: Read the frontmatter of the ADR: no `docs/issues/` path remains (`grep -n "docs/issues" docs/adrs/20261211161701*.md` prints nothing).
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891502948

### F5 - The ADR requires the banner and the Status line in the same position

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696890
- Concern: If an amended ADR is later superseded, Agreement 2 and Agreement 4 both require the position directly under the title.
- Solution: Agreement 2 puts the banner under the title and after the `Status` line when there is one; Agreement 4 says an amendment banner follows the `Status` line.
- Current-tree verification: Read Agreements 2 and 4 of the ADR.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891503333

### F6 - The ADR References repeat the frontmatter artifacts

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696907
- Concern: The spec, the placement ADR and the skill are already in `related-artifacts`; the conventions say not to duplicate them in `## References`.
- Solution: `## References` keeps only the link to issue #3186; the other links remain in the text where they are used and in the frontmatter.
- Current-tree verification: Read `## References` and the frontmatter of the ADR.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891503647

### F7 - V1 describes an empty-ip change that the ADR does not have

- PR number: 3228
- Source review ID: 6302476277
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890696920
- Concern: The code accepts an empty `ip=`; the ADR describes non-IP values, not an empty-`ip` clause, so the drafted entry does not describe the actual patch.
- Solution: V1 is redone against the text of ADR `20260716000000`: its Decision says non-IP values are silently ignored, the code rejects them (`PeerIp::DnsName` and `PeerIp::Invalid` give distinct errors in `select_peer_ip_with_policy`), and the entry names that statement. The empty `ip=` is stated as a code change of #3175 that is not used.
- Current-tree verification: Read V1 in `manual-verification-evidence.md`; `grep -n "PeerIp::" packages/http-core/src/services/announce.rs` shows the match arms.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891504073

### F8 - The banner and the Status line both claim the first line under the title

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978073
- Concern: Agreement 2 and Agreement 4 (and the skill) cannot both hold for an ADR that is amended and partly superseded; `20261016154414` already has a Status line followed by a note.
- Solution: Same change as F5, and the skill, the README summary and the template say "after the `Status` line when there is one".
- Current-tree verification: Read Agreements 2 and 4, the skill steps, `docs/adrs/README.md` "Maintaining an ADR" and `docs/templates/ADR.md`.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891504424

### F9 - The skill gives a different start date for the rule than the ADR

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978095
- Concern: The skill says the rule applies to ADRs merged after 2026-12-11; Agreement 7 and decision 6 say it applies from the date the ADR merges, with every older ADR getting the section at its next patch.
- Solution: The skill now says the rule applies from the date that ADR merges and that each existing ADR gets an `Amendments` section the next time it is patched.
- Current-tree verification: Read the first paragraph of "Maintaining an ADR" in the skill and Agreement 7 of the ADR.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891504762

### F10 - "Logging a patch" leaves out collecting older notes and the never-rewritten rule

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978105
- Concern: Agreement 7 and Agreement 2 hold two parts of the rule that the skill omits, so a writer using only the skill would add a fifth note form.
- Solution: Same change as F3: step 2 collects older notes and says entries are never rewritten or removed.
- Current-tree verification: Read step 2 of "Logging a patch" in the skill.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891505179

### F11 - The account of existing practice misses the form the ADR adopts

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978110
- Concern: `20260821172000` and `20261111170611` already have an `## Amendments` section before `## References`, and the `### Amendment` of `20260612000000` is inside the decision, not trailing.
- Solution: The practice list names the two ADRs with the adopted form and their dates, and describes the `20260612000000` form as an `### Amendment` subsection inside the decision.
- Current-tree verification: Read the practice list in the ADR; `grep -n "^## Amendments" docs/adrs/20260821172000*.md docs/adrs/20261111170611*.md` prints one line each.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891505541

### F12 - V1 describes a change neither the ip ADR nor the code matches

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978117
- Concern: `20260716000000` has no Agreement section and says nothing about an empty `ip=`; the code at this head accepts it, so the drafted entry and the "Met" of M1 rest on a statement the ADR does not have.
- Solution: Same change as F7; the PR description's Validation section is corrected to match.
- Current-tree verification: Read V1 in `manual-verification-evidence.md`.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891505911

### F13 - The implementer sets the acceptance verification to DONE

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978123
- Concern: implement-task says not to verify one's own acceptance criteria; the Status column is the verdict.
- Solution: The seven Status cells of "Acceptance Verification" are `TODO` again with the evidence kept for the task reviewer. T4 stays `DONE`: it covers running `linter all` and scenarios M1 and M2, which ran, not the verdict on the criteria.
- Current-tree verification: Read the "Acceptance Verification" table and the Implementation Plan table in the spec.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891506268

### F14 - The implementation completion review is not recorded

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978129
- Concern: The spec asks for a retrospective or a progress-log entry saying why none is needed; the section still read "Not yet assessed" and the checkpoint was open.
- Solution: `implementation-retrospective.md` is added (the practice table no longer matched the tree; the banner position and the V1 walkthrough were corrected), the Retrospective line links it and the checkpoint is ticked.
- Current-tree verification: Read the "Implementation Completion Review" section and the checkpoints in the spec, and the new retrospective file.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891506619

### F15 - The skill description still names only creating an ADR

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978135
- Concern: Words a task uses must be in the description; amending and superseding are missing.
- Solution: Same change as F1.
- Current-tree verification: Read the `description` line of the skill.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891506995

### F16 - `Partly superseded by` is filed as a terminal state and missing from the summaries

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978147
- Concern: A partly superseded ADR still stands in part and can be amended; the README summary and the ADR Lifecycle list name only `Superseded by`.
- Solution: The skill separates the terminal `Superseded by` from the non-terminal `Partly superseded by`; the README summary and the index ADR Lifecycle list name both, and the index says "special states".
- Current-tree verification: Read "ADR Status" in the skill, `docs/adrs/README.md` "Maintaining an ADR" and "ADR Lifecycle" in `docs/adrs/index.md`.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891507290

### F17 - The frontmatter links the spec by its open path

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4890978158
- Concern: `docs/skills/semantic-skill-link-convention.md` asks an ADR to name an issue spec as `issue #NNNN`.
- Solution: Same change as F4.
- Current-tree verification: `grep -n "docs/issues" docs/adrs/20261211161701*.md` prints nothing.
- Resolution reference: docs(adrs): [#3186] order the banner after the Status line and complete the rule in the skill
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3228#discussion_r4891507616

### F18 - The commit subjects write [3186] where the title writes [#3186]

- PR number: 3228
- Source review ID: 6302819192
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3228#pullrequestreview-6302819192
- Concern: The review body notes that the earlier commit subjects use `[3186]` while the PR title and the history use `[#3186]`.
- Solution: None for the pushed commits: the repository keeps intermediate commits and never rewrites a branch's history, so their subjects stay. The commits of this round and later use `[#3186]`.
- Current-tree verification: `git log --format=%s torrust/develop..HEAD` lists five subjects with `[3186]` (pushed) and the round commits with `[#3186]`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3228#issuecomment-7629248842
- Follow-up PR URL: NA
- Reply URL: N/A

## Processing Log

- 2026-12-11 17:37 UTC - Started the audit before the first reply. `claude[bot]` review 6302397378 is not from a listed reviewer and was not processed; the maintainer is told. CodeRabbit comment 7627231004 is a review-in-progress placeholder with no finding. The maintainer and da2ce7 had posted `ACK a7e6e5405` at the previous head; the fix push makes those ACKs stale and the maintainer is told.
- 2026-12-11 17:37 UTC - All 18 rows were checked against the tree at the previous head before editing. All findings were valid. F18 is declined with the reason in its row.

- 2026-12-11 17:41 UTC - Fixes and this audit were pushed (after "docs(pr-reviews): [PR 3228] add review audit record"); replied on F1 to F17 and posted the PR comment for F18; recorded the reply URLs. The threads are resolved after the validator runs.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
