---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3307 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3307.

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

F1 to F6 come from the inline threads of review 6388666551 by `da2ce7`, and F7 to F10 from the inline threads of review 6467147272 by `da2ce7`; both are approvals at the head they reviewed. Neither body has a separate request. F11 is the one additional comment in the body of review 6467387553 by `coderabbitai[bot]`, which has no inline thread. F12 to F14 come from the inline threads of review 6467819569 by `da2ce7`, an approval at the head it reviewed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3307-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3307-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3307-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3307-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3307-f5 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3307-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3307-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3307-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3307-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3307-f10 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3307-f11 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3307-f12 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3307-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3307-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC2 names a suite in which order 14 cannot fail

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119869
- Concern: AC2 asked only for repeated nextest runs, but order 14 is a process-global finding that fails only when tests share a process, as in the `cargo test --workspace --all-features` run of the pre-push hook and `testing.yaml`; a nextest recheck would pass with the test still flaky.
- Solution: Asked the maintainer, as the reviewer suggested. He decided on 2026-12-22, in a Claude Code session, that AC2 also covers repeated `cargo test --workspace --all-features` runs. AC2 now names both suites; the order 14 paragraph of Delivery Strategy names the suite in which it fails; the AC2 evidence says those runs are not recorded yet and that AC2 waits for them. The decision is in the Progress Log.
- Current-tree verification: Read AC2, its evidence row, the order 14 paragraph and the newest Progress Log entry in the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022477435

### F2 - The #2394 audit had already excluded the compose check script

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119891
- Concern: The change brought `check-qbittorrent-e2e-compose.sh` into the #2396 scope, T5 and AC3 without saying that it lifts the exclusion in the #2394 inventory, or who decided it; `run-testing-baseline.sh` would be a stronger case.
- Solution: Asked the maintainer: he kept the exclusion on 2026-12-22, in a Claude Code session. The script is now background only, with a citation of the exclusion, and is out of the scope bullet, T5 and AC3. The background also names `run-testing-baseline.sh`, which the inventory does not list, as a tool of the same kind that stays out. A dated Progress Log entry corrects the earlier one.
- Current-tree verification: Searched the #2396 spec for `check-qbittorrent-e2e-compose.sh`: it appears only in the frontmatter, the background paragraph and the Progress Log.
- Resolution reference: docs(issues): [#2392] address the review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022477768

### F3 - The quoted decision does not say where it was given or what it answers

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119906
- Concern: The entry of 2026-12-15 19:35 UTC quotes "Yes, with #3303" without where it was given, and the #3303 spec does not show that the answer also holds AC2 open.
- Solution: Appended a dated correction to the EPIC Progress Log (the log is append-only): the answer was given in a Claude Code session on 2026-12-15, to the proposal to open one spec-only PR with the fixes, in which #3303 becomes order 14 and AC2 waits for it too. The proposal's words were checked in the session transcript.
- Current-tree verification: Read the newest Progress Log entry of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022478144

### F4 - The order 14 spec is now on `develop`

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119921
- Concern: PR #3304 has merged, so "The spec is in PR #3304" is stale, and the spec can now be listed in `related-artifacts`.
- Solution: Rebased the branch on `develop`, which has the #3303 spec, removed the sentence from the order 14 row and added the spec to `related-artifacts`.
- Current-tree verification: Read the order 14 row and the frontmatter of the EPIC spec; the pre-commit gate, which runs the frontmatter check, passed.
- Resolution reference: docs(issues): [#2392] address the review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022478539

### F5 - The commit message pairs a closing keyword with #3171

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119933
- Concern: The message of the sync commit had "closed" directly before the reference to #3171, which matches the closing-keyword pattern of `open-pull-request`.
- Solution: The rebase for F4 rewrote the commit anyway, so its message now says "the spec of #3171, which is closed". The subject is unchanged, and the step is kept.
- Current-tree verification: Ran the closing-keyword pattern of `open-pull-request` over the messages of the branch commits: no match.
- Resolution reference: docs(issues): [#2392] sync the EPIC and its subissue specs with the code
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022478919

### F6 - Say in AC4 that the inventory does not list the order 14 resource

- PR number: 3307
- Source review ID: 6388666551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r4960119944
- Concern: The order 14 row says the audit does not cover the `tracing` maximum level, while AC4 stays DONE without mentioning the gap.
- Solution: The AC4 evidence now says that the inventory does not list that level (G3 covers the global subscriber and the captured-log buffer) and that AC4 stays DONE because order 14 tracks it, as was done for order 11.
- Current-tree verification: Read the AC4 evidence row of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022479245

### F7 - The description says the audit excluded both tools, but it lists only one

- PR number: 3307
- Source review ID: 6467147272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022844187
- Concern: The pull request description said both developer tools stay out "as the #2394 audit decided", but the inventory excludes only `check-qbittorrent-e2e-compose.sh`; the merge tool copies the description into the merge commit.
- Solution: Edited the description: the compose check stays out as the audit decided, and `run-testing-baseline.sh`, which the audit does not list, and the other tools stay out as tools of the same kind, at the maintainer's decision of 2026-12-22. The question he answered named both scripts, so a dated #2396 log entry now records the decision for the second as well.
- Current-tree verification: Read the pull request description through the API after the edit, and the newest Progress Log entry of the #2396 spec.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022932795
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022932795

### F8 - More than two developer tools use a fixed tag

- PR number: 3307
- Source review ID: 6467147272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022844204
- Concern: "Two developer tools" read as the full list, but `run-container-baseline.sh`, `docker-build.sh` and `docker-run-local.sh` also use fixed tags.
- Solution: The background now calls the two tools examples and names the other three with their tags.
- Current-tree verification: Searched the three scripts for their tags: `torrust-tracker:local` in the container baseline and `torrust-tracker:release` in the other two; read the background paragraph of the #2396 spec.
- Resolution reference: docs(issues): [#2392] address the second review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022933333

### F9 - Order 14 can also fail in two other workflows

- PR number: 3307
- Source review ID: 6467147272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022844217
- Concern: The order 14 paragraph named only the pre-push hook and `testing.yaml`, while `deployment.yaml` runs the same `cargo test` on release branches and `coverage.yaml` runs `cargo llvm-cov`.
- Solution: The paragraph now lists the `cargo test` runs of the pre-push hook, `testing.yaml` and `deployment.yaml` (release branches, which gate publishing) and the `cargo llvm-cov` run of `coverage.yaml`.
- Current-tree verification: Searched `deployment.yaml` and `coverage.yaml` for those commands and read the order 14 paragraph of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the second review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022933817

### F10 - Two places could follow the wider AC2 further

- PR number: 3307
- Source review ID: 6467147272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022844234
- Concern: The order 11 paragraph gave a reason that nextest runs cannot test, and no subissue plans the reruns AC2 now waits for.
- Solution: The order 11 paragraph now says that its resource is process-global and that the repeated `cargo test` runs of AC2 are the first that could show it. The AC2 evidence says no subissue owns those reruns yet, and what #3303 and #2906 rerun.
- Current-tree verification: Read the order 11 paragraph and the AC2 evidence row of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the second review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5022934293

### F11 - Scope the rebind-with-deadline rule to tests that rebind

- PR number: 3307
- Source review ID: 6467387553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#pullrequestreview-6467387553
- Concern: The Phase 4 outcome stated the #3171 lesson as if every test had to wait for an address under a deadline, without saying that it covers only tests that rebind, or that a test of a before-return contract asserts the join outcome instead.
- Solution: The Phase 4 outcome now says the lesson covers only tests that rebind an address, gives the reason (a child may hold an inherited copy of the socket), and says that a test of a contract that holds before a call returns asserts that contract, as the #3171 tests assert the `Cancelled` outcome of the UDP tracker that `abandon_startup` stops and joins before it returns.
- Current-tree verification: Read the Phase 4 outcome of the EPIC spec, and `abandon_startup` and the `a_startup_abandoned_because_the_http_tracker_address_is_taken` tests in `src/app.rs`.
- Resolution reference: docs(issues): [#2392] scope the #3171 lesson in the EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#issuecomment-7965539580

### F12 - The #3171 lesson also applies to tests that expect a released address to be dead

- PR number: 3307
- Source review ID: 6467819569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023391032
- Concern: "It covers only tests that rebind an address" was narrower than its reason: while a child holds a copy of the socket the address is in use, so a test that expects nothing to answer can fail the same way. The `abandon_startup` example should rest on the `Cancelled` outcome, not on the call having returned.
- Solution: Rewrote the lesson in the Phase 4 outcome from the reviewer's wording: a test that uses an address after its release, by rebinding it or by expecting nothing to answer on it, waits under a deadline; a test of a before-return contract asserts what the call reports, as the #3171 tests assert that the UDP tracker ended as `Cancelled`.
- Current-tree verification: Read the Phase 4 outcome of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the third review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023466568

### F13 - The list of runs that share one process misses the pull request coverage run

- PR number: 3307
- Source review ID: 6467819569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023391052
- Concern: The order 14 paragraph, which a log entry said lists every run, missed the `cargo llvm-cov --all-features --workspace` run of `generate_coverage_pr.yaml`.
- Solution: The paragraph now says "for example" before the list and adds the `cargo llvm-cov` run of `generate_coverage_pr.yaml`; a log entry notes that the earlier one claimed the full list.
- Current-tree verification: Searched `generate_coverage_pr.yaml` for `cargo llvm-cov --all-features --workspace` and read the order 14 paragraph of the EPIC spec.
- Resolution reference: docs(issues): [#2392] address the third review of the EPIC sync
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023466881

### F14 - The description extends the maintainer's decision to tools that the question did not name

- PR number: 3307
- Source review ID: 6467819569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023391059
- Concern: The pull request description, and the F7 entry of this record, said the maintainer's decision of 2026-12-22 also covered the other developer tools, but his question named only two scripts.
- Solution: Edited the description: the decision covers `run-testing-baseline.sh`, and the other tools are named as background only, never in the scope. This entry corrects the F7 Solution, which repeated the wider claim; F7 is left as it was written.
- Current-tree verification: Read the pull request description through the API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023467159
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3307#discussion_r5023467159

## Processing Log

- 2026-12-22 19:00 UTC - Started the audit for review 6388666551 (submitted 2026-12-17 09:43 UTC). The maintainer answered the two questions of F1 and F2 in this session. The fixes are committed and not pushed yet; replies are pending.
- 2026-12-22 19:07 UTC - The fixes are on the pull request branch, rebased on `develop`. Replied on the six threads; they are resolved after this record is pushed.
- 2026-12-22 19:38 UTC - Round 2: processed review 6467147272 (submitted 2026-12-22 19:35 UTC). F7 is fixed in the pull request description; F8 to F10 are fixed in a commit that is not pushed yet. Replies are pending.
- 2026-12-22 19:42 UTC - The round 2 fixes are on the pull request branch. Replied on the four threads; they are resolved after this record is pushed.
- 2026-12-22 19:52 UTC - Round 3: processed review 6467387553 by `coderabbitai[bot]` (submitted 2026-12-22 19:50 UTC). Its one finding, F11, is fixed in a commit that is not pushed yet; the reply is pending.
- 2026-12-22 19:56 UTC - The F11 fix is on the pull request branch. Replied in the pull request conversation, because the finding has no thread to resolve.
- 2026-12-22 20:23 UTC - Round 4: processed review 6467819569 by `da2ce7` (submitted 2026-12-22 20:21 UTC). F14 is fixed in the pull request description; F12 and F13 are fixed in a commit that is not pushed yet. Replies are pending.
- 2026-12-22 20:27 UTC - The round 4 fixes are on the pull request branch. Replied on the three threads; they are resolved after this record is pushed.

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
