---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3449-2392-test-binds-default-health-check-port/ISSUE.md
last-updated-utc: "2026-12-31 09:36"
---

# Manual Verification Evidence

## Purpose

Record the real-artifact reproduction made while drafting this issue (V1) and, later, the recheck
on the fixed code (V2). This is evidence from commands actually performed; nothing here is
simulated.

## Preserving Verification Artifacts

The runs wrote their full output to a session scratch directory that is not kept. Everything a
reviewer needs (commands, times, exit statuses, counts and failure lines) is recorded inline
below.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-30, 13:51 to 17:01
- Artifact under test: `develop` at `7b94e011a` (merge of PR #3439), with no local change
- Operating system / environment: Linux 7.0.0-56-generic, stable Rust toolchain
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`. Other agent
  sessions ran builds and tests on the same machine during the runs.
- Prerequisites and setup performed: `ss -ltn 'sport = :1313'` listed no listener before V1a. The
  test binary was built with `cargo test --test protocol-announce-port-parity --no-run`, which
  printed
  `Executable tests/protocol/announce_port_parity.rs (target/debug/build/torrust-tracker/95f41919353d7cd0/out/protocol_announce_port_parity-95f41919353d7cd0)`.

## Verification Processes

### V1 - Reproduce the failure

- Goal: show that `protocol-announce-port-parity` fails while another process holds the default
  health-check address, and find out whether any other test of the workspace binds a default
  address.
- Initial state: the test binary built; port `1313` free.
- Status: `DONE`
- Outcome: **Reproduced**

#### Steps Performed

<!-- cspell:ignore ltnp addrinuse -->

1. V1a, port held by another process (started 13:51:31). A Python listener held
   `127.0.0.1:1313`; `ss -ltnp 'sport = :1313'` showed it; then the test ran. The listener was
   then killed and waited for, `ss` showed no listener, and the test ran again as a control. The
   commands, without the redirection of the test output to a log file:

   ```bash
   python3 -c 'import socket,time; s=socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 0); s.bind(("127.0.0.1",1313)); s.listen(); time.sleep(120)' & HOLDER=$!
   sleep 1; ss -ltnp 'sport = :1313'
   cargo test --test protocol-announce-port-parity   # port held
   kill $HOLDER; wait $HOLDER 2>/dev/null; sleep 1; ss -ltn 'sport = :1313'
   cargo test --test protocol-announce-port-parity   # port free
   ```

   Until 2026-12-31 this block left out `HOLDER=$!`, the two `ss` checks and the `wait`, which
   the run had; as printed then, `kill $HOLDER` would not have stopped the listener.

2. V1b, two runs at the same time (13:52:21 to 13:52:26). The built binary was started twice in
   the background, both were waited for, and this was repeated 100 times. The loop counted the
   non-zero exit statuses and the output lines that match `health check API.*AddrInUse`:

   ```bash
   B=target/debug/build/torrust-tracker/95f41919353d7cd0/out/protocol_announce_port_parity-95f41919353d7cd0
   T=$(mktemp -d); fails=0; inuse=0
   for i in $(seq 1 100); do
     $B >$T/a 2>&1 & A=$!; $B >$T/b 2>&1 & C=$!
     wait $A; ra=$?; wait $C; rb=$?
     for r in $ra $rb; do [ $r -ne 0 ] && fails=$((fails+1)); done
     inuse=$((inuse + $(cat $T/a $T/b | grep -c 'health check API.*AddrInUse')))
   done
   echo "runs=200 failures=$fails health_check_addrinuse=$inuse"
   ```

3. V1c, the workspace suite with the health-check port held (13:52:31 to 13:53:57). A Python
   listener held `127.0.0.1:1313` while this ran, after `cargo test --workspace --no-run`:

   ```bash
   cargo test --workspace --no-fail-fast
   ```

4. V1d, the workspace suite with all features and every default port held (16:59:58 to 17:01:27).
   A Python process held TCP `0.0.0.0:1313`, `0.0.0.0:1212` and `0.0.0.0:7070` and UDP
   `0.0.0.0:6969`; `ss -ltn` and `ss -lun` showed the four sockets before the run, which followed
   `cargo test --workspace --all-features --no-run`:

   ```bash
   cargo test --workspace --all-features --no-fail-fast
   ```

#### Observed Result

V1a, port held (exit status 101):

```text
running 1 test
test it_should_give_the_same_announce_port_verdict_on_both_protocols ... FAILED

---- it_should_give_the_same_announce_port_verdict_on_both_protocols stdout ----

thread 'it_should_give_the_same_announce_port_verdict_on_both_protocols' (153400) panicked at tests/protocol/../common/workspace.rs:182:10:
tracker application should start: ServiceStartup { service: "health check API", source: Start { source: Bind { source: Os { code: 98, kind: AddrInUse, message: "Address already in use" } } } }

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

V1a, port free (exit status 0):

```text
running 1 test
test it_should_give_the_same_announce_port_verdict_on_both_protocols ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

V1b:

```text
runs=200 failures=97 health_check_addrinuse=97
```

V1c (exit status 101): 150 `test result: ok` lines, one `test result: FAILED` line.

```text
test it_should_give_the_same_announce_port_verdict_on_both_protocols ... FAILED
error: test failed, to rerun pass `-p torrust-tracker --test protocol-announce-port-parity`
error: 1 target failed:
```

V1d (exit status 101): 150 `test result: ok` lines, one `test result: FAILED` line, with the same
three lines as V1c and the same `health check API` `AddrInUse` panic as V1a.

#### Conclusion

The defect is reproduced. The test fails whenever another process holds `127.0.0.1:1313`, and
when it was started twice at the same time, 100 times, 97 of the 200 runs failed. The loop counted
failed runs, not pairs, so it does not show how the failures were spread over the pairs. No other test of the workspace binds a default
address: with the four default ports held, only this test binary fails. V1c and V1d do not run
the tests that need an external service and are skipped without it (for example the MySQL and
PostgreSQL driver suites).

### V2 - Recheck on the fixed code

- Goal: repeat V1a, V1b and V1d on the fixed code.
- Status: `TODO`

## Failures and Follow-up

None so far.
