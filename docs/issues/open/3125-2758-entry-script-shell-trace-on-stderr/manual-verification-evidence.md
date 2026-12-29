---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md
last-updated-utc: "2026-12-28 11:37"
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

## Failures and Follow-up

None yet.
