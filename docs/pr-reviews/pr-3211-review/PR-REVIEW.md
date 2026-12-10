---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3211-review/PR-REVIEW.md. -->

# PR #3211 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3211.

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

One row for each independent concern: F1 to F3 from the three inline comments of the review `coderabbitai[bot]` submitted at 2026-12-09 20:04 UTC (review 6268210984).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3211-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3211-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3211-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3211-f4 | coderabbitai[bot] | Minor (inferred) | documentation | RE_RAISE_OF:F2 | FIXED | RESOLVED |
| F5 | review-finding:pr-3211-f5 | coderabbitai[bot] | Nit (inferred) | documentation | RE_RAISE_OF:F3 | NO_ACTION | SUPERSEDED |
| F6 | review-finding:pr-3211-f6 | coderabbitai[bot] | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3211-f7 | coderabbitai[bot] | Minor (inferred) | documentation | RE_RAISE_OF:F5 | FIXED | RESOLVED |
| F8 | review-finding:pr-3211-f8 | coderabbitai[bot] | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3211-f9 | coderabbitai[bot] | Minor (inferred) | security | RE_RAISE_OF:F6 | FIXED | RESOLVED |
| F10 | review-finding:pr-3211-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3211-f11 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3211-f12 | coderabbitai[bot] | Minor (inferred) | security | RE_RAISE_OF:F9 | FIXED | RESOLVED |
| F13 | review-finding:pr-3211-f13 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Define the error assertion without substring collisions

- PR number: 3211
- Source review ID: 6268210984
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862814393
- Concern: The planned secrecy assertion for the input `x` fails by coincidence: the fixed error text contains the letter `x`. The reviewer asks for a distinctive rejected value and a check that tells disclosure from a coincidental match.
- Solution: Q2 and task T2 now require a distinctive 32-character value with one invalid character and an assertion that the whole value is absent from the error.
- Current-tree verification: Read Q2 and the T2 row of `docs/issues/drafts/key-validate-on-deserialize/ISSUE.md`: both name the distinctive value.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec fixes its 3095 link and the findings of review 6268210984
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862949141

### F2 - Define completion criteria for option C

- PR number: 3211
- Source review ID: 6268210984
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862814374
- Concern: If the maintainer picks option C (document only), T2 and AC1 cannot pass, because they require invalid keys to be rejected.
- Solution: T2 is marked "not for option C", AC1 is limited to options A and B, and a new AC1-C defines completion for option C.
- Current-tree verification: Read the Implementation Plan and Acceptance Criteria of the spec: T2 and AC1 are conditional and AC1-C exists.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec fixes its 3095 link and the findings of review 6268210984
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862949751

### F3 - Apply the bug-fix process to the validation bypass

- PR number: 3211
- Source review ID: 6268210984
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862814402
- Concern: The spec describes incorrect deserialization behavior, so the create-issue skill requires the bug-fix sections whatever the issue type says.
- Solution: The Bug-Fix Process and Regression Test Strategy sections now follow fix-bug in a light form (analysis, reproduction, regression boundary, fix and recheck, evidence in `manual-verification-evidence.md`), and Q4 says why. The type stays `task` pending the maintainer.
- Current-tree verification: Read the two sections and Q4 of the spec; `linter markdown` and `linter cspell` pass.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec fixes its 3095 link and the findings of review 6268210984
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4862950259

### F4 - T4 and M2 are still unconditional for option C

- PR number: 3211
- Source review ID: 6268400501
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#pullrequestreview-6268400501
- Concern: Raised in comment r4862961810 of that review, a reply inside the F2 thread (so the row is review-anchored: GitHub parents every reply to the thread root): F2 made T2 and AC1 conditional, but T4 still requires the rustdoc to say every path validates and M2 still expects a rejection, which option C cannot meet.
- Solution: T4 now states the rustdoc outcome for options A and B and for option C; M2 is marked options A and B only; the automatic-check line names the new tests for A and B only.
- Current-tree verification: Read the T4 row, the M2 row and the Automatic Checks of the spec: all three name the option they apply to.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec makes T4 and M2 conditional on option C
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863061877

### F5 - M2 is still TODO and the manual-verification evidence file is absent

- PR number: 3211
- Source review ID: 6268408445
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#pullrequestreview-6268408445
- Concern: Raised in comment r4862968066 of that review, a reply inside the F3 thread (so the row is review-anchored): after the F3 fix, M2 is still `TODO` and `manual-verification-evidence.md` does not exist.
- Solution: None. This is a spec-only PR: manual scenarios run during implementation, and the issue template says to create `manual-verification-evidence.md` from its template when the scenarios are executed. The spec already names the file in the Bug-Fix Process, Regression Test Strategy and the M1 and M2 evidence cells.
- Current-tree verification: Read the Verification Plan notes of `docs/templates/ISSUE.md` ("Create `manual-verification-evidence.md` ... when executing these scenarios") and the M1 and M2 rows of the spec (status `TODO`, evidence sections V1 and V2).
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863131954
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863131954

### F6 - Account for errors before `TryFrom` runs

- PR number: 3211
- Source review ID: 6268850037
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863318676
- Concern: With option A, a key sent as an unquoted JSON number (for example `1234567890123456789`) fails while serde reads the `String`, before `TryFrom` runs, and serde's type error prints the number, so A does not meet AC4 (no secret in an error).
- Solution: Verified the claim: serde's default `visit_*` errors print the value. The Options table now records this gap for A; option B (a `Visitor` that overrides every non-string scalar `visit_*` with a fixed message) is the new recommendation (Q1 and the recommendation text); T2 feeds a number, a float and a boolean; T3 names both paths; AC4 covers every scalar kind.
- Current-tree verification: Read the Options table, the recommendation, Q1, Q2, T2, T3 and AC4 of the spec: they agree on B and on the numeric-input test.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec covers errors raised before the validation runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863382525

### F7 - The initial reproduction must be recorded while drafting

- PR number: 3211
- Source review ID: 6268935081
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#pullrequestreview-6268935081
- Concern: Raised in comment r4863385792 of that review, a reply inside the F3 thread (so the row is review-anchored), answering the `Superseded by F3` reply of F5: `fix-bug` ("Reproduce Before Review") requires the initial reproduction to be attempted and recorded in `manual-verification-evidence.md` while drafting, not at implementation.
- Solution: The reviewer is right and F5's decline is reversed. I ran a temporary test, observed the wrong outcome (`Key` and `PeerKey` deserialize an invalid key), reverted it, and recorded the outcome `Reproduced`, the command, the output and the test code in the new `manual-verification-evidence.md` (V2). The same run shows the number-secret gap of option A (F6). The Bug-Fix Process section links the evidence and M2 is `IN_PROGRESS`. V1 and the final recheck stay for implementation.
- Current-tree verification: Ran `cargo test -q -p torrust-tracker-core reproduction_f3 -- --nocapture` on the stable toolchain with the temporary test, then restored `peer_key.rs` (`git status` clean for it); read the evidence file and the Bug-Fix Process section.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec records the initial reproduction in manual-verification-evidence.md
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863488332

### F8 - Specify how the visitor receives non-string values

- PR number: 3211
- Source review ID: 6269048260
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863474404
- Concern: A visitor driven by `deserialize_str` still gets serde_json's own numeric type error, with the number, before any `visit_*` runs, so the scalar overrides of option B cannot redact it.
- Solution: Verified with a temporary test (recorded in `manual-verification-evidence.md`): `deserialize_str` prints the number, `deserialize_any` reaches the override. The spec now requires `deserialize_any` for option B and states the format limit (self-describing formats only).
- Current-tree verification: Ran the temporary test on the stable toolchain and restored `peer_key.rs`; read the option B row, the recommendation and the evidence file.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec requires deserialize_any so the visitor redacts every scalar
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863578654

### F9 - Require redaction for any selected option

- PR number: 3211
- Source review ID: 6268955458
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#pullrequestreview-6268955458
- Concern: A reply inside the F6 thread (comment r4863402192): the spec still let the maintainer pick option A with an explicit decision although A prints a numeric secret, and AC4 was limited to option B; the `handle-secrets` skill requires every error to exclude the secret.
- Solution: Valid. Option A is now stated as not acceptable (it stays in the table to record why); Q1 reads "B or C"; AC4 holds for every implemented option; AC1, the verification command and M2 name option B only; the stale option A cost line is removed.
- Current-tree verification: Read the Options note, Q1, AC1, AC4, the verification plan and the risks list of the spec; `linter markdown` and `linter cspell` pass.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec rules out option A
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869036777

### F10 - Add the template's issue-spec field

- PR number: 3211
- Source review ID: 6269284343
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863672034
- Concern: The evidence file links the spec through `related-artifacts` but omits the `issue-spec` field of the template.
- Solution: Valid: added `issue-spec` with the draft spec path to the frontmatter of `manual-verification-evidence.md`, keeping `related-artifacts`.
- Current-tree verification: Read the frontmatter of the file; `linter markdown`, `linter cspell` and the staged frontmatter check pass.
- Resolution reference: docs(issues): [review] fix: the evidence file of the Key deserialization spec follows the template and separates the reproduction from T2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869082891

### F11 - Distinguish the reproduction from the regression test

- PR number: 3211
- Source review ID: 6269284343
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4863672051
- Concern: The temporary test asserts that both invalid values deserialize with `Ok`, so it passes before the fix and fails after; saying it becomes T2 unchanged contradicts T2's red-then-green requirement.
- Solution: Valid: V2 now says T2 is a new test with the opposite assertions (both fail, no error holds the value), red before and green after, and that the final recheck (M2) confirms both invalid values are rejected.
- Current-tree verification: Read the V2 section of the evidence file and T2 of the spec; they agree.
- Resolution reference: docs(issues): [review] fix: the evidence file of the Key deserialization spec follows the template and separates the reproduction from T2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869083258

### F12 - Remove option A from T3

- PR number: 3211
- Source review ID: 6275733812
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#pullrequestreview-6275733812
- Concern: A reply in the F6 thread: T3 still listed option A as an implementation choice, which conflicts with AC4 and the secrecy rule.
- Solution: Valid: T3 now says "Implement option B" (not for option C); T4 and the ADR note no longer name option A as a candidate.
- Current-tree verification: Searched the spec for remaining mentions of option A: only the Options table, the rejection note, the reproduction note and AC4 remain, all of which say A is ruled out.
- Resolution reference: docs(issues): [review] fix: the Key deserialization spec drops option A from its tasks
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869145219

### F13 - The final recheck must be a rejection check

- PR number: 3211
- Source review ID: 6275993191
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869257373
- Concern: The final recheck still said it repeats V2 after the fix, but V2 asserts the bug and fails after the fix; M2 checked only a `Key`, not a `PeerKey`.
- Solution: Valid: the final recheck section of the evidence file, the M2 row and the bug-fix process line now describe a rejection check: an invalid `Key` and an invalid `PeerKey` must each return `Err` with no rejected value in the error.
- Current-tree verification: Read the final recheck section, the M2 row and the bug-fix process line; `linter markdown` and `linter cspell` pass.
- Resolution reference: docs(issues): [review] fix: the final recheck of the Key deserialization spec is a rejection check
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3211#discussion_r4869308973

## Processing Log

- 2026-12-09 20:14 UTC - Started audit for review `coderabbitai[bot]` 6268210984 (three inline findings). Review `claude[bot]` 6268132107 ("automated review is disabled" for forks) is not from a listed reviewer account and was not processed. Comment 7564007481 of `josecelano` is an `ACK` of head 9907b208; the pushes of this round make it stale and the head needs a new `ACK`.
- 2026-12-09 20:14 UTC - The Docs Lint failure of the first head (the spec linked `docs/issues/open/3095-…`, which #3200 moved to `closed/`) is fixed in the fix commit; it is not a reviewer finding. The branch merged current `develop` (which has #3200) so the link and the frontmatter check resolve locally. The fix commit was pushed before the audit record existed; no reply had been posted yet.
- 2026-12-09 20:14 UTC - Pushed the fix and the audit, replied on the three threads (F1 and F2 were already resolved by GitHub or the reviewer, F3 resolved here); no unresolved thread remains.
- 2026-12-09 20:19 UTC - Started round 2 for review `coderabbitai[bot]` 6268400501: its reply in the F2 thread says the F2 fix is incomplete and raises F4 (a re-raise of F2 for T4 and M2).
- 2026-12-09 20:22 UTC - Pushed the F4 fix and the audit and replied in the F2 thread, which stays resolved; no unresolved thread remains.
- 2026-12-09 20:26 UTC - Started round 3 for review `coderabbitai[bot]` 6268408445 (reply in the F3 thread): it asks for the manual-verification evidence file now; recorded as F5, NO_ACTION (the file is created when the scenarios run, at implementation).
- 2026-12-09 20:30 UTC - Pushed the round 3 audit and replied in the F3 thread (`Superseded by F3`), which stays resolved; no unresolved thread remains.
- 2026-12-09 20:43 UTC - Started round 4 for review `coderabbitai[bot]` 6268850037 (one inline finding, F6, valid). Checks of head 3635863 (CodeRabbit, Docs Lint) were green.
- 2026-12-09 20:46 UTC - Pushed the F6 fix and the audit, replied and resolved the thread; no unresolved thread remains.
- 2026-12-09 20:51 UTC - Started round 5 for review `coderabbitai[bot]` 6268935081 (reply in the F3 thread): it answers the F5 decline with `fix-bug`'s reproduce-before-review rule, which is right; recorded as F7 (a re-raise of F5), FIXED, and the F5 decision is reversed.
- 2026-12-09 20:54 UTC - Pushed the F7 fix and the audit and replied in the F3 thread, which stays resolved; no unresolved thread remains.
- 2026-12-09 21:01 UTC - Started round 6 for review `coderabbitai[bot]` 6269048260 (one inline finding, F8, valid). The F6 reply URL, left as a placeholder by a failed edit in round 4, was filled in the previous audit commit. The fix was pushed and the thread answered before this audit entry existed; the entry was late because the audit script failed.
- 2026-12-09 21:01 UTC - Replied on the F8 thread and resolved it; no unresolved thread remains.
- 2026-12-10 07:42 UTC - Started round 7 for review `coderabbitai[bot]` 6268955458 (a reply in the F6 thread, posted 2026-12-09 20:47 UTC and unread until now; recorded as F9, a re-raise of F6, valid). Checks of head 0c05c65 (CodeRabbit, Docs Lint) pass. The maintainer approved more rounds past the five-round limit.
- 2026-12-10 08:05 UTC - Pushed the F9 fix and replied in the F6 thread, which stays resolved; no unresolved thread remains.
- 2026-12-10 08:15 UTC - Found review `coderabbitai[bot]` 6269284343 (two inline findings, posted 2026-12-09 21:09 UTC, after the round 6 poll and missed by the restart cursor): F10 and F11, both valid. Listed all reviews of the PR before recording this round.
- 2026-12-10 08:30 UTC - Pushed the F9, F10 and F11 fixes (head da522bf) and replied on the threads; no unresolved thread remains.
- 2026-12-10 08:45 UTC - Listed all reviews: `coderabbitai[bot]` 6275733812 (reply in the F6 thread, one finding, F12, valid) and 6275793849 (reply in the F11 thread: it confirms the fix and only asks for the audit validation, which passes; no finding).
- 2026-12-10 08:55 UTC - Pushed the F12 fix (head 048dfbc) and replied in the F6 thread, which stays resolved; no unresolved thread remains.
- 2026-12-10 09:10 UTC - Started round 9 for review `coderabbitai[bot]` 6275993191 (one inline finding, F13, valid). Checks of head d2a0374 (CodeRabbit, Docs Lint) pass. Listed all reviews before recording.
- 2026-12-10 09:20 UTC - Pushed the F13 fix (head b068008), replied and resolved the thread; no unresolved thread remains.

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
