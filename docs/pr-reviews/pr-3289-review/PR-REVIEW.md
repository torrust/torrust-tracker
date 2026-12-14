---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3289 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3289.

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

F1-F3 come from CodeRabbit review 6340168295 (three inline comments, all Minor).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3289-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3289-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3289-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Update the completed verification status

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706126
- Concern: The introduction of the manual verification evidence and its follow-up section still said V3 had not run, although V3 reports a completed recheck of 2026-12-14 (including the two failures of the unrelated logging test).
- Solution: Rewrote the introduction to list V1 to V5 with V3 done on 2026-12-14, and the follow-up section to say that no run of the new tests failed and that the two all-features failures belong to the unrelated logging test.
- Current-tree verification: `git grep -n "not run yet\|pending the fix" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds nothing; the introduction and the "Failures and Follow-up" section of `manual-verification-evidence.md` name V3 as done.
- Resolution reference: docs(issues): [#3171] mark the V3 recheck done in the manual verification evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920793351

### F2 - Separate release-test failures from total suite failures

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706137
- Concern: The V4 summary reported 6 and 5 as failures of runs A and B, but each count included one failure of the unrelated logging test, which the text below counted again, so the numbers read like release-test counts.
- Solution: The counts are now failing runs split into release-test failures and the logging-test failure: run A 6 failing runs (5 release test, 1 logging), run B 5 failing runs (4 release test, 1 logging).
- Current-tree verification: `grep -n "failing runs" docs/issues/open/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md` shows both lines; `grep -c "app::tests::it_should_release_udp_listener" docs/issues/open/3171-2392-flaky-udp-listener-release-test/evidence/t1-holder-output.txt` shows the DIAG3171 lines behind 5 and 4 (the output file also holds run C).
- Resolution reference: docs(issues): [#3171] separate the release-test failures from the failing runs in V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920793759

### F3 - Keep the holder attribution conditional

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706150
- Concern: The V4 conclusion and the spec said the holder was identified and the late release ruled out, but no run matched the socket inode to a process at the failing bind (run B found the address free at its first poll, two reports have an empty inode), and skipping the tracker_checker tests also lowers the concurrent load.
- Solution: Accepted. V4 now calls a child process of a tracker_checker test the likely holder, a strongly supported hypothesis and not a direct observation, lists what supports it and what it cannot exclude (a late release under heavy load), and says the decision of the spec does not depend on the difference. The spec Findings, the Amendment, the note on the candidate causes and AC1 were reworded the same way. The progress-log entry of 2026-12-14 16:41 UTC that said "the holder is" was not rewritten (the log is append-only); a later entry records the correction.
- Current-tree verification: `git grep -n "ruled out" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds two lines, both about hypothesis (a) ("is not ruled out, only made less likely"); no line claims that the late release is ruled out. V4 of `manual-verification-evidence.md` has the lists "What supports it" and "What it does not exclude".
- Resolution reference: docs(issues): [#3171] state the holder of the UDP address as a supported hypothesis
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920794252

## Processing Log

- 2026-12-14 21:49 UTC - Started audit. CodeRabbit submitted review 6340168295 on the head `docs(issues): [#3171] record the mutation and 1000-run rechecks of the cleanup tests` (earlier, its "review in progress" comment needed no action).
- 2026-12-14 21:49 UTC - Committed the fixes for F1-F3, one commit each, locally; not yet pushed or replied.
- 2026-12-14 21:52 UTC - Pushed the F1-F3 fixes and the audit, replied on the three threads (reply URLs in the detail entries). When checked after the replies, GitHub showed the three threads as resolved; this account was not the one that resolved them (`viewerCanResolve` is false for it).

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
