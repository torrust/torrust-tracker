---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
last-updated-utc: "2026-12-11 13:28"
---

# Manual Verification Evidence

## Purpose

Real evidence for the replacement of the fixed listener-start sleep in the tracker-core
`TestEnv`. Everything below comes from commands actually run in this checkout.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11 12:28 (V1)
- Artifact under test: the test `it_should_make_every_listener_handle_an_event_published_right_after_the_environment_is_started`
  (added by the commit `test(tracker-core): [#2986] guard that listeners handle an event published right after the start`).
- Operating system / environment: Linux, `cargo test` in the repository workspace.
- Prerequisites and setup performed: none beyond the workspace build.

## Test Design Review (T1)

Prose-first Arrange-Act-Assert comparison (`write-unit-test` skill):

- **Arrange:** an environment with `persistent_torrent_completed_stat` on, so three listeners run;
  the swarm bus sender taken from the container.
- **Act:** publish one `PeerDownloadCompleted` event on the sender, with no announce and no yield.
- **Assert:** the sender reports three receivers; then, each within a 5 s deadline, the swarm
  statistics counter, the in-memory in-session downloads counter and the persisted global
  downloads (database and counter) show the event.
- Review result: one behavior per test, names say the behavior, no private state read, the only
  waits are bounded and wait for an effect. No change needed. The 5 s deadline is per assertion;
  a late subscription is also caught at once by the receiver count. The three waits share the
  fixture's `wait_until` helper, which gives each wait its own five-second absolute deadline.

## Fixture Design Review (T2)

- The sleep and the `todo` are removed from `TestEnv::run_jobs`; a comment states the reason: each
  listener takes its receiver before its task is spawned, and a broadcast receiver buffers events
  sent after its creation (65,536 events). No unused constant or import remains.
- The restart test without persistence had no bounded wait on the in-session total. The helper
  `wait_for_in_session_downloads(expected)` polls that one counter every 50 ms within a 5 s
  timeout and needs no persistence, unlike `wait_for_global_downloads_persisted`, which would
  panic with `database = None`. The test calls it between the announces and the restart.
- After the change: `cargo test -p torrust-tracker-core --test integration` passed three runs in
  a row (16 tests each).

## Verification Processes

### V1 - The test fails when a listener subscribes late

- Goal: show that the new test can fail, and so that it guards the contract.
- Initial state: `develop` plus the new test; `run_jobs` unchanged (subscribes before spawning, with the sleep).
- Status: `DONE`

#### Steps Performed

1. `cargo test -p torrust-tracker-core --test integration it_should_make_every` with the unchanged
   fixture: passed.
2. Probe, two temporary changes together in `packages/tracker-core/tests/common/test_env.rs`:
   the swarm statistics listener subscribes inside its spawned task (`bus.receiver()` called in
   the task), and the 100 ms sleep is removed. Ran the same command three times.
3. Restored the file from a copy taken before the probe (`cp`), then ran the whole binary
   (`cargo test -p torrust-tracker-core --test integration`): 16 passed.

#### Observed Result

```text
unchanged fixture:   test ... ok   (1 passed)
probe, run 1, 2, 3:  assertion `left == right` failed: the three listeners must be subscribed
                     when the environment is started
                       left: 2
                      right: 3
after the restore:   test result: ok. 16 passed; 0 failed
```

#### Conclusion

The test passes on the current fixture and fails 3 of 3 times when one listener subscribes late
and the sleep is gone: it guards the contract. The probe was reverted (`git status` showed only
the test file modified before the commit).
