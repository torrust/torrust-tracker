---
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/3460-rust-container-entry-point/EPIC.md
    - share/container/entry_script_sh
    - Containerfile
---

# Prototype Evidence - Entry Script Records

Experiments run while drafting the specification, from 2026-12-28 to 2026-12-30. They back the
claims of [EPIC.md](EPIC.md) and of [decision-record.md](decision-record.md); they are not the
manual verification of the implementation.

## Environment

- Image: `torrust-tracker-3125:before`, a release image built from `develop` on 2026-12-02
  (`sha256:1f1205b754a8…`). `share/container/entry_script_sh` has not changed since 2026-08-31
  (`9be7ae082`), so the script in the image is the one on `develop` at `9a465b3b3`.
- Docker on Linux. Every `docker run` uses `--rm`. `$IMG` is the image and `$S` a scratch folder.
- A modified script is mounted over the image's with `-v <file>:/usr/local/bin/entry.sh:ro`.
- Lines are checked on the host with Python's `json.loads` after a strict UTF-8 decode.

## E1 - What the script has in the image

```console
$ docker run --rm --entrypoint /bin/sh $IMG -c 'busybox | head -1; for t in printf date sed tr awk od stat jq python3 iconv; do command -v $t || echo "$t: MISSING"; done'
BusyBox v1.37.0 (2024-09-26 21:31:42 UTC) multi-call binary.
printf
/busybox/date
/busybox/sed
/busybox/tr
/busybox/awk
/busybox/od
/busybox/stat
jq: MISSING
python3: MISSING
iconv: MISSING
```

`printf` is a shell builtin. There is no JSON tool and no tool that validates or converts UTF-8.

## E2 - Time sources

```console
$ docker run --rm --entrypoint /bin/sh $IMG -c 'date -u +%Y-%m-%dT%H:%M:%S.%NZ; date -u +%s.%N; date -u -Ins; date -u +%Y-%m-%dT%H:%M:%S.000000Z'
2026-12-28T18:25:34.
1798482334.
2026-12-28T18:25:34,000000000+00:00
2026-12-28T18:25:34.000000Z
$ docker run --rm --entrypoint /bin/sh $IMG -c ': > /tmp/.ts; stat -c %y /tmp/.ts'
2026-12-28 18:25:46.641099213 +0000
```

- BusyBox `date` has no sub-second value: `%N` prints nothing (and the text after it is lost), and
  `-Ins` prints nine zeros.
- The modification time of a file just written has nine sub-second digits. In the prototype (E5) the
  values of successive records end in the same three digits (`.059107`, `.064107`, `.077107`): the
  kernel stamps files with a coarse clock, so the real precision is about one millisecond.

## E3 - What the script does today on each failure

Unmodified image. `stdout` and `stderr` are the two streams of `docker run`; the `+` trace lines of
`set -x` (issue #3125) are left out of the `stderr` column.

| Run | Exit | stdout | stderr without the trace |
| --- | ---- | ------ | ------------------------ |
| `-e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=oracle` | 1 | `Error: Unsupported Database Type: "oracle".` and `Please Note: Supported Database Types: "sqlite3", "mysql", "postgresql".` | nothing |
| `-e RUNTIME=foo` | 1 | `ERROR: running in unknown mode: "foo"` | nothing |
| `-e USER_ID=abc` | 1 | nothing | `adduser: invalid number 'abc'`, `chown: unknown user/group abc:abc`, `install: unknown user torrust`, `/usr/local/bin/entry.sh: cd: line 90: can't cd to /home/torrust: No such file or directory` |
| `-e USER_ID=` | 1 | nothing | `sh: out of range`, `adduser: invalid number ''`, `chown: unknown group`, `install: unknown user torrust`, the same `cd` line |
| `-e USER_ID=500 … --help` | 0 | nothing | the tracker's `help` record (the `USER_ID` check did not reject `500`; issue #3387) |

So:

- The two error messages that can be reached are plain text on **standard output**. A collector that
  reads the JSON stream on standard error gets nothing about the failure.
- The third message (`ERROR: USER_ID is not set, or less than 1000`) was never written in these runs
  (issue #3387).
- The script has no `set -e`: after a tool fails it continues. A wrong `USER_ID` produces four raw
  lines from four tools and the exit code comes from the last `cd … || exit 1`.
- One raw line comes from the shell itself (`sh: out of range`, from the `[ … -lt 1000 ]` test), not
  from a tool the script calls.

## E4 - Escaping a value for a JSON string in BusyBox

Four candidates, each fed the same values through an environment variable or, for bytes that
`docker run -e` does not pass unchanged, built inside the container with `printf`:

```sh
# A: backslash and quote only (the first prototype).
esc_a() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'; }
# B: A, lines joined with \n, every other control byte becomes a space.
esc_b() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | sed ':a;N;$!ba;s/\n/\\n/g' | tr '\000-\037\177' ' '; }
# C: awk writes \\, \", \n, \t, \r and \u00XX for the other control bytes.
esc_c() { printf '%s' "$1" | awk 'BEGIN { for (i = 1; i < 32; i++) ctl[sprintf("%c", i)] = sprintf("\\u%04x", i); ctl["\t"] = "\\t"; ctl["\r"] = "\\r"; ctl["\\"] = "\\\\"; ctl["\""] = "\\\"" }
  { out = ""; for (i = 1; i <= length($0); i++) { c = substr($0, i, 1); out = out ((c in ctl) ? ctl[c] : c) }
    printf "%s%s", (NR > 1 ? "\\n" : ""), out }'; }
# D: B, then every byte outside printable ASCII becomes a question mark.
esc_d() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | sed ':a;N;$!ba;s/\n/\\n/g' | tr -c '\040-\176' '?'; }
```

Result of `printf '{"message":"%s"}\n' "$(esc_x "$V")"`, parsed on the host (`ok` shows the value read back):

| Value | A | B | C | D |
| ----- | - | - | - | - |
| `oracle` | ok | ok | ok | ok |
| `a"b\c\\` | ok | ok | ok | ok |
| two lines (a line feed) | **not JSON** (two lines, neither parses) | ok, `two\nlines` | ok | ok |
| a tab | **not JSON** | ok, a space | ok, `\t` | ok, `?` |
| `0x01` and an ANSI escape (`0x1b[31m`) | **not JSON** | ok, spaces | ok, `\u0001`, `\u001b` | ok, `?` |
| a carriage return | **not JSON** | ok, a space | ok, `\r` | ok, `?` |
| `ñ €` (valid UTF-8) | ok | ok | ok | ok, but `??` and `???` |
| `bad`, the byte `0xff`, `utf8` (invalid UTF-8) | not tested | **not valid UTF-8** | **not valid UTF-8** | ok, `bad?utf8` |
| `%s %d $(id)` and an `id` in backticks | ok, unchanged | ok | ok | ok |
| empty | ok | ok | ok | ok |
| ends in a backslash | ok | ok | ok | ok |

Notes:

- The value is always an argument of `printf '%s'`, never part of the format and never evaluated, so
  `%s` and `$(id)` come out as text.
- `docker run -e` with that value delivered the replacement character (U+FFFD) instead of the byte,
  so the invalid byte was produced inside the container. Other ways of setting the environment, and
  the output of a tool, can carry any byte.
- The first version of C used the `awk` substitution function for the backslash and the quote and was wrong twice (`a"b` came
  out unescaped, and `a\b` was read back as `a` followed by a backspace). The table shows the
  corrected version. It is recorded here because it shows how easy this code is to get wrong.

## E5 - Prototype of the whole script

The image's script with `set -x` replaced by this block, the three `echo … exit 1` blocks replaced
by `fail 2 "…"`, `adduser`, `mkdir`, `chown`, `chmod` and `install` run through `step`, and three
`info` lines added. This is one possible shell design, written to measure it; the specification does
not prescribe it.

```sh
TARGET="ENTRYPOINT"
json_escape() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g' | sed ':a;N;$!ba;s/\n/\\n/g' | tr -c '\040-\176' '?'; }
# UTC time with microseconds, read from the modification time of a file.
now() { : > /tmp/.entry-ts; stat -c %y /tmp/.entry-ts | sed 's/^\(.*\) \(.*\)\.\(......\).*$/\1T\2.\3Z/'; }
# record LEVEL KIND MESSAGE [KEY VALUE]...   (a value of digits only is a number)
record() {
    level=$1; kind=$2; message=$3; shift 3; fields=""
    while [ "$#" -ge 2 ]; do
        case "$2" in
            ''|*[!0-9]*) fields="$fields,\"$1\":\"$(json_escape "$2")\"" ;;
            *) fields="$fields,\"$1\":$2" ;;
        esac
        shift 2
    done
    printf '{"timestamp":"%s","level":"%s","kind":"%s","target":"%s","message":"%s"%s}\n' \
        "$(now)" "$level" "$kind" "$TARGET" "$(json_escape "$message")" "$fields" >&2
}
info() { record INFO log "$@"; }
fail() { code=$1; shift; record ERROR startup_failure "Container entry script failed" error "$1" exit_code "$code"; exit "$code"; }
# step COMMAND...: run a tool; when it fails, its output becomes the error of a failure record.
step() { if ! output=$("$@" 2>&1); then fail 1 "$1 failed: $output"; fi; }
```

Runs (`-v $S/entry-proto.sh:/usr/local/bin/entry.sh:ro`); standard output was empty in all of them:

```console
$ docker run --rm -v … $IMG /usr/bin/torrust-tracker --help        # exit 0, 4 stderr lines, all JSON
{"timestamp":"2026-12-28T18:27:14.059107Z","level":"INFO","kind":"log","target":"ENTRYPOINT","message":"Created the runtime user","user":"torrust","user_id":1000}
{"timestamp":"2026-12-28T18:27:14.064107Z","level":"INFO","kind":"log","target":"ENTRYPOINT","message":"Installed the default configuration","source":"/usr/share/torrust/default/config/tracker.container.no-persistence.toml","path":"/etc/torrust/tracker/tracker.toml"}
{"timestamp":"2026-12-28T18:27:14.077107Z","level":"INFO","kind":"log","target":"ENTRYPOINT","message":"Starting the command as the runtime user","user":"torrust","command":"/usr/bin/torrust-tracker --help"}
(then the tracker's `help` record)

$ docker run --rm -v … -e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER='ora"cle\' $IMG /usr/bin/torrust-tracker   # exit 2
{"timestamp":"2026-12-28T18:27:14.564642Z","level":"INFO","kind":"log","target":"ENTRYPOINT","message":"Created the runtime user","user":"torrust","user_id":1000}
{"timestamp":"2026-12-28T18:27:14.572107Z","level":"ERROR","kind":"startup_failure","target":"ENTRYPOINT","message":"Container entry script failed","error":"Unsupported database driver in TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER: \"ora\"cle\\\". Supported: sqlite3, mysql, postgresql","exit_code":2}

$ docker run --rm -v … -e RUNTIME="$(printf 'f\too\nbar')" $IMG /usr/bin/torrust-tracker   # exit 2, last line:
{"timestamp":"2026-12-28T18:27:14.807107Z","level":"ERROR","kind":"startup_failure","target":"ENTRYPOINT","message":"Container entry script failed","error":"Unknown RUNTIME: \"f?oo\nbar\"","exit_code":2}

$ docker run --rm -v … -e USER_ID=abc $IMG /usr/bin/torrust-tracker   # exit 1, one line
{"timestamp":"2026-12-28T18:27:15.040107Z","level":"ERROR","kind":"startup_failure","target":"ENTRYPOINT","message":"Container entry script failed","error":"adduser failed: adduser: invalid number 'abc'","exit_code":1}

$ docker run --rm -v … -e USER_ID= $IMG /usr/bin/torrust-tracker      # exit 1, two lines, the first is not JSON
sh: out of range
{"timestamp":"2026-12-28T18:27:15.275107Z","level":"ERROR","kind":"startup_failure","target":"ENTRYPOINT","message":"Container entry script failed","error":"adduser failed: adduser: invalid number ''","exit_code":1}

$ timeout --foreground -s INT 6 docker run --rm -v … $IMG              # the default command, stopped after 6 s
113 stderr lines, all JSON: 3 with target ENTRYPOINT, then 110 from the tracker. stdout empty.
```

What this shows:

- The records of the script and of the tracker can share one stream and one shape, and a filter on
  `target` separates them.
- Wrapping each tool call turns a tool's error text into the `error` of one record, and stops the
  script at the first failure (today it continues).
- Wrapping each tool call does not catch what the shell itself writes (`sh: out of range`).
- The debugging command that issue #3125 documents still works with the prototype:
  `docker run --rm --entrypoint /bin/sh -v … $IMG -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker --help`
  exited `0` and wrote 175 trace lines and the same 4 JSON records on standard error, nothing else,
  and nothing on standard output. The functions add many trace lines (175 instead of the 66 of the
  script today).

## E6 - Capturing the whole script's standard error

A way to catch every raw line, the shell's included: keep the real standard error on file
descriptor 3, send descriptor 2 to a file, and turn the file into records when the script ends or
just before it hands over.

```sh
exec 3>&2 2>/tmp/.entry-stderr
flush() { while IFS= read -r line; do printf '{"level":"WARN","target":"ENTRYPOINT","message":"%s"}\n' "$(printf '%s' "$line" | sed 's/\\/\\\\/g; s/"/\\"/g' | tr -c '\040-\176' '?')" >&3; done < /tmp/.entry-stderr; : > /tmp/.entry-stderr; }
trap flush EXIT
[ -z "$USER_ID" ] && [ "$USER_ID" -lt 1000 ]
adduser --disabled-password --shell /bin/sh --uid "$USER_ID" torrust
chown nobody-here /tmp
if [ "$1" = fail ]; then exit 1; fi
flush; trap - EXIT; exec 2>&3 3>&-
exec sh -c 'echo "{\"from\":\"the command, on the real stderr\"}" >&2'
```

```console
$ docker run --rm --entrypoint /bin/sh -e USER_ID= -v $S/wrap-all.sh:/w.sh:ro $IMG /w.sh fail   # exit 1
{"level":"WARN","target":"ENTRYPOINT","message":"sh: out of range"}
{"level":"WARN","target":"ENTRYPOINT","message":"adduser: invalid number ''"}
{"level":"WARN","target":"ENTRYPOINT","message":"chown: unknown user nobody-here"}
$ docker run --rm --entrypoint /bin/sh -e USER_ID= -v $S/wrap-all.sh:/w.sh:ro $IMG /w.sh ok     # exit 0
(the same three lines, then)
{"from":"the command, on the real stderr"}
```

It works on the exit path and on the hand-over path, and the command that follows gets the real
standard error back. The lines appear only at the flush, not when they are written, and they are
lost if the shell is killed before it.

## E7 - A configuration mounted read-only

Run on 2026-12-29 with Docker 28.3.3, on `torrust-tracker-3125:before`
(`sha256:9ed5d5af0fd2...`, the script of `develop`) and on `torrust-tracker-3125:after`
(`sha256:efff4f226d5c...`, the script of the #3125 branch). `tracker.toml` is a copy of
`share/default/config/tracker.container.sqlite3.toml`. Trace lines are left out.

```console
$ docker run --rm -v $S/ro/tracker.toml:/etc/torrust/tracker/tracker.toml:ro $IMG /usr/bin/torrust-tracker --help   # exit 0
chown: /etc/torrust/tracker/tracker.toml: Read-only file system
chmod: /etc/torrust/tracker/tracker.toml: Read-only file system
(then the tracker's one JSON record of kind help)
```

The result is the same on both images: two plain-text lines, standard output empty, exit `0`. The
failed steps do not stop the start.

## E8 - A restarted container

The same day and images. The container is created without `--rm`, then started again.

```console
$ docker run --name $N $IMG /usr/bin/torrust-tracker --help   # exit 0
$ docker start -a $N                                          # exit 0
adduser: user 'torrust' in use                                # only on the image "before"
(then the tracker's one JSON record)
```

On the image of the #3125 branch the second start writes no plain-text line.

### The tracker reads the read-only file

Run on 2026-12-30 on `torrust-tracker:release` (`sha256:e25b4c47a38d...`), because the two images
above no longer existed. The same mount, with the default command, for six seconds.

The two plain-text lines of `chown` and `chmod` appeared again. After them came 16 JSON records:
the tracker loaded the configuration and went on to set up its database. This run then ended with
a `startup_failure` record about the SQLite database, because the test had no database folder; that
failure is not related to the read-only file and was not investigated.
