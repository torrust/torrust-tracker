# Finding 10 - The build downloads unverified code, and releases are not signed

| Field           | Value                                       |
| --------------- | ------------------------------------------- |
| Priority        | Medium (author's proposal)                  |
| Type of fix     | Our change: `Containerfile` and workflows   |
| Quantum-related | No. Nothing to migrate, because nothing is signed |
| Status          | Not started. The installer pin goes before the release |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

Several separate points. They may become separate issues:

- The container build downloads an installer script from the `main` branch of another
  repository and pipes it to `bash`, with no checksum.
- Base images are referenced by tag, not by digest.
- GitHub Actions are referenced by version tag, not by commit SHA.
- Crates and container images are published with tokens. Nothing is signed, and no provenance
  attestation or SBOM is produced.
- `deny.toml` configures no advisory policy.

## Where

- `Containerfile:27` and `:46`: the `cargo-binstall` installer, `curl | bash`.
- `Containerfile:14`, `:37`, `:60`, `:242`: base images by tag.
- `.github/workflows/`: actions by tag.

## Risk

If the installer's repository or a tag is compromised, the code runs inside our build and can
end in the published image. Users of the image have no way to check where it came from.

## Decided

- **Pinning the `cargo-binstall` installer goes before the next tracker release** (maintainer,
  2026-12-10). The other points of this finding wait.

## Ideas for the fix

- Pin the `cargo-binstall` installer to a release and verify its checksum, or install the tool
  another way.
- Pin actions to a full commit SHA, with the dependency updater keeping them current.
- Base images by digest: a trade-off, because a digest does not receive automatic security
  fixes. Needs a decision.
- Sign the container images and produce build provenance (for example with the GitHub artifact
  attestation feature). When signing is added, choose the algorithm with the post-quantum
  timeline in mind.
- Add an advisory policy to `deny.toml`.

## Evidence

- S19: a tag can be moved; use a lock file, or pin actions to a full-length commit SHA.
- S20: a base image can be pinned to a digest, at the cost of automatic security fixes.
- S21: signed provenance from Build level 2. The page is retired; version 1.2 was not read.

## Not verified

- The `cargo-binstall` installer's own integrity checks.
- Which signing tools support post-quantum signatures.
