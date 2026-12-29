---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3376 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3376.

<!-- Copied verbatim into each audit record after placeholder replacement. -->

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

<!-- Copied verbatim into each audit record. -->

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
| F1 | review-finding:pr-3376-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3376-f2 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3376-f3 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3376-f4 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3376-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3376-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3376-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3376-f8 | greptile-apps[bot] | Minor (inferred) | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - "Only Linux" is not the reason the test is skipped on Windows

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5060448141
- Concern: The module comment of `tests/metrics/fixed_ports.rs`, `tests/AGENTS.md`, the pull request description and the helper's documentation say that only Linux routes the whole `127.0.0.0/8` range to the loopback interface. The #2393 specification is narrower: macOS and the BSDs configure only `127.0.0.1`, while Windows answers on the whole range and is skipped conservatively.
- Solution: Reworded the three files to "macOS and the BSDs configure only `127.0.0.1`, so the test runs on Linux only; Windows is skipped conservatively" (the helper's documentation also says that Windows answers on the whole range). The pull request description was edited with the same sentence. Windows was not measured; the wording rests on the #2393 specification, as the finding does.
- Current-tree verification: `grep -rn "Only Linux" tests/ packages/test-helpers/src/` prints nothing; `grep -n "Windows" tests/metrics/fixed_ports.rs tests/AGENTS.md packages/test-helpers/src/random.rs` shows the new sentence in each file; `docs/issues/closed/2393-2392-test-port-allocation-races/ISSUE.md` lines 192-195 hold the decision the wording follows.
- Resolution reference: docs(tests): [#2906] say why a loopback-address test runs on Linux only
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5073248381

### F2 - A deterministic guard for this bug fits in the test itself

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5060448146
- Concern: Nothing automatic fails if the four addresses go back to `0.0.0.0`: a single run passes either way. Holding the same four ports on a second `random::loopback_ipv4()` address before the tracker starts plays the part of the other run. The approved strategy was "No new test", so the reviewer offers it as an option.
- Solution: The maintainer decided on 2026-12-28 to add the guard (issue progress log). `AnotherRunOnTheSameFixedPorts::holding_them_on_an_address_other_than(fixed_ports_ip)` binds two TCP listeners and two UDP sockets on a second random loopback address in the runner's Arrange, before the fixture starts. The Regression Test Strategy of the specification and `tests/AGENTS.md` describe it.
- Current-tree verification: Mutation checks M1 and M2 in `docs/issues/open/2906-2392-fixed-port-metrics-test-concurrent-runs/manual-verification-evidence.md`: with both HTTP, or both UDP, `bind_address` values back on `0.0.0.0`, `cargo +stable test --test metrics-fixed-ports` fails with `AddrInUse`; restored, it passes, and 20 paired runs passed 40 of 40.
- Resolution reference: test(metrics): [#2906] hold the fixed ports on a second loopback address before the tracker starts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5073248626

### F3 - The author of the work ticks the acceptance criteria, and no reviewer is named

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5060448149
- Concern: The commit that makes the change also ticks AC1 to AC3 and the `linter all` line, which the `commit-changes` and `implement-task` skills and the issue template forbid for the author of the work. A later reader cannot tell a verified criterion from a self-assessed one.
- Solution: Cleared the four ticks, at the maintainer's decision of 2026-12-28; a reviewer ticks a criterion once it is verified. A progress-log entry records the mistake and what this review found (AC2 and AC3 hold at the head it reviewed, AC1 rests on the recorded runs).
- Current-tree verification: `grep -c "^- \[x\] AC" docs/issues/open/2906-2392-fixed-port-metrics-test-concurrent-runs/ISSUE.md` prints `0`; the three criteria and the `linter all` line read `- [ ]`.
- Resolution reference: docs(issues): [#2906] clear the acceptance-criteria ticks the author of the work made
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5073248949

### F4 - The scenarios never check the listeners' ports

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#pullrequestreview-6514341749
- Concern: The scenarios count two listeners per protocol but never check their ports, so the test would still pass with port `0`. This was so before the pull request; asserting the bound addresses would pin what "fixed" means.
- Solution: The maintainer decided on 2026-12-28 to add the assertion (issue progress log). A new scenario, `it_should_listen_on_the_configured_fixed_ports`, compares the registered HTTP and UDP listener addresses with the run's address at the literal ports `17091`-`17094`.
- Current-tree verification: Mutation checks M3 and M4 in `docs/issues/open/2906-2392-fixed-port-metrics-test-concurrent-runs/manual-verification-evidence.md`: with the first HTTP listener, or the second UDP listener, on port `0`, the test fails the new assertion; restored, it passes.
- Resolution reference: test(metrics): [#2906] assert that the listeners are on the configured fixed ports
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#issuecomment-8148398065

### F5 - "CI runs no tests off Linux" is out of date

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#pullrequestreview-6514341749
- Concern: `ISSUE.md` says "CI runs no tests off Linux", but `platform-behaviour.yaml` runs UDP server tests on Windows (not this test).
- Solution: The Risks section of the specification now names the Windows-specific UDP server tests of `platform-behaviour.yaml` as the only tests CI runs off Linux. Sweep: the EPIC's risks had the same sentence and are corrected in the same commit; the closed #2393 specification has it too and is left as a historical record.
- Current-tree verification: `grep -rn "CI runs no tests off Linux" docs/issues/open/` prints only the progress-log entry that quotes the old sentence; `.github/workflows/platform-behaviour.yaml` line 61 runs `cargo test -p torrust-tracker-udp-server --test integration platform_windows` on `windows-latest`.
- Resolution reference: docs(issues): [#2906] name the tests that CI runs off Linux
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#issuecomment-8148398065

### F6 - The V2 evidence names neither the commit nor a command for "committed unchanged"

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#pullrequestreview-6514341749
- Concern: The evidence file says the tested file was "committed unchanged in the T2-T3 commit"; it should give the commit subject and the command that showed it, as the template asks.
- Solution: The V2 artifact line now names the commit by its subject and says that the file was not edited between the run and the commit, and that no command was run at the time to show it. For the runs of 2026-12-28 a saved copy of the tested file was compared with the committed file, and the evidence names that command.
- Current-tree verification: Read the V2 "Artifact under test" line and the "Review round of 2026-12-28" section of `docs/issues/open/2906-2392-fixed-port-metrics-test-concurrent-runs/manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#2906] name the commit of the tested file in the V2 evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#issuecomment-8148398065

### F7 - The EPIC decision of 25 December sits between those of November

- PR number: 3376
- Source review ID: 6514341749
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#pullrequestreview-6514341749
- Concern: In the Decisions section of `EPIC.md` the decision of 2026-12-25 sits between those of 2026-11-15 and 2026-11-17.
- Solution: Moved the entry to the end of the list, after the decision of 2026-11-26, and added the decision of 2026-12-28 after it.
- Current-tree verification: `grep -n "^- 20[0-9-]* (maintainer" docs/issues/open/2392-test-isolation/EPIC.md` lists the dates in ascending order, ending with 2026-11-26, 2026-12-25, 2026-12-28.
- Resolution reference: docs(issues): [#2906] put the EPIC decision of 2026-12-25 in date order and add the one of 2026-12-28
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#issuecomment-8148398065

### F8 - Type paths break the import rule

- PR number: 3376
- Source review ID: 6529578752
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5073250539
- Concern: The new scenario spells out the full paths of `Arc` and `AppContainer`, although neither name has a conflict. `AGENTS.md` asks for imports at the top of the file and allows full paths only to resolve naming conflicts. The reviewer marks it `P2`; the severity here is inferred from that.
- Solution: Imported `std::sync::Arc` and `torrust_tracker_lib::container::AppContainer` at the top of `tests/metrics/fixed_ports.rs`. The two scenarios that existed before this pull request had the same full paths, which the new one had copied, so all three now take `&Arc<AppContainer>`.
- Current-tree verification: `grep -c "std::sync::Arc<" tests/metrics/fixed_ports.rs` prints `0`; `cargo +stable test --test metrics-fixed-ports` passes (1 test).
- Resolution reference: refactor(tests): [#2906] import Arc and AppContainer in the fixed-port metrics test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3376#discussion_r5073291719

## Processing Log

- 2026-12-28 11:14 UTC - Started audit. Review 6514341749 by da2ce7 (an approval of the head before the fixes, with two Minor, two Suggestion and three Nit findings) was read on 2026-12-28; the maintainer decided F2, F3 and F4 the same day in a Claude Code session ("Apply all three"). The fix commits were pushed before this record was created (committer time of the last one: 2026-12-28T11:09:46Z), and the pull request description was edited at 2026-12-28T11:13:55Z with the F1 wording, the two test changes and the sentence about this record. No reply was posted before this record existed. Review 6510125936 is by `claude[bot]`, an account whose reviews this author does not process; it was reported to the maintainer and has no row.
- 2026-12-28 11:14 UTC - Replied on the three inline threads (F1 to F3, GitHub `created_at` 11:14:50Z to 11:14:54Z) and posted one conversation response for the review-body findings F4 to F7 (11:14:56Z). Recorded the reply URLs.
- 2026-12-28 11:15 UTC - Resolved the three threads of F1 to F3; each `resolveReviewThread` call returned `isResolved: true`. The thread list then showed one new unresolved thread: review 6529578752 by greptile-apps[bot] (submitted 2026-12-28T11:15:08Z, on the head with the fixes of F1 to F7) has one inline finding, recorded as F8, and an empty body.
- 2026-12-28 11:19 UTC - F8: the fix commit (committer time 2026-12-28T11:16:04Z) was pushed, then the reply was posted on its thread (GitHub `created_at` 11:19:56Z).
- 2026-12-28 11:20 UTC - Resolved the F8 thread (`isResolved: true`). `scripts/validate-audit-record.py --pr-number 3376 --base torrust/develop` reported 8 rows and 0 failures before the resolution. A fresh GraphQL fetch shows 4 threads, none unresolved.

<!-- Copied verbatim into each audit record. -->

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
