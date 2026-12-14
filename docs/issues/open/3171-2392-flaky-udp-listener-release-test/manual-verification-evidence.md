---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md
last-updated-utc: "2026-12-14 16:41"
---

# Manual Verification Evidence

Investigation evidence gathered while drafting the spec (V1, V2) and in T1 (V4), on the unfixed
code. V3 (the recheck after the fix) is not run yet.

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
run A: 6 failures in 254 runs; no process held the inode by the time of the scan (about 100 ms);
       3 to 9 child processes alive at every failure
run B: 5 failures in 215 runs; never held by this process; the address was free at the first
       to third poll (0.3 ms to 30 ms); at every failure the children were tracker_checker's:
       `sh -c ...`, `sleep 60`, and processes caught between fork and exec (`sh` with an empty
       command line, and one still named after the forking test thread, `console::ci::e2`)
run C: release-test failures=0, other failures=0, runs=500   (tracker_checker tests skipped)
```

Runs A and B each also had one failure of an unrelated test,
`bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them`
(`src/bootstrap/logging.rs:435`), which is not part of this issue.

#### Conclusion

The holder is a child process started by a concurrent `tracker_checker` test in the same test
binary. A child gets a copy of the parent's whole file-descriptor table when it is created
(`fork`, or the `clone` that `posix_spawn` uses) and keeps it until `exec`, which closes the
close-on-exec descriptors. When the child is created while the application's UDP socket (or the
test's reservation socket) is open, the socket stays bound after the application closes its own
descriptor, until the child reaches `exec`. Under load that takes up to tens of milliseconds, and
the test rebinds inside that window.

The application releases its listener in time: its own process never held the socket at the
failure. Hypothesis (b), a late release by the application, is ruled out. Hypothesis (a) is
confirmed in a form the spec did not name: the address is not taken by another socket but kept
alive by a descriptor copy in another test's child process. The rate drop from about 2.3% to 0 in
500 runs when those tests are skipped (at 2.3%, zero in 500 has a probability of about `e^-11.5`)
confirms the cause.

### V3 - Recheck after the fix

- Status: `TODO`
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

None yet. The investigation runs in V1 and V2 completed as planned; V3 is pending the fix.
