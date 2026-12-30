---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 3286
github-issue: 3354
spec-path: docs/issues/closed/3354-3286-pin-cargo-binstall-in-container-build/ISSUE.md
branch: "3354-pin-cargo-binstall-in-container-build"
related-pr: 3391
last-updated-utc: "2026-12-29 12:25"
semantic-links:
  skill-links:
    - create-issue
    - update-dependencies
  related-artifacts:
    - Containerfile
    - .hadolint.yaml
    - docs/containers.md
    - .github/workflows/container.yaml
    - .claude/skills/update-dependencies/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/10-build-and-release-supply-chain.md
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3354 - Pin and verify the `cargo-binstall` download in the container build

Parent EPIC: #3286, the cryptography audit
([`EPIC.md`](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md)). This issue is the part of
finding 10
([build and release supply chain](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/10-build-and-release-supply-chain.md))
that goes before the next major release.

## Goal

The container build installs a fixed version of `cargo-binstall` and checks its SHA-256 checksum
before running it. A change at the download source cannot silently change the build: it makes the
build fail.

## Background

The `Containerfile` installs `cargo-binstall` in two stages (`chef`, line 27, and `tester`,
line 46) with:

```text
curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
```

Two things move here:

1. The script comes from the `main` branch of another repository. Whatever that branch holds at
   build time runs as root inside our build.
2. The script then downloads the binary from `releases/latest/download/`, so the installed
   version is whatever the latest release is at build time.

Nothing is checked in either step. `.hadolint.yaml` records this as an accepted trade-off (rule
DL4006). The maintainer decided on 2026-12-10 that this trade-off ends before the next major
tracker release (finding 10, "Decided"). The rest of finding 10 waits until after the release.

`cargo-binstall` is a build tool: it installs `cargo-nextest` and `torrust-cargo-chef` in the
build stages. It is not copied into the runtime image. But code that runs in a build stage can
change what the build produces, so it can reach the published image.

## Pinning Method

### Decision

Do not run the installer script. Download the release archive of one fixed version directly, check
its SHA-256 against a value committed in the `Containerfile`, and unpack the binary into
`$CARGO_HOME/bin`:

```dockerfile
# Before the first FROM: one place for the pin.
ARG CARGO_BINSTALL_VERSION=1.31.0
ARG CARGO_BINSTALL_SHA256_X86_64=de50c507b1af1c336d4d2f509af572a432a635d5555168d9990648a537ad4e1a
ARG CARGO_BINSTALL_SHA256_AARCH64=73c7779ddadec62e9186622613e2ac6c3afa5501b7dfbbefe06c095e053a54b9

# In `chef` and in `tester` (after re-declaring the three ARGs in the stage):
RUN arch="$(uname -m)" \
 && case "${arch}" in \
      x86_64) sha256="${CARGO_BINSTALL_SHA256_X86_64}" ;; \
      aarch64) sha256="${CARGO_BINSTALL_SHA256_AARCH64}" ;; \
      *) echo "cargo-binstall: no pinned checksum for architecture ${arch}" >&2; exit 1 ;; \
    esac \
 && curl -L --proto '=https' --tlsv1.2 -sSf -o /tmp/cargo-binstall.tgz \
      "https://github.com/cargo-bins/cargo-binstall/releases/download/v${CARGO_BINSTALL_VERSION}/cargo-binstall-${arch}-unknown-linux-musl.tgz" \
 && echo "${sha256}  /tmp/cargo-binstall.tgz" | sha256sum -c - \
 && tar -xzf /tmp/cargo-binstall.tgz -C "${CARGO_HOME}/bin" --no-same-owner cargo-binstall \
 && rm /tmp/cargo-binstall.tgz
```

The exact text may change during implementation; the method does not. The version above is the
latest release on the day this draft was last updated. Upstream released three versions in the
four weeks before that day, so the implementation pins the latest release of the day it is done
and records that version and its checksums in the progress log.

### Why

- **It removes the script instead of pinning it.** The script only chooses an archive name from
  the operating system and the architecture, downloads it, unpacks it and runs
  `./cargo-binstall --self-install`, which copies the binary into `$CARGO_HOME/bin` (read at
  `main` on 2026-12-11). Pinning the script to a commit and checking its checksum would still
  leave the binary it downloads unchecked: the script verifies nothing. Checking the binary
  covers the code that really runs.
- **It is a documented way to install.** The `cargo-binstall` README lists it under "Manually":
  download the package, unpack it, move the executable into `$HOME/.cargo/bin`. The archive is
  the same one the script picks (`<arch>-unknown-linux-musl.tgz`).
- **The checksum in our repository is the trust anchor.** The build accepts only the bytes that
  were reviewed when the pin was set. Replacing the release asset, moving the tag or taking over
  the upstream repository makes the build fail at `sha256sum -c`.
- **It works with Docker and Podman.** `docs/containers.md` supports both. A plain `RUN` with
  `curl` and `sha256sum` needs no BuildKit-only feature, and both tools are already in the
  stages (`curl` is installed there today for the script; `sha256sum` is in the base image).

### Alternatives Considered

- **Keep the script, pinned to a commit SHA, with `BINSTALL_VERSION` set.** Rejected: the script
  is fetched from an immutable URL, but the binary it downloads is still not checked.
- **`ADD --checksum=sha256:... <url>`** (BuildKit). It does the download and the check in one
  instruction, but one instruction holds one checksum, so two architectures need extra stages
  selected by `TARGETARCH`, and it depends on the builder supporting the flag. More structure for
  the same guarantee.
- **Verify the upstream minisign signature.** Each release ships a `.sig` per archive and a
  `minisign.pub`. The public key is generated per release and published next to the archives, so
  inside the build it proves nothing more than the checksum does, and it would need a `minisign`
  binary in the build stage. It is useful once, by hand, when the pin is set (see the update
  procedure), not in the build.
- **`cargo install cargo-binstall --locked --version X`.** Compiles from crates.io: slow (several
  minutes in two stages), and the integrity then rests on the crates.io index checksum instead of
  a value we commit.

### Sources

- The installer script and what it does:
  <https://github.com/cargo-bins/cargo-binstall/blob/main/install-from-binstall-release.sh>,
  read on 2026-12-11.
- The manual install method: `README.md` of `cargo-binstall` at tag `v1.29.0` (read on 2026-12-11), section
  "Manually".
- The pinned release: <https://github.com/cargo-bins/cargo-binstall/releases/tag/v1.31.0>,
  published 2026-12-20, the latest release on 2026-12-22. The GitHub API reports it as an
  immutable release (`"immutable": true`): its tag cannot be moved and its assets cannot be
  changed or deleted
  (<https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases>).
- The two checksums: computed with `sha256sum` on the downloaded archives on 2026-12-22, and
  equal to the `digest` field GitHub reports for each release asset.
- Why a moving reference is a risk and a pin is the answer: source S19 of the EPIC.

## Scope

### In Scope

- `Containerfile`: replace both `curl | bash` installs with the pinned, verified download. The pin
  (version and checksums) is written once, as global `ARG`s.
- Both architectures the upstream publishes for Debian-based images and that the tracker image
  may be built on: `x86_64` and `aarch64`. Another architecture fails with a clear message.
- `.hadolint.yaml`: the DL4006 rationale describes the `curl | bash` pipe as an accepted
  trade-off. Rewrite it for the pipes that remain.
- `docs/containers.md`: a short subsection that says the build tools are pinned, and how to
  update the `cargo-binstall` pin (the update procedure below).
- `.claude/skills/update-dependencies/SKILL.md`: one step that points to that subsection, so each
  dependency update also checks the pin (see "Keeping the Pin Current").
- Finding 10 and the EPIC progress log: link this issue.

### Out of Scope

Postponed until after the release, by the maintainer's decision recorded in finding 10:

- GitHub Actions referenced by tag or moving ref.
- Base images by digest.
- Provenance and SBOM attestations, image signing.
- An advisory policy in `deny.toml` and a `cargo deny check advisories` step.

Also not here:

- No change to any workflow file.
- What `cargo binstall` itself installs (`cargo-nextest@0.9.140`, `torrust-cargo-chef@0.1.79`):
  the versions are already pinned; how `cargo-binstall` verifies them is "Not verified" in
  finding 10 and stays there.

## Keeping the Pin Current

A pin that nobody updates becomes an old tool with known bugs. Two measures:

1. **Documented procedure** in `docs/containers.md`:
   1. Read the latest release at <https://github.com/cargo-bins/cargo-binstall/releases> and its
      notes.
   2. Download `cargo-binstall-x86_64-unknown-linux-musl.tgz` and
      `cargo-binstall-aarch64-unknown-linux-musl.tgz` of that release and run `sha256sum` on
      them. Compare with the digest GitHub shows for each asset. Optionally verify the `.sig`
      files with `minisign` and the release's `minisign.pub`.
   3. Change the three `ARG` values in the `Containerfile` in one commit.
   4. Build the image (`docker build --target release ...`) and let the container workflow run on
      the pull request.
2. **A trigger**: the `update-dependencies` skill gets a step "check the tools pinned in the
   `Containerfile`" that links to the procedure. Whoever updates the dependencies follows that
   skill on every run, so the pin is compared with the latest release at the same rhythm as the
   crates. This also gives the already pinned `cargo-nextest` and `torrust-cargo-chef` versions a
   place where they are checked; today no document covers them.

Not proposed here: an automatic check in CI that fails or warns when the pin is behind. It would
be a workflow change, which is outside the decided part of finding 10. It can be added with the
postponed part, where the actions get pinned and need the same kind of freshness check.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none known. The method and its alternatives are recorded in this spec; it is
  one build step, not a project-wide pattern. If the postponed part of finding 10 later sets a
  general policy for pinned external downloads, that policy gets the ADR.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. This is hardening: nothing is broken today.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                   | Notes / Expected Output                                                                                                   |
| --- | ------ | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Pin and verify in the `Containerfile`  | Both stages install `cargo-binstall` from the pinned archive after a checksum check. `.hadolint.yaml` rationale updated.  |
| T2  | DONE   | Document the update procedure          | Subsection in `docs/containers.md`; step in the `update-dependencies` skill that links to it.                             |
| T3  | DONE   | Verify                                 | Manual scenarios M1-M4 executed and recorded in `manual-verification-evidence.md`. Depends on T1.                         |
| T4  | DONE   | Link the audit draft                   | Finding 10 status and the EPIC progress log name this issue. Depends on the issue number.                                 |

## Commit Points

| Task | Coherent change set                                                  | Commit policy                                |
| ---- | -------------------------------------------------------------------- | -------------------------------------------- |
| T1   | `Containerfile` and `.hadolint.yaml`                                 | Commit after `linter all` and M1, M2 pass.   |
| T2   | `docs/containers.md` and the `update-dependencies` skill             | Commit after `linter all`.                   |
| T3   | `manual-verification-evidence.md` and the spec's status fields       | Commit after the scenarios are recorded.     |
| T4   | Finding 10 and the EPIC progress log                                 | Commit after `linter all`.                   |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/3286-pin-cargo-binstall-in-container-build/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

- 2026-12-11 12:21 UTC - Claude Code (Claude Fable 5.2) - Drafted the spec. Read the installer
  script at `main`, downloaded the two `v1.29.0` archives and computed their checksums, and ran
  the proposed commands once in a `rust:slim-trixie` container (x86_64): the checksum check
  passed and `cargo binstall -V` printed `1.29.0`. -
  [finding 10](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/10-build-and-release-supply-chain.md)
- 2026-12-14 20:12 UTC - Claude Code (Claude Fable 5.2) - The EPIC got its GitHub issue (#3286)
  on 2026-12-14, so this draft became its subissue: folder renamed with the `3286-` prefix,
  `epic: 3286`. `cargo-binstall` `v1.30.0` was released on 2026-12-12: moved the proposed pin
  from `1.29.0` to `1.30.0` and computed the two new checksums. The container run of the first
  entry used `1.29.0`; `1.30.0` has not been run yet. - #3286
- 2026-12-22 17:39 UTC - Claude Code (Claude Fable 5.2) - The EPIC spec moved to
  `docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/` (pull request #3287):
  changed every link to it in this file, also the link targets of the two entries above.
  `cargo-binstall` `v1.31.0` was released on 2026-12-20: moved the proposed pin to `1.31.0`,
  computed its two checksums, and wrote that the implementation pins the latest release of its
  day. `1.31.0` has not been run yet. - #3287
- 2026-12-25 12:57 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft on 2026-12-25
  and chose a spec-only pull request before the implementation. He gave both in the working
  session with the agent that wrote this spec; that conversation has no public URL, so this
  entry is its record. Created GitHub issue #3354 and moved the spec to
  `docs/issues/open/3354-3286-pin-cargo-binstall-in-container-build/`; the link targets of the
  entries above follow the move. The issue could not be linked as a sub-issue of #3286 with the
  contributor account (the API answered 404): that link is a maintainer action.
  `cargo-binstall` `v1.31.0` is still the latest release. - #3354
- 2026-12-25 13:10 UTC - Claude Code (Claude Fable 5.2) - Applied the finding of the CodeRabbit review of
  pull request #3361: a cached install layer prints no checksum line, so M1 now rebuilds the two
  stages without cache and the notes say how M4 is recorded when CI reuses the layer. The audit
  record is `docs/pr-reviews/pr-3361-review/PR-REVIEW.md`. -
  [Manual Verification Scenarios](#manual-verification-scenarios)
- 2026-12-28 12:13 UTC - Claude Code (Claude Sonnet 5.6, then Claude Opus 5.6) - The spec merged in pull
  request #3361. Implemented T1, T2 and T4, and ran M1, M2 and M3. The pin is `cargo-binstall`
  `v1.31.0`, still the latest release, with the two checksums written in "Decision". M4 needs the
  pull request. No retrospective: the implementation follows the spec, and the one failed build was
  a Docker daemon stopped in the middle of it. -
  [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-28 12:20 UTC - Claude Code (Claude Opus 5.6) - Opened the implementation pull request. - #3391
- 2026-12-28 13:48 UTC - Claude Code (Claude Opus 5.6) - All workflow checks passed on the pull request.
  Recorded M4: the `Container` workflow built the image and checked the archive in both stages. -
  [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-28 16:57 UTC - Claude Code (Claude Opus 5.6) - Rebased on `develop` to resolve a conflict in the EPIC,
  where #3356 was listed at the same place. Applied the finding of the Greptile review of pull request
  #3391: a pass of the `update-dependencies` skill that updates only a pinned tool now reaches a
  pull request. The maintainer approved this skill change on 2026-12-28 in the working session. The
  audit record is `docs/pr-reviews/pr-3391-review/PR-REVIEW.md`. - #3391
- 2026-12-28 17:55 UTC - Claude Code (Claude Opus 5.6) - Rebased on `develop` again, for the same kind of conflict
  with #3357. Moved the `semantic-links` block of the `update-dependencies` skill under `metadata`,
  as Greptile and CodeRabbit asked. The maintainer approved it on 2026-12-28 in the working session.
  Seven other skills have the same misplaced block; they are not part of this issue. - #3391
- 2026-12-29 12:25 UTC - Task reviewer (Claude Opus 5.6) - Verified AC1 to AC7 on the merged commit, in a separate agent
  session. It ran the wrong-checksum build of the `tester` stage again (it fails at the check) and
  read the CI logs. The local release build (V1) and the `chef` case of V2 were checked against the
  recorded evidence, not run again. `linter all` was read in the CI log of the `Unit` jobs. -
  [Acceptance Verification](#acceptance-verification)
- 2026-12-29 12:25 UTC - Claude Code (Claude Opus 5.6) - Pull request #3391 merged on 2026-12-29 and closed #3354. Archived
  the spec to `docs/issues/closed/`. Applied the corrections of the review: "Automatic Checks" said
  that `linter all` runs `hadolint`, V4 did not name the run of the final head, and finding 10 still
  described the installer as present. - #3391

## Acceptance Criteria

- [x] AC1: The `Containerfile` contains no download from a branch or from
      `releases/latest`: `cargo-binstall` comes from the release URL of one fixed version.
- [x] AC2: The build checks the SHA-256 of the downloaded archive against a value committed in
      the `Containerfile` before unpacking it, and a wrong value makes the build fail at that
      step.
- [x] AC3: The version and the checksums are written in one place in the `Containerfile`.
- [x] AC4: The `release` target builds locally on x86_64, and the `Container` workflow passes on
      the pull request.
- [x] AC5: `docs/containers.md` documents how to update the pin, and the `update-dependencies`
      skill links to it.
- [x] AC6: `.hadolint.yaml` no longer describes the `curl | bash` trade-off.
- [x] AC7: Finding 10 and the EPIC progress log link this issue.
- [x] `linter all` exits with code `0`
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`.
- `hadolint` on the `Containerfile`: the pre-commit hook and the `Container` workflow run it.
- The `Container` workflow on the pull request (`Test (Docker)` job: builds the `release` target
  and runs the E2E suite against the image).
- No Rust code changes, so no new unit test. The checksum check is exercised by M2.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                              | Human-oriented command/steps                                                                                                                                       | Expected Result                                                                                           | Status | Evidence                                     |
| --- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The image builds with the pin         | `docker build --no-cache-filter chef,tester --progress=plain --target release --tag torrust-tracker:release --file Containerfile .` on x86_64, then run the image and query the health check                       | Build succeeds; the install step runs in `chef` and `tester` (not `CACHED`) and the log shows `/tmp/cargo-binstall.tgz: OK` in both; the tracker starts    | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | A changed archive stops the build     | `docker build --target tester --build-arg CARGO_BINSTALL_SHA256_X86_64=<64 zeros> --file Containerfile .`, and the same for `--target chef`                         | Build fails at the `sha256sum -c` step with `FAILED`; nothing is unpacked                                 | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | The aarch64 checksum is the right one | Download the `aarch64` archive of the pinned release, run `sha256sum`, compare with the `ARG` value and with the asset digest GitHub reports                        | The three values are equal                                                                                | DONE   | `manual-verification-evidence.md` section V3 |
| M4  | CI builds the image                   | Read the `Container` workflow run of the pull request                                                                                                              | `Test (Docker)` passes; the checksum line is shown as the cache note below says                                           | DONE   | `manual-verification-evidence.md` section V4 |

Notes:

- The release workflow builds only `linux/amd64` (`.github/workflows/container.yaml` sets no
  `platforms`). The `aarch64` branch is there for contributors who build on ARM machines, as the
  script allowed. It cannot be built on the author's machine (no QEMU emulation installed), so M3
  checks the value and the shell logic is the same for both branches. This limit is stated in the
  evidence file.
- **Build cache.** A cached install layer does not run `sha256sum` again, so a successful build
  can have no checksum line in its log. M1 therefore rebuilds the two stages with
  `--no-cache-filter chef,tester` and prints the full log with `--progress=plain`. M2 needs no
  such flag: the wrong checksum is a build argument the install step uses, so the step has no
  cached layer and runs. For M4 the `Container` workflow can reuse layers (the GitHub Actions
  cache on GitHub-hosted runners, the local BuildKit cache on the self-hosted runner). If the
  build log of the run shows the install step with the line `/tmp/cargo-binstall.tgz: OK`, that
  is the evidence. If it shows the step as `CACHED`, the evidence records that, and names
  another run of the same workflow, on a commit with the same install instruction and the same
  three `ARG` values, whose log shows the line; if there is none, M4 is recorded as passed for
  the build and as not shown for the checksum line, and M1 carries that part.
- Record the Docker and BuildKit versions with each command result.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | `Containerfile`: both stages download from `releases/download/v${CARGO_BINSTALL_VERSION}/`, version `1.31.0`; no `curl \| bash`, `releases/latest` or branch URL is left |
| AC2   | DONE                   | V2; the reviewer ran the `tester` case again on the merged tree: exit 1, `/tmp/cargo-binstall.tgz: FAILED` |
| AC3   | DONE                   | `Containerfile`: the values are only in the global `ARG`s; the stages declare them again without a value |
| AC4   | DONE                   | V1 (not run again by the reviewer) and V4, with the `Container` run of the final head |
| AC5   | DONE                   | `docs/containers.md`, "Pinned Build Tools"; Step 1c of the `update-dependencies` skill links to it |
| AC6   | DONE                   | `.hadolint.yaml`: the DL4006 rationale describes only the pipes that remain |
| AC7   | DONE                   | Finding 10 and the EPIC progress log name #3354 |

## Risks and Trade-offs

- **The pin gets old.** A fixed version does not receive upstream fixes by itself. Mitigation:
  the procedure and the trigger in "Keeping the Pin Current". The trigger depends on a person or
  an agent running the skill; nothing fails automatically when the pin is behind.
- **Trust on first use.** The checksums are those of the archives as GitHub served them on
  the day the pin was set. If the release was already bad on that day, the pin keeps it. Mitigation: the
  release is immutable and the checksums equal the digests GitHub recorded at upload. A
  release may be only days old when the pin is set, so a problem in it may not be known yet;
  the engineering policy prefers the latest stable version, and the release before it is the
  fallback.
- **GitHub must be reachable at build time.** Already true today (the script and the archive both
  come from GitHub).
- **An architecture without a checksum fails.** Today the script also supports `armv7` and
  `riscv64`. No workflow builds them, and the tracker image is not documented for them. The
  failure message names the architecture, and adding one is a new `ARG` and a new `case` line.
- **The build arguments can override the checksum.** Whoever sets build arguments already
  controls the build, so this opens nothing new. It is what M2 uses.

## Implementation Completion Review

- Retrospective: `Not needed`. The implementation follows the spec without a design change; the
  progress log gives the reason.

## References

- Finding 10: [build and release supply chain](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/10-build-and-release-supply-chain.md)
- EPIC: [cryptography audit and post-quantum readiness](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md)
- Related PRs: #3217 (the audit draft), #3361 (this spec), #3391 (the implementation)
- Related issues: #2853 (the last change to the same `Containerfile` stages)
