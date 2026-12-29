---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3386-package-creation-guide/ISSUE.md
last-updated-utc: "2026-12-29 11:40"
---

# Manual Verification Evidence

## Purpose

Record of the scenarios M1 to M3 of the specification of issue #3386.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29, between 11:25 and 11:41.
- Artifact under test: the skill of the commit "docs(skills): [#3386] add the create-workspace-package
  skill", corrected as V1 describes.
- Operating system / environment: Linux, the stable Rust toolchain of the workspace, Docker.
- Setup: throwaway crates created in the working tree and removed afterwards; nothing of them was
  committed or pushed.

## Verification Processes

### V1 - Follow the skill for a publishable library (M1)

- Goal: create `packages/example-skill-check` from the skill alone and run step 13.
- Initial state: branch with the skill committed, clean tree.
- Status: `DONE`

#### Steps Performed

1. Wrote `Cargo.toml`, `src/lib.rs` with a crate-level doc comment and one test, `README.md` and
   `LICENSE`, with a dependency on `torrust-tracker-primitives`, and added the crate to `members` and
   `default-members`.
2. Ran the commands of the Verification section.

#### Observed Result

```text
cargo metadata --no-deps                                     exit 0
cargo machete                                                exit 1
cargo deny check bans                                        exit 0
cargo test -p torrust-tracker-example-skill-check            exit 0
cargo test --doc -p torrust-tracker-example-skill-check      exit 0
cargo package --allow-dirty -p torrust-tracker-example-skill-check   exit 101
cargo +stable package --workspace --no-verify --allow-dirty  exit 0
cargo machete --with-metadata                                exit 0
docker build --target recipe --file Containerfile .          exit 0
linter all                                                   exit 0
./contrib/dev-tools/git/hooks/pre-commit.sh                  exit 0
```

`cargo machete` reported `torrust-tracker-e2e-tools` and other existing crates, which
`cargo machete --with-metadata` does not report; it also reported the throwaway crate while it did
not yet use its dependency. `cargo package -p` built against the published
`torrust-tracker-primitives-3.0.0` and failed with `error[E0599]` in that crate. The first runs of
`linter all` failed on clippy's `missing_const_for_fn` in the throwaway code itself.

#### Conclusion

Passed after the skill was corrected: it now gives `cargo machete --with-metadata` and the
workspace packaging check of the pre-push hook.

### V2 - Follow the skill for unpublished tools (M2)

- Goal: create a `publish = false` binary crate under `packages/` and one under
  `contrib/dev-tools/`.
- Initial state: the crate of V1 present.
- Status: `DONE`

#### Steps Performed

1. Created `packages/example-skill-tool` and `contrib/dev-tools/checks/example-skill-devtool`, added
   both to `members`, and added the `.dockerignore` line of the developer tool.
2. Ran the checks below.

#### Observed Result

```text
cargo metadata --no-deps                                     exit 0
cargo machete --with-metadata                                exit 0
cargo deny check bans                                        exit 0
cargo test -p torrust-tracker-example-skill-tool -p example-skill-devtool   exit 0
docker build --target recipe --file Containerfile .          exit 0
linter all (after the throwaway `main` functions were made const)   exit 0
./contrib/dev-tools/git/hooks/pre-commit.sh                  exit 0
```

#### Conclusion

Passed.

### V3 - The request leads to the skill (M3)

- Goal: a fresh agent session asked to create a package loads `create-workspace-package` first.
- Initial state: the skill committed except for the correction of V1.
- Status: `BLOCKED`

#### Steps Performed

1. Asked a subagent of the implementing session to create a package for counting tracker announce
   requests, to stop before editing and to report what it loaded or read.

#### Observed Result

```text
No skill loaded with the Skill tool: the repository's skills were not in the subagent's list.
Read, in order: .claude/skills/README.md, then create-workspace-package/SKILL.md.
```

#### Conclusion

The skill was found through the skills index, but this does not show that its description makes a
fresh session load it. M3 stays blocked until a fresh session is run.

## Failures and Follow-up

`claude -p` could not run V3 on this machine: the login of the command-line tool had expired. To
run it, start a fresh session in the repository with the request "create a new package for X" and
read which skill it loads first.
