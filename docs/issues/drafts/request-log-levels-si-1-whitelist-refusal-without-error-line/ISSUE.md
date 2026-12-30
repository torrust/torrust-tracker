---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md
branch: "{issue-number}-request-log-levels-si-1-whitelist-refusal-without-error-line-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - packages/tracker-core/src/whitelist/authorization.rs
    - packages/test-helpers/src/logging.rs
    - packages/axum-http-server/tests/server/v1/contract/configured_as_whitelisted.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Do not log a whitelist refusal as an error in `tracker-core`

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-1 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decisions 1 and 4; inventory rows U4, H2 and U11 (a scrape). The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: the ADR of issue #1166.
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

An announce or scrape for a torrent that is not whitelisted writes no `ERROR` line from `tracker-core`, and tests can assert that a request wrote no line at a given level.

## Background

`WhitelistAuthorization::authorize` carries `#[instrument(skip(self, info_hash), err)]` (`packages/tracker-core/src/whitelist/authorization.rs:48`). `tracing` logs the `Err` of such a function at `ERROR`. The `Err` here is `TorrentNotWhitelisted`: a refusal by policy, not a failure. So a refused HTTP announce writes one `ERROR` line (row H2), and a refused UDP announce writes two, this one and the line of the UDP error handler (rows U4 and U2). The runtime check of #1166 confirmed both.

A scrape is a third case, found in the review of pull request 3276 and read in the code only: `ScrapeHandler::handle_scrape` (`packages/tracker-core/src/scrape_handler.rs:170-190`) calls `authorize` for every info hash and turns an `Err` into zeroed data, so the scrape succeeds. The `err` attribute still logs each refusal: a scrape with N info hashes that are not whitelisted writes N `ERROR` lines, on HTTP and on UDP, and no error handler of either server sees them.

The workspace has one other `#[instrument(err)]`: `connection_cookie::make` (`packages/udp-core/src/connection_cookie.rs:132`). Its `Err` is a clock value that is not a normal number, which is a fault of the host and not a refusal, so it stays.

This sub-issue is first because it is small and because the next ones need a new kind of test assertion: "this request wrote **no** line at `ERROR`". The helper (`packages/test-helpers/src/logging.rs`) only answers "is there a line with these words", over a bounded shared buffer.

## Scope

### In Scope

- Remove `err` from the `#[instrument]` of `authorize`. The span stays.
- Keep the refusal visible at `DEBUG`: after this change a refused HTTP announce or scrape still writes one `DEBUG` record that names the refusal and the info hash. Today the `err` line is the only record of an HTTP whitelist refusal (the access lines do not show it), so removing it without a replacement would hide the refusal at every level. This holds for an announce and for a scrape, on HTTP and on UDP. A scrape discards the error inside `tracker-core` before any server sees it, so the record has to be written where the refusal is decided, in `tracker-core` (`authorize` or its caller), and not in a server's error handler. The specification fixes the exact place and form under the rule of the ADR, and says whether a refused UDP announce then has two `DEBUG` records (this one and the line of the UDP error handler) or one.
- Search the workspace again for `#[instrument(... err ...)]` on a function whose `Err` is a refusal, and list what is found in the specification pull request before changing it.
- Design and add the test assertion "no line at level L (or above) for this identifier" in `packages/test-helpers`. It must not pass because the line left the buffer or because the test subscriber's threshold hid it. One way: assert first a line of the same request that is known to be written, then the absence.
- Change `configured_as_whitelisted.rs:42` and `:132`: they assert the `ERROR` line today; they assert its absence after.
- The entry in "Changes in 4.0.0" of `docs/logging.md`.

### Out of Scope

- The line of the UDP error handler for the same refusal (SI-2).
- A `DEBUG` record for the other refusals of the HTTP tracker (a missing parameter, a key): SI-4 (Question 7 of the EPIC, answered yes on 2026-12-15). This sub-issue adds it only for the whitelist refusal, whose record it removes.
- A counter for whitelist refusals: the follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md), not part of this EPIC.

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

The work changes levels by a decision, but what it changes is a defect in substance (Bug-Fix Process of the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#bug-fix-process)), so the session follows the [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Defect: a torrent that is not whitelisted is a refusal by policy, and `tracker-core` logs it at `ERROR`, as if the tracker had failed.
- Reproduction: section V1 of the [evidence of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md) shows it on a tracker built from `develop` `8d788161f`. It covers the announce on HTTP and UDP. The scrape (row U11) was only read in the code, so the session reproduces it first.
- Red before green: task TR adds the regression test and records its failing run in `manual-verification-evidence.md` before the fix.
- Recheck: the manual scenarios below repeat the reproduction on the fixed build, after the last production change.

## Regression Test Strategy

An integration test of each server, because the line comes from `tracker-core` and the refusal from a real request: the two assertions of `configured_as_whitelisted.rs` (HTTP announce and scrape), turned into an absence assertion for the chosen info hash, and one test for a UDP scrape. They need the helper of T2, so TR comes after it. They fail today because the `ERROR` line exists.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Search `instrument` attributes with `err` | The list, with the kind of `Err` of each |
| T2 | TODO | Design the absence assertion | The helper, with a test of the helper that fails when the line exists |
| TR | TODO | Regression test, seen red before the fix | The HTTP and UDP tests fail because the `ERROR` line of `authorize` is there |
| T3 | TODO | Remove `err` from `authorize` and change the two HTTP tests | The two tests pass with the absence assertion |
| TG | TODO | Green run and recheck | TR passes; the manual scenarios are repeated on the build of the last production change, both recorded in `manual-verification-evidence.md` |
| T4 | TODO | Document | The entry in "Changes in 4.0.0" |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Search `instrument` attributes with `err` | Commit after focused validation and review. |
| T2 | Design the absence assertion | Commit after focused validation and review. |
| TR | Regression test | Run it red and record the run; commit it with the fix that makes it green, so that every commit passes its tests. |
| T3 | Remove `err` from `authorize` and change the two HTTP tests | Commit after focused validation and review. |
| TG | Green run and recheck | Commit the evidence. |
| T4 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md`
- [ ] Draft completed by the sub-issue session and approved by the maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-12-14 18:03 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Drafted with the draft EPIC from the maintainer's decisions of 2026-12-14 and the inventory of #1166. Not approved as a final specification; no GitHub issue created.
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (finding F1): the whitelist refusal keeps a `DEBUG` record in this sub-issue, so it does not depend on Open Question 7 of the EPIC.
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 2 of PR 3276 (finding F7): a scrape also calls `authorize` and discards its error, so the `DEBUG` record is written in `tracker-core` and covers announce and scrape on both protocols (new AC5).
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. The counter for whitelist refusals is now in the follow-up draft `request-refusal-counters`.
- 2026-12-15 16:54 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Question 7 of the EPIC: SI-4 adds the reason of the other HTTP tracker refusals. The scope of this sub-issue does not change.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the bug sections link `fix-bug` and name the regression test (finding F23), with task TR before the fix.
- 2026-12-22 16:23 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): row U11 is named among the rows this draft implements (finding F26).
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7). The plan has a task for the green run and the recheck (F35), and the reason for committing the test with its fix is corrected (F36).

## Acceptance Criteria

- [ ] AC1: A refused HTTP announce (torrent not whitelisted) writes no `ERROR` record; a test asserts it with the info hash it chose.
- [ ] AC2: At `debug`, the same refused announce writes one `DEBUG` record that names the refusal and the info hash; a test asserts it.
- [ ] AC5: A scrape with an info hash that is not whitelisted writes no `ERROR` record and, at `debug`, one `DEBUG` record for that info hash; tests assert it for HTTP and for UDP.
- [ ] AC3: The absence assertion fails when the line is present, shown by a test of the helper.
- [ ] AC4: No `#[instrument(err)]` is left on a function whose `Err` is a refusal.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- Relevant tests for changed components, including tests that assert log output
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Refused HTTP announce | Start the tracker with `listed = true`; send an announce for a torrent that is not whitelisted; read the log | No `ERROR` record. The bencoded `failure reason` is unchanged. With `trace_filter = "debug"`: one `DEBUG` record that names the refusal | TODO | `manual-verification-evidence.md` section V1 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | Not yet verified |
| AC2 | TODO | Not yet verified |
| AC3 | TODO | Not yet verified |
| AC4 | TODO | Not yet verified |
| AC5 | TODO | Not yet verified |

## Risks and Trade-offs

- `authorize` has one `Err` today, the refusal (it reads the in-memory whitelist). If it later gains an `Err` that is a failure, that case needs its own `ERROR` event; the specification says so in a comment on the function.
- The absence assertion is shared by four sub-issues. A weak design here weakens their tests, so it is reviewed on its own.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)
