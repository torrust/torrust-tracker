# PR #3143 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3143.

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Reviews processed: coderabbitai[bot] 6156637540 (COMMENTED; F1 to F4, inline) and da2ce7 6166115542 (COMMENTED; F5 from its body, F6 to F15 inline). The rest of the da2ce7 review body is a summary and verdict with no request. The `claude[bot]` review 6156317769 only says that its automated review is disabled for fork pull requests and has no row; CodeRabbit's summary in the PR description has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3143-f1 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3143-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3143-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3143-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3143-f5 | da2ce7 | Minor (inferred) | other | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3143-f6 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3143-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3143-f8 | da2ce7 | Nit | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3143-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3143-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3143-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3143-f12 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3143-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3143-f14 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3143-f15 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The UDP receive option needs the async I/O planning items

- PR number: 3143
- Source review ID: 6156637540
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4774127630
- Concern: A change to the UDP receive buffer alters asynchronous reception (`poll_recv_from`), but the design section names only the performance check; the `create-issue` skill asks for an ownership map, lifetime invariants on normal and failure or drop paths, absolute deadlines for awaited readiness operations, and a design-review checkpoint.
- Solution: Added the four items to "Design and Ownership Review" for option A or B on UDP, keeping the performance check and linking the UDP main-loop draft.
- Current-tree verification: Read `.claude/skills/create-issue/SKILL.md` (asynchronous I/O list) and `packages/udp-server/src/server/receiver.rs`; read the new section of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): add dependencies, verification and the tolerance ADR rules to the scrape cap plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784684491

### F2 - Record task dependencies and verification

- PR number: 3143
- Source review ID: 6156637540
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4774127664
- Concern: The task table records neither each task's dependencies nor how it is verified, so T4 could start against an undecided policy or counter.
- Solution: Added "Depends on" and "Verified by" columns to the task table: T4 depends on T2 and, for A, on T3.
- Current-tree verification: Read the task table of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`: six rows, six columns (ID, Status, Task, Notes / Expected Output, Depends on, Verified by).
- Resolution reference: docs(issues): add dependencies, verification and the tolerance ADR rules to the scrape cap plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784684956

### F3 - Add the test-loop checkpoints to the test plan

- PR number: 3143
- Source review ID: 6156637540
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4774127682
- Concern: The test plan omits two `create-issue` checkpoints: finish each increment's test design review before the next, and stop for maintainer review after the final increment.
- Solution: Added both sentences after the `write-unit-test` paragraph under "Commit Points".
- Current-tree verification: Read `.claude/skills/create-issue/SKILL.md` (progressive test-development loop) and the paragraph in `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): add dependencies, verification and the tolerance ADR rules to the scrape cap plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784685401

### F4 - Add the UDP result for option C

- PR number: 3143
- Source review ID: 6156637540
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4774127699
- Concern: M2 states no expected result for option C.
- Solution: M2 now says C keeps 74 entries (UDP keeps truncating).
- Current-tree verification: Read the M2 row of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): keep option C open with the text of tolerance ADR rule 7 in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784685871

### F5 - Four earlier CodeRabbit threads have no reply, resolution or audit record

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#pullrequestreview-6166115542
- Concern: The review body says threads 4774127630, 4774127664, 4774127682 and 4774127699 have no reply, resolution or audit record; the rest of the body is a summary and verdict with no further request.
- Solution: Processed the four threads as F1 to F4 (fixed, replied, resolved) and created this audit record.
- Current-tree verification: Listed the PR review comments with `gh-bot api`: each of the four threads now has a reply from josecelano-bot; this record exists.
- Resolution reference: docs(pr-reviews): record the review round of PR 3143
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#issuecomment-7378353293

### F6 - The PR description names no validation

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876269
- Concern: The `open-pull-request` skill asks the PR body for the validation performed; the body names none.
- Solution: Added a validation paragraph to the PR body with `gh-bot pr edit`, naming the linters and hooks that ran; the attribution footer is kept.
- Current-tree verification: Read the PR body with `gh-bot pr view 3143 --json body` after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3143#issuecomment-7378353293
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784686432

### F7 - The goal leaves out option C

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876279
- Concern: The goal gives two outcomes while the decision table keeps the split (C) open.
- Solution: The goal now names A, B and C and leaves the choice to the maintainer.
- Current-tree verification: Read the "Goal" section of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): keep option C open with the text of tolerance ADR rule 7 in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784686912

### F8 - The sibling issues and the rejection counter have no numbers

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876288
- Concern: The spec says the sibling leniencies and the rejection counter have their own issues, but names none, so T3's dependency cannot be followed; the `generalize-error-events` draft is related.
- Solution: Added a table of the sibling draft specs and their spec PRs (#3142 HTTP `ip`, #3144 `port = 0`, #3146 `num_want`, #3148 rejection counter), stating that none has a GitHub issue number yet, linked the `generalize-error-events` EPIC draft and the `HttpScrapeError` note in `http-core`, and pointed the counter mentions at PR #3148.
- Current-tree verification: `gh-bot pr view` of 3142, 3144, 3146 and 3148: open, one draft file each, `github-issue: null` in each diff; `gh-bot issue list --search` found no issue; read `packages/http-core/src/services/scrape.rs` lines 148-155.
- Resolution reference: docs(issues): link the sibling leniency specs and name the recorded decision in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784687358

### F9 - A buffer one byte larger rejects the over-cap scrape by itself

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876297
- Concern: With a 1497-byte buffer a 75-hash datagram reaches the parser with 74 hashes and one leftover byte and is refused (option B's verdict), so option A must trim the payload; and a partial 75th hash is cut by the kernel, so "already rejected" holds only for datagrams that fit.
- Solution: Added the consequence to the UDP finding list (T3 decides) and qualified the table row about the partial hash.
- Current-tree verification: Read `packages/udp-protocol/src/common.rs` (`MAX_PACKET_SIZE = 1496`), `packages/udp-protocol/src/request.rs` (`as_chunks` remainder check before `take`) and `packages/udp-server/src/server/receiver.rs`; `16 + 75 * 20 = 1516` and `1497 - 16 = 1481 = 74 * 20 + 1`.
- Resolution reference: docs(issues): state the kernel cut and the one-byte-larger buffer effect in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784687727

### F10 - The tolerance ADR names this cap as its example of a permitted difference

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876302
- Concern: Option C's row, the risks and open question 5 say C needs an explicit exception without quoting rule 7, whose example is the scrape cap ADR.
- Solution: Quoted rule 7 with its example, set out both readings without deciding, and rephrased the risk and open question 5 as a question to the maintainer.
- Current-tree verification: Read rule 7 of `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`.
- Resolution reference: docs(issues): keep option C open with the text of tolerance ADR rule 7 in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784688107

### F11 - "One issue ago" and "the two decisions" do not identify anything

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876313
- Concern: The reason names no issue or decision; the scrape cap ADR came with #2417 and has six numbered decisions.
- Solution: Reworded: the truncation and the absence of a log or metric (decision 1 of the ADR) were recorded on 2026-10-05 with #2417, before the tolerance ADR of #2842.
- Current-tree verification: Read the "Decision" section of `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`: decision 1 covers both.
- Resolution reference: docs(issues): link the sibling leniency specs and name the recorded decision in the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784688577

### F12 - The HTTP counter has nowhere to learn that hashes were dropped

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876324
- Concern: `Scrape` holds only the kept hashes, so `http-core`, which sends `TcpScrape`, cannot see a drop; and the plan omits the objective event, the ADR comment and the parity test (tolerance ADR rules 5, 4, 7).
- Solution: T3 now settles where the HTTP drop is reported (a change to the public `Scrape` type or the service call); T4, T5 and AC2 name the objective event, the ADR comment and the parity test.
- Current-tree verification: Read `packages/http-protocol/src/v1/requests/scrape.rs` (`Scrape { info_hashes }`, `extract_info_hashes` with `.take`), `packages/http-core/src/services/scrape.rs` (`Event::TcpScrape` sent at line 136), and rules 4, 5 and 7 of the tolerance ADR.
- Resolution reference: docs(issues): add dependencies, verification and the tolerance ADR rules to the scrape cap plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784689011

### F13 - The checkpoint list differs from the template

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876332
- Concern: The template's `agent-replies/` checkpoint and the matching bullet under "Implementation Completion Review" are missing, and the "spec drafted" checkpoint is unticked.
- Solution: Added the checkpoint and the bullet from `docs/templates/ISSUE.md` and ticked the "spec drafted" checkpoint.
- Current-tree verification: Compared the checkpoints and completion section of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` with `docs/templates/ISSUE.md`.
- Resolution reference: docs(issues): align the scrape cap spec checkpoints with the issue template
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784689447

### F14 - The boundary tests that AC4 and T5 ask for already exist

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876340
- Concern: The 100/101 and 74/75 tests exist and would stay green if the counter were never incremented, so AC4 is already true.
- Solution: T5 and AC4 now name the existing tests by file and function, and ask under A for a test that fails when a truncated scrape is not counted and one showing 100 or 74 are not counted; under B or C, the listed tests are rewritten.
- Current-tree verification: `grep -n "fn "` in `packages/http-protocol/src/v1/requests/scrape.rs`, `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_scrape_request.rs`, `packages/udp-protocol/src/request.rs`, `packages/udp-server/src/handlers/mod.rs` and `packages/udp-server/tests/server/contract.rs` found the eight named tests in five files (two HTTP parser, one HTTP contract, three UDP parser, one handler, one UDP contract).
- Resolution reference: docs(issues): add dependencies, verification and the tolerance ADR rules to the scrape cap plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784689944

### F15 - One package in the test command does not exist

- PR number: 3143
- Source review ID: 6166115542
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4781876351
- Concern: `torrust-axum-http-server` is not a workspace package; the manifest names it `torrust-tracker-axum-http-server`.
- Solution: Fixed the name and noted `torrust-tracker-http-core` and `torrust-tracker-udp-core` for a counter placed there.
- Current-tree verification: A Cargo package ID lookup with `-p` resolves the four names in the command and the two optional ones, and refuses `torrust-axum-http-server`.
- Resolution reference: docs(issues): use the manifest package names in the scrape cap test command
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3143#discussion_r4784690486

## Processing Log

- 2026-12-03 12:29 UTC - Six signed fix commits pushed to the fork; `git ls-remote` showed the pushed head, the commit `docs(issues): use the manifest package names in the scrape cap test command`. Updated the PR description with a validation paragraph (F6), REST `updated_at` 2026-12-03T12:29:31Z.
- 2026-12-03 12:30 UTC - Posted the PR conversation response for F5 and F6 (created 12:30:02Z) and replies on the fourteen inline threads (created 12:30:10Z to 12:30:42Z).
- 2026-12-03 12:31 UTC - The thread fetch showed that coderabbitai[bot] had already resolved its four threads (F1 to F4) itself. Resolved the ten da2ce7 threads (F6 to F15) after a `reply-status` check (`all_replied`); a GraphQL refresh shows 14 threads and 0 unresolved. Created this audit record after the replies, a late start: the skill asks for it before the first reply. F5 has no thread (`NON_RESOLVABLE`). This audit commit stays local and goes up with the next push of the branch.
- 2026-12-03 13:05 UTC - Correction (round 2, da2ce7 review 6170267010): rewrote four statements in place. The F2 verification said "eight columns" (the table has six); the F14 verification said "the six named tests" (eight tests in five files); the F12 verification cited `packages/http-core/src/container.rs` for `Event::TcpScrape`, where it appears only in tests (it is sent in `packages/http-core/src/services/scrape.rs`); and the 12:29 entry named the pushed head by its commit id, which the `open-pull-request` skill forbids in durable records, so it now names the commit by its subject. The other entries are unchanged.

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
