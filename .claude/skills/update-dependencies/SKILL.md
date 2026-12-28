---
name: update-dependencies
description: Update Cargo dependencies with cargo update, telling Cargo.lock-only updates from breaking ones, then check, commit and push. Use when updating or bumping dependencies.
metadata:
  author: torrust
  version: "1.12"
  semantic-links:
    skill-links:
      - update-github-workflow-actions
    related-artifacts:
      - .github/dependabot.yaml
      - .claude/skills/update-github-workflow-actions/SKILL.md
      - docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md
      - docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md
      - Cargo.toml
      - Containerfile
      - docs/containers.md
---

# Updating Dependencies

This skill guides you through updating project dependencies for the Torrust Tracker project.

Use `.claude/skills/add-rust-dependency/SKILL.md` when introducing a new crate.
This skill is for updating already-declared dependencies.
Use `.claude/skills/update-github-workflow-actions/SKILL.md` for GitHub Actions
workflow dependency updates and organization action-allowlist synchronization.
When updating crates and workflow actions together, complete the crate update first and use the
same dedicated branch for the subsequent workflow-action update.

Delivery policy:

- Never push directly to `develop` or `main`.
- Merges into `develop` or `main` must go through a PR opened in `torrust/torrust-tracker` from a fork branch (`<fork-owner>:<branch>`).
- Remote names are contributor-specific (`josecelano`, `origin`, `torrust`, etc.); use your configured fork remote.

## Update Categories

Before starting, decide which category the update falls into:

| Category     | Description                                  | Branch / Issue                                                 |
| ------------ | -------------------------------------------- | -------------------------------------------------------------- |
| **Trivial**  | `cargo update` only — no code changes needed | Timestamped branch, no issue required                          |
| **Breaking** | Dependency change requires code rework       | If small: same branch. If large: open a separate issue per dep |

Use `cargo update --dry-run` or read the dependency changelog to classify before starting.

## Quick Reference

```bash
# Get one high-resolution timestamp (YYYYMMDD-HHMMSS) for this invocation.
TIMESTAMP=$(date +%Y%m%d-%H%M%S)
UPDATE_OUTPUT=".tmp/${TIMESTAMP}-cargo-update.txt"
UPDATE_BRANCH="${TIMESTAMP}-update-dependencies"

# Create branch
git checkout develop && git pull --ff-only
git checkout -b "$UPDATE_BRANCH"

# Ensure the workspace-local ignored log directory exists.
mkdir -p .tmp

# Recompute the MSRV floor first (Step 1b of the complete workflow). If it is
# higher than the pin, raise `rust-version` in its own commit before the update.

# Check the tools pinned in the Containerfile (Step 1c). If one is behind, update it in its
# own commit before the update.

# Update dependencies and list what the MSRV floor still holds back (Step 2).
# The subshell keeps `-e` from closing an interactive shell; `pipefail` makes a
# Cargo failure visible through `tee`, and `-e` stops the subshell at it. A failed
# update leaves a stale lockfile, and the output of a failed dry run is an error,
# not a held list. Run the dry run again after any deferral of Step 3, and report
# the last output.
(
  set -eo pipefail
  cargo update 2>&1 | tee "$UPDATE_OUTPUT"
  cargo update --dry-run --ignore-rust-version 2>&1 | tee ".tmp/${TIMESTAMP}-held-by-msrv.txt"
)

# If Cargo.lock has no changes, the floor was not raised and no pinned tool was updated, there
# is no PR: report the held list in the result of the pass and stop here.
# If Cargo.lock has no changes but Step 1b or Step 1c made a commit (Step 2): skip the
# dependency commit below, push those commits, and take the PR title from Step 6.

# Verify
./contrib/dev-tools/git/hooks/pre-commit.sh --format=json

# Commit and push (using the captured `cargo update` output as the commit body)
git add Cargo.lock
git commit -S -m "chore: update dependencies" -m "$(cat "$UPDATE_OUTPUT")"
git push {your-fork-remote} "$UPDATE_BRANCH"

# Open a PR targeting torrust/torrust-tracker:develop. Use
# docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md and replace its Cargo-output
# placeholder with the complete "$UPDATE_OUTPUT" contents verbatim.
```

## Complete Workflow

### Step 1: Create a Branch

Generate one high-resolution timestamp for both the branch and captured output filename. This
avoids ordinary same-day/same-second collisions and prevents the output capture of one invocation
from overwriting another's:

```bash
TIMESTAMP=$(date +%Y%m%d-%H%M%S)
UPDATE_OUTPUT=".tmp/${TIMESTAMP}-cargo-update.txt"
UPDATE_BRANCH="${TIMESTAMP}-update-dependencies"
git checkout develop
git pull --ff-only
git checkout -b "$UPDATE_BRANCH"

mkdir -p .tmp
```

Confirm the branch is cut from an up-to-date `develop` before running anything. A branch cut from
`main` (or any older branch) lacks the current hooks and tooling, so every commit fails or checks
against stale rules.

For breaking-change updates that require a tracked issue:

```bash
UPDATE_BRANCH="${TIMESTAMP}-{issue-number}-update-dependencies"
git checkout -b "$UPDATE_BRANCH"
```

### Step 1b: Recompute the MSRV Floor

The workspace `rust-version` is the newest stable Rust release published at least three months
ago ([calendar-based MSRV policy](../../../docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md)).
Recompute it before the update, because the floor decides which versions `cargo update` selects.
This step is the procedure the release processes link to.

```bash
# The 1.N.0 releases with their publication dates, newest first.
gh api 'repos/rust-lang/rust/releases?per_page=30' \
  --jq '.[] | select(.tag_name | test("^1\\.[0-9]+\\.0$")) | "\(.tag_name) \(.published_at[0:10])"'

# The current pin.
sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml
```

Take the newest release that is at least three calendar months old today; the ADR says how a
month end counts. Then:

- **Not higher than the pin**: nothing to do, and nothing to record. The computed value is lower
  than the pin only after a security raise; the pin stays.
- **Higher than the pin** (the facts behind this step are also in the Enforcement section of the
  ADR): raise `rust-version` in the root `Cargo.toml`, in its own commit, before
  the dependency update. Name the old floor, the new floor and the policy in the commit message,
  for example `chore: raise the MSRV from 1.98 to 1.99`. Clippy reads `rust-version`, so a raise
  can enable lints that were silent on the old floor: run `linter clippy` and fix what it reports
  in the same commit. Two documents repeat the number: update it in the Project Overview of
  `AGENTS.md` and in Step 2 of `.claude/skills/setup-dev-environment/SKILL.md`, also in that
  commit. Say in the PR description that the floor was raised.

A dependency that needs a newer Rust than the floor is not a reason to raise it. The one
exception is a published security advisory with no fixed release compatible with the floor: then
raise the pin to the lowest release that admits the fix, and put the advisory identifier in the
commit message and the PR description.

### Step 1c: Check the Tools Pinned in the `Containerfile`

`cargo update` does not see the build tools the `Containerfile` pins. Compare each of them with its
latest release: `cargo-binstall`, `cargo-nextest` and `torrust-cargo-chef`. When one is behind,
update it in its own commit, following
[Pinned Build Tools](../../../docs/containers.md#pinned-build-tools). Name the tool, the old version
and the new one in the commit message, for example
`build(container): update cargo-binstall from 1.30.0 to 1.31.0`, and say in the PR description that
the tool was updated.

### Step 2: Run Cargo Update

```bash
mkdir -p .tmp
(
  set -eo pipefail
  : "${UPDATE_OUTPUT:?set UPDATE_OUTPUT as in Step 1}"
  cargo update 2>&1 | tee "$UPDATE_OUTPUT"
)
```

`pipefail` makes a Cargo failure visible through `tee`, and `-e` stops the subshell at the first
failure. The subshell keeps `-e` from closing an interactive shell. If the update fails, stop: the
lockfile is stale, and a dry run on it would list ordinary updates as held by the floor. If you run
the commands one at a time in your own shell instead, set `pipefail` only (`set -o pipefail`), not
`-e`, and check the exit status of each command before the next.

After the update, list what the floor still holds back. With `Cargo.lock` up to date, the
updates this command still reports are the ones `rust-version` blocks, plus any you deferred with
`cargo update --precise`:

```bash
mkdir -p .tmp
(
  set -eo pipefail
  : "${TIMESTAMP:?set TIMESTAMP as in Step 1}"
  cargo update --dry-run --ignore-rust-version 2>&1 | tee ".tmp/${TIMESTAMP}-held-by-msrv.txt"
)
```

Like the update block, which stops if `UPDATE_OUTPUT` is not set, this block sets the options and
creates `.tmp` itself, and stops if `TIMESTAMP` is not set, so a fresh shell cannot write to a
wrong file name or lose the output. If the command fails (for example, the registry is
unreachable), stop: its output is an error, not a held list.

Report that output in the PR description, also when it lists nothing: the list is the evidence
for judging the length of the window.

If `Cargo.lock` has no changes, Step 1b did not raise the floor and Step 1c updated no tool, there is
nothing to update — exit early, and report the held list in the result of the pass, because no PR
will carry it. If Step 1b or Step 1c made a commit, do not stop here: that commit must still reach
`develop`. Skip the dependency commit of Step 5, and run Step 4, the push of Step 5 and Step 6 for
those commits alone.

Review `"$UPDATE_OUTPUT"` to identify any major version bumps that may be breaking.

This unique filename prevents captured-output collisions only. Concurrent update workflows must
not share a Git working tree because Git's branch checkout and index remain shared.

### Step 3: Handle Breaking Changes

If any updated dependency introduced a breaking API change:

- **Small rework** (a few lines, no design decisions): fix it in this branch and continue.
- **Large rework** (architectural impact or significant effort): revert that specific dependency
  in `Cargo.toml`, keep the other trivial updates, and open a new issue for the breaking
  dependency separately.

```bash
# Revert a single crate to its current locked version to defer it
cargo update --precise {old-version} {crate-name}
```

`cargo update --precise` is only recorded in `Cargo.lock`; the next plain `cargo update` moves the
crate again whenever the manifest requirement is loose (for example `"0"` or `"1"`). To defer a
breaking release durably, also pin the manifest requirement to the current series (for example
`ringbuf = "0.5"`), commit that pin, and open a follow-up issue or PR that raises the pin together
with the required code changes. Loosely-ranged `0.x` crates are the usual source of breaking
minors, so after any `cargo update` run `cargo check --workspace --all-targets` to find them, and
separate lints introduced by a newer toolchain from real dependency breakage by comparing with the
base branch.

Any manifest requirement edit is more than a lockfile-only update: say so in the commit and the PR
description. Only some edits also cross the compatibility boundary of the old requirement. A bump
such as `"0.27.0"` to `"0.28.0"` excludes versions the old requirement allowed, so it is outside the
old compatible range. A bump such as `"0.28.0"` to `"0.28.1"` only raises the minimum within the old
range and must not be described as outside it. State which case applies.

A deferral changes `Cargo.lock` after the held list of Step 2 was captured. If you deferred or
reworked anything in this step, run the held-list command of Step 2 again and report that output,
saying which of its entries are your deferrals and not held by the floor. A deferral pinned in a
manifest no longer appears in that output, so also list every deferral by crate and deferred
version in the PR description.

### Step 4: Verify

```bash
cargo machete
./contrib/dev-tools/git/hooks/pre-commit.sh --format=json
```

If the run fails and deeper diagnostics are needed, retry with:

```bash
./contrib/dev-tools/git/hooks/pre-commit.sh --format=text --verbosity=verbose
```

Fix any failures before proceeding.

### Step 5: Commit and Push

Use the complete output captured from `cargo update` as the commit body. This preserves the
authoritative package-by-package update, addition, and removal list in Git history instead of
maintaining a manually abbreviated summary. Do not edit or summarize this output for the commit
body unless it contains information that must not be committed.

```bash
git add Cargo.lock
git commit -S -m "chore: update dependencies" -m "$(cat "$UPDATE_OUTPUT")"
git push {your-fork-remote} "$UPDATE_BRANCH"
```

### Step 6: Open PR

Target: `torrust/torrust-tracker:develop`  
Title: `chore: update dependencies`

Use [the Cargo dependency-update PR template](../../../docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md)
for the PR-body structure. Include the complete `"$UPDATE_OUTPUT"` contents in the PR description
as well as the commit body, replacing the template's placeholder verbatim. Do not replace it with
a manually abbreviated package list unless the output contains information that must not be
published.

With an unchanged lockfile (Step 2), the PR carries only the commits of Step 1b and Step 1c, and the
template does not fit as written. Choose the title by what the PR carries:

- A raise, with or without tool updates: `chore: raise the MSRV from <old> to <new>`.
- Tool updates only: `build(container): update <tool> from <old> to <new>`, or
  `build(container): update the pinned build tools` for more than one tool.

Then correct the template:

- The summary says that `Cargo.lock` did not change, and names the raise and each tool update with
  its old and new version.
- The touched files are those of the commits, not `Cargo.lock`. For a raise: `Cargo.toml`, the
  documents that repeat the number and any source files changed by the Clippy fixes of Step 1b. For a
  tool update: the `Containerfile`.
- The `cargo update` section holds the output of the update that found nothing to change.
- The section on dependencies held back by the floor stays, as for every pass.

## Optional: One Commit per Dependency

When reviewers want each update traceable, update one package at a time instead of one big
`cargo update`:

1. Run `cargo update --dry-run` and list the packages that would change.
2. For each package, run `cargo update -p <crate>` (use `<crate>@<version>` when several versions
   exist), capture its complete output, and commit `Cargo.lock` with that output as the body.
3. A per-crate update can leave related packages behind (for example a sibling crate of the same
   project). Finish with a plain `cargo update` for the remainder and confirm that
   `cargo update --dry-run` reports nothing left.
4. A command that changes no package version only re-resolves dependency edges in `Cargo.lock`.
   Say that in its commit message instead of claiming an update, and mention newly added
   transitive packages (`Adding ...` lines) in the commit that introduces them.
5. Prove each commit: re-run its command from the parent commit and check that the resulting
   `Cargo.lock` equals the committed one.

There is no single `cargo update` run in this mode, so the PR description holds each step's
output in its own block, as it appears in the commit bodies. List the verification actually run
(for example the workspace test suite on the final tree) and nothing that was not run.

## CI Failures Caused Outside the Change

Failing early does not by itself show that the change is innocent: dependency fetching, formatting
and other linters run before the project tests, and a bad manifest, dependency selection or
formatting change can fail there. Read the first failing step of each failed job and investigate it
normally. Only when the log itself shows an external failure (for example a shared build cache such
as `sccache` returning a storage quota or availability error) treat the change as not the cause:
re-run the failed jobs once the quota or outage clears instead of changing code, and record the
cause in the PR conversation.

## Decision Guide

| Scenario                                       | Action                                                     |
| ---------------------------------------------- | ---------------------------------------------------------- |
| `cargo update` with no code changes            | Trivial — timestamped branch, no issue                     |
| Breaking change, small rework (< 1 hour)       | Fix in the same branch, note in PR description             |
| Breaking change, large rework (> 1 hour)       | Defer: revert that dep, open a separate issue, separate PR |
| Multiple breaking deps, independent migrations | One issue + PR per dependency to keep diffs reviewable     |
