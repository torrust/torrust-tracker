---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md
last-updated-utc: "2026-12-30 12:08"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands or interactions actually performed against the artifact;
do not invent commands, output, logs, or results.

## Preserving Verification Artifacts

The full streams of each run are in the [`evidence/`](evidence/) subfolder.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-02 22:12
- Artifact under test: the release image built from `develop` at `2071d4617` (Merge
  torrust/torrust-tracker#3154), tagged `torrust-tracker-3125:before`, image id
  `sha256:1f1205b754a8…`.
- Operating system / environment: Linux 7.0.0-44-generic, Docker; the runtime image is
  `gcr.io/distroless/cc-debian13:debug`, so the entry script runs in BusyBox `sh`.
- Prerequisites and setup performed:
  `docker build --target release -t torrust-tracker-3125:before -f Containerfile .` (exit 0).

## Verification Processes

### V1 - Reproduce the trace on the release image (M1)

- Goal: see whether the container's standard error holds lines that are not JSON.
- Initial state: no container named `tracker-3125-v1`; the image above; default configuration of
  the image (no mounted configuration, so `tracker.container.no-persistence.toml`).
- Status: `DONE` — **Reproduced**.

#### Steps Performed

Run one at a time, each waiting for the previous one.

1. 22:12:49 `docker run -d --name tracker-3125-v1 -e USER_ID=$(id -u) torrust-tracker-3125:before`
2. Waited until `docker inspect -f '{{.State.Health.Status}}' tracker-3125-v1` printed `healthy`
   (22:12:54).
3. 22:12:54 `docker logs tracker-3125-v1 > evidence/v1-stdout.txt 2> evidence/v1-stderr.txt`
4. `docker stop tracker-3125-v1`, then `docker rm tracker-3125-v1` (22:12:54).
5. Counted the lines:

   ```sh
   wc -l < evidence/v1-stdout.txt
   wc -l < evidence/v1-stderr.txt
   jq -cR 'fromjson? | objects' evidence/v1-stderr.txt | wc -l
   grep -c '^+ ' evidence/v1-stderr.txt
   ```

#### Observed Result

```text
stdout_lines=0 stderr_lines=120 json=54 trace=66
```

The first lines of standard error ([full file](evidence/v1-stderr.txt)):

```text
+ '[' -z 1000 ]
+ adduser --disabled-password --shell /bin/sh --uid 1000 torrust
+ mkdir -p /etc/torrust/tracker/
+ chown -R 1000:1000 /var/lib/torrust /var/log/torrust /etc/torrust
+ chmod -R 2770 /var/lib/torrust /var/log/torrust /etc/torrust
```

Every line of standard error is either a JSON record or a trace line that starts with a plus sign and a space
(`grep -v '^{' | grep -v '^+ '` printed nothing).

#### Conclusion

The bug is reproduced: 66 of the 120 lines on standard error are the entry script's `set -x` trace,
before the tracker's 54 JSON records. Standard output is empty. The numbers match the ones #2766
recorded in its manual scenario M3.

### P1 - Probe for the decision: is the trace available on demand without `set -x`?

- Goal: before choosing an option, see whether an operator can still get the trace when the script
  has no `set -x`. This is not the fix: the image is the one of V1, with a copy of the script
  mounted over `/usr/local/bin/entry.sh`.
- Initial state: `entry.sh` = `grep -v '^set -x$' share/container/entry_script_sh`, mode `0555`, in a
  scratch folder (`$S`); image `torrust-tracker-3125:before`; run of 2026-12-28 11:27 UTC.
- Status: `DONE`

#### Steps Performed

One container at a time; each was read 5 seconds after its start and then removed.

1. `docker run -d --name t3125-a -e USER_ID=$(id -u) -v $S/entry.sh:/usr/local/bin/entry.sh:ro torrust-tracker-3125:before`
2. `docker logs t3125-a > t3125-a.out 2> t3125-a.err`, then `docker rm -f t3125-a`
3. `docker run -d --name t3125-ax -e USER_ID=$(id -u) -v $S/entry.sh:/usr/local/bin/entry.sh:ro --entrypoint /bin/sh torrust-tracker-3125:before -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker`
4. `docker logs t3125-ax > t3125-ax.out 2> t3125-ax.err`, then `docker rm -f t3125-ax`
5. The same counts as in V1.

#### Observed Result

```text
t3125-a stdout=0 stderr=50 json=50 trace=0
t3125-ax stdout=0 stderr=116 json=50 trace=66
```

Full streams: [without the trace](evidence/p1-no-trace-stderr.txt),
[under `sh -x`](evidence/p1-sh-x-stderr.txt). The 50 records, against 54 in V1, are a shorter wait
(5 seconds, not until healthy), not a difference in the script.

#### Conclusion

Without `set -x` the stream is only JSON, and running the script under `sh -x` through
`--entrypoint` gives the same 66 trace lines. The maintainer chose option A with this result.

### T1 - Regression test red (before the fix)

- Goal: see the maintained check fail against the broken artifact.
- Test boundary: `non_json_lines` in `src/console/ci/e2e/logs_parser.rs` (unit tests) and its
  assertion in `TrackerContainer`, which the e2e tests runner executes against the release image,
  the only way to run the entry script.
- Date (UTC): 2026-12-29. Artifact: the release image built from `develop` at `952f6141d`
  (Merge torrust/torrust-tracker#3383), with the check added to the runner and the entry script
  unchanged, tagged `torrust-tracker-3125:before`, image id `sha256:9ed5d5af0fd2…`.
- Toolchain: rustc 1.100.1, Docker 28.3.3.
- Status: `DONE`

The unit tests, run first against a stub that returned no line:

```text
test result: FAILED. 12 passed; 3 failed; 0 ignored; 0 measured; 238 filtered out
    it_should_find_the_lines_of_a_shell_trace
    it_should_not_accept_a_record_that_a_log_collector_prefixed_as_a_json_line
    it_should_not_accept_json_that_is_not_an_object_as_a_json_line
```

The e2e tests runner against the image:

```sh
docker build -f Containerfile --target release -t torrust-tracker-3125:before .
cargo run -p torrust-tracker-e2e-tools --bin e2e_tests_runner -- \
  --config-toml-path ./share/default/config/tracker.e2e.container.sqlite3.toml \
  --tracker-image torrust-tracker-3125:before --skip-build
```

It exited `101` ([full message](evidence/t1-e2e-red.txt)):

```text
The container wrote 80 lines on stderr that are not JSON objects:
+ '[' -z 1000 ]
+ adduser --disabled-password --shell /bin/sh --uid 1000 torrust
+ mkdir -p /etc/torrust/tracker/
```

The count differs from the 66 of V1 because the runner starts the container with its own
configuration and environment.

### T3 - Regression test green (after the fix)

- Date (UTC): 2026-12-29. Artifact: the release image built from the code of
  `fix(container): [#3125] stop the entry script writing a shell trace on stderr`, tagged
  `torrust-tracker-3125:after`, image id `sha256:96805307949e…`.
- Status: `DONE`

The command of T1 with `--tracker-image torrust-tracker-3125:after` exited `0`. The unit tests of
`console::ci::e2e` passed (41 passed, 0 failed).

### V2 - Recheck the reproduction on the fixed image (M2)

- Initial state: as V1, with the image above and no container named `tracker-3125-v2`.
- Date (UTC): 2026-12-29 11:00. Status: `DONE`

#### Steps Performed

The steps of V1: `docker run -d -e USER_ID=$(id -u)`, wait until healthy, `docker logs` with the
streams split, `docker stop`, `docker rm`, the same counts.

#### Observed Result

```text
stdout_lines=0 stderr_lines=54 json=54 trace=0
```

Full [standard error](evidence/v2-stderr.txt); standard output was empty.

#### Conclusion

The bug is gone: the 66 trace lines of V1 are not written, and every line on standard error is a JSON
record.

### V3 - The trace on demand on the fixed image (M3)

- Date (UTC): 2026-12-29 11:28, on the final image (both fixes, `sha256:efff4f226d5c…`). Status: `DONE`

#### Steps Performed

1. `docker run -d --name tracker-3125-v3 -e USER_ID=$(id -u) --entrypoint /bin/sh torrust-tracker-3125:after -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker`
2. After 6 seconds, `docker logs tracker-3125-v3` with the streams split, then `docker rm -f`.

#### Observed Result

```text
stdout_lines=0 stderr_lines=121 json=54 trace=67
```

Full [standard error](evidence/v3-stderr.txt): the trace first, then the tracker's records.

#### Conclusion

The documented command gives the trace that the image wrote before the fix, plus one line for the new
`id torrust` check.

### T5 - A restarted container (found by the task review)

- Goal: a container that starts again must also write only JSON on standard error.
- Finding (task review round 1): `adduser` runs again on the file system of the first start and
  writes `adduser: user 'torrust' in use`.
- Date (UTC): 2026-12-29. Status: `DONE`

Red: the e2e tests runner, extended to restart the container, against the image with only the
`set -x` fix (`sha256:96805307949e…`). It exited `101`
([message](evidence/t5-e2e-restart-red.txt)):

```text
The container wrote 1 lines on stderr that are not JSON objects:
adduser: user 'torrust' in use
```

Green: the same command against the image built with
`fix(container): [#3125] do not add the torrust user again when the container restarts`
(`sha256:efff4f226d5c…`) exited `0`.

### V4 - Restart on the fixed image (M4)

- Date (UTC): 2026-12-29 11:21, image `sha256:efff4f226d5c…`. Status: `DONE`

#### Steps Performed

1. `docker run -d --name tracker-3125-v4 -e USER_ID=$(id -u) torrust-tracker-3125:after`
2. Waited until healthy, `docker restart tracker-3125-v4`, waited until healthy.
3. `docker logs tracker-3125-v4` with the streams split, then `docker rm -f`.

#### Observed Result

```text
stdout_lines=0 stderr_lines=164 json=164
```

Full [standard error](evidence/v4-stderr.txt), both starts.

#### Conclusion

A restarted container writes only JSON records.

## Failures and Follow-up

Task review round 1 failed AC1 and AC4 on the restart line; T5 fixes it. The review also noted plain
`chown:` and `chmod:` lines with a read-only mounted `tracker.toml`. That is not the default
configuration and belongs to the separate work on the entry script's own output.
