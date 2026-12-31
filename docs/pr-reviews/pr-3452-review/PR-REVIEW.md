---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3452 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3452>.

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
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3452-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3452-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3452-f3 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F1 | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3452-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3452-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3452-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3452-f7 | da2ce7 | Minor | documentation | RE_RAISE_OF:F1 | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3452-f8 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3452-f9 | da2ce7 | Suggestion | testing | RE_RAISE_OF:F2 | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3452-f10 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3452-f11 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3452-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3452-f13 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3452-f14 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3452-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3452-f16 | da2ce7 | Nit | testing | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The V1a commands never assign HOLDER

- PR number: 3452
- Source review ID: 6564233188
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5101267523
- Concern: The command block of V1a uses `kill $HOLDER` without assigning it, so the control run labeled "port free" can start with the port still held.
- Solution: The run had the assignment, two `ss` checks and a wait; the record had left them out. The block now shows the commands as they ran, and a note says what it left out before.
- Current-tree verification: Compared the block with the command recorded in the session transcript of 2026-12-30; `grep -n "HOLDER=" manual-verification-evidence.md` finds the assignment.
- Resolution reference: docs(issues): [#3449] record the V1a commands as they ran
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107985400

### F2 - No maintained test of the guard

- PR number: 3452
- Source review ID: 6564234752
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5101268902
- Concern: The fixture-based binaries have valid configurations after the fix, so they would still pass if the guard were removed. Asks for tests of a missing section, a missing `bind_address` and a fixed port.
- Solution: The Scope, the Regression Test Strategy, T2, T3, the commit points and AC3 now plan three maintained tests that expect the panic of the guard. Architectural Decisions records how this was decided.
- Current-tree verification: Read the changed sections of `ISSUE.md`; the text that said no separate test is added is gone from that file.
- Resolution reference: docs(issues): [#3449] plan maintained tests of the fixture guard
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107985638

### F3 - Save the listener PID before stopping it

- PR number: 3452
- Source review ID: 6564234752
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6564234752
- Concern: The same missing `HOLDER` assignment, and a request to wait until the listener is ready before the test runs.
- Solution: Fixed with F1. The block shows the `sleep 1` and the `ss` check that ran between the start of the listener and the test.
- Current-tree verification: Read the V1a block of `manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3449] record the V1a commands as they ran
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F4 - The fixture has 13 test binaries, not 14

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107662765
- Concern: Thirteen targets call `TrackerApplicationFixture::start`; 12 pass the guard and `protocol-announce-port-parity` is refused. The count was wrong in the Scope, the Regression Test Strategy, T2 and AC3, and in the text of issue #3449.
- Solution: Corrected the four places in the specification and the text of issue #3449. The Scope now says that the thirteenth binary is the test this issue repairs.
- Current-tree verification: `grep -rln "TrackerApplicationFixture::start" tests --include=*.rs` lists 13 files; `grep -n "14" ISSUE.md` finds no count of binaries.
- Resolution reference: docs(issues): [#3449] correct the number of fixture-based test binaries
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107985887

### F5 - The default-feature run held one default port

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107662780
- Concern: V1c held only `127.0.0.1:1313`; V1d held the four ports. The Background and the pull request description gave the four ports to both runs.
- Solution: The Background, the V1 and V2 rows and the pull request description now name the ports of each run.
- Current-tree verification: Compared the Background with V1c and V1d in the evidence file; read the description back from GitHub.
- Resolution reference: docs(issues): [#3449] name the ports held in each workspace run; https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107986063
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107986063

### F6 - The V1b loop counts failing runs, not failing pairs

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107662791
- Concern: `fails` grows once per non-zero exit status, so 97 is a number of runs out of 200. The number of pairs with a failure, and the reason given for the other three pairs, were not observed.
- Solution: The evidence, the Background of the specification, the order 15 row of the EPIC, the pull request description and the text of issue #3449 now say that 97 of 200 runs failed. The unobserved reason is removed, and the evidence says what the loop does not show.
- Current-tree verification: `grep -rn "of 100 pairs" docs/issues/open/3449-* docs/issues/open/2392-*` finds nothing.
- Resolution reference: docs(issues): [#3449] count the failures of V1b as runs, not pairs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5107986296

### F7 - HOLDER is never assigned

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: The review confirms the finding of comment 5101267523.
- Solution: Fixed with F1.
- Current-tree verification: Read the V1a block of `manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3449] record the V1a commands as they ran
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F8 - Check the port in the loaded configuration

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: Check the port in the configuration that the tracker loads, inside `start_tracker_with_config`: a missing section reads as `1313`, an inherited override is seen, and the root package needs no TOML parser.
- Solution: Adopted. The Scope, the design review, the alternatives table, AC3 and the Risks describe the new guard. It uses `bootstrap::config::initialize_configuration`, the function that the application start uses.
- Current-tree verification: Read `src/bootstrap/config.rs`, `src/bootstrap/app.rs` and `tests/common/workspace.rs`: the function is public, the start calls it with the same path, and `start` and `restart` both go through `start_tracker_with_config`.
- Resolution reference: docs(issues): [#3449] check the loaded configuration in the fixture guard
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F9 - Nothing maintained fails if the guard is removed

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: Supports comment 5101268902 and names `lifecycle-fixture-shutdown-assertion` as a precedent for such a test.
- Solution: Fixed with F2. The Regression Test Strategy names that file as the precedent.
- Current-tree verification: Read the Regression Test Strategy of `ISSUE.md`.
- Resolution reference: docs(issues): [#3449] plan maintained tests of the fixture guard
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F10 - Not every other configuration uses port 0

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: `cli-configuration` and one `lifecycle-shutdown-policy` test set another health-check port.
- Solution: The Background names both as child-process tests that need a known port.
- Current-tree verification: Read `tests/lifecycle/shutdown_policy.rs` and `tests/configuration/cli_configuration/base_source_precedence.rs`.
- Resolution reference: docs(issues): [#3449] name the tests that set a fixed health-check port
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F11 - The checkpoint for reviewer reply files is missing

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: The workflow checkpoints of the specification leave out one checkpoint of the issue template.
- Solution: Added the checkpoint, with its link adapted to the folder of the specification.
- Current-tree verification: Compared the checkpoint with `docs/templates/ISSUE.md`.
- Resolution reference: docs(issues): [#3449] add the missing reviewer replies checkpoint
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F12 - The AC4 evidence of the EPIC does not name order 15

- PR number: 3452
- Source review ID: 6572327541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6572327541
- Concern: The AC4 evidence names order 14 as a finding outside the inventory, but not order 15.
- Solution: The evidence says that the test of order 15 was added after the audit and that AC4 stays DONE because order 15 tracks it.
- Current-tree verification: Read the AC4 row of `EPIC.md`.
- Resolution reference: docs(issues): [#2392] name order 15 in the AC4 evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8250504484

### F13 - Isolate the guard tests from inherited overrides

- PR number: 3452
- Source review ID: 6572734656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5108000605
- Concern: An inherited `TORRUST_TRACKER_CONFIG_OVERRIDE_HEALTH_CHECK_API__BIND_ADDRESS` with port `0` makes the guard accept every configuration, so the tests that expect its panic fail. Asks how the tests run without that override.
- Solution: The Regression Test Strategy now says that the tests run with no per-value override in the environment, and the Risks accept the case. The suggested child process is not planned: the failure is visible, no test passes by mistake, and unsetting the variable removes it.
- Current-tree verification: Read the Regression Test Strategy and the Risks of `ISSUE.md`.
- Resolution reference: docs(issues): [#3449] say that the guard tests need no inherited override
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5108035301

### F14 - Without the guard, one of the three tests can meet another panic

- PR number: 3452
- Source review ID: 6573006071
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5108223691
- Concern: In one binary the tests run in parallel, and two of the configurations load as `127.0.0.1:1313`. Without the guard, the second start can fail with `AddrInUse` and panic, so the mutation check does not show what it says, and a bare `#[should_panic]` would pass.
- Solution: Adopted both additions. Each test expects text that only the message of the guard has, and the mutation check runs the tests one at a time.
- Current-tree verification: Read the Regression Test Strategy of `ISSUE.md`, and the start error text in `manual-verification-evidence.md` (`health check API`).
- Resolution reference: docs(issues): [#3449] make the guard's mutation check show what it says
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#discussion_r5108271230

### F15 - The decision text says more than the quote of the maintainer

- PR number: 3452
- Source review ID: 6573006071
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6573006071
- Concern: Architectural Decisions ties the words of the maintainer to a recommendation they do not mention, and the progress log gives the tests as the instruction of the maintainer.
- Solution: Architectural Decisions now says that the message does not mention the tests, that covering them is the reading of the author, and that the maintainer has not confirmed it in words. A new progress log entry corrects the earlier one, which stays as it was.
- Current-tree verification: Read Architectural Decisions and the Progress Log of `ISSUE.md`.
- Resolution reference: docs(issues): [#3449] separate the maintainer's words from the author's reading
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8251318761

### F16 - Three guard tests in one binary need a documented exception

- PR number: 3452
- Source review ID: 6573006071
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3452#pullrequestreview-6573006071
- Concern: `tests/AGENTS.md` asks for a single `#[tokio::test]` runner per binary, and T4 did not plan an exception. In a new binary the tests would also make the 13 of AC3 into 14.
- Solution: T4 and AC5 plan the exception, and AC3 counts the 13 binaries of this specification. The text of issue #3449 has the same criteria.
- Current-tree verification: Read T4, AC3 and AC5 of `ISSUE.md` and the Execution Model of `tests/AGENTS.md`.
- Resolution reference: docs(issues): [#3449] plan the single-runner exception for the guard tests
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3452#issuecomment-8251318761

## Processing Log

- 2026-12-31 09:46 UTC - Pushed the fixes of the first round: reviews 6564233188 (Greptile), 6564234752
  (CodeRabbit) and 6572327541 (da2ce7, approved). The push made the `ACK` comments of da2ce7 and
  josecelano on the previous head stale. Review 6564210416 (`claude[bot]`) only says that automated
  review is disabled for forks, so it has no row.
- 2026-12-31 09:47 UTC - Replied to the five threads, and to the findings of the two review bodies
  in one conversation response.
- 2026-12-31 09:47 UTC - Updated the pull request description and the text of issue #3449. The first attempt,
  before the replies, failed, so the replies of F4, F5 and F6 described these edits shortly before
  they were made.
- 2026-12-31 09:47 UTC - Resolved the five threads.
- 2026-12-31 09:47 UTC - Created this record. It was created after the first replies, not
  before them as the workflow asks; the findings were normalized before the replies were posted.
- 2026-12-31 09:54 UTC - Pushed the fix of the second round: review 6572734656 (CodeRabbit).
- 2026-12-31 09:54 UTC - Replied to the thread of F13 and resolved it.
- 2026-12-31 10:24 UTC - Pushed the fix of the third round: review 6573006071 (da2ce7, approved). The push
  made the `ACK` comment of da2ce7 on the previous head stale.
- 2026-12-31 10:24 UTC - Updated the text of issue #3449, replied to the thread of F14 and resolved it, and
  answered F15 and F16 in a conversation response.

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
