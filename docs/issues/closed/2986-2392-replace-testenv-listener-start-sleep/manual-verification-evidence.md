---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
last-updated-utc: "2026-12-11 17:23"
---

# Manual Verification Evidence

## Purpose

Real evidence for the replacement of the fixed listener-start sleep in the tracker-core
`TestEnv`. Everything below comes from commands actually run in this checkout.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11 12:28 (V1); 2026-12-11 17:08 to 17:12 (V2 to V4); 17:23 (V4 default-run timing)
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

1. Built the test binary once and took its path from cargo's JSON output:
   `cargo test -p torrust-tracker-core --test integration --no-run --message-format=json`
   (the `executable` of the target named `integration` with kind `test`). The loop script below
   (it was kept in the session scratchpad, not in the repository; this is its full text, with one variable renamed `busy` for the spell check, and the two `trap` lines added after the review of PR 3229 so that an interrupted run stops its busy loops; the runs used the script without the traps and ended normally) runs that
   binary `<runs>` times, counts a run as a pass when the binary exits with status 0 (cargo's test
   harness exits non-zero when any test fails) and as a failure otherwise, keeping the last 15 lines
   of each failing run. `<binary>` stands for the path of that executable:

   ```bash
   #!/usr/bin/env bash
   # usage: loop.sh <label> <runs> <load:0|N> [test filter]
   set -u
   B=<binary>
   label=$1; runs=$2; load=$3; filter=${4:-}
   busy=()
   trap 'for p in "${busy[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null' EXIT
   trap 'exit 130' INT TERM
   for i in $(seq 1 "$load"); do bash -c 'while :; do :; done' & busy+=($!); done
   pass=0; fail=0; start=$(date -u +%FT%TZ)
   for i in $(seq 1 "$runs"); do
     if out=$($B $filter 2>&1); then pass=$((pass+1)); else fail=$((fail+1)); echo "$out" | tail -15 > "<scratchpad>/$label.fail.$i"; fi
   done
   for p in "${busy[@]}"; do kill "$p" 2>/dev/null; done
   wait 2>/dev/null
   echo "$label runs=$runs load=$load filter='$filter' pass=$pass fail=$fail start=$start end=$(date -u +%FT%TZ) loadavg_after=$(cut -d' ' -f1 /proc/loadavg)"
   ```

   The commands were `loop.sh v2-idle 300 0 <test name>` and `loop.sh v2-load 300 32 <test name>`
   with `<test name>` the full test name above.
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

1. The same loop ran the whole binary (no filter) 100 times idle, then 100 times with the 32 busy loops:
   `loop.sh v3-idle 100 0` and `loop.sh v3-load 100 32`.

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
4. At 17:23 UTC, timed twenty runs of the default (parallel) binary on the current tree and
   twenty with the sleep restored by the same temporary patch (restored from a copy afterwards,
   `git status` clean).

#### Observed Result (single-threaded runs)

```text
after  (no sleep):    1.41 1.42 1.42 1.42 1.42 1.42 1.43 s
before (sleep back):  2.83 2.83 2.83 2.83 2.83 2.84 2.85 s
```

#### Observed Result (default parallel runs)

```text
after  (no sleep):    0.57 0.58 0.58 0.59 0.60 0.60 0.60 0.60 0.60 0.61 0.61 0.61 0.61 0.61 0.62 0.62 0.62 0.63 0.63 0.64 s
before (sleep back):  0.53 0.53 0.54 0.54 0.54 0.54 0.54 0.54 0.54 0.54 0.54 0.55 0.55 0.55 0.56 0.58 0.58 0.58 0.58 0.59 s
```

#### Conclusion

The single-threaded run is 1.41 s shorter (2.83 s to 1.42 s), as predicted for 14 environments at
100 ms each. The default parallel run shows no saving: its time is bounded below by the two
500 ms `STILL_PENDING_AFTER` tests and the sleeps overlap across threads, and the runs with the
sleep removed were about 0.06 s slower (median 0.61 s against 0.54 s), which is the order of the
noise of a host shared with other sessions (the two builds were timed one after the other, not
interleaved); the spec expected little or no difference, and this shows none that favours the change.
