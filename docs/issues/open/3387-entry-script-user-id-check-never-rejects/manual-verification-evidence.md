---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3387-entry-script-user-id-check-never-rejects/ISSUE.md
last-updated-utc: "2026-12-28 12:24"
---

# Manual Verification Evidence

## Purpose

Record the reproduction of the bug before the fix. The final like-for-like recheck is added to
this file when the fix is implemented.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28, 11:35 to 11:38.
- Artifact under test: the release image built with
  `docker build --target release -t torrust-tracker-3125:before -f Containerfile .` from `develop`
  at `2071d4617` (image id `sha256:1f1205b754a8`, created 2026-12-02). The entry script inside the
  image was compared with `share/container/entry_script_sh` on `develop` at `bd4d189bf`:
  `docker run --rm --entrypoint /busybox/sh torrust-tracker-3125:before -c 'cat /usr/local/bin/entry.sh' | diff - share/container/entry_script_sh`
  printed nothing and exited 0, so the image runs the current script.
- Operating system / environment: Linux 7.0.0-56-generic, Docker Engine 28.3.3. Inside the image:
  BusyBox v1.37.0 `sh`, `adduser`, `chown` (runtime base `gcr.io/distroless/cc-debian13:debug`).
  The image sets `USER_ID=1000` and runs the entry script as root (`Config.User` is empty).
- Prerequisites and setup performed: none. No ports were published and, except in V7, no volume
  was mounted. Each case used its own container, started after the previous one was removed.

## How the Cases Were Run

Cases V1 to V6 and V8 were run with the disposable script [`evidence/repro.sh`](evidence/repro.sh),
one call per case, for example `./repro.sh 999 -e USER_ID=999`. For each case the script:

1. starts a detached container with `docker run -d --name uidbug-<case> <args> <image>`;
2. waits 6 seconds;
3. records the container state and exit code, the first lines of stdout and of stderr, and, when
   the container is still running, `/proc/1/status`, `ps`, the `torrust` line of `/etc/passwd`
   and the ownership of the storage directory and the installed configuration file;
4. removes the container and its anonymous volumes.

The copy of the script in this folder differs from the one that ran in two ways. Double quotes
were added around `$out` and `$IMG`, which the repository's shell linter requires; neither value
contains a space, so the commands are the same. And it now creates its output directory `ev/`
itself (`mkdir -p ev || exit 1`): for the recorded runs that directory was created by hand before
the first case. Run the script from a directory where it may create `ev/`.

The raw output of each case is in [`evidence/`](evidence/). The script records stderr with the
shell trace lines of the helper functions (`clean`, `to_lc`, `cmp_lc`, `echo`, `tr`) filtered out
and cut to the first 14 lines; the control case was recorded before that filter was added and
keeps the first 40 unfiltered lines. For the cases that exit, the last lines of the unfiltered
stderr were captured in a second run of the same command and are in the `*-tail.txt` files.

stdout was empty in every case: the entry script prints only on stderr, and the tracker had not
logged anything on stdout in the first 6 seconds.

## Summary

| Case | `USER_ID`         | Guard rejected it? | What the script did                                                                                                          | Exit code   | Tracker process |
| ---- | ----------------- | ------------------ | ---------------------------------------------------------------------------------------------------------------------------- | ----------- | --------------- |
| V1   | `1000` (control)  | No (correct)       | Created `torrust` with uid 1000 and started the tracker.                                                                     | 0 (running) | uid 1000        |
| V2   | `999`             | No (**wrong**)     | Created `torrust` with uid 999 and started the tracker.                                                                      | 0 (running) | uid 999         |
| V3   | `0`               | No (**wrong**)     | `adduser` failed (`uid '0' in use`), the script went on, chowned the storage to `0:0`, and exited at `cd /home/torrust`.     | 1           | never started   |
| V4   | empty             | No (**wrong**)     | `[` failed (`sh: out of range`), `adduser` failed, `chown` failed, the script went on and exited at `cd /home/torrust`.      | 1           | never started   |
| V5   | `abc`             | No (**wrong**)     | `adduser` failed (`invalid number 'abc'`), `chown` failed, the script went on and exited at `cd /home/torrust`.              | 1           | never started   |
| V6   | `-5`              | No (**wrong**)     | `adduser` failed (`invalid number '-5'`), `chown` printed its usage text, the script exited 1.                               | 1           | never started   |
| V8   | `65532`           | No (expected)      | `adduser` failed (`number 65532 is not in 0..60000 range`), the script went on and exited 1.                                 | 1           | never started   |

The error message `ERROR: USER_ID is not set, or less than 1000` was printed in no case.

**The tracker never ran as root.** With `USER_ID=0` the container exits with code 1 before the
tracker starts, because no `torrust` user and no `/home/torrust` exist. This is an accident of the
later commands, not the guard.

## Verification Processes

### V1 - Control: `USER_ID=1000`

- Goal: show the normal behavior.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh control-1000 -e USER_ID=1000`

#### Observed Result

Raw output: [`evidence/user-id-control-1000.txt`](evidence/user-id-control-1000.txt).

```text
status=running exit_code=0
+ '[' -z 1000 ]
+ adduser --disabled-password --shell /bin/sh --uid 1000 torrust
...
Name:   torrust-tracker
Uid:    1000    1000    1000    1000
Gid:    1000    1000    1000    1000
PID   USER     GROUP    COMMAND
    1 torrust  torrust  torrust-tracker
torrust:x:1000:1000:Linux User,,,:/home/torrust:/bin/sh
```

#### Conclusion

The tracker runs as uid 1000. The trace shows that only the first test of the guard (`-z`) is
evaluated: it is false, so `&&` skips the `-lt 1000` test.

### V2 - `USER_ID=999`

- Goal: check a value that the message says is rejected ("less than 1000").
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh 999 -e USER_ID=999`

#### Observed Result

Raw output: [`evidence/user-id-999.txt`](evidence/user-id-999.txt).

```text
status=running exit_code=0
+ '[' -z 999 ]
+ adduser --disabled-password --shell /bin/sh --uid 999 torrust
+ mkdir -p /etc/torrust/tracker/
+ chown -R 999:999 /var/lib/torrust /var/log/torrust /etc/torrust
...
Name:   torrust-tracker
Uid:    999     999     999     999
Gid:    999     999     999     999
PID   USER     GROUP    COMMAND
    1 torrust  torrust  torrust-tracker
torrust:x:999:999:Linux User,,,:/home/torrust:/bin/sh
```

#### Conclusion

Not rejected: the tracker runs as uid 999. The `-lt 1000` test is never evaluated.

### V3 - `USER_ID=0`

- Goal: check whether the tracker can be started as root.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh 0 -e USER_ID=0`
2. The same `docker run`, then `docker logs` filtered and cut to the last 9 lines.

#### Observed Result

Raw output: [`evidence/user-id-0.txt`](evidence/user-id-0.txt) and
[`evidence/user-id-0-tail.txt`](evidence/user-id-0-tail.txt).

```text
status=exited exit_code=1
+ '[' -z 0 ]
+ adduser --disabled-password --shell /bin/sh --uid 0 torrust
adduser: uid '0' in use
+ mkdir -p /etc/torrust/tracker/
+ chown -R 0:0 /var/lib/torrust /var/log/torrust /etc/torrust
+ chmod -R 2770 /var/lib/torrust /var/log/torrust /etc/torrust
...
+ cd /home/torrust
/usr/local/bin/entry.sh: cd: line 90: can't cd to /home/torrust: No such file or directory
+ exit 1
```

#### Conclusion

Not rejected by the guard. The tracker does not start, so it does not run as root. The operator
gets two unrelated error lines instead of the guard's message, and the storage directories were
already chowned to `0:0` (see V7 for the effect on a mounted directory).

### V4 - `USER_ID=` (empty)

- Goal: check the "not set" half of the message.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh empty -e USER_ID=`
2. The same `docker run`, then `docker logs` filtered and cut to the last 9 lines.
3. A variable that is really unset, which `docker run -e` cannot produce because the image sets
   it: `docker run -d --name uidbug-unset --entrypoint /bin/sh torrust-tracker-3125:before -c 'unset USER_ID; exec /usr/local/bin/entry.sh /usr/bin/torrust-tracker'`,
   then `docker inspect` and `docker logs ... | head -5`.

#### Observed Result

Raw output: [`evidence/user-id-empty.txt`](evidence/user-id-empty.txt) and
[`evidence/user-id-empty-tail.txt`](evidence/user-id-empty-tail.txt).

```text
status=exited exit_code=1
+ '[' -z  ]
+ '['  -lt 1000 ]
sh: out of range
+ adduser --disabled-password --shell /bin/sh --uid  torrust
adduser: invalid number ''
+ mkdir -p /etc/torrust/tracker/
+ chown -R : /var/lib/torrust /var/log/torrust /etc/torrust
chown: unknown group
+ chmod -R 2770 /var/lib/torrust /var/log/torrust /etc/torrust
...
+ cd /home/torrust
/usr/local/bin/entry.sh: cd: line 90: can't cd to /home/torrust: No such file or directory
+ exit 1
```

Step 3 (unset) printed the same first five lines and the container exited with code 1.

#### Conclusion

Not rejected. This is the only case where the second test runs: `[ "" -lt 1000 ]` is an error in
BusyBox `sh` (`sh: out of range`), which counts as false, so the `if` body is skipped.

### V5 - `USER_ID=abc` (not a number)

- Goal: check a value that is not a number.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh nonnumeric -e USER_ID=abc`
2. The same `docker run`, then `docker logs` filtered and cut to the last 9 lines.

#### Observed Result

Raw output: [`evidence/user-id-nonnumeric.txt`](evidence/user-id-nonnumeric.txt) and
[`evidence/user-id-nonnumeric-tail.txt`](evidence/user-id-nonnumeric-tail.txt).

```text
status=exited exit_code=1
+ '[' -z abc ]
+ adduser --disabled-password --shell /bin/sh --uid abc torrust
adduser: invalid number 'abc'
+ mkdir -p /etc/torrust/tracker/
+ chown -R abc:abc /var/lib/torrust /var/log/torrust /etc/torrust
chown: unknown user/group abc:abc
+ chmod -R 2770 /var/lib/torrust /var/log/torrust /etc/torrust
...
+ cd /home/torrust
/usr/local/bin/entry.sh: cd: line 90: can't cd to /home/torrust: No such file or directory
+ exit 1
```

#### Conclusion

Not rejected by the guard. The container exits with code 1 after several failed commands.

### V6 - `USER_ID=-5`

- Goal: check a negative number, which is "less than 1000".
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh negative -e USER_ID=-5`

#### Observed Result

Raw output: [`evidence/user-id-negative.txt`](evidence/user-id-negative.txt).

```text
status=exited exit_code=1
+ '[' -z -5 ]
+ adduser --disabled-password --shell /bin/sh --uid -5 torrust
adduser: invalid number '-5'
+ mkdir -p /etc/torrust/tracker/
+ chown -R -5:-5 /var/lib/torrust /var/log/torrust /etc/torrust
chown: unrecognized option: 5
BusyBox v1.37.0 (2024-09-26 21:31:42 UTC) multi-call binary.

Usage: chown [-RhLHPcvf]... USER[:[GRP]] FILE...
```

#### Conclusion

Not rejected by the guard. The value reaches `chown` as an option.

### V7 - Effect on a mounted directory when the value is invalid

- Goal: see what the script changes on the host before it fails.
- Initial state: for each value, a new host directory `vol-<value>` owned by uid 1000, mode
  `0775`, with one file `file` (mode `0664`).
- Status: `DONE`

#### Steps Performed

1. `docker run --name uidbug-vol-0 -e USER_ID=0 -v $PWD/vol-0:/var/lib/torrust/tracker torrust-tracker-3125:before`,
   then `ls -lnd vol-0 vol-0/file` on the host.
2. The same with `USER_ID=abc` and `vol-abc`.

#### Observed Result

```text
USER_ID=0 exit=1
ls: cannot open file '.../vol-0/file': Permission denied
drwxrws--- 2 0 0 60 Dec 28 11:37 .../vol-0
USER_ID=abc exit=1
drwxrws--- 2 1000 1000 60 Dec 28 11:37 .../vol-abc
-rwxrws--- 1 1000 1000  2 Dec 28 11:37 .../vol-abc/file
```

#### Conclusion

With `USER_ID=0` the host directory is left owned by `root:root` with mode `2770`, and the host
user can no longer read it; it had to be chowned back as root. With `USER_ID=abc` the owner is
unchanged but `chmod -R 2770` was still applied. A guard that rejects the value first would leave
the directory untouched. (That `chmod -R 2770` also marks regular files executable is the
script's normal behavior for a valid value too, and is not part of this bug.)

### V8 - `USER_ID=65532` (above the range BusyBox `adduser` accepts)

- Goal: find the upper limit of the values that work, for the design of the fix.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `./repro.sh inuse-65532 -e USER_ID=65532` (the case name was shortened to `65532` in the
   evidence file).

#### Observed Result

Raw output: [`evidence/user-id-65532.txt`](evidence/user-id-65532.txt).

```text
status=exited exit_code=1
+ '[' -z 65532 ]
+ adduser --disabled-password --shell /bin/sh --uid 65532 torrust
adduser: number 65532 is not in 0..60000 range
```

#### Conclusion

BusyBox `adduser` accepts only 0 to 60000. The message does not promise to reject this value, so
this is not the bug, but it fails in the same unclear way and the fix should decide what to do
with it.

### V9 - The ends of the valid range: `USER_ID=1` and `USER_ID=60000`

- Goal: confirm that both ends of the range chosen for the fix work today, so the regression
  cases R8 and R9 of the specification expect what the image does. Added on 2026-12-28 after a
  review finding on the specification pull request.
- Initial state: no container.
- Status: `DONE`

#### Steps Performed

1. `docker run --rm --name uidbug-end-1 -e USER_ID=1 torrust-tracker-3125:before id -u 2>/dev/null; echo "USER_ID=1 exit=$?"`
2. The same with `60000`.

#### Observed Result

```text
1
USER_ID=1 exit=0
60000
USER_ID=60000 exit=0
```

#### Conclusion

With both values the entry script creates the user and runs the given command (`id -u`) as that
uid. These runs did not start the tracker.

## Reproduction Outcome

**Reproduced.** The wrong outcome itself was observed on the release image: values the message
says are rejected (`999`, `0`, `-5`, empty) and a value that is not a number (`abc`) all pass the
guard, and the message is never printed.

## Failures and Follow-up

No process failed or was blocked. The test in V7 left `vol-0` owned by root on the host; it was
chowned back with a container run as root and removed. All `uidbug-*` containers were removed.
