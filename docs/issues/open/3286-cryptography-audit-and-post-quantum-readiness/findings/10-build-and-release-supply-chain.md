# Finding 10 - The build downloads unverified code, and releases are not signed

| Field           | Value                                       |
| --------------- | ------------------------------------------- |
| Priority        | Medium (author's proposal)                  |
| Type of fix     | Our change: `Containerfile` and workflows   |
| Quantum-related | No. Nothing to migrate, because nothing is signed |
| Status          | Installer pin done in #3354. The other points are not started |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

Several separate points. They may become separate issues:

- The container build downloads an installer script from the `main` branch of another
  repository and pipes it to `bash`, with no checksum.
- Base images are referenced by tag, not by digest.
- GitHub Actions are referenced by version tag or by a moving ref, not by commit SHA. For
  example `actions/checkout@v7.0.1` is a version tag, and `dtolnay/rust-toolchain@stable`
  (`.github/workflows/testing.yaml:57`) moves whenever that action changes.
- Crates and container images are published with tokens. Nothing is signed, and no SBOM is
  produced. The release image build (`.github/workflows/container.yaml:295-302`) uses
  `docker/build-push-action` with `push: true` and no `provenance`, `sbom` or `attests`
  input. According to the review of this draft, the action then adds a provenance attestation
  by default; this was not checked on a published image.
- `deny.toml` configures no advisory policy.

## Where

- `Containerfile`: the `cargo-binstall` installer, `curl | bash`, in the stages `chef` and `tester`
  (removed by #3354).
- `Containerfile`: base images by tag, in the stages `chef`, `tester`, `gcc` and `runtime`.
- `.github/workflows/`: actions by tag.

## Risk

If the installer's repository or a tag is compromised, the code runs inside our build and can
end in the published image. Users of the image have no way to check where it came from.

## Decided

- **Pinning the `cargo-binstall` installer goes before the next tracker release** (maintainer,
  2026-12-10). The other points of this finding wait.
  The pin is [#3354](../../../closed/3354-3286-pin-cargo-binstall-in-container-build/ISSUE.md): the first
  point under "Problem" and under "Where" describes the build before it.

## Ideas for the fix

- Done in #3354: pin the `cargo-binstall` installer to a release and verify its checksum, or
  install the tool another way.
- Pin actions to a full commit SHA, with the dependency updater keeping them current.
- Base images by digest: a trade-off, because a digest does not receive automatic security
  fixes. Needs a decision.
- Sign the container images and produce build provenance (for example with the GitHub artifact
  attestation feature). When signing is added, choose the algorithm with the post-quantum
  timeline in mind.
- Add an advisory policy to `deny.toml`, and run it: today the workflow
  (`.github/workflows/testing.yaml:162`) and the pre-commit hook run only
  `cargo deny check bans`, so a policy alone would check nothing.

## Evidence

- S19: a tag can be moved; use a lock file, or pin actions to a full-length commit SHA.
- S20: a base image can be pinned to a digest, at the cost of automatic security fixes.
- S21: signed provenance from Build level 2. The page is retired; version 1.2 was not read.

## Not verified

- How `cargo-binstall` verifies the tools it installs in the build (`cargo-nextest` and
  `torrust-cargo-chef`). Its own archive is verified since #3354.
- Which signing tools support post-quantum signatures.
- Whether the published release images carry a provenance attestation.
