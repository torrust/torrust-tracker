---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3403-http-tracker-restart-fails-to-bind/ISSUE.md
last-updated-utc: "2026-12-30 13:07"
---

# Manual Verification Evidence

## Purpose

Reproduction of the bug before any fix, against a real tracker, the checks of its cause (V1 to V7), and the recheck
with the fix (V8 and V9).

## Environment and Prerequisites

The list describes V1 to V7. V8 and V9 name their own date and artifact; the machine, the toolchain, the
configuration and the script are the same.

- Date and time (UTC): 2026-12-28, 18:01 to 18:11.
- Artifact under test: `target/debug/torrust-tracker`, built with `cargo build --bin torrust-tracker` from
  `torrust/develop` at `2bd1ef710741106fcd99987457353079d4c07afe`, with no local change. The binary was copied to a
  run directory outside the repository before V7 changed the source, and V1 to V6 used that copy.
- Toolchain: stable Rust, `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system: Linux 7.0.0-56-generic, with `net.ipv4.tcp_fin_timeout = 60` and `net.ipv4.tcp_tw_reuse = 2`
  (`sysctl`).
- Configuration: `evidence/tracker.toml`: one UDP tracker, one HTTP tracker without TLS, the REST API and the health
  check API, all on `127.0.0.1`, with a SQLite database. The script gives the HTTP tracker another port in each
  scenario, so that the closed connections of one scenario cannot affect the next.
- Script: `evidence/restart-reproduction.sh`. It stops the tracker with `SIGINT` and stops only the processes it
  started, by PID.
- The timestamps come from `date -u +%T.%3N`. On this machine they sometimes step back by less than a second
  between two lines (for example `18:09:00.922` and then `18:09:00.102` in V3). The script runs one command after
  the other, so the order of the lines is the order of the steps. The cause of the steps back is not known.

## Verification Processes

V1 to V5 are one run of the script, in this order, started at 18:08:48 and ended at 18:10:10:

```bash
bash evidence/restart-reproduction.sh <run directory>/tracker-develop <run directory>/run2 \
  server-closes open-at-shutdown client-closes other-listeners how-long
```

Its complete output is `evidence/run-develop.txt`. In the output of `ss -tan` the fourth column is the local address
of the entry and the fifth is the other end. An entry holds the port of a listener only when that port is in the
fourth column.

The same scenarios had been run once before, from 17:59 to 18:02, with the commands typed in a shell instead of the
script. The results were the same; that output was not kept.

### V1 - The HTTP tracker closes a connection, restart after 3 seconds

- Goal: reproduce the failure with the smallest input.
- Initial state: a new tracker on ports that no socket uses.
- Status: `DONE` (before the fix)
- Outcome: **Reproduced**.

#### Steps Performed

Scenario `server-closes`: one request with `Connection: close`, so that the tracker closes the connection first;
`SIGINT`; a new start 3 seconds later.

#### Observed Result

```text
===== server-closes: the tracker closes one connection, restart after 3 s
[18:08:48.240] start the tracker with the HTTP tracker on port 27081, log server-closes-run1.log
[18:08:48.347] pid 1677295 is ready
[18:08:48.350] curl -H Connection: close http://127.0.0.1:27081/health_check
HTTP 200
[18:08:48.358] ss -tan, ports 27081
LISTEN    0      1024       127.0.0.1:27081         0.0.0.0:*
TIME-WAIT 0      0          127.0.0.1:27081       127.0.0.1:49442
[18:08:48.376] send SIGINT to pid 1677295
[18:08:48.385] pid 1677295 exited with exit code 0
[18:08:48.388] ss -tan, ports 27081
TIME-WAIT 0      0          127.0.0.1:27081       127.0.0.1:49442
[18:08:51.409] start the tracker with the HTTP tracker on port 27081, log server-closes-run2.log
[18:08:51.518] pid 1678072 exited during startup with exit code 1
RESULT server-closes: the restart FAILED
{"level":"INFO","target":"UDP TRACKER","message":"Started UDP tracker","service_binding":"udp://127.0.0.1:26969"}
{"level":"ERROR","target":"torrust_tracker","message":"Tracker startup failed","error":"Configured HTTP tracker startup failed. Correct its configuration or make its listener address available: Could not start the HTTP tracker listener. Check that its bind address is available: could not bind HTTP tracker listener: Address already in use (os error 98)","exit_code":1}
```

#### Conclusion

After the request, the table of connections has a `TIME-WAIT` entry on the port of the HTTP tracker, and it is still
there after the tracker has exited. The second start binds the UDP tracker, fails to bind the HTTP tracker with
`Address already in use (os error 98)` and exits with code 1, although no process listens on the port.

### V2 - A keep-alive connection is open when the tracker stops

- Goal: see whether a client that never asks to close has the same effect.
- Initial state: a new tracker; a client that sends one request and keeps its connection open.
- Status: `DONE` (before the fix)
- Outcome: **Reproduced**.

#### Steps Performed

Scenario `open-at-shutdown`: the client gets its answer and waits; `SIGINT`; the client closes when it sees that the
tracker closed; a new start 3 seconds later.

#### Observed Result

```text
===== open-at-shutdown: a keep-alive connection is open when the tracker stops, restart after 3 s
[18:08:51.523] start the tracker with the HTTP tracker on port 27082, log open-at-shutdown-run1.log
[18:08:51.631] pid 1678131 is ready
[18:08:51.653] client: got HTTP/1.1 200 OK
[18:08:52.636] ss -tan, ports 27082
LISTEN    0      1024       127.0.0.1:27082         0.0.0.0:*
ESTAB     0      0          127.0.0.1:36030       127.0.0.1:27082
ESTAB     0      0          127.0.0.1:27082       127.0.0.1:36030
[18:08:52.654] send SIGINT to pid 1678131
[18:08:52.654] client: the tracker closed the connection, closing it too
[18:08:53.667] pid 1678131 exited with exit code 0
[18:08:53.670] ss -tan, ports 27082
TIME-WAIT 0      0          127.0.0.1:27082       127.0.0.1:36030
[18:08:56.692] start the tracker with the HTTP tracker on port 27082, log open-at-shutdown-run2.log
[18:08:56.803] pid 1679361 exited during startup with exit code 1
RESULT open-at-shutdown: the restart FAILED
{"level":"INFO","target":"UDP TRACKER","message":"Started UDP tracker","service_binding":"udp://127.0.0.1:26969"}
{"level":"ERROR","target":"torrust_tracker","message":"Tracker startup failed","error":"Configured HTTP tracker startup failed. Correct its configuration or make its listener address available: Could not start the HTTP tracker listener. Check that its bind address is available: could not bind HTTP tracker listener: Address already in use (os error 98)","exit_code":1}
```

#### Conclusion

The tracker closes the open connection when it stops, so it is the side that closes first. The entry stays on its
port and the restart fails as in V1.

### V3 - Only the client closes its connection

- Goal: a control. The restart must work when the tracker did not close first.
- Initial state: a new tracker.
- Status: `DONE` (before the fix)

#### Steps Performed

Scenario `client-closes`: one request without `Connection: close`; `curl` closes its connection when it ends.

#### Observed Result

```text
===== client-closes: only the client closes its connection, restart after 3 s
[18:08:56.808] start the tracker with the HTTP tracker on port 27083, log client-closes-run1.log
[18:08:56.917] pid 1679420 is ready
[18:08:56.919] curl http://127.0.0.1:27083/health_check
HTTP 200
[18:08:56.926] ss -tan, ports 27083
LISTEN    0      1024       127.0.0.1:27083         0.0.0.0:*
TIME-WAIT 0      0          127.0.0.1:39628       127.0.0.1:27083
[18:08:56.944] send SIGINT to pid 1679420
[18:08:56.954] pid 1679420 exited with exit code 0
[18:08:56.956] ss -tan, ports 27083
TIME-WAIT 0      0          127.0.0.1:39628       127.0.0.1:27083
[18:08:59.981] start the tracker with the HTTP tracker on port 27083, log client-closes-run2.log
[18:09:00.901] pid 1680090 is ready
RESULT client-closes: the restart worked
[18:09:00.922] send SIGINT to pid 1680090
[18:09:00.102] pid 1680090 exited with exit code 0
{"level":"INFO","target":"UDP TRACKER","message":"Started UDP tracker","service_binding":"udp://127.0.0.1:26969"}
{"level":"INFO","target":"torrust_tracker_axum_http_server::server","message":"Started HTTP tracker","service_binding":"http://127.0.0.1:27083/"}
{"level":"INFO","target":"API","message":"Started tracker API","service_binding":"http://127.0.0.1:21280/"}
{"level":"INFO","target":"HEALTH CHECK API","message":"Started health check API","service_role":"health_check_api","instance_index":0,"service_binding":"http://127.0.0.1:21380/"}
```

#### Conclusion

The `TIME-WAIT` entry is on the port of the client (`39628`), not on the port of the tracker, and the restart works.

### V4 - The other listeners

- Goal: see whether the REST API, the health check API and the UDP tracker have the same bug.
- Initial state: a new tracker.
- Status: `DONE` (before the fix)

#### Steps Performed

Scenario `other-listeners`: one request with `Connection: close` to the REST API and one to the health check API,
and one UDP connect request to the UDP tracker.

#### Observed Result

```text
===== other-listeners: the REST API and the health check API close one connection each,
===== and the UDP tracker answers one request, restart after 3 s
[18:09:00.107] start the tracker with the HTTP tracker on port 27084, log other-listeners-run1.log
[18:09:00.216] pid 1680151 is ready
[18:09:00.218] curl -H Connection: close http://127.0.0.1:21280/api/health_check
HTTP 200
[18:09:00.226] curl -H Connection: close http://127.0.0.1:21380/health_check
HTTP 200
[18:09:00.247] send one UDP connect request to 127.0.0.1:26969
UDP connect response: action 0 transaction id 12345
[18:09:00.261] ss -tan, ports 27084 21280 21380
LISTEN    0      1024       127.0.0.1:27084         0.0.0.0:*
LISTEN    0      128        127.0.0.1:21380         0.0.0.0:*
LISTEN    0      128        127.0.0.1:21280         0.0.0.0:*
TIME-WAIT 0      0          127.0.0.1:55462       127.0.0.1:27084
TIME-WAIT 0      0          127.0.0.1:56576       127.0.0.1:21280
TIME-WAIT 0      0          127.0.0.1:21380       127.0.0.1:57844
TIME-WAIT 0      0          127.0.0.1:21280       127.0.0.1:56570
[18:09:00.280] send SIGINT to pid 1680151
[18:09:00.290] pid 1680151 exited with exit code 0
[18:09:00.292] ss -tan, ports 27084 21280 21380
TIME-WAIT 0      0          127.0.0.1:55462       127.0.0.1:27084
TIME-WAIT 0      0          127.0.0.1:56576       127.0.0.1:21280
TIME-WAIT 0      0          127.0.0.1:21380       127.0.0.1:57844
TIME-WAIT 0      0          127.0.0.1:21280       127.0.0.1:56570
[18:09:03.313] start the tracker with the HTTP tracker on port 27084, log other-listeners-run2.log
[18:09:03.421] pid 1680904 is ready
RESULT other-listeners: the restart worked
[18:09:03.423] send SIGINT to pid 1680904
[18:09:03.432] pid 1680904 exited with exit code 0
{"level":"INFO","target":"UDP TRACKER","message":"Started UDP tracker","service_binding":"udp://127.0.0.1:26969"}
{"level":"INFO","target":"torrust_tracker_axum_http_server::server","message":"Started HTTP tracker","service_binding":"http://127.0.0.1:27084/"}
{"level":"INFO","target":"API","message":"Started tracker API","service_binding":"http://127.0.0.1:21280/"}
{"level":"INFO","target":"HEALTH CHECK API","message":"Started health check API","service_role":"health_check_api","instance_index":0,"service_binding":"http://127.0.0.1:21380/"}
```

#### Conclusion

The REST API (`21280`) and the health check API (`21380`) each have a `TIME-WAIT` entry on their own port, and the
restart works. The two entries with the ports `27084` and `21280` in the fifth column are the connections that the
health check API opened to probe the HTTP tracker and the REST API; they are on the client's port. The UDP tracker
binds its port again after it answered a request.

### V5 - How long the restart fails

- Goal: measure the time during which a start fails.
- Initial state: a new tracker.
- Status: `DONE` (before the fix)

#### Steps Performed

Scenario `how-long`: as V1, then a start every 5 seconds until one works.

#### Observed Result

```text
===== how-long: the tracker closes one connection, then a start every 5 s until one works
[18:09:03.437] start the tracker with the HTTP tracker on port 27085, log how-long-run1.log
[18:09:03.544] pid 1681007 is ready
[18:09:03.547] curl -H Connection: close http://127.0.0.1:27085/health_check
HTTP 200
[18:09:03.554] ss -tan, ports 27085
LISTEN     0      1024       127.0.0.1:27085         0.0.0.0:*
TIME-WAIT  0      0          127.0.0.1:27085       127.0.0.1:45822
[18:09:03.571] send SIGINT to pid 1681007
[18:09:03.584] pid 1681007 exited with exit code 0
[18:09:08.609] start the tracker with the HTTP tracker on port 27085, log how-long-attempt-1.log
[18:09:08.742] pid 1685788 exited during startup with exit code 1
could not bind HTTP tracker listener: Address already in use (os error 98)
[18:09:13.792] start the tracker with the HTTP tracker on port 27085, log how-long-attempt-2.log
[18:09:13.938] pid 1691285 exited during startup with exit code 1
could not bind HTTP tracker listener: Address already in use (os error 98)
... (starts 3 to 11 fail in the same way; see evidence/run-develop.txt)
[18:10:05.602] start the tracker with the HTTP tracker on port 27085, log how-long-attempt-12.log
[18:10:05.710] pid 1716095 exited during startup with exit code 1
could not bind HTTP tracker listener: Address already in use (os error 98)
[18:10:10.718] start the tracker with the HTTP tracker on port 27085, log how-long-attempt-13.log
[18:10:10.826] pid 1717025 is ready
RESULT how-long: start 13 worked, 67 s after the tracker stopped
[18:10:10.829] ss -tan, ports 27085
LISTEN    0      1024                      127.0.0.1:27085         0.0.0.0:*
[18:10:10.850] send SIGINT to pid 1717025
[18:10:10.861] pid 1717025 exited with exit code 0
```

#### Conclusion

The tracker closed the connection at 18:09:03.5 and stopped in the same second. The starts from 18:09:08 to 18:10:05
failed, the last one 62 seconds after the stop. The start at 18:10:10, 67 seconds after the stop, worked, and the
`TIME-WAIT` entry was gone. This agrees with the 60 seconds of `TIME-WAIT` on Linux.

### V6 - The socket options that the tracker sets at startup

- Goal: check that the HTTP tracker does not set `SO_REUSEADDR` and that the other two listeners do.
- Initial state: no tracker running; HTTP tracker on port `27086`.
- Status: `DONE`

#### Steps Performed

Run at 18:02:11, with the configuration of the script and `27086` as the port of the HTTP tracker. The tracker was
stopped with `SIGINT` when it was ready.

```bash
TORRUST_TRACKER_CONFIG_TOML_PATH=<run directory>/tracker-27086.toml \
  strace -f -e trace=socket,setsockopt,bind,listen -o v6-strace.txt <run directory>/tracker-develop
grep -E "socket\(AF_INET|setsockopt|bind\(|listen\(" v6-strace.txt | grep -v -E "AF_UNIX|NETLINK"
```

#### Observed Result

The output of the `grep`, also in `evidence/strace-startup.txt`:

```text
1495796 socket(AF_INET, SOCK_DGRAM|SOCK_CLOEXEC, IPPROTO_UDP) = 11
1495796 bind(11, {sa_family=AF_INET, sin_port=htons(26969), sin_addr=inet_addr("127.0.0.1")}, 16) = 0
1495796 socket(AF_INET, SOCK_STREAM|SOCK_CLOEXEC, IPPROTO_TCP) = 12
1495796 bind(12, {sa_family=AF_INET, sin_port=htons(27086), sin_addr=inet_addr("127.0.0.1")}, 16) = 0
1495796 listen(12, 1024)                = 0
1495796 socket(AF_INET, SOCK_STREAM|SOCK_CLOEXEC, IPPROTO_IP) = 13
1495796 setsockopt(13, SOL_SOCKET, SO_REUSEADDR, [1], 4) = 0
1495796 bind(13, {sa_family=AF_INET, sin_port=htons(21280), sin_addr=inet_addr("127.0.0.1")}, 16) = 0
1495796 listen(13, 128)                 = 0
1495796 socket(AF_INET, SOCK_STREAM|SOCK_CLOEXEC, IPPROTO_IP) = 14
1495796 setsockopt(14, SOL_SOCKET, SO_REUSEADDR, [1], 4) = 0
1495796 bind(14, {sa_family=AF_INET, sin_port=htons(21380), sin_addr=inet_addr("127.0.0.1")}, 16) = 0
1495796 listen(14, 128)                 = 0
```

#### Conclusion

The sockets of the REST API (`21280`) and of the health check API (`21380`) get `SO_REUSEADDR` before `bind`. The
socket of the HTTP tracker (`27086`) gets no option before `bind`. The UDP socket gets none either.

### V7 - A temporary change that sets the option, and a temporary test

- Goal: check that the missing option is the cause, and that a unit test can show the bug.
- Initial state: the source of `torrust/develop` at `2bd1ef710`.
- Status: `DONE`. The change and the test were reverted; they are not part of this branch.

#### Steps Performed

1. At 18:01:03, the test below was added to `packages/axum-http-server/src/server.rs` without the production line,
   and run with `cargo test -p torrust-tracker-axum-http-server --lib temporary_it_should`.
2. At 18:01:24, the production line was added and the same command was run again. The complete temporary change,
   from `git diff`:

   ```diff
   diff --git a/packages/axum-http-server/src/server.rs b/packages/axum-http-server/src/server.rs
   index 0dffa3f5a..12db8b7f1 100644
   --- a/packages/axum-http-server/src/server.rs
   +++ b/packages/axum-http-server/src/server.rs
   @@ -88,6 +88,7 @@ impl Launcher {
                socket.set_only_v6(true)?;
            }
    
   +        socket.set_reuse_address(true)?;
            socket.set_nonblocking(true)?;
            socket.bind(&addr.into())?;
            socket.listen(1024)?;
   @@ -394,6 +395,28 @@ mod tests {
            }
        }
    
   +    #[test]
   +    fn temporary_it_should_bind_again_while_a_connection_the_server_closed_first_is_still_closing() {
   +        use std::io::Read;
   +
   +        // Arrange: a listener accepts one connection and closes it before the client does.
   +        let listener = Launcher::create_tcp_listener(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)), false).expect("bind the listener");
   +        let address = listener.local_addr().expect("read the listener address");
   +        listener.set_nonblocking(false).expect("make accept blocking");
   +        let mut client = std::net::TcpStream::connect(address).expect("connect to the listener");
   +        let (accepted, _) = listener.accept().expect("accept the connection");
   +        drop(accepted);
   +        assert_eq!(client.read(&mut [0u8; 1]).expect("read the end of the stream"), 0);
   +        drop(client);
   +        drop(listener);
   +
   +        // Act
   +        let result = Launcher::create_tcp_listener(address, false);
   +
   +        // Assert
   +        assert!(result.is_ok(), "the second bind failed: {result:?}");
   +    }
   +
        #[test]
        fn it_should_return_a_typed_bind_error_when_the_listener_address_is_already_in_use() {
            // Arrange
   ```

3. `cargo build --bin torrust-tracker`, and a copy of that binary to `<run directory>/tracker-patched`.
4. `cargo test -p torrust-tracker-axum-http-server --lib already_in_use`, the existing test of a port that another
   listener uses, with the change still applied.
5. `git checkout -- packages/axum-http-server/src/server.rs`. Then
   `git diff --quiet HEAD -- packages/axum-http-server/src/server.rs` exited with 0 at 18:01:36.
6. At 18:10:15, after V1 to V5, the two scenarios that had failed were run with the changed binary:

   ```bash
   bash evidence/restart-reproduction.sh <run directory>/tracker-patched <run directory>/run3 \
     server-closes open-at-shutdown
   ```

#### Observed Result

Step 1, without the production line:

```text
running 1 test
test server::tests::temporary_it_should_bind_again_while_a_connection_the_server_closed_first_is_still_closing ... FAILED

failures:

---- server::tests::temporary_it_should_bind_again_while_a_connection_the_server_closed_first_is_still_closing stdout ----

thread 'server::tests::temporary_it_should_bind_again_while_a_connection_the_server_closed_first_is_still_closing' (1469579) panicked at packages/axum-http-server/src/server.rs:416:9:
the second bind failed: Err(Os { code: 98, kind: AddrInUse, message: "Address already in use" })

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.00s
```

Step 2, with the production line:

```text
running 1 test
test server::tests::temporary_it_should_bind_again_while_a_connection_the_server_closed_first_is_still_closing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.00s
```

Step 4:

```text
test server::tests::it_should_return_a_typed_bind_error_when_the_listener_address_is_already_in_use ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.00s
```

Step 6, the lines that show the state and the result; the complete output is `evidence/run-temporary-change.txt`:

```text
===== server-closes: the tracker closes one connection, restart after 3 s
[18:10:16.131] pid 1718043 is ready
TIME-WAIT  0      0                         127.0.0.1:27081       127.0.0.1:56962
TIME-WAIT  0      0                         127.0.0.1:27081       127.0.0.1:56962
[18:10:19.184] pid 1718594 is ready
RESULT server-closes: the restart worked
===== open-at-shutdown: a keep-alive connection is open when the tracker stops, restart after 3 s
[18:10:19.312] pid 1718660 is ready
TIME-WAIT 0      0                         127.0.0.1:27082       127.0.0.1:37838
[18:10:24.482] pid 1719798 is ready
RESULT open-at-shutdown: the restart worked
```

#### Conclusion

With `SO_REUSEADDR` set, the tracker starts while the `TIME-WAIT` entry is still on its port, in both scenarios that
fail without it. The option does not let a second listener take a port that another listener uses. The temporary
test fails without the option and passes with it, in less than a second, so it can become the regression test.

### V8 - The regression test, before and after the fix

- Goal: see the maintained test (R1) fail without the fix and pass with it.
- Initial state: `torrust/develop` at `65fe185444023cfe76a9bdd78765b0d37ccf511d`, with only the test added.
- Status: `DONE`

The boundary is `Launcher::create_tcp_listener`: it decides the socket options, and it is the smallest unit that can
show the bug without a tracker, HTTP or waiting.

#### Steps Performed

1. On 2026-12-29 at 13:22:37, with the test and without the fix:
   `cargo test -p torrust-tracker-axum-http-server --lib still_closing`.
2. The fix was added: `#[cfg(unix)] socket.set_reuse_address(true)?;` before the bind.
3. At 13:23:15: `cargo test -p torrust-tracker-axum-http-server`, all the tests of the package.

After step 3 `cargo +nightly fmt --all` split one line of the test in three. Nothing else changed in the source.

#### Observed Result

Step 1:

```text
running 1 test
test server::tests::it_should_bind_its_address_again_when_a_connection_that_the_previous_listener_closed_first_is_still_closing ... FAILED

thread 'server::tests::it_should_bind_its_address_again_when_a_connection_that_the_previous_listener_closed_first_is_still_closing' (1174087) panicked at packages/axum-http-server/src/server.rs:434:9:
no socket listens on 127.0.0.1:37049, only a connection that the previous listener closed uses it, but the bind failed: Err(Os { code: 98, kind: AddrInUse, message: "Address already in use" })

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.00s
```

Step 3, the lines about the listener and the result of each test binary:

```text
test server::tests::it_should_bind_its_address_again_when_a_connection_that_the_previous_listener_closed_first_is_still_closing ... ok
test server::tests::it_should_return_a_typed_bind_error_when_the_listener_address_is_already_in_use ... ok
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s
test server::v1::contract::using_ipv6_v6only::should_accept_ipv6_connections_with_ipv6_v6only_enabled ... ok
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.12s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

#### Conclusion

The test fails with the error of the bug and passes with the fix. A port on which another socket listens is still
refused, and the existing tests, the one of `ipv6_v6only` included, pass unchanged.

#### Test Design Review

- **Arrange:** a listener closes a connection before its client does, and then it is dropped. The causal difference
  is that order, so the test closes the accepted side first and checks that the client reads the end of the stream.
- **Act:** `create_tcp_listener` with the same address.
- **Assert:** it returns a listener. The message says what holds the port, so that the failure can be read without
  opening the test.
- The code was compared with these sentences. One comment stays, because the code cannot say why the order matters.
- The setup is not in a helper: it is the cause under test, and only this test uses it.
- The test has no sleep. The connect, the accept and the read end at once, because both ends are in the test.
- The CI runs the tests of this package on Linux only. On Windows, where the fix does not apply, the test was not run.

### V9 - The recheck: the scenarios of V1 to V5 with the fix

- Goal: see that the restarts that failed work now, and that the others still work.
- Artifact under test: `target/debug/torrust-tracker`, built with `cargo build --bin torrust-tracker` from the code of
  the commit `fix(axum-http-server): [#3403] bind the port again after a restart`.
- Initial state: no tracker of the script running.
- Status: `DONE`

#### Steps Performed

On 2026-12-29, from 13:24:08 to 13:24:28, while the linters ran on the same machine:

```bash
bash evidence/restart-reproduction.sh <run directory>/tracker-fixed <run directory> \
  server-closes open-at-shutdown client-closes other-listeners how-long
```

#### Observed Result

The lines that show the state and the result; the complete output is `evidence/run-fixed.txt`:

```text
===== server-closes: the tracker closes one connection, restart after 3 s
[13:24:08.543] ss -tan, ports 27081
TIME-WAIT  0      0          127.0.0.1:27081       127.0.0.1:44804
[13:24:11.673] pid 1206032 is ready
RESULT server-closes: the restart worked
===== open-at-shutdown: a keep-alive connection is open when the tracker stops, restart after 3 s
[13:24:13.841] ss -tan, ports 27082
TIME-WAIT  0      0          127.0.0.1:27082       127.0.0.1:45720
[13:24:16.972] pid 1206973 is ready
RESULT open-at-shutdown: the restart worked
RESULT client-closes: the restart worked
RESULT other-listeners: the restart worked
===== how-long: the tracker closes one connection, then a start every 5 s until one works
[13:24:28.884] pid 1209079 is ready
RESULT how-long: start 1 worked, 5 s after the tracker stopped
[13:24:28.887] ss -tan, ports 27085
LISTEN     0      1024       127.0.0.1:27085         0.0.0.0:*
TIME-WAIT  0      0          127.0.0.1:27085       127.0.0.1:54386
```

#### Conclusion

The two restarts that failed in V1 and V2 work, and so does the first start of V5, which had failed for 62 seconds. In
all three the `TIME-WAIT` entry is still on the port of the HTTP tracker, so the tracker starts because of the option
and not because the entry is gone. The scenarios of V3 and V4 still work.

## What Was Not Verified

- Other operating systems than Linux.
- An HTTP tracker with TLS. It uses the same function to create its listener.
- An IPv6 listener, with or without `ipv6_v6only`.
- A release build.

## Failures and Follow-up

- In the first, typed run of the scenarios, the line that printed the exit code of the tracker printed `0` for the
  failed start. The cause was the line itself: it read `$?` after a command substitution that had replaced it. The
  script stores the exit code in a variable first; its output shows `1`, which agrees with the `exit_code` field of
  the `ERROR` record.
- V1 to V5 and step 6 of V7 were run with a first version of the script, which did not check that its requests
  worked. If `curl` had failed, it would still have restarted the tracker and printed a result. The recorded runs are
  not affected: their output shows the `HTTP 200` answers and the entries in the table of connections. The review of
  PR #3404 found this. The script now prints `SETUP FAILED` and tries no restart when a request or a client fails.
  The new version was run on 2026-12-28 from 18:26:31 to 18:27:49 with the binary and the five scenarios of V1 to V5:

  ```text
  RESULT server-closes: the restart FAILED
  RESULT open-at-shutdown: the restart FAILED
  RESULT client-closes: the restart worked
  RESULT other-listeners: the restart worked
  RESULT how-long: start 12 worked, 62 s after the tracker stopped
  ```

  Then it was run with a `curl` and a `python3` that only exit with 7, first in `PATH`. Each of the five scenarios
  printed `SETUP FAILED <scenario>: no restart was tried`, and no `RESULT` line.
