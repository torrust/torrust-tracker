---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3419-ignore-udp-receive-error-probe-lock-file/ISSUE.md
last-updated-utc: "2026-12-30 12:24"
---

# Manual Verification Evidence

## Purpose

Record the reproduction of the bug, and later the recheck of the fix.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29 10:13
- Artifact under test: `develop` at `06679ecaa`
- Operating system / environment: Linux; rustc 1.100.1, cargo 1.100.1, cargo-machete 0.9.1
- Prerequisites and setup performed: clean working tree; the probe folder has no `Cargo.lock`

## Verification Processes

### V1 - Reproduction

- Goal: show that the pre-commit machete step creates the lock file.
- Initial state: `Cargo.lock` absent in the probe folder.
- Status: `DONE`

#### Steps Performed

1. `cargo machete --with-metadata` at the repository root (10:13:13 to 10:13:21 UTC, exit 0).
2. `git status --short`.

#### Observed Result

```text
?? docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.lock
```

#### Conclusion

Reproduced: the step created the untracked lock file. It was deleted afterwards.

### V2 - Recheck

- Goal: show that the same step leaves no untracked lock file once the ignore rule exists.
- Initial state: `develop` at `6b4ff7fe6` plus the patch that adds the probe folder's `.gitignore`; `Cargo.lock` absent in the probe folder.
- Status: `DONE`

#### Steps Performed

1. `cargo machete --with-metadata` at the repository root (11:55:27 to 11:55:32 UTC, exit 0; cargo 1.100.1, cargo-machete 0.9.1).
2. `ls` of the probe folder, `git status --short`, then `git check-ignore -v` on the probe's `Cargo.lock`.

#### Observed Result

```text
Cargo.lock  Cargo.toml  README.md  src
?? docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/.gitignore
docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/.gitignore:2:Cargo.lock    docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.lock
```

#### Conclusion

The lock file was written and `git status --short` did not list it; the only entry was the new `.gitignore`, not yet committed.

### V3 - Recheck with the fix committed

- Goal: repeat V2 with the ignore file committed, because the `git status --short` output of V2 still listed the new `.gitignore`, a file of the probe folder.
- Initial state: clean working tree at the commit "docs(issues): [#3419] record the fix pull request number", which contains the committed `.gitignore`; `git status --short` printed nothing; the probe's `Cargo.lock` deleted.
- Status: `DONE`

#### Steps Performed

1. `cargo machete --with-metadata` at the repository root (12:21:28 to 12:21:39 UTC, exit 0; cargo 1.100.1, cargo-machete 0.9.1).
2. `ls` of the probe folder.
3. `git status --short` (exit 0).
4. `git status --short --ignored` on the probe folder, then `git check-ignore -v` on the probe's `Cargo.lock`.

#### Observed Result

`ls`:

```text
Cargo.lock
Cargo.toml
README.md
src
```

`git status --short` printed nothing.

`git status --short --ignored` and `git check-ignore -v`:

```text
!! docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.lock
docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/.gitignore:2:Cargo.lock    docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.lock
```

#### Conclusion

The lock file was written and `git status --short` listed no file at all, so none of the probe folder.

## Failures and Follow-up

None.
