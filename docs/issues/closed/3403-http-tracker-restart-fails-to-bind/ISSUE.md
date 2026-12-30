---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3403
spec-path: docs/issues/closed/3403-http-tracker-restart-fails-to-bind/ISSUE.md
branch: "3403-http-tracker-restart-fails-to-bind"
related-pr: 3430
last-updated-utc: "2026-12-30 13:07"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/axum-http-server/src/server.rs
    - packages/axum-rest-api-server/src/server.rs
    - packages/axum-health-check-api-server/src/server.rs
    - packages/udp-server/src/server/bound_socket.rs
---

<!-- skill-link: create-issue -->

# Issue #3403 - The tracker cannot restart for about a minute after the HTTP tracker closed a connection

## Goal

A tracker that is stopped and started again on the same ports starts, whatever connections the HTTP tracker closed
before it stopped. Only another process that listens on the port makes the start fail.

## Background

Source: found on 2026-12-28 while verifying issue #3357 by hand, where a tracker restarted on the same port did not
start. The maintainer asked to file it as a bug of its own on the same day. The closed specification of issue #3326
already recorded the same failure once, without a cause
(`docs/issues/closed/3326-rustls-deprecated-apis/manual-verification-evidence.md`).

### What happens

1. A client connects to the HTTP tracker, and the tracker is the first side to close that connection. This happens
   when the client asks for it (`Connection: close`), and for every connection that is still open when the tracker
   stops.
2. The operating system keeps a closed connection in its table for a while after the side that closed first has
   finished. On Linux this state is called `TIME-WAIT` and lasts 60 seconds. The entry still uses the port of the
   HTTP tracker.
3. The tracker stops, and it is started again before that time is over.
4. The HTTP tracker asks for its port. The operating system refuses, because the entry of step 2 uses it, and the
   tracker did not say that such entries may be ignored (the socket option `SO_REUSEADDR`).
5. The tracker logs an `ERROR` record of kind `startup_failure` and exits with code 1:

   ```text
   Configured HTTP tracker startup failed. Correct its configuration or make its listener address available: Could
   not start the HTTP tracker listener. Check that its bind address is available: could not bind HTTP tracker
   listener: Address already in use (os error 98)
   ```

When only the client closes first, the entry is on the client's port and the restart works.

### Cause

`Launcher::create_tcp_listener` in `packages/axum-http-server/src/server.rs` builds the socket with the `socket2`
crate: `Socket::new`, `set_only_v6`, `set_nonblocking`, `bind`, `listen`. It never calls `set_reuse_address(true)`.

The REST API (`packages/axum-rest-api-server/src/server.rs`) and the health check API
(`packages/axum-health-check-api-server/src/server.rs`) use `std::net::TcpListener::bind`. On Unix the standard
library sets `SO_REUSEADDR` before it binds, so these two listeners do not have the bug.

The HTTP tracker also used `std::net::TcpListener::bind` until pull request #1928 (commit `2efd3d4f6`, 2026-06-20).
That change needed `socket2` to set `IPV6_V6ONLY` before the bind, for the `ipv6_v6only` option, and the address
reuse was lost with it. No release tag contains that commit.

### What it violates

- An operator expects that a service can be restarted at once. Web servers set this option on their listeners for
  that reason, and so does the Rust standard library.
- The three HTTP listeners of the tracker behave differently for no reason.
- The message tells the operator to correct the configuration or to make the address available. Neither is possible:
  the configuration is right and no process uses the port.

### Impact

- A tracker with HTTP clients has such entries almost all the time, so a restart within a minute of the last one
  fails. Version upgrades, configuration changes and crashes are all restarts.
- A connection that is open when the tracker stops is enough (V2). A reverse proxy that keeps connections open to
  the tracker is such a client.
- With a supervisor that starts the tracker again after a failure, the tracker is down until an attempt falls after
  the waiting time. Without one it stays down until somebody notices. The UDP trackers and the APIs of the same
  process are down too, because the tracker exits.
- A remote client can create such an entry without authentication, with one request. It cannot make the tracker
  stop, and it cannot create new entries while the tracker is down.
- HTTPS uses the same function, so it is affected in the same way. This was not run here; issue #3357 saw it after
  a refused TLS handshake.

### Verified against `torrust/develop` at `2bd1ef710` (2026-12-28)

Reproduction outcome: **Reproduced** (V1 and V2 in `manual-verification-evidence.md`), on Linux with a debug build.

| Before the tracker stops | Restart after 3 seconds | Evidence |
| ------------------------ | ----------------------- | -------- |
| The HTTP tracker closed one connection first | Fails with the error above | V1 |
| One keep-alive connection to the HTTP tracker is open | Fails with the error above | V2 |
| Only the client closed its connection to the HTTP tracker | Works | V3 |
| The REST API and the health check API closed one connection each, the UDP tracker answered one request | Works | V4 |

- In V5 a start was tried every 5 seconds. The starts failed until 62 seconds after the tracker stopped, and the
  next one, at 67 seconds, worked.
- `strace` shows `setsockopt(SO_REUSEADDR)` before the `bind` of the REST API and of the health check API, and no
  such call for the HTTP tracker (V6).
- With one more line in `create_tcp_listener`, `socket.set_reuse_address(true)?`, the restarts of V1 and V2 work, and
  a second listener on a port in use is still refused (V7). The line was a temporary check and is not in this branch.

Not verified: other operating systems and HTTPS.

## Scope

### In Scope

- The listener of the HTTP tracker allows the reuse of an address that only closed connections use.
- A regression test that is red before the fix.
- The documentation comment of `create_tcp_listener`.

### Out of Scope

- The REST API and the health check API: they do not have the bug (V4).
- The UDP tracker: UDP has no closed connections that hold a port, and its restart works (V4). For a UDP socket the
  same option would mean something else on Linux: two processes could bind the same port.
- The text of the startup error for a port that another process really uses.
- Starting the services again without leaving the process, or waiting and trying the bind again.

## Design Decisions

The maintainer (josecelano) approved this specification on 2026-12-28, in the session that wrote it, with the words
"Draft approved". The approval takes the recommendation of the table, so the answer is Q1 (a).

| ID | Question | Options | Recommendation |
| -- | -------- | ------- | -------------- |
| Q1 | On which platforms does the HTTP tracker set the option? | (a) On Unix only, as the standard library does. (b) On every platform. | (a). On Windows `SO_REUSEADDR` lets a second process bind a port that is in use, which is why the standard library does not set it there. The other two listeners then behave the same as the HTTP tracker on every platform. |

## Architectural Decisions

- Related ADRs: `None known`.
- ADRs to create: `None known`. The fix restores what the listener did before pull request #1928.

## Design and Ownership Review

- **Responsibility:** `Launcher::create_tcp_listener` owns every option of the listening socket. The fix is one more
  option there, set before `bind`.
- **Lifetime:** nothing changes. The listener is still closed when the server stops.
- **What must not change:** a second listener on a port where another one listens is refused with the typed bind
  error, and `ipv6_v6only` still decides whether an IPv6 socket also takes IPv4.
- **Deadlines:** the regression test waits only for local socket calls that end at once (connect, accept, read of
  the end of the stream). It needs no sleep and does not wait for the 60 seconds.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: the sections "What happens" and "Cause".
- Reproduction: done, V1 to V5 in `manual-verification-evidence.md`.
- Regression-test boundary: the section below. A temporary version of the test was run while drafting: it failed
  without the option and passed with it (V7).
- Regression test added and seen red before the fix (T1).
- Fix (T2).
- Green run and like-for-like recheck with the same script and scenarios (T3).

## Regression Test Strategy

The boundary is a unit test of `Launcher::create_tcp_listener` in `packages/axum-http-server/src/server.rs`, next to
the existing test of the bind error. The function is the place that decides the socket options, and the test needs
no tracker, no HTTP and no waiting.

| Test | What it does | What it asserts | Criteria |
| ---- | ------------ | --------------- | -------- |
| R1 | Creates a listener with `create_tcp_listener` on a free local port. A client connects, the test accepts the connection and closes the accepted side first. The client reads the end of the stream and closes. The test drops the listener and calls `create_tcp_listener` with the same address. | The second call returns a listener. | AC1 |

- The existing test `it_should_return_a_typed_bind_error_when_the_listener_address_is_already_in_use` covers AC2 and
  must pass unchanged. It passed with the temporary line of V7.
- A test that reads the option back from the socket was considered and rejected: it would repeat the implementation
  instead of showing the behavior.
- A test that starts, stops and starts an `HttpServer` with a real request would show the same through more code.
  The manual scenarios M1 and M2 do that on a real tracker.
- The temporary test of V7 is the starting point of R1. If R1 cannot pass on a platform of the CI where the fix does
  not apply (Q1), it is limited to the platforms of the fix and the reason is recorded.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | DONE | Regression test, seen red | R1 added with the `write-unit-test` skill and run against the code without the fix. The failing command and its output are in the evidence file (V8). |
| T2  | DONE | Set the option in `create_tcp_listener` | R1 and the existing tests of the package pass. The documentation comment says why the option is set and on which platforms (Q1). |
| T3  | DONE | Recheck and close | M1 to M5 repeated with the same script on the final code; acceptance criteria and completion review. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The regression test and the fix, so that no commit has a failing test; the red run is in the evidence file | Commit after focused validation and required review. |
| T3 | Recheck evidence and acceptance updates | Commit after review. |

For the test, follow the `write-unit-test` skill and record its design review before the commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-tracker-restart-fails-to-bind/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../../../agents/orchestration.md#agents-and-artifacts))
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 18:12 UTC - Claude Code (Claude Fable 5.2) - Drafted from the failure seen while verifying issue #3357. Reproduced on `torrust/develop` at `2bd1ef710` for a connection that the HTTP tracker closed and for one that was open at shutdown; the REST API, the health check API and the UDP tracker are not affected. The missing `SO_REUSEADDR` is confirmed with `strace` and with a temporary one-line change. Q1 is open for the maintainer - `manual-verification-evidence.md`
- 2026-12-28 18:16 UTC - Claude Code (Claude Opus 5.6) - The maintainer approved the specification, and with it the recommended answer Q1 (a). The approval includes creating the public GitHub issue.
- 2026-12-28 18:16 UTC - Claude Code (Claude Opus 5.6) - Created GitHub issue #3403 and moved this specification from `docs/issues/drafts/` to `docs/issues/open/`. - <https://github.com/torrust/torrust-tracker/issues/3403>
- 2026-12-28 18:22 UTC - Claude Code (Claude Opus 5.6) - Opened the pull request of this specification, #3404. - <https://github.com/torrust/torrust-tracker/pull/3404>
- 2026-12-28 18:28 UTC - Claude Code (Claude Opus 5.6) - The reproduction script now reports a failed setup instead of a restart result, from the review of #3404. The five scenarios were run again and gave the same results. - `manual-verification-evidence.md`
- 2026-12-29 13:15 UTC - josecelano - Merged the pull request of this specification, #3404. - <https://github.com/torrust/torrust-tracker/pull/3404>
- 2026-12-29 13:25 UTC - Claude Code (Claude Opus 5.6) - The maintainer asked in the same session to implement the fix there ("Implement it here"). T1 and T2: the regression test failed without the fix and passes with it, and all the tests of the package pass. T3: the five scenarios were run again with the fixed tracker and every restart worked. - `manual-verification-evidence.md` (V8 and V9)
- 2026-12-29 13:25 UTC - Claude Code (Claude Opus 5.6) - Completion review: the fix is the one that this specification planned, with the same test and boundary, and nothing new was learned, so there is no retrospective.
- 2026-12-29 13:39 UTC - Claude Code (Claude Opus 5.6) - The independent acceptance review passed with three minor findings. All three were accepted: the statements about other Unix systems and about the CI are corrected here and in the documentation comment, and T3 is done. The fix itself did not change after V9. - `agent-replies/task-reviewer-t3-r1.json`
- 2026-12-29 13:43 UTC - Claude Code (Claude Opus 5.6) - Opened the pull request of the fix, #3430. - <https://github.com/torrust/torrust-tracker/pull/3430>
- 2026-12-30 13:07 UTC - josecelano - Merged the pull request of the fix, #3430, which closed issue #3403. - <https://github.com/torrust/torrust-tracker/pull/3430>
- 2026-12-30 13:07 UTC - Claude Code (Claude Opus 5.6) - Archived this specification: moved it from `docs/issues/open/` to `docs/issues/closed/` and set its status to done.

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria unticked.

- [x] AC1: `create_tcp_listener` binds an address again while a connection that the previous listener closed first
      is still in the table of the operating system.
- [x] AC2: `create_tcp_listener` still returns the bind error when another listener is active on the address.
- [x] AC3: A tracker started 3 seconds after it stopped starts, both when the HTTP tracker had closed a connection
      and when a connection was open at shutdown.
- [x] AC4: The behavior of `ipv6_v6only` does not change: the existing tests of the package pass unchanged.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-axum-http-server`
- Pre-push checks

### Manual Verification Scenarios

Each scenario is one run of the script with the tracker binary, a run directory and the scenario name:
`bash evidence/restart-reproduction.sh <tracker binary> <run directory> <scenario>`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The HTTP tracker closes a connection, restart after 3 s | Scenario `server-closes` | Before the fix: the restart fails. After it: it works | DONE | V1 (before the fix), V9 (after it) |
| M2  | A connection is open when the tracker stops, restart after 3 s | Scenario `open-at-shutdown` | As M1 | DONE | V2 (before the fix), V9 (after it) |
| M3  | Only the client closes, restart after 3 s | Scenario `client-closes` | The restart works, before and after the fix | DONE | V3 (before the fix), V9 (after it) |
| M4  | The other listeners close connections, restart after 3 s | Scenario `other-listeners` | The restart works, before and after the fix | DONE | V4 (before the fix), V9 (after it) |
| M5  | A start every 5 s after the HTTP tracker closed a connection | Scenario `how-long` | Before the fix: the starts fail for about 60 s. After it: the first start works | DONE | V5 (before the fix), V9 (after it) |

V6 and V7 of the evidence file are checks of the cause. They are not repeated after the fix.

### Disposable Verification Scripts

`evidence/restart-reproduction.sh`, with its configuration `evidence/tracker.toml`, automates the scenarios above.
It needs a real tracker process that is stopped and started, and the table of connections of the operating system,
which a maintained test of the whole application would have to wait a minute for. The maintained protection is R1.
The script stays in this folder with the closed spec; whoever implements the issue reruns it for T3. Its two Python
parts are a client that keeps a connection open and one UDP request, where a Rust program would need its own crate
for a few lines.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | DONE | R1 passes, and fails with `os error 98` when the option is removed (V8, repeated in the review) |
| AC2 | DONE | `it_should_return_a_typed_bind_error_when_the_listener_address_is_already_in_use` passes unchanged (V8) |
| AC3 | DONE | Scenarios `server-closes` and `open-at-shutdown` (V9, repeated in the review) |
| AC4 | DONE | The existing tests of the package pass unchanged, `should_accept_ipv6_connections_with_ipv6_v6only_enabled` included (V8) |

## Risks and Trade-offs

- With the option, a start no longer fails when old connections of the previous tracker are still closing. That is
  the purpose. It does not allow two listeners on the same address: V7 ran the existing test of that case on Linux
  with the option set. On systems derived from BSD, macOS included, the option is known to allow a listener on all
  addresses and another on one specific address with the same port. This was not run here, and it is also what the
  listeners of the standard library do there.
- On Windows the option has another meaning (Q1). Mitigation: answer (a) does not set it there.
- R1 depends on how the operating system treats closed connections. Mitigation: it was run on Linux before this
  specification was written. The CI runs the tests of this package on Linux only and builds it on macOS and Windows,
  so R1 was not run on those two.

## Implementation Completion Review

- Retrospective: not needed; the progress log says why.

## References

- Related issues: #3357 (where the failure was seen), #3326 (its evidence records the same failure), #1671 (the
  `ipv6_v6only` option)
- Related PRs: #1928 (introduced the `socket2` listener), #3404 (this specification), #3430 (the fix)
