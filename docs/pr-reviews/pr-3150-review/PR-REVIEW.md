---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/closed/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3150 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3150.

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

The first nine findings come from the review da2ce7 submitted on the first head of the PR, the commit `docs(issues): [#2986] add the spec to replace the TestEnv listener-start sleep` (review 6166659925).
CodeRabbit first posted a rate limit notice and `claude[bot]` an automated-review-disabled notice;
neither carried a finding. F10 to F12 come from the CodeRabbit review 6175216550 on the second head, and F13 to F15 from da2ce7's review 6175774829 on the third head.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3150-f1 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3150-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3150-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3150-f4 | da2ce7 | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3150-f5 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3150-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3150-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3150-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3150-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3150-f10 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3150-f11 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3150-f12 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3150-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3150-f14 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3150-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The planned probe cannot make the planned test fail

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305402
- Concern: The planned test announces `started` first; `announce_peer_started` ends with `yield_now()`, which lets the listener tasks subscribe, and the 100 ms sleep still exists during T1, so a late subscription goes unnoticed. The probe needs both changes and the test should publish on the bus sender right after `started()`, as `number_of_swarm_bus_listeners` does; the spec should say what the test adds to the two existing three-receiver tests.
- Solution: Rewrote T1: the test publishes a `PeerDownloadCompleted` event on the swarm bus sender right after `started()`, with no announce and no yield; the probe moves the subscription into the task and removes the sleep together; the new test adds that a listener handles an event published at that moment, beyond the receiver count of the two existing tests.
- Current-tree verification: `integration.rs` lines 17-32 (`number_of_swarm_bus_listeners` publishes on the sender) and 337 and 370 (two tests asserting three receivers right after `started()`); `test_env.rs` `announce_peer_started` ends with `yield_now()`; the T1 row now carries the new text.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788773671

### F2 - One test that needs a processed event has no bounded wait

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305412
- Concern: `it_should_reset_in_session_completed_downloads_after_a_persistence_free_restart` asserts the in-memory listener's effect with only one `yield_now()` and the sleep of the second `TestEnv::started`, so the spec statement that every such test uses a bounded wait is false and the removal changes this test's margin.
- Solution: Named the test in the Background section, corrected the statement and the risk mitigation, and made a bounded wait for that test part of T2 (reuse or extend the helper, decided in the design review).
- Current-tree verification: Read `integration.rs` lines 287-326: the first assertion on `get_torrents_downloads_in_session_total()` has no wait between the `completed` announce and the second `TestEnv::started`; the spec text now names it.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788774776

### F3 - M4 cannot show the saving with a default run, and M2 omits CPU load

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305419
- Concern: Tests run in parallel threads by default, so the saving does not add up and two 500 ms tests bound the time from below; T3 and AC4 ask for runs under load but M2 describes idle runs only.
- Solution: M4 now runs with `--test-threads=1` and states the expected difference (about 1.3 s for 13 environments, little or none by default); M2 and T3 cover idle and loaded runs.
- Current-tree verification: Re-read the M2, M4 and T3 rows of the spec; `grep -c STILL_PENDING_AFTER packages/tracker-core/tests/common/test_env.rs` shows the 500 ms constant the reviewer names.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788774245

### F4 - The spec adds a test but does not include the test-development loop

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305432
- Concern: `create-issue` asks a plan that adds tests for the `write-unit-test` loop, a recorded design review and a maintainer stop; the Commit Points row only says focused validation and required review.
- Solution: Added a Test Development Loop subsection, a design-review reference in the checkpoint, the review and maintainer stop in the commit points, and made T3 start after the maintainer's review, following the wording of the #2953 spec.
- Current-tree verification: Compared with `docs/issues/closed/2953-fix-persisted-downloads-integration-test-race/ISSUE.md` (Commit Points and design review) and re-read the changed rows.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788771998

### F5 - A spec-only branch takes the `-spec` suffix

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305443
- Concern: The head branch has the base name, which the skills reserve for the implementation branch. Renaming needs a new PR, so the reviewer proposes deleting the fork branch after merge, before the implementation branch is created.
- Solution: Recorded the deviation and the repair (delete the fork branch after the merge, before creating the implementation branch of the same name) in the spec's progress log. The head branch is not renamed, to keep the open PR and its ACKs.
- Current-tree verification: `git rev-parse --abbrev-ref HEAD` gives `2986-replace-testenv-listener-start-sleep`; the progress log entry records the repair.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788775196

### F6 - Option D is rejected for a reason that does not hold for its own example

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305450
- Concern: The "started" log line is written at the first poll, before the receive loop, so it needs no first event; Option B also allows a probe event.
- Solution: Replaced the reason with the simpler one: the poll waits for something the subscription already guarantees.
- Current-tree verification: `listener.rs` (`run_in_memory_event_listener_unspawned` logs "Starting ..." before `dispatch_in_memory_events`); the option D row now carries the new reason.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788772570

### F7 - Template items dropped without a note

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305455
- Concern: The acceptance criteria lack the manual-verification line; the `Bug-Fix Process` and `Regression Test Strategy` headings and the reviewer-replies checkpoint are missing.
- Solution: Added the acceptance line, the two headings with `Not applicable` and the reasons, and the reviewer-replies checkpoint.
- Current-tree verification: Compared the spec headings and checkboxes with `docs/templates/ISSUE.md`.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788773139

### F8 - On `develop`, the #1347 EPIC records #2986 as handled outside it

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305462
- Concern: Q1 offers #1347 as a candidate although its progress log lists #2986 among the follow-ups handled outside that EPIC.
- Solution: Dropped #1347 as a candidate in Q1, cited the log entry, and adjusted the reference line.
- Current-tree verification: `git show torrust/develop:docs/issues/open/1347-overhaul-packages-testing/EPIC.md` line 412 names #2986.
- Resolution reference: docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788771419

### F9 - The PR description names no validation performed

- PR number: 3150
- Source review ID: 6166659925
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4782305469
- Concern: The `open-pull-request` skill lists a validation line among the items a PR body must include, and the body is copied into the merge commit.
- Solution: Added a one-line validation section to the PR description (outside the repository tree), stated in the consolidated PR conversation response.
- Current-tree verification: `gh-bot pr view 3150 --json body` after the edit shows the validation section.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3150#issuecomment-7386689999
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788770880

### F10 - T1 does not cover the persistent listener's immediate-event handling

- PR number: 3150
- Source review ID: 6175216550
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788889684
- Concern: T1 asserts only the in-memory counter after publishing `PeerDownloadCompleted` right after `started()`, so a late subscription in the persistent or swarm statistics listener would go undetected.
- Solution: T1 now runs with persistence enabled and waits for the effect of each of the three listeners, all of which handle the event.
- Current-tree verification: `handler.rs` of `swarm-coordination-registry` (line 29) and `tracker-core` (lines 30 and 95) all match `Event::PeerDownloadCompleted`; the T1 row names the three effects.
- Resolution reference: docs(issues): [#2986] address CodeRabbit's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788961810

### F11 - Remove the sleep during the negative probe

- PR number: 3150
- Source review ID: 6175216550
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788889695
- Concern: The M1 row moved the subscription into the task but left the 100 ms sleep, so the task subscribes during the sleep and the test can pass. I missed this row when I fixed the same problem in T1 (F1).
- Solution: M1 now names both temporary changes of the T1 probe and requires reverting both.
- Current-tree verification: Re-read the M1 and T1 rows: both describe the same two changes. Swept the spec for other mentions of the probe: none left.
- Resolution reference: docs(issues): [#2986] address CodeRabbit's review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788962353

### F12 - Remove PR-branch commit IDs from the audit

- PR number: 3150
- Source review ID: 6175216550
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788889705
- Concern: The audit cites head commit IDs, which a rebase can invalidate; the review ID and the Conventional Commit subject identify the review and the fix.
- Solution: Replaced the IDs in the Findings introduction and in the processing log entry (a correction entry records the rewrite) with commit subjects.
- Current-tree verification: `grep -n` for the two short IDs in the audit and the spec returns nothing.
- Resolution reference: docs(pr-reviews): [#3150] remove commit ids from the audit and record CodeRabbit's review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4788961269

### F13 - The PR description still offers #1347 and lists only this spec

- PR number: 3150
- Source review ID: 6175774829
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789324281
- Concern: The description's fourth bullet still proposes #1347 although Q1 rules it out, and its first line omits the audit record that the PR now adds; the body is copied into the merge commit.
- Solution: Edited the PR description (outside the tree): Q1 bullet and first line corrected. Stated in the consolidated PR conversation response.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3150 --jq .body` shows the corrected first line and the Q1 bullet.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3150#issuecomment-7387984588
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789382039

### F14 - Reusing the persisted-downloads wait in the restart test cannot work

- PR number: 3150
- Source review ID: 6175774829
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789324308
- Concern: The restart test runs with `database = None` and no persistent listener; `wait_for_global_downloads_persisted` calls `persistence.as_ref().expect(...)` and waits for a persisted total that test never increments, so it would panic.
- Solution: T2 now says to extend the wait helper so its loop waits on one counter (the in-session total) and drops the reuse option.
- Current-tree verification: `integration.rs` lines 287-326 set `core_config.database = None`; `test_env.rs` `wait_for_global_downloads_persisted` starts with `persistence.as_ref().expect(...)`.
- Resolution reference: docs(issues): [#2986] address da2ce7's second review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789383049

### F15 - The stamp and the progress log miss the second spec revision

- PR number: 3150
- Source review ID: 6175774829
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789324321
- Concern: The previous spec commit changed the T1 and M1 rows after the 17:28 stamp and progress-log entry without recording it.
- Solution: Added a progress-log entry naming both reviews and the rows, and a new `last-updated-utc` stamp (taken from the clock).
- Current-tree verification: The spec's progress log has the new entry and its frontmatter carries the new stamp.
- Resolution reference: docs(issues): [#2986] address da2ce7's second review of the TestEnv sleep spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3150#discussion_r4789382572

## Processing Log

- 2026-12-03 17:29 UTC - Started audit. The review arrived 2026-12-03 09:08 UTC, and the poller had timed out without
  waking this session, so processing started on the maintainer's instruction on 2026-12-03, before any reply.
- 2026-12-03 17:34 UTC - Pushed the spec fix (commit `docs(issues): [#2986] address da2ce7's review of the TestEnv sleep spec`), replied on the nine threads, edited the PR description (F9) and posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3150#issuecomment-7386689999, then resolved the nine threads. `validate-audit-record.py` reported 9 rows, 0 failures. The earlier `ACK`s name the first head, so the head needs new ones.
- 2026-12-03 17:44 UTC - CodeRabbit review 6175216550 arrived on the second head (2026-12-03 17:42 UTC) with F10 to F12. Correction to the 17:34 UTC entry and to the Findings introduction: they cited PR-branch commit IDs, now replaced by commit subjects as F12 asks; the entry's other content is unchanged.
- 2026-12-03 17:49 UTC - Pushed the F10 to F12 fixes, replied on the three CodeRabbit threads and resolved them. Swept my earlier replies and the consolidated PR comment for the same mistake as F12 and removed the commit IDs from them. `validate-audit-record.py` reported 12 rows, 0 failures. The earlier `ACK`s name earlier heads, so the head needs new ones.
- 2026-12-03 18:17 UTC - da2ce7's review 6175774829 arrived on the third head (2026-12-03 18:15 UTC, with an ACK) with F13 to F15, none blocking; processed as round 3 of the review loop.
- 2026-12-03 18:20 UTC - Pushed the F14 and F15 fixes, edited the PR description (F13), posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3150#issuecomment-7387984588, replied on the three threads and resolved them. `validate-audit-record.py` reported 15 rows, 0 failures. The earlier `ACK`s name earlier heads, so the head needs new ones.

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
