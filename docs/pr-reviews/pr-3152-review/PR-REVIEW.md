---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3152 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3152.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`
- Reviewer: the author's GitHub login
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`, `documentation`, `maintainability`, `security`, `other`

## Findings

Round 1: review 6166664096 by `da2ce7` (12 inline findings, submitted 2026-12-03 09:08 UTC). A review by `claude[bot]` (2026-12-02 18:20 UTC) is not from a listed reviewer and is not processed here; the maintainer was told.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3152-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3152-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3152-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3152-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3152-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3152-f6 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3152-f7 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3152-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3152-f9 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3152-f10 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3152-f11 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3152-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3152-f13 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3152-f14 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3152-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3152-f16 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3152-f17 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3152-f18 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3152-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3152-f20 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Q4 leaves out `verify_key_expiration`, which uses the fraction of a second today

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308617
- Concern: Q4 named only `PartialEq` and `expiry_time` as readers that ignore fractions. `verify_key_expiration` compares the full `Duration`, so truncating makes a key expire up to one second earlier, and four tests pin the fraction.
- Solution: Q4 is answered (truncate) and its decision entry names `verify_key_expiration`, the cost and the four tests; AC6 requires the new rule.
- Current-tree verification: `grep -n -A4 "it_should_ignore_the_fraction" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` prints the four test names of the Q4 entry, and `grep -n "AC6" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` prints AC6.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845497906

### F2 - The driver suite leaves out MySQL, which can hold such a row at this head

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308625
- Concern: #3093 widened the MySQL column to BIGINT, so a row above the maximum can be written on MySQL too; the driver-suite row and the Out of Scope entry for the column width were out of date.
- Solution: The driver-suite row now lists SQLite, PostgreSQL and MySQL, and Out of Scope says #3093 widened the column and all three stores are covered.
- Current-tree verification: `grep -n "MySQL" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the table row and the Out of Scope entry; AC2 says MySQL is included.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845491930

### F3 - `torrust-tracker-core` is recorded as unpublished, so AC5 has no document to point at

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308633
- Concern: The spec called the crate published and asked for an entry in "the 4.0.0 notes", a document that does not cover this crate; #2583 lists the first publish of `torrust-tracker-core` as BLOCKED.
- Solution: The "published crate" wording is gone; Effects and Risks say the crate is not published (no semver bump owed) and record the break in the row 14 note of #2583; T5 and AC5 name that place and the upgrade note.
- Current-tree verification: `grep -n "2583\|published" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the corrected sentences, T5 and AC5; row 14 of #2583 reads `BLOCKED` at 0.1.0.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845495947

### F4 - The task ids in the Bug-Fix Process paragraph do not match the Implementation Plan

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308644
- Concern: The paragraph put the red tests in T1, the fix in T2 and the recheck in T3, while the table uses T2, T3 to T5 and T6.
- Solution: The paragraph now uses the ids of the table: red tests T2, fix T3 to T5, green run and recheck T6.
- Current-tree verification: `grep -n "T2\|T6" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the paragraph and the table agree.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845497340

### F5 - `expiry_time` does not have the only `# Panics` section of the key API

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308653
- Concern: `Key::random` also has a `# Panics` section, so "the only" and "no `# Panics` left" were wrong.
- Solution: The Goal, the Impact line, T4, AC1 and the Scope now limit the claim to `PeerKey::expiry_time`, and Scope notes that `Key::random` is not part of this issue.
- Current-tree verification: `grep -n "Panics" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows every mention names `PeerKey::expiry_time`; none says "the only".
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845495435

### F6 - M2 has no "before" run, and "no panic" is already today's result

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308664
- Concern: The only real-tracker scenario had no before state and an expected result ("no panic") that does not tell the builds apart; `GET /keys/reload` returns no key.
- Solution: M2 is now the before run on an unchanged private tracker (the steps of #3055 evidence V1 step 10) and M3 the same steps after the fix with the Q3 outcome; the three runs of the corrected M3 (startup refusal, reload, repair) are described in F14.
- Current-tree verification: `grep -n "M2\|M3" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows both rows; the evidence file has sections V4 and V5 for them.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845496375

### F7 - The frontmatter of the evidence file does not follow the template

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308673
- Concern: The file used `doc-type: evidence`; the template prescribes `doc-type: manual-verification-evidence`, `issue-spec` and `last-updated-utc`.
- Solution: The frontmatter uses the three keys of the template.
- Current-tree verification: `sed -n 1,5p docs/issues/open/3095-peerkey-expiry-by-construction/manual-verification-evidence.md` shows `doc-type: manual-verification-evidence`, `issue-spec` and `last-updated-utc`; the frontmatter validator passed at commit.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845493787

### F8 - The reproduction code is not the code that ran

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308680
- Concern: The evidence held four statements and no test function, did not show the module the command filtered on, and lacked the Environment section.
- Solution: The evidence pastes the module as it ran (and notes the first attempt refused by `let-underscore-drop`), adds the Environment section with rustc, cargo and the operating system, and says why a unit test stands in for a run of the real tracker.
- Current-tree verification: `grep -n "mod tmp_repro_3095\|rustc\|Why a unit test" docs/issues/open/3095-peerkey-expiry-by-construction/manual-verification-evidence.md` shows the module, the versions and the explanation.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845492575

### F9 - The startup failure applies to a private tracker only

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308686
- Concern: `load_peer_keys` in `src/app.rs` skips the key load when `core.private` is false, so one such row stops only a private tracker; `reload_keys` has no such condition.
- Solution: Background, the Q3 decision, M3, the Risks and evidence V3 now say it applies to a private tracker and that `reload_keys` fails on any tracker.
- Current-tree verification: Read `src/app.rs` `load_peer_keys` (returns before the load when not private); `grep -n "private" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the conditions.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845493155

### F10 - A stored row alone does not panic

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308693
- Concern: No production path formats a loaded key, so a hand-written row alone does not panic; the sentence overstated it.
- Solution: The What-happens paragraph says a stored row alone does not panic and that the panic needs a caller that formats the key, and cites the #3055 evidence.
- Current-tree verification: `grep -n "alone does not panic" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the sentence; the loading decision no longer says the row panics.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845496824

### F11 - Q5: the change is not one line

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308705
- Concern: The recommendation called the `Key` change one line, but `#[serde(try_from = "String")]` needs a `TryFrom<String> for Key`.
- Solution: Q5 is answered as a separate issue and states the real change (`TryFrom<String>` plus the attribute and tests); the open question is gone.
- Current-tree verification: `grep -n "TryFrom<String> for Key" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` prints the Q5 decision entry with the conversion.
- Resolution reference: docs(issues): [#3095] record the maintainer decisions and fix the spec review findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845494428

### F12 - The description has no list of files and no validation

- PR number: 3152
- Source review ID: 6166664096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4782308708
- Concern: `open-pull-request` asks for the files touched and the validation performed; the PR description had a summary and the issue link only.
- Solution: The PR description is edited to list the files and the validation, and to name the update of this round. It is outside the repository tree.
- Current-tree verification: `gh-bot pr view 3152 --json body` shows the files and the validation after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3152#issuecomment-7526540087
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845495014

### F13 - T3 leaves the workspace not compiling and its tests not runnable

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680397
- Concern: T3 changed the return type of `expiry_from_now` to `KeyExpiry`, but its consumers migrate in T4, so the T3 commit does not compile and its focused tests cannot run.
- Solution: T3 is now additive (the type, constructor and serde beside the existing code; `PeerKey`, `expiry_from_now` and `generate_key` unchanged). T4 is one compiling increment: the field change, `expiry_from_now` and the migration of every site. The Commit Points table matches.
- Current-tree verification: `grep -n "| T3\|| T4" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the two rows and the Commit Points entries.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845762229

### F14 - M3 cannot send a reload request while the oversized row is present

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680432
- Concern: With the row present, the fixed tracker fails at startup before any listener opens, so a single M3 run cannot also call `reload`.
- Solution: M3 is split into three runs (startup refusal, reload with a row inserted while the tracker runs, repair and start) and the note explains the order. The claim was checked in `src/app.rs`: `complete_startup` calls `load_data_from_database` before `start_jobs`. The round 1 text of F6 below described the single-run M3 and was corrected (see the Processing Log).
- Current-tree verification: Read `src/app.rs` `complete_startup`; `grep -n "M3" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the three runs.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845760173

### F15 - Mark this startup consequence as proposed

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680447
- Concern: The evidence V3 heading stated that a stored row above the maximum aborts the startup, but today's loader accepts it; only the validating loader of Q3 does.
- Solution: The heading says "would abort ... (proposed, not today)" and the body states that today the loader accepts the row.
- Current-tree verification: `grep -n "^## V3\|Today the loader accepts" docs/issues/open/3095-peerkey-expiry-by-construction/manual-verification-evidence.md` shows the heading and the sentence.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845763244

### F16 - Specify the required test-development loop

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680414
- Concern: The plan named the skill and an evidence file but not the per-increment test-design review or the maintainer stop after the final increment.
- Solution: The Commit Points section now states the progressive loop: a smallest increment per task, an explicit test-design review with the prose-first Arrange-Act-Assert comparison before the next one, recorded in `test-design-review.md`, and a stop for maintainer review after the final increment.
- Current-tree verification: `grep -n "progressive test-development loop" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` shows the paragraph.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845762742

### F17 - Use repository-relative paths in the verification commands

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680456
- Concern: The verification commands of this audit used bare `ISSUE.md` and evidence file names, which fail from the repository root.
- Solution: Every verification command now uses the path under `docs/issues/open/3095-peerkey-expiry-by-construction/`.
- Current-tree verification: `grep -n "grep -n\|sed -n" docs/pr-reviews/pr-3152-review/PR-REVIEW.md` shows only repository-relative paths.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845761706

### F18 - Replace the branch commit ID with its subject

- PR number: 3152
- Source review ID: 6246899821
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845680468
- Concern: Two Processing Log entries cited a branch commit by its short id, which a rebase makes stale.
- Solution: Both entries cite the commit by its subject, "docs(pr-reviews): [#3095] start the review audit of PR 3152" (see the correction in the Processing Log).
- Current-tree verification: `grep -n "Pushed the head" docs/pr-reviews/pr-3152-review/PR-REVIEW.md` shows the entry citing the commit subject; no entry cites a branch commit id.
- Resolution reference: docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845760969

### F19 - The red regression tests have no path through the review gate

- PR number: 3152
- Source review ID: 6247253217
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845951377
- Concern: T2 requires the loader and driver tests to run red, while the progressive loop asks for a passing focused run before each test-design review, so the plan did not say how a red run satisfies the gate.
- Solution: The Commit Points section says the T2 regression tests are the exception: they fail first and their red run is the evidence (`fix-bug` step 4), so they are committed with that evidence and no review yet; their test-design review happens when they pass, at the end of T5, with the tests of T3 and T4.
- Current-tree verification: `grep -n "exception to" docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md` prints the paragraph.
- Resolution reference: docs(issues): [#3095] state how the red regression tests pass the test-design gate
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4846024285

### F20 - Show the evidence claimed by both commands

- PR number: 3152
- Source review ID: 6247253217
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4845951399
- Concern: The verification commands of F1 and F11 did not print the evidence they claim (the four test names, the `TryFrom` conversion).
- Solution: The F1 command now prints the lines with the four test names and a second command prints AC6; the F11 command greps the `TryFrom<String> for Key` conversion itself.
- Current-tree verification: Ran both new commands against the current spec; each prints the stated lines (the test names at lines 157 to 160, the conversion in the Q5 entry).
- Resolution reference: docs(pr-reviews): [#3095] add round 3 of the review audit of PR 3152
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3152#discussion_r4846024833

## Processing Log

- 2026-12-08 18:03 UTC - Started audit: review 6166664096 (da2ce7, 12 inline findings). The fixes are in the commit "docs(issues): [#3095] record the maintainer decisions and fix the spec review findings", made before this record; replies follow the push.
- 2026-12-08 18:15 UTC - Pushed the head with the fix commit and the commit "docs(pr-reviews): [#3095] start the review audit of PR 3152" to the fork; replied on all twelve threads of review 6166664096.
- 2026-12-08 18:16 UTC - Posted the PR conversation response for F12, resolved the twelve threads (GraphQL refresh: 0 unresolved), and recorded the reply URLs in this record; the audit validator exits 0. This audit commit is the only push of the round after that push.
- 2026-12-08 18:33 UTC - Round 2: review 6246899821 (coderabbitai[bot]) on the head after round 1 has six inline findings (F13 to F18). The fixes are in the commit "docs(issues): [#3095] sequence T3 and T4, split M3 into three runs and add the test loop", made before this entry.
- 2026-12-08 18:33 UTC - Correction: for F18 the two round 1 entries above that cited a branch commit id were edited in place to cite the commit subject, and for F14 the Solution of F6 was edited in place to point to F14 for the corrected three-run M3. Their earlier wording is in the git history of this file.
- 2026-12-08 18:36 UTC - Pushed the round 2 commits to the fork and replied on the six threads of review 6246899821.
- 2026-12-08 18:37 UTC - Resolved the six threads (GraphQL refresh: 0 unresolved) and recorded the reply URLs in this record; the audit validator exits 0. This audit commit is the only push of the round after the push of its fixes.
- 2026-12-08 18:52 UTC - Round 3: review 6247253217 (coderabbitai[bot]) on the same head has two inline findings (F19, F20). The fix for F19 is the commit "docs(issues): [#3095] state how the red regression tests pass the test-design gate", made before this entry; the fix for F20 is in the audit commit that adds this entry. A review 6247114169 of the same head only confirmed F18 and held no new finding.
- 2026-12-08 18:56 UTC - Pushed the round 3 commits, replied on the two threads of review 6247253217, resolved them (GraphQL refresh: 0 unresolved) and recorded the reply URLs in this record; the audit validator exits 0.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
