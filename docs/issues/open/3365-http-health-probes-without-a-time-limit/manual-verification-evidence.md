---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3365-http-health-probes-without-a-time-limit/ISSUE.md
last-updated-utc: "2026-12-28 10:28"
---

# Manual Verification Evidence

## Purpose

Reproduction of the bug before any fix, against a real tracker.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28, 10:17 to 10:19. V1 was first run on 2026-12-25, 12:50 to 12:54, with the script as
  it was before it took the port as an argument and deleted its network rule on exit, against a tracker built from
  `torrust/develop` at `bd8aebd1372a64b9107970f004d087870abf3a9c`. It gave the same results: no answer in 30 seconds,
  then 1, 7 and 7 open connections, and a failed check with a `WARN` for the refused connection. That output is in the
  history of this file.
- Artifact under test: `target/debug/torrust-tracker`, built with `cargo build --bin torrust-tracker` from the branch
  of this specification, at its commit "docs(issues): [#3365] add the specification of the health probe bug". That
  commit adds only this specification folder and one word in `project-words.txt` to `torrust/develop` at
  `bd8aebd1372a64b9107970f004d087870abf3a9c` (`git diff --stat` between the two), so the code is the same.
- Toolchain: stable Rust, `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system: Linux 7.0.0-56-generic.
- Configuration: `evidence/v1-tracker.toml` (one HTTP tracker, the REST API and the health check API). The access token
  in it is the default one of the development configuration.
- The script runs in its own network namespace (`unshare -rn`), so its network rule cannot affect the machine. It also
  deletes the rule when it ends.

## Verification Processes

The tracker itself cannot easily be made to hang in one service only. So the script starts a listener that accepts
connections and never answers, and a network rule sends the new connections for the port of one service to it. The
probe then sees what it would see from that service when it is stuck. The last step sends them to a closed port
instead, as a control. The fourth argument of the script is the port: `17070`, the HTTP tracker, when it is not given.

### V1 - The HTTP tracker accepts the probe and stays silent

- Goal: see what the health check does when the HTTP tracker accepts the connection and never replies.
- Initial state: a new tracker with every service working.
- Status: `DONE` (before the fix)

#### Steps Performed

```bash
unshare -rn bash evidence/v1-stuck-service.sh <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory>
```

#### Observed Result

```text
[10:17:27.395] control: every service answers
{"status":"Ok","message":"","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Ok":"200 OK"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Ok":"200 OK"}}]}
curl exit 0, HTTP 200, 0.004818s

[10:17:27.406] start a listener that accepts and never answers on 127.0.0.1:19999

[10:17:27.910] send new connections for port 17070 to that listener

[10:17:27.916] health check, client gives up after 30 s

curl exit 28, HTTP 000, 30.002119s

[10:17:57.926] tracker log lines written since the redirect
{"timestamp":"2026-12-28T10:17:27.920621Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"10d23b1e-a6bf-48a7-b1af-6905164fc04e"}
{"timestamp":"2026-12-28T10:17:27.925234Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","method":"GET","uri":"/api/health_check","request_id":"28ea3c2e-7cf8-4618-b88a-68f6a52699fa"}
{"timestamp":"2026-12-28T10:17:27.925267Z","level":"INFO","kind":"log","target":"API","message":"response","latency_ms":"0","status_code":"200 OK","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","request_id":"28ea3c2e-7cf8-4618-b88a-68f6a52699fa"}
{"timestamp":"2026-12-28T10:17:42.153685Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
{"timestamp":"2026-12-28T10:17:57.153792Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
(end)

[10:17:57.931] tracker connections to the stuck service still open
1

[10:17:57.971] poll six times, each client gives up after 2 s
poll 1: curl exit 28
poll 2: curl exit 28
poll 3: curl exit 28
poll 4: curl exit 28
poll 5: curl exit 28
poll 6: curl exit 28

[10:18:10.119] tracker connections to the stuck service still open
7

[10:18:20.525] the same, 10 s later
7

[10:18:20.906] control: a refused connection instead
{"status":"Error","message":"health check failed","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Ok":"200 OK"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Err":"the service did not answer"}}]}
curl exit 0, HTTP 200, 0.005957s
{"timestamp":"2026-12-28T10:18:20.124961Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"603616bf-efc0-4fcf-9592-50c623274746"}
{"timestamp":"2026-12-28T10:18:20.130489Z","level":"WARN","kind":"log","target":"torrust_tracker_axum_http_server::server","message":"the health check could not reach the service","error":"error sending request for url (http://127.0.0.1:17070/health_check): client error (Connect): tcp connect error: Connection refused (os error 111)"}
{"timestamp":"2026-12-28T10:18:20.130530Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","method":"GET","uri":"/api/health_check","request_id":"4b555e9c-8bd3-47ec-a5dd-9aa1c307ed67"}
{"timestamp":"2026-12-28T10:18:20.130557Z","level":"INFO","kind":"log","target":"API","message":"response","latency_ms":"0","status_code":"200 OK","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","request_id":"4b555e9c-8bd3-47ec-a5dd-9aa1c307ed67"}
{"timestamp":"2026-12-28T10:18:20.130649Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"response","latency_ms":"5","status_code":"200 OK","request_id":"603616bf-efc0-4fcf-9592-50c623274746"}
```

#### Conclusion

**Reproduced.** The client got no answer in 30 seconds. The log has no line that names the silent service, although the
REST API answered its own probe at once. Each abandoned health check left one connection open: one after the first, and
seven after six more. A refused connection gives a failed check and a `WARN` instead.

### V2 - The REST API accepts the probe and stays silent

- Goal: the same as V1 for the probe of the REST API.
- Initial state: a new tracker with every service working.
- Status: `DONE` (before the fix)

#### Steps Performed

```bash
unshare -rn bash evidence/v1-stuck-service.sh <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory> 11212
```

#### Observed Result

```text
[10:18:20.431] control: every service answers
{"status":"Ok","message":"","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Ok":"200 OK"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Ok":"200 OK"}}]}
curl exit 0, HTTP 200, 0.004485s

[10:18:20.441] start a listener that accepts and never answers on 127.0.0.1:19999

[10:18:20.946] send new connections for port 11212 to that listener

[10:18:20.954] health check, client gives up after 30 s

curl exit 28, HTTP 000, 30.002498s

[10:18:50.964] tracker log lines written since the redirect
{"timestamp":"2026-12-28T10:18:20.958335Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"6562c6fc-994e-4ee5-9640-47e982a0a236"}
{"timestamp":"2026-12-28T10:18:20.962789Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"request","server_socket_addr":"127.0.0.1:17070","service_binding":"http://127.0.0.1:17070/","method":"GET","uri":"/health_check","request_id":"f5d2c323-a44d-4eaf-bf7d-526ad9fbd9f9"}
{"timestamp":"2026-12-28T10:18:20.962823Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"response","server_socket_addr":"127.0.0.1:17070","service_binding":"http://127.0.0.1:17070/","latency_ms":"0","status_code":"200 OK","request_id":"f5d2c323-a44d-4eaf-bf7d-526ad9fbd9f9"}
{"timestamp":"2026-12-28T10:18:35.188005Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
{"timestamp":"2026-12-28T10:18:50.188001Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
(end)

[10:18:50.968] tracker connections to the stuck service still open
1

[10:18:51.583] poll six times, each client gives up after 2 s
poll 1: curl exit 28
poll 2: curl exit 28
poll 3: curl exit 28
poll 4: curl exit 28
poll 5: curl exit 28
poll 6: curl exit 28

[10:19:03.486] tracker connections to the stuck service still open
7

[10:19:13.905] the same, 10 s later
7

[10:19:13.128] control: a refused connection instead
{"status":"Error","message":"health check failed","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Err":"the service did not answer"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Ok":"200 OK"}}]}
curl exit 0, HTTP 200, 0.004722s
{"timestamp":"2026-12-28T10:19:13.156852Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"d2e3b3ad-4f9c-421b-9c17-28188148f42d"}
{"timestamp":"2026-12-28T10:19:13.161114Z","level":"WARN","kind":"log","target":"torrust_tracker_axum_rest_api_server::server","message":"the health check could not reach the service","error":"error sending request for url (http://127.0.0.1:11212/api/health_check): client error (Connect): tcp connect error: Connection refused (os error 111)"}
{"timestamp":"2026-12-28T10:19:13.161126Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"request","server_socket_addr":"127.0.0.1:17070","service_binding":"http://127.0.0.1:17070/","method":"GET","uri":"/health_check","request_id":"0f551c2a-6ab0-4d0d-9d10-fca8c2411b5b"}
{"timestamp":"2026-12-28T10:19:13.161162Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"response","server_socket_addr":"127.0.0.1:17070","service_binding":"http://127.0.0.1:17070/","latency_ms":"0","status_code":"200 OK","request_id":"0f551c2a-6ab0-4d0d-9d10-fca8c2411b5b"}
{"timestamp":"2026-12-28T10:19:13.161284Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"response","latency_ms":"4","status_code":"200 OK","request_id":"d2e3b3ad-4f9c-421b-9c17-28188148f42d"}
```

#### Conclusion

**Reproduced.** The result is the same as in V1 with the two services exchanged: no answer in 30 seconds, no log line
that names the REST API although the HTTP tracker answered its own probe at once, and 1, 7 and 7 open connections. A
refused connection gives a failed check and a `WARN` instead.

## Failures and Follow-up

None. The recheck after the fix repeats V1 and V2 with the same commands.
