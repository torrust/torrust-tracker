---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3300 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3300.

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

F1 comes from the body of CodeRabbit's review 6358951603, which has no inline thread. F2 to F13 come from
the inline threads of da2ce7's approving review 6388671482, and F14 to F17 from those of the approving
review 6466316988. F18 comes from the inline thread of CodeRabbit's review 6467737956.
F19 to F21 come from the inline threads of da2ce7's approving review 6468259087.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3300-f1 | coderabbitai[bot] | Nit (inferred) | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3300-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3300-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3300-f4 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3300-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3300-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3300-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3300-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3300-f9 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3300-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3300-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3300-f12 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3300-f13 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3300-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3300-f15 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3300-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3300-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3300-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3300-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3300-f20 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3300-f21 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The never-panics generator cannot produce general strings

- PR number: 3300
- Source review ID: 6358951603
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#pullrequestreview-6358951603
- Concern: The generator of `whatever_the_text_of_the_query::it_should_never_panic` joins a fixed list of pieces, so NUL, U+0080 and `ip=%A` are never generated. The reviewer asks for a general-string branch next to the pieces and the valid announce prefix.
- Solution: Untrusted text now mixes the pieces with any character. The prefix was replaced, not kept: with it, the parsers of the announce params almost never received untrusted text, because one malformed segment refuses the whole query. Half of the cases are now a valid announce in which one param's value is untrusted text; the other half are separators and untrusted text in any order. The property's assertion is unchanged.
- Current-tree verification: Panics planted one at a time in production code, 20 runs each: NUL and U+0080 in the query were caught in 0 runs by the old generator and in 20 by the new one; a malformed escape in `ip` in 0 and 17. The full table is in `docs/issues/open/3192-1347-add-tests-http-protocol/test-refactor-plans/v1-query.md`. `cargo test -p torrust-tracker-http-protocol --lib`: 224 passed.
- Resolution reference: test(http-protocol): [#3192] let the never-panics property reach every param parser
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#issuecomment-7747987895

### F2 - The surviving-mutant count omits P2

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123773
- Concern: The progress log and the PR description say three mutants of `percent_encoding.rs` survived the old tests of the whole package. The record table marks four (P2, P5, P6, P14), and P15 and P16 were not run against the package.
- Solution: Added a dated correction to the append-only progress log ("at least four") and said the same in the record and the PR description.
- Current-tree verification: The table in `percent-encoding.md` marks P2, P5, P6 and P14 as surviving the whole package, and P15 and P16 as not run.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021697591

### F3 - The announce record counts ten `is_err()`-only tests

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123805
- Concern: Nine tests asserted only `is_err()`; the `numwant` test was already precise.
- Solution: The row now says nine of the ten. The commit message stays, as the reviewer allows.
- Current-tree verification: Listed the `is_err()` assertions of `announce.rs` at the old merge base: eight `..._param_is_invalid` tests and the missing-param test.
- Resolution reference: test(http-protocol): [#3192] expect only the prefix of a malformed query failure reason
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021698234

### F4 - The spec frontmatter does not record the PR or the started work

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123818
- Concern: `related-pr` is `null` and `status` is `planned` while S1 is in progress.
- Solution: Set `related-pr: 3300` and `status: in-progress`.
- Current-tree verification: `in-progress` is one of the values in `docs/skills/semantic-skill-link-convention.md`.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021698613

### F5 - The info-hash length test asserts no byte count

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123838
- Concern: The PR description says wrong-length info-hashes assert the variant and the byte count, but `InvalidLength(_)` ignores its source.
- Solution: Split the test: 0 and 19 bytes must be `NotEnoughBytes`, 21 bytes must be `TooManyBytes`. The count exists only in the message text of the `torrust-info-hash` crate, so it is not asserted, and the PR description now says that only the peer id tests assert it.
- Current-tree verification: Two mutants that swap the source variant are each killed by the matching test. `cargo test -p torrust-tracker-http-protocol --lib`: 224 passed.
- Resolution reference: test(http-protocol): [#3192] assert whether a wrong-length info-hash is too short or too long
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021698982

### F6 - The spec excludes the process edits made in this PR

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123850
- Concern: Out of Scope lists cross-cutting process and skill edits without the approved exception.
- Solution: Added the approved exception, with its date and the files, to the Out of Scope entry.
- Current-tree verification: The entry matches the progress-log entry of 2026-12-15 21:33 UTC.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021699349

### F7 - The percent-encoding record miscounts tests and a text length

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123868
- Concern: The module had nine tests, not eight, and the old peer id text is 31 bytes, not 32.
- Solution: Corrected both.
- Current-tree verification: The table lists 3 + 2 + 2 + 1 + 1 tests; `invalid percent-encoded peer id` is 31 bytes long and the info-hash text 32.
- Resolution reference: test(http-protocol): [#3192] assert whether a wrong-length info-hash is too short or too long
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021699786

### F8 - The coverage note cites a PR that added no scrape tests

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123881
- Concern: PR #3143 merged only a draft spec.
- Solution: The note now names #3230, #3235 and #3259.
- Current-tree verification: The merge diffs of these three PRs each add tests to `v1/requests/scrape.rs`.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021700259

### F9 - A new test pins text that the empty-segment spec will change

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123901
- Concern: The draft spec of finding F7 asks the #3192 tests not to check the exact `InvalidParam` text.
- Solution: The test expects the prefix followed by the text of the parse error itself.
- Current-tree verification: Two mutants (a changed prefix, a dropped parse error) are both killed by this test.
- Resolution reference: test(http-protocol): [#3192] expect only the prefix of a malformed query failure reason
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021700718

### F10 - The findings have no `lessons.md` row

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123914
- Concern: The findings procedure asks for a `lessons.md` row per finding; the file does not exist, and the lockfile downgrade has no row.
- Solution: Created `lessons.md` with rows for F1 to F5, F7 and the lockfile downgrade, and updated the F7 register entry to merged with option B decided.
- Current-tree verification: F6 needs no row: the register says it has no owner and only restricts the property. The issue and PR states were read from GitHub on 2026-12-22.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021701124

### F11 - The ownership list names work that has merged

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123932
- Concern: Most owners in the guidance have merged or closed.
- Solution: Refreshed the list now: what has merged, and the two that are still drafts (empty segments, the rejection counter).
- Current-tree verification: The issue states were read from GitHub on 2026-12-22.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021701587

### F12 - The query record is older than its last section

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123952
- Concern: `last-updated-utc` predates the round 1 section.
- Solution: Updated the stamp, and those of the other records changed in this round.
- Current-tree verification: Read the frontmatter of the changed records.
- Resolution reference: docs(issues): [#3192] correct the S1 records after review round 2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021702014

### F13 - Say how the new rule meets decisions that already weigh pipeline cost

- PR number: 3300
- Source review ID: 6388671482
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r4960123963
- Concern: Read alone, the `AGENTS.md` rule could overrule the ADR that makes rebases optional.
- Solution: Added a sentence: recorded decisions that already weigh this cost, such as optional rebases, still stand.
- Current-tree verification: The ADR `20261013161419_stop_requiring_pull_request_rebases.md` accepts CI cost as a reason to skip an optional rebase.
- Resolution reference: docs(agents): keep recorded pipeline-cost decisions out of the right-option rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5021702367

### F14 - The later `AGENTS.md` sentence is outside the recorded approval

- PR number: 3300
- Source review ID: 6466316988
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5022157589
- Concern: The sentence of round 2 came from a reviewer, is not in the progress log, and the PR description lists it under the rules the maintainer approved.
- Solution: Logged the sentence with its source and the maintainer's approval of the final wording (implementation session, 2026-12-22). The Out of Scope entry and the PR description now say so, and say "commits".
- Current-tree verification: Read the new progress-log entry and the Out of Scope entry.
- Resolution reference: docs(issues): [#3192] record the approved AGENTS.md wording and fix the records after review round 3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023228786

### F15 - Say whose recorded decisions stand

- PR number: 3300
- Source review ID: 6466316988
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5022157600
- Concern: Without an owner, an agent could record its own shortcut and rely on it.
- Solution: Used the proposed sentence, placed before "Only real urgency". The maintainer approved this wording.
- Current-tree verification: Read the rule in `AGENTS.md`.
- Resolution reference: docs(agents): say that only decisions the maintainer recorded stand against the right-option rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023229148

### F16 - Two test-review rows describe replaced tests

- PR number: 3300
- Source review ID: 6466316988
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5022157608
- Concern: The rows for the info-hash length test and the malformed-query test describe the versions before round 2.
- Solution: Each row now says that it was replaced and links the round 2 section.
- Current-tree verification: `linter markdown` passes on both records.
- Resolution reference: docs(issues): [#3192] record the approved AGENTS.md wording and fix the records after review round 3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023229589

### F17 - Two existing tests pin the `InvalidParam` text

- PR number: 3300
- Source review ID: 6466316988
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5022157623
- Concern: "Not pinned here" is true only for the tests of this issue; two older tests in `query.rs` assert the text.
- Solution: The ownership list now names both tests as the ones to change with the empty-segment work.
- Current-tree verification: Searched `packages/http-protocol/src` for `malformed query param`: the only assertions of the text are in those two tests.
- Resolution reference: docs(issues): [#3192] record the approved AGENTS.md wording and fix the records after review round 3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023229975

### F18 - The audit's thread-state rule does not check `isResolved`

- PR number: 3300
- Source review ID: 6467737956
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023323247
- Concern: GitHub returns `viewerCanResolve=false` for resolved threads too, so the rule copied into this record could mark a resolved thread `OPEN`.
- Solution: Replaced the Status Values and Completion Rules text of this record with the current template text, which reads `isResolved` first. The template and the `process-pr-review` skill already had this rule on `develop`, so they need no change.
- Current-tree verification: Compared both sections with `docs/templates/PR-REVIEW-TEMPLATE.md`: the rules are the same.
- Resolution reference: docs(pr-reviews): [#3192] use the current template rules in the PR 3300 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023391523

### F19 - The quoted approval does not show what was asked

- PR number: 3300
- Source review ID: 6468259087
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023762452
- Concern: "Yes, hold and push" does not name the wording or what was to be held.
- Solution: Added a progress-log entry with the question the maintainer answered, and that "hold" refers to the merge.
- Current-tree verification: Read the new entry in `ISSUE.md`.
- Resolution reference: docs(issues): [#3192] show the question behind the approval and name the third InvalidParam test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023848293

### F20 - The audit log gives a wrong reason for the outdated rule

- PR number: 3300
- Source review ID: 6468259087
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023762465
- Concern: The template changed on `develop` before this record was created, not after.
- Solution: Appended a correcting entry to the Processing Log. The earlier entry stays, because the log is append-only.
- Current-tree verification: `89ecc618a` merged the template change at 2026-12-15 19:18 UTC; this audit started at 19:53 UTC on a branch whose base did not contain it.
- Resolution reference: docs(pr-reviews): [#3192] record review round 5 of PR 3300 and correct the reason for F18
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023848594

### F21 - A third test compares the whole `InvalidParam` text

- PR number: 3300
- Source review ID: 6468259087
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023762473
- Concern: A test of `axum-http-server` also compares the full text, so it changes with the empty-segment work.
- Solution: The ownership list now names it with the two tests of `query.rs`.
- Current-tree verification: Searched `packages` for `malformed query param`: three tests outside this PR compare the whole text; two contract tests check only that it is contained.
- Resolution reference: docs(issues): [#3192] show the question behind the approval and name the third InvalidParam test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3300#discussion_r5023848972

## Processing Log

- 2026-12-15 19:53 UTC - Started audit. Verified F1 against the current tree and fixed it locally. The `claude[bot]` review 6356467707 only says that automated review is disabled for forks; it has no finding.
- 2026-12-15 19:58 UTC - Pushed the round 1 commits, then replied to F1 in a PR comment.
- 2026-12-22 17:53 UTC - Round 2: da2ce7's approving review 6388671482 of 2026-12-17 has 12 inline findings (F2 to F13). Rebased on `torrust/develop` to resolve a conflict in the `open-pull-request` skill. All 12 hold against the current tree and are fixed locally.
- 2026-12-22 18:04 UTC - Pushed the round 2 commits, corrected the PR description, replied to F2 to F13 on their threads and resolved the 12 threads.
- 2026-12-22 20:02 UTC - Round 3: da2ce7's approving review 6466316988 has 4 inline findings (F14 to F17). F14 and F15 waited for the maintainer's decision on the `AGENTS.md` wording, given in the implementation session on 2026-12-22. All four are fixed locally.
- 2026-12-22 20:07 UTC - Pushed the round 3 commits, corrected the PR description, replied to F14 to F17 on their threads and resolved the 4 threads.
- 2026-12-22 20:17 UTC - Round 4: CodeRabbit's review 6467737956 has 1 inline finding (F18), valid: this record was created before the template changed on `develop`. Fixed locally.
- 2026-12-22 20:21 UTC - Pushed the round 4 commit, replied to F18 on its thread and resolved it.
- 2026-12-22 20:55 UTC - Correction to the round 4 entry: the template changed on `develop` at 2026-12-15 19:18 UTC (`89ecc618a`), before this record was created at 19:53 UTC. The record had the old rule because the branch was on an older base, and the later rebase did not refresh the copied text.
- 2026-12-22 20:55 UTC - Round 5: da2ce7's approving review 6468259087 has 3 inline findings (F19 to F21), all valid. Fixed locally.
- 2026-12-22 21:00 UTC - Pushed the round 5 commits, replied to F19 to F21 on their threads and resolved the 3 threads.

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
