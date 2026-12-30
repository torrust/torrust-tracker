---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2906-2392-fixed-port-metrics-test-concurrent-runs/ISSUE.md
last-updated-utc: "2026-12-28 19:04"
---

# Manual Verification Evidence

## Purpose

Record the real-artifact reproduction made while drafting this issue (V1), its rerun on the
`develop` the implementation starts from (T1), the design review of the test change (T2) and the
recheck after it (V2). This is evidence from commands actually performed; nothing here is
simulated.

## Preserving Verification Artifacts

The runs wrote their output to a `mktemp -d` directory that was removed afterwards. Everything a
reviewer needs (commands, exit statuses, failure lines) is recorded inline below.

## Environment and Prerequisites

- Date and time (UTC): 2026-11-16 22:03:41 to 22:04:10 (a first, unrecorded run on 2026-11-16 at
  17:30 against `b009b6425` gave the same 20 of 20 result)
- Artifact under test: `develop` at `0373f05f8` merged into the #2394 audit branch; the branch adds
  documentation only, so the test code is `develop`'s
- Operating system / environment: Linux 7.0.0-43-generic, stable Rust toolchain
  `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1`
- Prerequisites and setup performed: nothing else on the machine listening on ports
  `17091`-`17094`; the test binary built with
  `cargo +stable test --test metrics-fixed-ports --no-run`, which printed
  `Executable tests/metrics/fixed_ports.rs (target/debug/deps/metrics_fixed_ports-8f5d0020928c0968)`

## Verification Processes

### V1 - Reproduce the collision

- Goal: show that a second run of `metrics-fixed-ports` on the same machine fails while the first
  holds its fixed ports.
- Initial state: the test binary built; ports `17091`-`17094` free.
- Status: `DONE`

#### Steps Performed

1. V1a, port held by another process. A Python listener bound `0.0.0.0:17091` and stayed open
   while the binary ran once:

   <!-- cspell:ignore returncode ltnu -->

   ```bash
   python3 - target/debug/deps/metrics_fixed_ports-8f5d0020928c0968 <<'PY'
   import socket, subprocess, sys
   s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
   s.bind(("0.0.0.0", 17091)); s.listen()
   r = subprocess.run([sys.argv[1]], capture_output=True, text=True)
   print("exit status:", r.returncode)
   PY
   ```

2. V1b, two runs at the same time. The binary was started twice in the background and both were
   awaited, 20 times in a row (each pair finished before the next started):

   ```bash
   bin=target/debug/deps/metrics_fixed_ports-8f5d0020928c0968
   d=$(mktemp -d)
   for i in $(seq 1 20); do
     "$bin" >"$d/a$i" 2>&1 & pa=$!
     "$bin" >"$d/b$i" 2>&1 & pb=$!
     wait $pa; ea=$?; wait $pb; eb=$?
     echo "pair $i: exit a=$ea b=$eb"
   done
   grep -L 'test result: ok' "$d"/* | wc -l   # failed runs
   grep -l AddrInUse "$d"/* | wc -l          # runs with AddrInUse
   ```

#### Observed Result

V1a: exit status `101`.

```text
tracker application should start: ServiceStartup { service: "HTTP tracker", source: Listener { source: Bind { source: Os { code: 98, kind: AddrInUse, message: "Address already in use" } } } }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

V1b: in every pair exactly one run exited `101` and the other `0`. Run a failed in pairs 4-7, 9-11,
15, 16, 19 and 20 (11 pairs), run b in the other 9. 40 runs, 20 failed, 20 with `AddrInUse`. Which
listener lost the race varied, for example:

```text
tracker application should start: ServiceStartup { service: "UDP tracker", source: Listener { source: Bind { source: Os { code: 98, kind: AddrInUse, message: "Address already in use" } } } }
```

#### Conclusion

Reproduced, as the issue's V1 expects: two concurrent runs on one machine always collide.

### V1 rerun (T1) - Reproduce on the `develop` the work starts from

- Goal: repeat V1 on the commit the implementation starts from.
- Date and time (UTC): 2026-12-25 19:44:35 to 19:44:56
- Artifact under test: `develop` at `bd8aebd13`, the test unchanged
- Operating system / environment: Linux 7.0.0-56-generic, stable Rust toolchain
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`
- Initial state: nothing listening on ports `17091`-`17094` (`ss -ltnu` showed none); the binary
  built with `cargo +stable test --test metrics-fixed-ports --no-run`, which printed
  `Executable tests/metrics/fixed_ports.rs (target/debug/build/torrust-tracker/b37d81f99be16e3c/out/metrics_fixed_ports-b37d81f99be16e3c)`
- Status: `DONE`

#### Steps Performed

The V1a and V1b commands above, with `bin` set to the path printed by the build and the output
directory in the session's scratch folder instead of `mktemp -d`.

#### Observed Result

V1a: exit status `101`, with the same `HTTP tracker` `AddrInUse` line and
`test result: FAILED. 0 passed; 1 failed` as above.

V1b: in every pair exactly one run exited `101` and the other `0`. Run a failed in pairs 1, 3, 5,
6, 8, 9, 12, 14, 15, 18 and 20 (11 pairs), run b in the other 9. 40 runs, 20 failed, 20 with
`AddrInUse`; this time the `UDP tracker` listener lost the race in all 20.

#### Conclusion

The collision still happens on `bd8aebd13`: 20 of 20 pairs had one failure.

### T2 design review - prose-first Arrange-Act-Assert

The change is one increment: the four `bind_address` values of `FIXED_PORT_CONFIG` use a
`{FIXED_PORTS_IP}` placeholder, which `fixed_port_config()` fills with the address the runner
draws from `random::loopback_ipv4()`; the runner is ignored off Linux, and the module comment says
why the ports are fixed and how concurrent runs avoid each other. The temporary prose written for
the runner:

- Arrange: the tracker starts with two HTTP and two UDP listeners on the fixed ports
  `17091`-`17094` of a loopback address that no other run uses; the first listener of each
  protocol has metrics disabled.
- Act: one announce reaches every listener (two HTTP, two UDP after a connect).
- Assert: the aggregate statistics count only the metrics-enabled listener of each protocol, and
  the application shuts down cleanly.

Comparison with the code:

- The one causal initial-state difference this issue adds, the per-run address, is visible in the
  runner's Arrange as `let fixed_ports_ip = random::loopback_ipv4();` and passed by name to
  `fixed_port_config(fixed_ports_ip)`. The fixed ports and the metrics policy stay visible in the
  configuration constant, as before.
- No fixture changed: `TrackerApplicationFixture` still owns the workspace, startup deadline and
  shutdown. `fixed_port_config()` names one action (fill the address into the configuration),
  like the fixture's `{STORAGE_PATH}` substitution.
- The production Act (the announces) and the independently specified expected counts are
  unchanged and stay in the two scenario functions (AC2). The runner's existing layout, where the
  scenario calls sit under `// Act` and each scenario holds its own assertions, is kept as it is:
  changing it is outside this issue.
- The prose was then removed; what the code cannot say (why the ports are fixed, why another
  address avoids the collision, why Linux only) is kept as the module comment (AC3).

### V2 - Recheck after the change

- Goal: show that two runs of `metrics-fixed-ports` started at the same time on one machine both
  pass.
- Date and time (UTC): 2026-12-25 19:48:59 to 19:49:20
- Artifact under test: `develop` at `bd8aebd13` with the T2 change to `tests/metrics/fixed_ports.rs`
  (uncommitted at the time of the run). The file was not edited between the run and the commit
  `test(metrics): [#2906] bind the fixed-port listeners on a random loopback address`; no command
  was run at the time to show that the committed file is the tested one. Correction of 2026-12-28
  (review of PR #3376): this line said "committed unchanged in the T2-T3 commit" without the
  commit subject or a command.
- Operating system / environment: Linux 7.0.0-56-generic, stable Rust toolchain
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`
- Initial state: nothing listening on ports `17091`-`17094`; the binary rebuilt with
  `cargo +stable test --test metrics-fixed-ports --no-run` at the same path as in the V1 rerun
  (SHA-256 starting `ee876473af5174ee`); `cargo +stable test --test metrics-fixed-ports` passed
  once before
- Status: `DONE`

#### Steps Performed

1. V2a, two runs at the same time, 20 times: the V1b loop, unchanged.
2. V2b, the ports held on `127.0.0.1`: a Python TCP listener on `127.0.0.1:17091` and a UDP socket
   on `127.0.0.1:17093` stayed open while the binary ran once (the V1a script with these two
   binds instead of `0.0.0.0:17091`).

#### Observed Result

V2a: every pair printed `exit a=0 b=0`. 40 runs, 40 with
`test result: ok. 1 passed; 0 failed`, 0 with `AddrInUse`.

V2b: exit status `0`, `test result: ok. 1 passed; 0 failed`.

#### Conclusion

Two concurrent runs on one machine no longer collide (AC1), and a process holding the same ports
on `127.0.0.1` does not block the test either. A process that holds one of these ports on
`0.0.0.0` still does, as the helper's documentation says; nothing in the suite does that.

### Review round of 2026-12-28 - guard and port assertions

Two increments, each reviewed after it passed and committed on its own, at the maintainer's
decision of 2026-12-28 (issue progress log).

- Date and time (UTC): 2026-12-28 11:01:08 to 11:01:56
- Artifact under test: the PR branch at the commit
  `test(metrics): [#2906] assert that the listeners are on the configured fixed ports`. The runs
  used the working-tree file before that commit; a copy of it saved before the runs was compared
  with the committed file afterwards
  (`cmp <copy> <(git show HEAD:tests/metrics/fixed_ports.rs)`, no difference).
- Operating system / environment: Linux 7.0.0-56-generic, stable Rust toolchain
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`
- Status: `DONE`

#### Increment 1 - the test holds the ports as another run would

Prose written for the runner's Arrange: another run of this binary already holds the four fixed
ports on its own loopback address; the tracker then starts on this run's address.

Comparison with the code: `AnotherRunOnTheSameFixedPorts::holding_them_on_an_address_other_than(fixed_ports_ip)`
names that state and sits in the runner's Arrange, before the fixture starts. It owns only the four
sockets (two TCP listeners, two UDP sockets) and the choice of a second address, which it draws
again if it equals the run's own, so the guard cannot fail by chance. The sockets are released
when the value is dropped at the end of the runner. The Act and the assertions are untouched.

#### Increment 2 - the listeners are on the configured ports

Prose: Act, read the addresses the tracker registered for its HTTP and UDP listeners. Assert, they
are the run's address at ports `17091` and `17092` (HTTP) and `17093` and `17094` (UDP).

Comparison with the code: the new scenario `it_should_listen_on_the_configured_fixed_ports` reads
the registered URLs through the existing `common` helpers and compares them with four literal
socket addresses built from `fixed_ports_ip`, which the runner passes in by name. The expected
ports are written out in the assertion, not derived from the configuration constant.
`listener_addresses()` only turns URLs into sorted socket addresses.

#### Mutation checks

Each mutation was applied to the working tree, `cargo +stable test --test metrics-fixed-ports`
was run, and the file was restored from the saved copy.

| ID | Mutation | Result |
| --- | --- | --- |
| M1 | Both HTTP `bind_address` values back to `0.0.0.0` | `FAILED`: `ServiceStartup { service: "HTTP tracker", ... AddrInUse }` |
| M2 | Both UDP `bind_address` values back to `0.0.0.0` | `FAILED`: `ServiceStartup { service: "UDP tracker", ... AddrInUse }` |
| M3 | First HTTP listener on port `0` | `FAILED`: left `[127.32.41.183:17092, 127.32.41.183:59985]`, right `[127.32.41.183:17091, 127.32.41.183:17092]` |
| M4 | Second UDP listener on port `0` | `FAILED`: left `[127.81.92.239:17093, 127.81.92.239:47400]`, right `[127.81.92.239:17093, 127.81.92.239:17094]` |

After the restore the test passed again (`test result: ok. 1 passed`).

#### V2 repeated with the new test

The V1b loop, unchanged, from 11:01:35 to 11:01:56: every pair exited `0` and `0`. 40 runs, 40
with `test result: ok. 1 passed`, 0 with `AddrInUse`.

#### Conclusion

A single run now fails if a listener returns to `0.0.0.0` or to port `0`, and two concurrent runs
still pass, each holding four more sockets on a second address.

## Failures and Follow-up

None.
