---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md
last-updated-utc: "2026-12-14 09:43"
---

# Manual Verification Evidence

## Purpose

Real verification of the calendar-based MSRV floor on the implementation branch: the workspace
compiles on the floor, Cargo refuses a toolchain below it, the raise moves no dependency, the CI
job reads exactly one value, and no live prose states another floor. Nothing here is simulated;
the output is captured from the commands.

## Preserving Verification Artifacts

The captured output is in [`evidence/`](evidence/). In the stored output the repository path is
replaced with `<repo>` and the home directory with `<home>`. In the V1 output the line that
identified the commit under test by its id is replaced by the commit subject, because a branch
commit id does not survive a rebase. The rest is verbatim.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11. The dry runs of V3 ran at about 14:00, around the edit of
  the pin; V1, V2, the rest of V3 and V4 ran at 14:10 to 14:11 on the finished branch (the first
  line of the V1 output is its `date -u`).
- Artifact under test: the implementation branch after the commit
  `docs: [#2183] document when and how the MSRV floor is recomputed`, with a clean working tree.
- Toolchains: `rustc 1.98.1 (48a229cea 2026-09-01)` for the floor and
  `rustc 1.97.1 (8bab26f4f 2026-07-14)` for the release below it, both installed with
  `rustup toolchain install <version> --profile minimal`. The default toolchain is
  `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system: Linux 7.0.0-44-generic.
- Setup: each check used its own target directory, removed before the run
  (`.tmp/target-msrv-1.98`, `.tmp/target-msrv-1.97`), and `RUSTC_WRAPPER` was set to empty, so no
  compiler cache and no artifact of another toolchain took part.

## Verification Processes

### V1 - The workspace compiles on the floor (M1)

- Goal: the promise of `rust-version = "1.98"` holds for the committed `Cargo.lock`.
- Initial state: `.tmp/target-msrv-1.98` did not exist (the `ls` in the output fails).
- Status: `DONE`

#### Steps Performed

1. `rm -rf .tmp/target-msrv-1.98`
2. `CARGO_TARGET_DIR=.tmp/target-msrv-1.98 RUSTC_WRAPPER= cargo +1.98 check --locked --workspace --all-targets --all-features`

#### Observed Result

Full output: [`evidence/m1-check-on-floor-1.98.txt`](evidence/m1-check-on-floor-1.98.txt)
(507 lines). Its first and last lines:

```text
$ date -u
2026-12-11 14:10:53 UTC
$ rustc +1.98 --version
rustc 1.98.1 (48a229cea 2026-09-01)
$ git log -1 --format=%s
docs: [#2183] document when and how the MSRV floor is recomputed
$ ls .tmp/target-msrv-1.98
ls: cannot access '.tmp/target-msrv-1.98': No such file or directory
$ CARGO_TARGET_DIR=.tmp/target-msrv-1.98 RUSTC_WRAPPER= cargo +1.98 check --locked --workspace --all-targets --all-features
  ...
    Finished `dev` profile [optimized + debuginfo] target(s) in 24.62s
exit code: 0
wall time: 25 s
```

#### Conclusion

The check exits `0` on the floor toolchain from an empty target directory. The expected result of
M1 is met.

### V2 - Cargo enforces the pin (M2)

- Goal: a toolchain one minor release below the pin is refused by Cargo itself.
- Initial state: `.tmp/target-msrv-1.97` did not exist.
- Status: `DONE`

#### Steps Performed

1. `rm -rf .tmp/target-msrv-1.97`
2. `CARGO_TARGET_DIR=.tmp/target-msrv-1.97 RUSTC_WRAPPER= cargo +1.97 check --locked --workspace --all-targets --all-features`

#### Observed Result

Full output: [`evidence/m2-check-below-floor-1.97.txt`](evidence/m2-check-below-floor-1.97.txt).
Its first and last lines:

```text
$ rustc +1.97 --version
rustc 1.97.1 (8bab26f4f 2026-07-14)
$ CARGO_TARGET_DIR=.tmp/target-msrv-1.97 RUSTC_WRAPPER= cargo +1.97 check --locked --workspace --all-targets --all-features
error: rustc 1.97.1 is not supported by the following packages:
  agent-reply-validator@0.1.0 requires rustc 1.98
  agent-reply-validator@0.1.0 requires rustc 1.98
  ...

exit code: 101
```

#### Conclusion

Cargo stops before compiling and names the packages that require rustc 1.98. The expected result
of M2 is met.

### V3 - The raise moves no dependency, and the job reads one value (M3, M4)

- Goal: the lockfile is unchanged by the raise, and the extraction command of the `msrv` job
  prints exactly the pin.
- Initial state: the branch with the pin at `1.98`.
- Status: `DONE`

#### Steps Performed

1. Before the raise, with the pin at `1.88`: `cargo update --dry-run`.
2. After editing `rust-version`: `cargo metadata --format-version 1 --locked` (exit `0`), then
   `git diff --exit-code Cargo.lock` (exit `0`), then `cargo update --dry-run` and
   `cargo update --dry-run --ignore-rust-version`.
3. On the finished branch: the extraction command of the job, and
   `git diff --exit-code torrust/develop -- Cargo.lock`.

#### Observed Result

```text
$ sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml
1.98
$ git diff --exit-code torrust/develop -- Cargo.lock; echo $?
0
```

The dry runs are stored whole:
[`evidence/cargo-update-dry-run-floor-1.88.txt`](evidence/cargo-update-dry-run-floor-1.88.txt),
[`evidence/cargo-update-dry-run-floor-1.98.txt`](evidence/cargo-update-dry-run-floor-1.98.txt) and
[`evidence/cargo-update-dry-run-ignore-rust-version.txt`](evidence/cargo-update-dry-run-ignore-rust-version.txt).
With the floor at `1.88` Cargo would lock 14 packages; at `1.98` it would lock 18: the same ones
plus `uuid` 1.26.1 to 1.29.3 and the new `parking_lot` 0.13.0, `lock_api` 0.5.0 and
`parking_lot_core` 0.10.0. The output at `1.98` and the output with `--ignore-rust-version` differ
only in their `Locking` line.

#### Conclusion

`Cargo.lock` is the same as on `develop`, nothing was advanced by this issue, and the floor at
`1.98` holds no dependency back. The extraction command prints one line, `1.98`. The expected
results of M3 and M4 are met.

### V4 - The prose and the manifest agree (M5)

- Goal: no live statement gives a floor other than the manifest's.
- Initial state: the finished branch.
- Status: `DONE`

#### Steps Performed

1. `git grep -n -i -e msrv -e rust-version -- . ':!docs/issues/closed'`, stored (lines cut at 260
   characters) in [`evidence/m5-msrv-sweep.txt`](evidence/m5-msrv-sweep.txt), and every hit read.

#### Observed Result

219 hits when the sweep ran, before this document and the retrospective were added. By kind:

- The root manifest pin and the `rust-version.workspace = true` inheritance line of each of the
  37 manifests.
- This issue folder, the new ADR and its index row, the `msrv` job, and the documents this issue
  changed (`AGENTS.md`, the four skills, the two release processes, the dependency-update PR
  template, the EPIC of issue 1669 and the PGO draft): they state `1.98`, the rule, or point at
  the manifest.
- Historical records, left as written: the review audits under `docs/pr-reviews/`, the evidence
  of ADR `20261021190318` ("on the workspace MSRV (cargo 1.88.0)") and of the I2P discussion
  ("MSRV 1.88"), which say what the floor was when they were written.
- The `derive_more::Constructor` comments and `#[allow]` reasons that call the locked
  `derive_more` release "MSRV-compatible", in `primitives`, `http-protocol`, `axum-http-server`,
  `axum-rest-api-server` and `udp-server`: 24 lines (the specification counted 26 when it was last
  verified), the category the specification expects.
- The `MSRV` entry in `project-words.txt` and the evidence path in `cspell.json`.

#### Conclusion

No remaining hit states a current floor other than `1.98`. The expected result of M5 is met.

### V5 - The `msrv` job passes on GitHub (AC4)

- Goal: the job added to `testing.yaml` reads the floor from the manifest, installs that toolchain and
  passes on the pull request, which V1 shows only for a local run.
- Initial state: pull request 3226 at its last head, `ec5127d90`, which `develop` now contains.
- Status: `DONE`

#### Steps Performed

1. Read the result of the `Testing` workflow run of that head and of its `MSRV` job with
   `gh api repos/torrust/torrust-tracker/actions/runs/48845110602/jobs`.
2. Read the job log with `gh api repos/torrust/torrust-tracker/actions/jobs/150198450785/logs` and
   selected the lines that show what the job read, installed and ran.

#### Observed Result

Stored in [`evidence/ci-msrv-job-pr-3226.txt`](evidence/ci-msrv-job-pr-3226.txt); the job is
<https://github.com/torrust/torrust-tracker/actions/runs/48845110602/job/150198450785>. The lines
that matter:

```text
job: MSRV, id 150198450785, conclusion success
started_at 2026-12-11T18:39:14Z, completed_at 2026-12-11T18:42:28Z
  step  3 success  Read MSRV from Cargo.toml
  step  4 success  Setup Toolchain
  step  7 success  Check Workspace on MSRV
  1.98-x86_64-unknown-linux-gnu installed - rustc 1.98.1 (48a229cea 2026-09-01)
  cargo check --locked --workspace --all-targets --all-features
  Finished `dev` profile [optimized + debuginfo] target(s) in 2m 52s
```

The job ran on the merge that GitHub builds of the head with `develop` as it was then, as line 132
of the job log (1507 lines), written by the checkout step, shows. An earlier run of the same job, on the head the pull request had before it was rebased onto `develop`
(<https://github.com/torrust/torrust-tracker/actions/runs/48829660424/job/150152599954>), also
concluded `success`. Whether it was the first run of the job on GitHub was not checked. The run on `develop` for the
merge commit of the pull request had not started when this was written (job 150319716198, queued).

#### Conclusion

The job extracted `1.98` from `Cargo.toml` (the log of the toolchain action shows `toolchain: 1.98` nine times; the evidence file keeps three of those lines), installed
exactly rustc 1.98.1, and the check with the committed `Cargo.lock` finished without error. The
expected result of AC4 is met on GitHub, not only locally.
