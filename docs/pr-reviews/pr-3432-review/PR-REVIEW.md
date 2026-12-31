---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3432 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3432.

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

Round 1, on the head `test(tracker): [#3405] assert the validation result of every shipped template`: CodeRabbit review 6547322247 (one finding in the review body, no inline thread, valid). The review of `claude[bot]` (6545829214) holds no finding: its body says only that automated review is disabled for forks. The Greptile summary comment (8187806910) holds no finding.

Round 2, on the head `chore: [#3405] merge develop into the private mode branch`: CodeRabbit review 6560579765 (one inline finding, valid).

Round 3, on the head `docs(pr-reviews): [#3405] record the second review round of PR 3432`: review 6572526625 of `da2ce7`, changes requested (two inline findings, F3 and F4, and four in the body, F5 to F8; all valid).

Round 4, on the head `docs(pr-reviews): [#3405] record the third review round of PR 3432`: review 6572861075 of `da2ce7`, approved (four findings in the body, F9 to F12; none blocks, all valid).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3432-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3432-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3432-f3 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3432-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3432-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3432-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3432-f7 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3432-f8 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3432-f9 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3432-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3432-f11 | da2ce7 | Nit | link-integrity | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3432-f12 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - AC3 is checked while four shipped configurations were never started

- PR number: 3432
- Source review ID: 6547322247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6547322247
- Concern: AC3 says that every shipped configuration file starts, but the evidence of the specification said that four templates were validated and not started. Start them before marking AC3 complete.
- Solution: The seven files in `share/default/config` were started unchanged with a release binary, the MySQL and PostgreSQL ones against new database containers. Each answered its health check and exited `0`. The results are section V4 of the evidence file, and the AC3 row of the specification cites it.
- Current-tree verification: `grep -c '^| .tracker\..*| yes | .*| 0 |' docs/issues/open/3405-2387-si-3-reject-private-mode-with-udp-trackers/manual-verification-evidence.md` prints `7`; `ls share/default/config/*.toml | wc -l` prints `7`.
- Resolution reference: docs(issues): [#3405] record the start of every shipped configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8191180324

### F2 - The security guide gives a later behavior to the commit it describes

- PR number: 3432
- Source review ID: 6560579765
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5098322777
- Concern: `docs/security/operator-guide.md` says that it describes `develop` at commit `51cbcb139`. At that commit a private tracker with UDP trackers logs a warning and continues without them, but the guide says that it refuses to start. Mark the rejection as a later change, or update the described commit.
- Solution: The bullet says that the behavior changed after that commit, in issue #3405, and what the tracker did before. The described commit stays, because the other statements of the guide were not checked against a later one.
- Current-tree verification: `git show 51cbcb139:src/app.rs | grep -n 'private mode'` prints the warning at line 565; `grep -c 'This changed after the commit above, in issue #3405' docs/security/operator-guide.md` prints `1`.
- Resolution reference: docs(security): [#3405] say when private mode with UDP trackers became an error
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5098373758

### F3 - The record says that every shipped configuration starts, and two do not

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5107827096
- Concern: The AC3 row and AC3 say that the seven shipped configurations start unchanged. After the merge of `develop` the MySQL and PostgreSQL files need the database TLS mode of #3356. The record and the pull request description must say which files start unchanged and what the other two need, with a run or a test at the merged state.
- Solution: The seven files were started again with a release binary of the merged branch: five start unchanged, and the MySQL and PostgreSQL files start with a TLS mode override. AC3, its row, section V5 of the evidence file and the pull request description say so. The statement of F1 that the seven start unchanged was true for the head of its round only.
- Current-tree verification: `grep -c "five start unchanged\|other five start unchanged\|Five files start unchanged" docs/issues/open/3405-2387-si-3-reject-private-mode-with-udp-trackers/ISSUE.md` prints `2`; the results of the nine runs are the table of section V5.
- Resolution reference: docs(issues): [#3405] correct which shipped configurations start unchanged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5107943520

### F4 - The MySQL and PostgreSQL templates are outside the consistency test

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5107827103
- Concern: The test of the shipped templates runs on five of the seven, because the other two do not load without a TLS mode, so it does not detect one that the rule rejects. Set the override for those two and validate the seven.
- Solution: The test lists the seven templates and sets the TLS mode override for the two network database templates.
- Current-tree verification: With `private = true` and a `[[udp_trackers]]` section added to `tracker.container.mysql.toml`, `cargo test --lib bootstrap::config::tests::it_should_load_every` failed with `Err(UdpTrackersInPrivateMode)`; with the file restored the ten tests of the module pass.
- Resolution reference: test(tracker): [#3405] validate the MySQL and PostgreSQL templates too
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#discussion_r5107943735

### F5 - The test tree does not list the new module

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572526625
- Concern: `tests/AGENTS.md` lists the modules of `cli_configuration/` without `inconsistent_settings.rs`.
- Solution: The tree lists the module. The maintainer approved the edit of this file on 2026-12-31 in the Claude Code session of this pull request.
- Current-tree verification: `grep -c inconsistent_settings.rs tests/AGENTS.md` prints `1`.
- Resolution reference: test(tracker): [#3405] check that a normal start matches the service start records
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250370007

### F6 - The module documentation of the application describes the removed check

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572526625
- Concern: The module documentation of `src/app.rs` says that the application checks this constraint, and says "public" where private is meant.
- Solution: It says that the configuration is validated before the application starts, with this rule as the example.
- Current-tree verification: `grep -c "on top of a core public tracker" src/app.rs` prints `0`.
- Resolution reference: docs(tracker): [#3405] say that the application does not check the options
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250370007

### F7 - Two open EPICs describe the skip as current

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572526625
- Concern: The EPICs #2411 and #2993 say that UDP trackers are not started in private mode, and #2411 cites a line of `src/app.rs`.
- Solution: Both say that the configuration is rejected at startup. #2411 cites the validation, and #2993 keeps the old behavior as history.
- Current-tree verification: `grep -c "src/app.rs:551" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `0`; line 603 of `packages/configuration/src/v3_0_0/mod.rs` is the check that #2411 cites.
- Resolution reference: docs(issues): [#3405] update the EPICs that describe the private mode skip
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250370007

### F8 - The assertion that no service started passes if the messages are renamed

- PR number: 3432
- Source review ID: 6572526625
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572526625
- Concern: `assert_no_service_started` finds services by two message prefixes. Add an assertion that a normal start matches them.
- Solution: The assertion and a new test share the function that finds the records. The new test starts a tracker normally and requires a match.
- Current-tree verification: `cargo test --test cli-configuration inconsistent` passes with the two tests of `tests/configuration/cli_configuration/inconsistent_settings.rs`.
- Resolution reference: test(tracker): [#3405] check that a normal start matches the service start records
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250370007

### F9 - The control test notices only the start line of the health check API

- PR number: 3432
- Source review ID: 6572861075
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572861075
- Concern: The fixture already waits for the `Started on` line of the health check API, so the assertion cannot fail on its own, and the fixture has no UDP tracker. Require a match for each started service, UDP included.
- Solution: The test starts the fixture with a UDP tracker and requires the `Started on:` record of the UDP tracker, the HTTP tracker and the health check API.
- Current-tree verification: With a prefix added to the start line of the UDP tracker, `cargo test --test cli-configuration recognizes` failed with `no record matches the started listener of UDP TRACKER`; with the file restored it passes.
- Resolution reference: test(tracker): [#3405] require the start record of every service of a normal start
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250969886

### F10 - A fixture comment is no longer true

- PR number: 3432
- Source review ID: 6572861075
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572861075
- Concern: A comment in `tests/common/native_tracker/command.rs` says that the configuration binary always supplies explicit sources, and the control test uses the default fixture.
- Solution: The control test supplies explicit sources, so the comment is true again. The same comment in `mod.rs` is restored.
- Current-tree verification: `grep -rc "NativeTracker::start()" tests/configuration` prints `0` for every file.
- Resolution reference: test(tracker): [#3405] require the start record of every service of a normal start
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250969886

### F11 - The EPIC 2411 cites moved lines

- PR number: 3432
- Source review ID: 6572861075
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572861075
- Concern: The EPIC cites lines 80 and 84 of `packages/configuration/src/v3_0_0/core.rs`; this change moved them to 83 and 87.
- Solution: It cites lines 83 and 87.
- Current-tree verification: Line 83 of the file is `default_inactive_peer_cleanup_interval` and line 87 is `default_listed`.
- Resolution reference: docs(issues): [#3405] update the moved lines and the dates of the two EPICs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250969886

### F12 - The edited EPICs keep their old date

- PR number: 3432
- Source review ID: 6572861075
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3432#pullrequestreview-6572861075
- Concern: The EPICs #2411 and #2993 were edited and keep `last-updated-utc` of 2026-12-28.
- Solution: Both have the date of the edit.
- Current-tree verification: `grep -h last-updated-utc` on the two files prints 2026-12-31 for each.
- Resolution reference: docs(issues): [#3405] update the moved lines and the dates of the two EPICs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3432#issuecomment-8250969886

## Processing Log

- 2026-12-29 15:47 UTC - Started audit before the first reply. Review 6547322247 by `coderabbitai[bot]` has one finding in its body (F1), valid.
- 2026-12-29 15:51 UTC - After the push of the fix, replied to F1 in the pull request conversation. It has no thread to resolve.
- 2026-12-30 13:09 UTC - Review 6560579765 by `coderabbitai[bot]` has one inline finding (F2), valid. After the push of the fix, replied in its thread and resolved it.
- 2026-12-31 09:40 UTC - Review 6572526625 by `da2ce7` has six findings (F3 to F8), all valid. After the push of the fixes, replied to F3 and F4 in their threads and to F5 to F8 in one comment of the pull request, and corrected the pull request description.
- 2026-12-31 10:08 UTC - Review 6572861075 by `da2ce7` approves and has four findings (F9 to F12), all valid. After the push of the fixes, replied to them in one comment of the pull request.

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
