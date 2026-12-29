---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3405-2387-si-3-reject-private-mode-with-udp-trackers/ISSUE.md
last-updated-utc: "2026-12-29 13:48"
---

# Manual Verification Evidence

## Purpose

Show, with the real release binary, what the tracker does today with a private configuration that has UDP trackers (task T1), and what it does after the change (scenarios M1 to M3).

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29, from 13:35 to 13:39.
- Artifacts under test, both `cargo build --release --bin torrust-tracker` with `rustc 1.100.1 (20ddd0171 2026-11-25)` (stable):
  - **before**: `develop` at `b9ee521a6`, without any change of this issue;
  - **after**: the same commit plus the changes of this pull request in `packages/configuration` and `src/app.rs`.
- Operating system / environment: Linux x86_64. The ports 1212, 1313, 6868, 6969, 7070 and 7171 were free.
- Configurations:
  - **public with UDP**: `share/default/config/tracker.development.sqlite3.toml`, unchanged (two UDP trackers, two HTTP trackers, the REST API and the health check API);
  - **private with UDP**: a copy of it with `private = false` replaced by `private = true`;
  - **private without UDP**: a copy of the previous one without its two `[[udp_trackers]]` sections.

Every run used this script, one run at a time (`run.sh <binary> <configuration> <output prefix>`):

```bash
#!/usr/bin/env bash
# usage: run.sh <binary> <configuration> <output prefix>
bin=$1; cfg=$2; out=$3
mkdir -p storage/tracker/lib/database
echo "start $(date -u +%T.%3N)"
"$bin" --config-toml-path "$cfg" >"$out.stdout" 2>"$out.stderr" & pid=$!
ready=no
for _ in $(seq 100); do
  kill -0 $pid 2>/dev/null || break
  if curl -fsS http://127.0.0.1:1313/health_check >/dev/null 2>&1; then ready=yes; break; fi
  sleep 0.1
done
echo "health check answered: $ready"
if [ $ready = yes ]; then
  sleep 1
  echo "listening sockets of the tracker:"; ss -Hlntup | grep "pid=$pid," | awk '{print $1, $5}' | sort
  kill -TERM $pid
fi
wait $pid; echo "exit code: $?"
echo "stdout bytes: $(stat -c %s "$out.stdout"), stderr records: $(wc -l <"$out.stderr")"
echo "WARN/ERROR:"; jq -c 'select(.level=="WARN" or .level=="ERROR")' "$out.stderr"
echo "end $(date -u +%T.%3N)"
```

## Verification Processes

### V0 - Today's behavior (T1)

- Goal: record what a private tracker with UDP trackers does before the change.
- Initial state: the **before** binary and the **private with UDP** configuration.
- Status: `DONE`

#### Observed Result

```text
start 13:35:58.713
health check answered: yes
listening sockets of the tracker:
tcp 0.0.0.0:1212
tcp 0.0.0.0:7070
tcp 0.0.0.0:7171
tcp 127.0.0.1:1313
exit code: 0
stdout bytes: 0, stderr records: 113
end 13:36:08.254
```

The record about the UDP trackers:

```json
{"timestamp":"2026-12-29T13:36:07.042966Z","level":"WARN","kind":"log","target":"torrust_tracker_lib::app","message":"Could not start UDP trackers while in private mode. UDP is not safe for private trackers!"}
```

The run also logged two `sqlx::query` warnings, `slow statement: execution time exceeded alert threshold`, for the migrations of the new database. The machine was compiling at the time; they have nothing to do with this issue and the later runs, on the existing database, do not have them.

#### Conclusion

The tracker starts and exits `0`. The two configured UDP trackers do not listen (no `udp` socket), and one `WARN` is the only sign.

### V1 - Rejected configuration (M1, and the recheck of T6)

- Goal: the configuration of V0 no longer starts, and the message says what to change.
- Initial state: the **after** binary and the same **private with UDP** configuration.
- Status: `DONE`

#### Observed Result

```text
start 13:39:08.134
health check answered: no
exit code: 2
stdout bytes: 0, stderr records: 2
end 13:39:08.252
```

The complete standard error:

```json
{"timestamp":"2026-12-29T13:39:08.137301Z","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading base configuration from explicit configuration file","path":"\".tmp/si3/m1.toml\""}
{"timestamp":"2026-12-29T13:39:08.137494Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration is inconsistent. Correct the reported settings and restart: UDP trackers cannot run in private mode because they do not check authentication keys, but `core.private` is `true` and `[[udp_trackers]]` are configured. Remove every `[[udp_trackers]]` section, or set `core.private = false` and remove `[core.private_mode]` if it is present.","exit_code":2}
```

#### Conclusion

Met. The tracker exits `2` with one `startup_failure` record that names both settings and says what to change. The only other record is the one of the configuration loading, so no service started.

### V2 - Private without UDP (M2)

- Goal: a private tracker without UDP trackers starts with no `WARN`.
- Initial state: the **after** binary and the **private without UDP** configuration.
- Status: `DONE`

#### Observed Result

```text
start 13:39:08.258
health check answered: yes
listening sockets of the tracker:
tcp 0.0.0.0:1212
tcp 0.0.0.0:7070
tcp 0.0.0.0:7171
tcp 127.0.0.1:1313
exit code: 0
stdout bytes: 0, stderr records: 111
WARN/ERROR:
end 13:39:09.522
```

The record about the UDP trackers:

```json
{"timestamp":"2026-12-29T13:39:08.284410Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::app","message":"No UDP trackers configured"}
```

#### Conclusion

Met. It starts, stops with `0`, and logs no `WARN` and no `ERROR`.

### V3 - Public with UDP (M3)

- Goal: the unchanged development configuration starts as before.
- Initial state: the **public with UDP** configuration, run with the **before** binary (13:36:19) and with the **after** binary (13:39:09).
- Status: `DONE`

#### Observed Result

Both runs gave the same result:

```text
health check answered: yes
listening sockets of the tracker:
tcp 0.0.0.0:1212
tcp 0.0.0.0:7070
tcp 0.0.0.0:7171
tcp 127.0.0.1:1313
udp 0.0.0.0:6868
udp 0.0.0.0:6969
exit code: 0
stdout bytes: 0, stderr records: 143
WARN/ERROR:
```

The level, target and message of every record of the two runs, sorted and with the durations in the messages replaced by `T`, were compared with `diff`: no difference.

#### Conclusion

Met. The two UDP trackers listen, and the log is the one of before.

## Test Evidence

These are results of automated tests, kept here because they show that the new tests guard the rule. They are not manual verification.

**The process test fails without the change.** `TORRUST_TRACKER_BINARY` pointed `cargo test --test cli-configuration private_tracker` at the **before** binary:

```text
tracker should exit rather than run without its UDP tracker: "invalid-source tracker child did not exit within 10s; force-killed and reaped with signal: 9 (SIGKILL)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 36 filtered out; finished in 10.01s
```

**One mutation for each clause of the rule**, in `Configuration::validate_udp_trackers_run_only_in_public_mode`. Each compiled, was run with `cargo test -p torrust-tracker-configuration --lib` (stable), and was undone (`cmp` with the saved file found no difference).

| Clause | Mutation | Tests that failed |
| --- | --- | --- |
| Only a private tracker is rejected | `core.private` not read | `it_should_accept_a_tracker_that_is_public_or_has_no_udp_trackers`, case `public_with_a_udp_tracker` |
| An empty list is no UDP tracker | `is_some()` instead of the emptiness check | the same test, case `private_with_an_empty_udp_trackers_list` |
| An absent key is no UDP tracker | an absent key also rejected | the same test, case `private_without_the_udp_trackers_key` |
| Private with UDP trackers is rejected | the result of the check ignored | `it_should_reject_a_private_tracker_with_udp_trackers`, both cases |

**Prose-first comparison.** For each new test, the Arrange, Act and Assert were stated in prose (for example: a private tracker with one UDP tracker; validate the configuration; the error of this rule) and compared with the code. The two values that decide the result, `private` and `udp_trackers`, are visible in each case, so no prose was kept.

**Removed test.** `it_should_not_start_udp_tracker_services_for_a_private_tracker` (`src/app.rs`) is gone with the branch it tested. `it_should_reject_a_private_tracker_with_udp_trackers` and the process test cover the new behavior.

## Failures and Follow-up

None.
