---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3171-2392-flaky-udp-listener-release-test/ISSUE.md
last-updated-utc: "2026-12-15 17:33"
---

# Manual Verification Evidence

Investigation evidence gathered while drafting the spec (V1, V2) and in T1 (V4), on the unfixed
code; the tests of the fix and their mutations (V5); and the 1000-run rechecks after the fix (V3,
done on 2026-12-14).

## Environment and Prerequisites

- Date and time (UTC): 2026-12-03, about 17:00 to 18:20
- Artifact under test: `torrust/develop` at the merge of PR 3143 (`3ba958773`), no code changes
  except the temporary diagnostic in V2, which was reverted (`git checkout src/app.rs`).
- Operating system: Linux 7.0.0-44-generic, 32 CPUs. The tree has no `rust-toolchain` file, so
  the default toolchain applied: `cargo 1.100.0 (3acc79c0c 2026-11-05)` and `rustc 1.100.0
  (0ef1bc386 2026-11-09)` (`cargo --version`, `rustc --version`), `cargo test` profile `test`.
  The pre-push step that failed runs `cargo +stable test --tests --benches --examples --workspace
  --all-targets --all-features` (`contrib/dev-tools/git/hooks/pre-push.sh`); V1 and V2 ran the lib
  target with default features, so the feature set differs from the failing step.
- Setup: `cargo test -p torrust-tracker --lib --no-run`, then the produced test binary run directly.

## Verification Processes

### V1 - Reproduce under load

- Goal: show the failure needs load and not the test alone.
- Status: `DONE`

#### Steps Performed

0. Built the binary and selected it, from the repository root:

   ```bash
   cargo test -p torrust-tracker --lib --no-run
   BIN=$(ls -t target/debug/build/torrust-tracker/*/out/torrust_tracker_lib-* | grep -v '\.d$' | head -1)
   T=app::tests::it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails
   ```

1. Test alone, 200 times:

   ```bash
   fa=0; for i in $(seq 200); do $BIN $T --exact >/dev/null 2>&1 || fa=$((fa+1)); done; echo "isolated fails=$fa/200"
   ```

2. Whole lib test binary (all tests in one process), 300 times, counting non-zero exits and
   collecting the failed test names and panic messages (`$S` is a scratch directory):

   ```bash
   fb=0; for i in $(seq 300); do $BIN >$S/b.log 2>&1 || { fb=$((fb+1)); sed -n '/^failures:$/,/^test result/p' $S/b.log | grep '^    ' >>$S/fails.txt; grep -h "panicked at" -A1 $S/b.log | grep -v panicked | grep -v '^--' >>$S/msgs.txt; }; done; echo "suite fails=$fb/300"
   ```

   The post-fix recheck (V3) runs the same step 2 with `seq 1000`.

#### Observed Result

```text
isolated: fails=0/200
whole binary: suite fails=7/300   (every failure: app::tests::it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails)
panic: UDP listener should be released before startup returns: Os { code: 98, kind: AddrInUse, message: "Address already in use" }
```

An earlier 150-run pass of the whole binary gave 5/150 failures of the same test.

#### Conclusion

Reproduced at about 2.3% under the whole-binary load, never alone.

### V2 - Who holds the address at the failure

- Goal: tell a stolen port (hypothesis a) from a late release (hypothesis b).
- Status: `DONE`

#### Steps Performed

1. Temporarily replaced the final `UdpSocket::bind(udp_address).expect(..)` of the test with code
   that, on failure, prints the `/proc/net/udp` lines for the port and retries the bind every
   100 ms for 3 s, then panics with the result.
2. Looped the whole lib binary until failures appeared. Reverted the diagnostic.

#### Observed Result

Full output: [`evidence/diagnostic-output.txt`](evidence/diagnostic-output.txt). Two failures:

```text
addr=127.153.198.182:32892 released_after_100ms_steps=Some(0)  table: local 127.153.198.182:32892 (B6C6997F:807C), state 07
addr=127.193.226.105:59566 released_after_100ms_steps=Some(0)  table: local 127.193.226.105:59566 (69E2C17F:E8AE), state 07
```

#### Conclusion

At the failing assertion a socket is bound to exactly the reserved random address, and the bind
succeeds within the first 100 ms retry. The address is random per run, so a socket of this process is the likely holder, but the table does not name its owner. Hypothesis (a) is not ruled out but is made less likely; (b), a late release, is the working hypothesis. The holder is to be named (T1).

### V4 - T1: name the holder

- Goal: name which owner still holds the reserved UDP address when the test rebinds it (AC1).
- Status: `DONE`
- Date and time (UTC): 2026-12-14, about 15:40 to 16:40
- Artifact under test: `torrust/develop` at the merge of PR 3259 (`a28fcedd8`), with only the
  temporary diagnostic below, reverted afterwards (`git checkout src/app.rs`).
- Toolchain: `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  Linux 7.0.0-48-generic, 32 CPUs; lib test binary with default features, selected as in V3.

#### Steps Performed

1. Replaced the final rebind of the test with a diagnostic that, when the bind fails, reads the
   socket inode of the address from `/proc/net/udp` and looks for `socket:[<inode>]` among the open
   file descriptors of processes. Run A scanned this process, its children and every other
   process once. Run B, faster, polled only this process (`SELF`) and its children every 0.5 ms,
   printing each child's name and command line, until the address was free. The diagnostic is kept
   as [`evidence/t1-holder-diagnostic.patch`](evidence/t1-holder-diagnostic.patch) (run B's
   version).
2. Looped the whole lib test binary (V1 step 2) until 5 or 6 failures appeared.
3. Run C, the A/B control: the same binary and loop, 500 runs, with the 20 tests of
   `console::ci::e2e::tracker_checker` skipped (`$BIN --skip console::ci::e2e::tracker_checker`).
   These are the only tests in the binary that start child processes (`sh`, `sleep 60`).

#### Observed Result

Full output: [`evidence/t1-holder-output.txt`](evidence/t1-holder-output.txt).

```text
run A: 6 failing runs in 254 (5 of the release test, 1 of the logging test below); no process
       held the inode by the time of the scan (about 100 ms); 3 to 9 child processes alive at
       the post-failure scan of every release-test failure
run B: 5 failing runs in 215 (4 of the release test, 1 of the logging test below); never held by
       this process; the address was free at the first to third poll (0.3 ms to 30 ms); at every
       release-test failure the children were tracker_checker's: `sh -c ...`, `sleep 60`, and
       processes with an empty command line, named `sh` or, once, `console::ci::e2` (the name of
       the forking test thread); the state of these was not recorded
run C: release-test failures=0, other failures=0, runs=500   (tracker_checker tests skipped)
```

The failing runs that are not release-test failures (one in each of runs A and B) failed in an unrelated test,
`bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them`
(`src/bootstrap/logging.rs:435`), which is not part of this issue.

#### Conclusion

The holder is, most likely, a child process started by a concurrent `tracker_checker` test in the
same test binary. This is a strongly supported hypothesis, not a direct observation: no run
matched the socket's inode to a process at the failing bind, because the holder let go within
less than a millisecond, before any scan could read it (run B's first poll already found the
address free, and two of its reports have no inode at all).

What supports it:

- A child gets a copy of the parent's whole file-descriptor table when it is created (`fork`, or
  the `clone` that `posix_spawn` uses) and keeps it until `exec`, which closes the close-on-exec
  descriptors. A socket open at that moment stays bound after its owner closes its own descriptor,
  until the child reaches `exec`. Under load that can take milliseconds.
- At the post-failure scan of every release-test failure of run B, children of the test process
  were alive. The scan runs after the bind has failed (its first poll was 0.3 ms to 30 ms after),
  so it does not establish that those children existed when the bind failed; it shows that the
  tests were spawning processes around that time. Nothing recorded shows a child holding
  the socket: the diagnostic did not record process states, and the children with an empty
  command line, including the one still carrying the forking thread's name (`console::ci::e2`),
  could be starting processes or exited children not yet reaped (an exited child holds no
  descriptors). They are not evidence of a child between `fork` and `exec`.
- The address was never held by this process itself in the scans of runs A and B, and was free
  again within 0.3 ms to 120 ms.
- Run C: 0 failures in 500 runs of the same binary with the 20 `tracker_checker` tests skipped,
  where the rebind is immediate (no polling), against about 2.3% with them (at 2.3%, zero in 500
  has a probability of about `e^-11.5`).

What it does not exclude: skipping those tests also lowers the concurrent load, so run C cannot
tell a child's inherited descriptor from a late release of the application that only appears
under heavy load. The decision recorded in the spec does not depend on the difference: the tests
that replace the rebind assert the application's own cleanup (V5), which is the property that
matters whichever of the two it was, and the late-release alternative stays covered by the
tests of the UDP server and its job.

### V5 - T2 to T4: the tests of the abandoned startup, red by mutation

- Goal: prove that the tests which replace the port rebind fail when the cleanup of an abandoned
  startup is broken (AC3), since no defect exists to turn them red.
- Status: `DONE`
- Date (UTC): 2026-12-14. Toolchain as in V4. Code state: the commit
  `fix(app): [#3171] report how started components stop when a startup is abandoned`.

#### Prose-first Arrange-Act-Assert comparison

- **Arrange.** The application is configured as an ordinary public tracker, except that the
  address of its HTTP tracker is held by another listener. The UDP tracker starts before the HTTP
  tracker, so it is running when the HTTP tracker cannot start.
- **Act.** `start_jobs` starts the components.
- **Assert.** The startup is abandoned; its cause is the HTTP tracker startup; the UDP tracker
  appears among the stopped components as cancelled; no stopped component failed, panicked or was
  aborted.

In the code, Arrange and Act are the scenario function `abandon_startup_at_the_http_tracker` of
the test module `a_startup_abandoned_because_the_http_tracker_address_is_taken`; each of the three
tests asserts one sentence of the Assert paragraph. The only comment kept says why the UDP tracker
is the component named: it starts before the HTTP tracker.

#### Steps Performed

Mutate, then restore (`write-unit-test`), each followed by
`cargo test -p torrust-tracker --lib a_startup_abandoned`; every mutation compiled:

1. M1, the cleanup is not requested: removed `job_manager.cancel()` from `abandon_startup`.
2. M2, the cleanup is not awaited: `abandon_startup` returns no outcomes without calling
   `wait_for_all`.
3. M3, another service is blamed: the HTTP tracker start error is mapped to
   `Error::ServiceStartup { service: "UDP tracker", .. }`.

#### Observed Result

Full output: [`evidence/t2-mutation-output.txt`](evidence/t2-mutation-output.txt).

| Code state | the cause is the HTTP tracker startup | the UDP tracker was stopped | every component stopped gracefully |
| --- | --- | --- | --- |
| unmutated | ok | ok | ok |
| M1 | ok | FAILED | FAILED |
| M2 | ok | FAILED | ok |
| M3 | FAILED | ok | ok |

```text
M1: udp_instance_0_127.0.0.1:0 should have been cancelled and joined before the startup returned;
    stopped components: [JobOutcome { name: "swarm_coordination_registry_event_listener", status: Aborted }, ...
    (test result: FAILED. 1 passed; 2 failed; finished in 25.04s, the shutdown deadline)
M2: udp_instance_0_127.0.0.1:0 should have been cancelled and joined before the startup returned;
    stopped components: []
M3: unexpected cause: ServiceStartup { service: "UDP tracker", source: Listener { source: Bind { source: Os { code: 98, kind: AddrInUse, ... } } } }
```

The whole lib binary, unmutated: `test result: ok. 247 passed; 0 failed` (245 before: one test
removed, three added).

#### Conclusion

Each cleanup mutation (M1, M2) turns at least one cleanup test red, with a message that names the
component, and leaves the test of the cause green, as it should: they do not change why the
startup was abandoned. M3 turns only the test of the cause red.

### V3 - Recheck after the fix

- Status: `DONE` (2026-12-14, 19:46 to 21:33 UTC, toolchain as in V4, code state: the commit
  `fix(app): [#3171] report how started components stop when a startup is abandoned`)
- Deviation from the procedure below: the test binary was copied from Cargo's output to the
  scratchpad before the loops, and the all-features run used `cargo test --workspace
  --all-features --lib --no-run` (the feature set of the pre-push step) because
  `-p torrust-tracker --all-features` built a binary identical to the default one (`cmp`).
  Both were selected from Cargo's JSON output with the `[ -x "$BIN" ]` check.
- Result, whole binary, 1000 runs each (V1 step 2):

  ```text
  default features:            suite fails=0/1000
  workspace, --all-features:   suite fails=2/1000
      2  bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them
  ```

  None of the 2000 runs failed in the tests of the abandoned startup. The two failures belong to
  another test (`src/bootstrap/logging.rs:435`), which also failed once in each T1 loop; it is
  outside this issue and needs its own.
- Baseline for comparison: 7 failures in 300 runs of the release test (V1).
- Procedure (kept as written before the fix):
- Procedure: the V1 glob finds the binary only under this Cargo's `target/debug/build/*/out/`
  layout, and an empty `$BIN` would make the whole-binary loop report zero failures without running
  a test. V3 therefore selects the binary from Cargo's own output and stops when it is not an
  executable file, and records `cargo --version` first:

  ```bash
  cargo --version
  BIN=$(cargo test -p torrust-tracker --lib --no-run --message-format=json \
    | jq -r 'select(.executable != null and .target.kind[0] == "lib") | .executable' | tail -1)
  [ -x "$BIN" ] || { echo "no test binary: '$BIN'"; exit 1; }
  ```

  Then step 2 of V1 with `seq 1000` on that default-features binary. For the all-features run,
  select the binary again with `--all-features`, so the second run cannot reuse the first binary,
  and repeat step 2 of V1 with `seq 1000`:

  ```bash
  BIN=$(cargo test -p torrust-tracker --lib --all-features --no-run --message-format=json \
    | jq -r 'select(.executable != null and .target.kind[0] == "lib") | .executable' | tail -1)
  [ -x "$BIN" ] || { echo "no test binary: '$BIN'"; exit 1; }
  ```

## Failures and Follow-up

No run of the tests of the abandoned startup failed (V3, V5). The two failures of the 1000-run
all-features recheck belong to the unrelated `bootstrap::logging` test, which also failed once in
each T1 loop; it needs its own issue. The holder in V4 is a supported hypothesis, not a direct
observation (see its conclusion).
