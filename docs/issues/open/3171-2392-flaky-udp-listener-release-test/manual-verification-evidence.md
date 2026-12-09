---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md
last-updated-utc: "2026-12-03 18:30"
---

# Manual Verification Evidence

Investigation evidence gathered while drafting the spec, on the unfixed code. V3 (the recheck after
the fix) is not run yet.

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
