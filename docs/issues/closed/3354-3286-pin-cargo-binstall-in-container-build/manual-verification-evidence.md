---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3354-3286-pin-cargo-binstall-in-container-build/ISSUE.md
last-updated-utc: "2026-12-29 12:25"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date (UTC): V2 and V3 on 2026-12-25, V1 and V4 on 2026-12-28.
- Artifact under test: the `Containerfile` of the commit
  `build(container): pin cargo-binstall and verify its checksum`, on `develop` at `bd4d189bf`. After
  the V2 run only one comment line of the `Containerfile` changed.
- Pin under test: `cargo-binstall` 1.31.0, the latest release on both days.
- Environment: Linux x86_64, Docker 28.3.3, buildx v0.26.1, BuildKit v0.23.2.
- Not covered: a build on `aarch64`. The machine has no QEMU emulation, and CI builds only
  `linux/amd64`. V3 checks the pinned value; the shell code around it is the same for both
  architectures.

## Verification Processes

### V1 - The Image Builds With the Pin (M1)

- Goal: the release image builds with the pinned download, and the tracker in it starts.
- Status: `DONE`

#### Steps Performed

1. Build with the two install stages uncached:

   ```sh
   docker build --no-cache-filter chef,tester --progress=plain --target release --tag torrust-tracker:release --file Containerfile .
   ```

2. Start the image, wait 15 seconds, and query it:

   ```sh
   docker run -d --name binstall-pin-m1 torrust-tracker:release
   docker inspect -f '{{.State.Status}} {{.State.Health.Status}}' binstall-pin-m1
   docker exec binstall-pin-m1 /usr/bin/http_health_check http://localhost:1313/health_check
   ```

#### Observed Result

The build exited 0. Step `#24` is `chef 4/5` and step `#15` is `tester 3/5`; both ran:

```text
#24 1.044 /tmp/cargo-binstall.tgz: OK
#15 4.545 /tmp/cargo-binstall.tgz: OK
#59 naming to docker.io/library/torrust-tracker:release done
```

The container:

```text
running healthy
{"kind":"healthy","message":"the health endpoint answered 200 OK","status":200,"exit_code":0}
```

#### Conclusion

As expected.

### V2 - A Changed Archive Stops the Build (M2)

- Goal: a checksum that does not match stops the build before the archive is unpacked.
- Status: `DONE`

#### Steps Performed

1. Build each stage with a wrong checksum:

   ```sh
   docker build --progress=plain --target tester --build-arg CARGO_BINSTALL_SHA256_X86_64=0000000000000000000000000000000000000000000000000000000000000000 --file Containerfile .
   docker build --progress=plain --target chef --build-arg CARGO_BINSTALL_SHA256_X86_64=0000000000000000000000000000000000000000000000000000000000000000 --file Containerfile .
   ```

#### Observed Result

Both builds exited 1 at the install step. `tester`:

```text
#10 5.258 sha256sum: WARNING: 1 computed checksum did NOT match
#10 5.258 /tmp/cargo-binstall.tgz: FAILED
```

`chef`:

```text
#9 1.935 sha256sum: WARNING: 1 computed checksum did NOT match
#9 1.935 /tmp/cargo-binstall.tgz: FAILED
```

#### Conclusion

As expected. `tar` follows `sha256sum -c` in the same `&&` chain, so nothing is unpacked.

### V3 - The aarch64 Checksum Is the Right One (M3)

- Goal: the pinned `aarch64` value is the checksum of the published archive.
- Status: `DONE`

#### Steps Performed

1. Download `cargo-binstall-aarch64-unknown-linux-musl.tgz` of release `v1.31.0` and run
   `sha256sum` on it.
2. Read the `digest` of the asset from `repos/cargo-bins/cargo-binstall/releases/latest` in the
   GitHub API.
3. Read `CARGO_BINSTALL_SHA256_AARCH64` in the `Containerfile`.

#### Observed Result

```text
sha256sum:     73c7779ddadec62e9186622613e2ac6c3afa5501b7dfbbefe06c095e053a54b9
GitHub digest: 73c7779ddadec62e9186622613e2ac6c3afa5501b7dfbbefe06c095e053a54b9
Containerfile: 73c7779ddadec62e9186622613e2ac6c3afa5501b7dfbbefe06c095e053a54b9
```

#### Conclusion

The three values are equal.

### V4 - CI Builds the Image (M4)

- Goal: the `Container` workflow passes on the pull request.
- Status: `DONE`

#### Steps Performed

1. Read the result of the `Container` workflow run of pull request #3391:
   <https://github.com/torrust/torrust-tracker/actions/runs/52294646789>.
2. Search the log of its `Test (Docker) (release)` job for `cargo-binstall`.

#### Observed Result

The run and the job ended with `success`. The two `Publish` jobs were skipped. Step `#12` is
`chef 4/5` and step `#13` is `tester 3/5`; neither was `CACHED`:

```text
#12 0.649 /tmp/cargo-binstall.tgz: OK
#13 5.347 /tmp/cargo-binstall.tgz: OK
```

#### Conclusion

As expected. CI checked the archive in both stages.

That run was on a head before two rebases. The run of the final head,
<https://github.com/torrust/torrust-tracker/actions/runs/52353560453>, also passed, and its log shows
`/tmp/cargo-binstall.tgz: OK` in both stages.

## Failures and Follow-up

The first V1 build, on 2026-12-25, printed `/tmp/cargo-binstall.tgz: OK` in both stages and then
failed in the later step `cargo chef cook`, with `error reading from server: EOF`. The system journal
shows that `docker.service` was stopped at 21:11:45 UTC, the second of the last line of the build
log. The whole scenario was run again on 2026-12-28; V1 records that run.
