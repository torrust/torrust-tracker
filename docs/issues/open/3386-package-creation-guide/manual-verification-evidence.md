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

Last lines of the program output (`cargo metadata` printed only its JSON document; the `linter all`,
pre-commit and `recipe` runs are the ones with all three throwaway crates present):

```text
$ cargo machete (first run)
cargo-machete found the following unused dependencies in this directory:
torrust-tracker-example-skill-check -- ./packages/example-skill-check/Cargo.toml:
torrust-tracker-primitives
If you believe cargo-machete has detected an unused dependency incorrectly,

$ cargo deny check bans
bans ok

$ cargo test -p torrust-tracker-example-skill-check
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test --doc -p torrust-tracker-example-skill-check
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo package --allow-dirty -p torrust-tracker-example-skill-check
error[E0599]: no associated function or constant named `read_from` found for struct `aquatic_udp_protocol::InfoHash` in the current scope
error[E0599]: no associated function or constant named `read_from` found for struct `aquatic_udp_protocol::PeerId` in the current scope
error: could not compile `torrust-tracker-primitives` (lib) due to 2 previous errors
error: failed to verify package tarball

$ cargo +stable package --workspace --no-verify --allow-dirty
Packaged 34 files, 189.2KiB (31.2KiB compressed)
Packaged 14 files, 145.1KiB (33.3KiB compressed)
Packaged 9 files, 57.9KiB (14.4KiB compressed)

$ linter all
2026-12-29T11:39:38.598672Z  INFO torrust_linting::cli: All linters passed

$ pre-commit.sh
[Step 8/13] Checking for unused dependencies (cargo machete --with-metadata) ... PASS (5s)
[Step 9/13] Checking workspace layer boundary bans (cargo deny check bans) ... PASS (1s)
SUCCESS: All pre-commit checks passed! (46s)

$ docker build --target recipe
#15 DONE 0.2s
#16 DONE 0.2s
#17 DONE 0.5s
```

The `cargo machete --with-metadata` result listed for this scenario is not a separate M1 run: it is the
one run shown under V2, made while the crate of V1 was present.

Excerpt of the JSON document that `cargo metadata --no-deps` printed in the V1 run, filtered with
`jq` to the new crate:

```json
{"name":"torrust-tracker-example-skill-check","version":"0.1.0","publish":null,"deps":["torrust-tracker-primitives"]}
```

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

Last lines of the program output (`cargo metadata` printed only its JSON document; the `linter all`,
pre-commit and `recipe` runs are the ones with all three throwaway crates present):

```text
$ cargo machete --with-metadata
cargo-machete didn't find any unused dependencies in this directory. Good job!
Done!

$ cargo deny check bans
bans ok

$ cargo test -p torrust-tracker-example-skill-tool -p example-skill-devtool
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ docker build --target recipe
#15 DONE 0.2s
#16 DONE 0.2s
#17 DONE 0.5s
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
