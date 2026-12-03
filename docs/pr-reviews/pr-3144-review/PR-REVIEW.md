---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3144 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3144.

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

One row for each inline review comment; the review bodies hold no other actionable assertion (reviews 6166149557, 6170939427, 6171557288 and 6174524085 for findings; the later CodeRabbit reviews hold only thread replies).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3144-f1 | da2ce7 | Major | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3144-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3144-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3144-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3144-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3144-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3144-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3144-f8 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3144-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3144-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3144-f11 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3144-f12 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3144-f13 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3144-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3144-f15 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3144-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The #2842 specification paths do not resolve in the merged tree

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904033
- Concern: `develop` moved the #2842 specification to `docs/issues/closed/` (#3140); the body link and the `related-artifacts` entry would point at a missing file after the merge, failing the link check for every contributor, and the T4 sentence no longer matched the archived wording.
- Solution: Rebased the branch on `develop`, pointed the body link at `../../closed/2842-inbound-tolerance-adr/ISSUE.md`, used `"issue #2842"` in `related-artifacts`, and reworded the T4 sentence after the archived specification.
- Current-tree verification: `linter lychee` on the rebased tree: "All local Markdown links passed checking!"; `grep -n 2842` on the spec shows only the `closed/` path and `"issue #2842"`.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785501878

### F2 - The sibling issues have no numbers

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904044
- Concern: "Have their own issues" could not be followed: no sibling issue was named.
- Solution: Out of Scope and References name the sibling specifications by PR (#3142, #3143, #3148), say none has a GitHub issue yet, and mark `num_want` as still to be filed.
- Current-tree verification: Read Out of Scope and References on the current tree: the three PR numbers and the `num_want` note are present; `gh-bot pr view` on #3142, #3143 and #3148 shows each is an open spec-only PR.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785502442

### F3 - No reproduction is recorded for a bug specification

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904052
- Concern: The `fix-bug` skill asks for a real-artifact reproduction recorded in `manual-verification-evidence.md` with a classified outcome; the spec rested on reading the parsers.
- Solution: Ran the HTTP and UDP announces against a tracker built from `develop` and added `manual-verification-evidence.md`, outcome Reproduced, with the configuration, commands, timestamps and output.
- Current-tree verification: The evidence file exists on the current tree with V1 (HTTP response listing the first peer with `porti0e`) and V2 (`Invalid request: Port can't be 0`).
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785502941

### F4 - The suggested home for the parity test cannot reach both parsers

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904055
- Concern: `deny.toml` lets neither `udp-core` nor `http-core` depend on both protocol crates, and the place was assigned to T2, the maintainer's decision.
- Solution: The parity test is placed in the root crate's `tests/` (both protocol crates are dev-dependencies there) and assigned to T1; the decision is recorded in a Decisions section.
- Current-tree verification: Read `deny.toml` lines 66-79: both protocol crates are allowed only under `torrust-tracker` and `torrust-tracker-client-lib`; the spec's Regression Test Strategy names the root `tests/`.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785503493

### F5 - AC4 checks only the parsers, and the ADR asks for more

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904061
- Concern: ADR rule 7 asks the parity test to include the wire-to-domain conversion; AC4 ran only the parsers.
- Solution: With the maintainer's decision to refuse at the first project-owned conversion, AC4 sends ports 0, 1 and 65535 over both protocols to a running tracker; unit tests cover both conversions and AC3 shows the UDP parser accepts port 0.
- Current-tree verification: Read AC2 to AC4 and the Regression Test Strategy on the current tree.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785503981

### F6 - A scrape cannot show the `ip:0` peer

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904065
- Concern: M1 offered a scrape, which returns counts and no peer addresses.
- Solution: M1 drops the scrape and gives the second announce with another peer id, `port=6881` and `compact=0`.
- Current-tree verification: Read M1 on the current tree; V1 of the evidence file records that request and its response.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785504666

### F7 - M2 cannot be run with `torrust-tracker-client`

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904071
- Concern: The client refuses `--port 0` (`parse_non_zero_port`), and the expected text lacked the `Invalid request:` prefix.
- Solution: M2 uses a raw packet, says why the client cannot be used, gives `Invalid request: Port can't be 0` as the before-fix text, and says the after-fix run needs a connect request first.
- Current-tree verification: V2 of the evidence file received `Invalid request: Port can't be 0` from the real tracker; read M2 on the current tree.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785505213

### F8 - The two places to enforce the check are not observably equal on UDP

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904078
- Concern: A parser check refuses before the connection id is checked; a check in `peer_builder::from_request` refuses after `authenticate`, with an `Invalid announce request:` text; ADR rule 6 places the refusal at the first project-owned type.
- Solution: The maintainer chose the first project-owned conversion on both protocols; the Decisions section records both UDP consequences and Risks repeats them.
- Current-tree verification: Read the Decisions and Risks sections on the current tree; `grep -n InvalidAnnounceRequest packages/udp-server/src/error.rs` shows the `Invalid announce request:` prefix.
- Resolution reference: docs(issues): address review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785505784

### F9 - The description lacks the files touched and the validation performed

- PR number: 3144
- Source review ID: 6166149557
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4781904086
- Concern: The `open-pull-request` skill asks the description to list the files or packages touched and the validation performed.
- Solution: Rewrote the PR description with Files and Validation sections (outside the repository tree).
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3144 --jq .body` shows the Files and Validation sections.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785506297
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785506297

### F10 - Make the counter mitigation conditional

- PR number: 3144
- Source review ID: 6170939427
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785555161
- Concern: The spec relied on the rejection counter, which is out of scope and may not exist when the fix ships.
- Solution: The paragraph now says the detection depends on the counter from #3148 and names the gap without it: only error logs and client reports, no metric.
- Current-tree verification: Read the Evidence on real clients section on the current tree.
- Resolution reference: docs(issues): address CodeRabbit review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785627083

### F11 - Add the required test-development review loop

- PR number: 3144
- Source review ID: 6170939427
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785555170
- Concern: T1 to T3 produce tests, but the plan lacked the per-task design review and the maintainer review stop that `create-issue` requires.
- Solution: Under Commit Points, T1 to T3 follow `write-unit-test` with a recorded prose-first Arrange-Act-Assert design review each, and a maintainer review stop follows T3.
- Current-tree verification: Read the paragraph after the Commit Points table on the current tree.
- Resolution reference: docs(issues): address CodeRabbit review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785627684

### F12 - Move the specification when the issue is created

- PR number: 3144
- Source review ID: 6170939427
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785555181
- Concern: The issue-creation checkpoint did not include moving the specification out of `drafts/`.
- Solution: The checkpoint now includes the move to `docs/issues/open/{number}-announce-port-zero-udp-http-parity/` and the path updates.
- Current-tree verification: Read the Workflow Checkpoints on the current tree.
- Resolution reference: docs(issues): address CodeRabbit review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785628195

### F13 - Create the reproduction directory before starting the tracker

- PR number: 3144
- Source review ID: 6170939427
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785555194
- Concern: The recorded start command wrote its log into `.tmp/port-zero-repro/` without creating the folder.
- Solution: The recorded command begins with `mkdir -p .tmp/port-zero-repro`, which the run did.
- Current-tree verification: Read the Environment section of the evidence file on the current tree.
- Resolution reference: docs(issues): address CodeRabbit review of the port=0 parity spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4785628736

### F14 - The record of the four decisions cannot be found where the spec pointed

- PR number: 3144
- Source review ID: 6171557288
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4786041716
- Concern: The spec said the maintainer recorded the four decisions in review of PR #3144, but no maintainer review or comment on the pull request states them, so a reader could not check them.
- Solution: On the maintainer's instruction (relayed by the EPIC #1347 coordinator session), the Decisions section says the decisions were given in the session chat on 2026-12-03 between 13:27 and 13:30 UTC, not in a PR review, and writes them out as a dated decision log; no GitHub comment is asked for.
- Current-tree verification: Read the Decisions section on the current tree: the "Decision log" table has four rows dated 13:27 to 13:30 UTC; the times come from the maintainer's answers in the session transcript.
- Resolution reference: docs(issues): record the port=0 decisions as a dated decision log
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4788054350

### F15 - The test-development paragraph left out three parts of the `create-issue` requirement

- PR number: 3144
- Source review ID: 6171557288
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4786041729
- Concern: The paragraph omitted the test refactoring-pattern catalog, the helper-boundary rule (named actions and abstraction level, not caller count) and the independent Task Reviewer for the final pre-PR review.
- Solution: Added the three parts to the paragraph after the Commit Points table.
- Current-tree verification: Read that paragraph on the current tree: it names `docs/testing/refactoring-patterns/`, the helper-boundary rule and the Task Reviewer.
- Resolution reference: docs(issues): say where the port=0 decisions were given and complete the test loop
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4788054945

### F16 - The `num_want` specification already exists in an open pull request

- PR number: 3144
- Source review ID: 6174524085
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4788330711
- Concern: The spec said `num_want` had no specification yet, but its draft is in PR #3146, so the sibling list was one short.
- Solution: Out of Scope and the Related PRs line of References now name PR #3146; the sentence that none of the siblings has a GitHub issue number is kept. The F2 entry above describes the earlier wording as it was when F2 was fixed.
- Current-tree verification: `grep -n 3146` on the spec shows Out of Scope and References; `gh-bot pr view 3146` shows the open `num_want` parity draft.
- Resolution reference: docs(issues): name the num_want parity spec among the port=0 siblings
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3144#discussion_r4788597541

## Processing Log

- 2026-12-03 13:38 UTC - Late start: replied to and resolved the nine `da2ce7` threads (review 6166149557) without this record; the fix commit had been pushed first.
- 2026-12-03 13:48 UTC - Replied to and resolved the four `coderabbitai[bot]` threads (review 6170939427) after pushing their fix commit, still without this record.
- 2026-12-03 13:56 UTC - Created this record from the template after CodeRabbit noted that the audit must precede thread resolution; recorded F1 to F13 with their reply URLs.
- 2026-12-03 16:42 UTC - Recorded F14 and F15 from review 6171557288 (`da2ce7`, APPROVED) after pushing their fix commits and replying on both threads.
- 2026-12-03 17:22 UTC - Recorded F16 from review 6174524085 (`da2ce7`, APPROVED at the previous head) after pushing its fix commit and replying on its thread; the maintainer chose to fix it in this pull request.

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
