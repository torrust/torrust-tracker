---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
last-updated-utc: "2026-12-11 17:12"
---

# Manual Verification Evidence

## Purpose

Real evidence for the replacement of the fixed listener-start sleep in the tracker-core
`TestEnv`. Everything below comes from commands actually run in this checkout.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11 12:28 (V1); 2026-12-11 17:08 to 17:20 (V2 to V4)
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

### V2 - Repeated runs of one listener-dependent test

- Goal: show that the listener-dependent test does not flake once the fixed sleep is gone.
- Initial state: `develop` with the merged change (branch `2986-verify-testenv-listener-start`,
  cut from `develop` after the merge of PR 3220); test binary built once with `cargo test -p torrust-tracker-core --test integration --no-run`.
- Status: `DONE`

#### Steps Performed

1. A small loop script (kept in the session scratchpad, not in the repository) ran the built test binary
   `<binary> it_should_make_every_listener_handle_an_event_published_right_after_the_environment_is_started`
   300 times and counted passes and failures; the output of a failing run would be kept.
2. Idle run: nothing added. The machine was not quiet: other agent sessions kept the load average
   at about 6 to 11 throughout.
3. Loaded run: the same loop with 32 busy loops (`bash -c 'while :; do :; done'`, one per CPU of the
   32-CPU host) running beside it; the loops were stopped by their process ids when the loop ended.

#### Observed Result

```text
v2-idle  runs=300 load=0  pass=300 fail=0 (2026-12-11T17:08:38Z to 17:08:45Z)
v2-load  runs=300 load=32 pass=300 fail=0 (2026-12-11T17:08:45Z to 17:09:06Z)
```

#### Conclusion

300 of 300 passes idle and 300 of 300 under full CPU load.

### V3 - Repeated runs of the whole binary

- Goal: show that the whole tracker-core integration binary (19 tests) stays stable.
- Initial state: as in V2.
- Status: `DONE`

#### Steps Performed

1. The same loop ran the whole binary (no filter) 100 times idle, then 100 times with the 32 busy loops.

#### Observed Result

```text
v3-idle  runs=100 load=0  pass=100 fail=0 (2026-12-11T17:09:06Z to 17:10:01Z)
v3-load  runs=100 load=32 pass=100 fail=0 (2026-12-11T17:10:01Z to 17:11:02Z)
```

#### Conclusion

100 of 100 passes idle and 100 of 100 under full CPU load, with every test of the binary
running in each pass.

### V4 - Time saved by removing the sleep

- Goal: measure the saving of the removed 100 ms sleep per started environment.
- Initial state: the same tree and test binary as V2 (the binary has the new test, so it starts 14 environments).
- Status: `DONE`

#### Steps Performed

1. Timed seven runs of `<binary> --test-threads=1` on the current tree with `/usr/bin/time -f %e`.
2. Temporarily restored the sleep for the baseline: `run_jobs` made `async` again with
   `tokio::time::sleep(Duration::from_millis(100)).await` at its end and its caller awaiting it;
   rebuilt and timed seven runs the same way.
3. Restored `test_env.rs` from a copy taken before the edit (`git status` clean afterwards).

#### Observed Result

```text
after  (no sleep):    1.41 1.42 1.42 1.42 1.42 1.42 1.43 s
before (sleep back):  2.83 2.83 2.83 2.83 2.83 2.84 2.85 s
```

#### Conclusion

The single-threaded run is 1.41 s shorter (2.83 s to 1.42 s), as predicted for 14 environments at
100 ms each. The default parallel run was not timed: the spec expects little or no difference there.
