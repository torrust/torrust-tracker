---
name: run-pre-commit-checks
description: Run every check of the pre-commit hook, or one step alone to debug it. Use when about to commit, or when the pre-commit hook fails.
metadata:
  author: torrust
  version: "1.0"
---

# Run Pre-commit Checks

## Git Hook (Recommended Setup)

The repository ships a `pre-commit` Git hook that runs `./contrib/dev-tools/git/hooks/pre-commit.sh`
automatically on every `git commit`. Install it once after cloning:

```bash
./contrib/dev-tools/git/install-git-hooks.sh
```

After installation the hook fires automatically; you do not need to invoke the script
manually before each commit.

> **For AI agents**: before invoking the script manually, check whether the hook is installed:
>
> ```bash
> ./contrib/dev-tools/git/check-git-hooks.sh
> ```
>
> If installed, skip the manual run — `git commit` will trigger it automatically.
> Running both would execute every check twice.

## Automated Checks

> **⏱️ Expected runtime: ~1 minute** on a modern developer machine with warm caches.
> AI agents should set a command timeout of **at least 3 minutes** before invoking
> `./contrib/dev-tools/git/hooks/pre-commit.sh`.

Run the pre-commit script. **It must exit with code `0` before every commit.**

For AI agents: set `TORRUST_GIT_HOOKS_LOG_DIR=.tmp` so per-step log files are
written inside the workspace (git-ignored) instead of `/tmp` (outside workspace,
requiring permission prompts):

```bash
TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh
```

### Restricted Agent Sandboxes

Some restricted sandboxes also omit Cargo from the `PATH` inherited by hook
subprocesses. When both restrictions apply, run:

```bash
PATH="$HOME/.cargo/bin:$PATH" \
TORRUST_GIT_HOOKS_LOG_DIR=.tmp \
./contrib/dev-tools/git/hooks/pre-commit.sh
```

This is an agent-environment workaround. Normal developer environments should
continue using the standard command above.

The script runs these steps in order:

1. `./contrib/dev-tools/checks/format-project-words.sh` - formats `project-words.txt` with
   `LC_ALL=C sort -u`
2. `cargo run --quiet --package clippy-allow-reasons -- --staged` - prospective native-reason
   check for changed staged Clippy allow attributes. The command resolves the first available
   base reference from `origin/develop`, `upstream/develop`, `torrust/develop`, or local `develop`.
3. `cargo run --quiet --package source-location-check -- --staged` - check, on the staged content, that non-test Rust code
   does not use `Location::caller()`, `#[track_caller]` or `torrust-located-error` (ADR
   `20261118045443_errors_do_not_record_source_locations`). Exceptions go in
   `contrib/dev-tools/checks/source-location-check/allow-list.txt`, one reason per entry.
4. `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --staged` -
   read-only v1 frontmatter check of the staged content of staged Markdown files. A staged edit
   to a draft or open issue spec without v1 frontmatter fails with `legacy-shape`. See
   `contrib/dev-tools/checks/frontmatter-validator/README.md` for the migration checklist.
5. `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout` -
   repository-wide check of the agent skills in the index: every skill at
   `.claude/skills/<name>/SKILL.md`, the redirect stubs under `.github/skills/` and their
   inventory, each skill's `name`, and the index `.claude/skills/README.md`. See the validator
   README for each finding.
6. `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-descriptions` -
   check of each skill's `description` in the index: whole as YAML reads it (not cut by a `#`
   comment) and 200 characters or less. See the `add-new-skill` skill's description rules.
7. `cargo run --quiet --package agent-reply-validator --bin agent-reply-validator -- --all` -
   check of the staged content of every agent reply file in the index: every file in an
   `agent-replies/` folder or named like a reply file. See the `agent-reply-v1` schema in
   `docs/schemas/README.md`.
8. `cargo machete --with-metadata` - unused dependency check
9. `cargo deny check bans` - workspace layer-boundary dependency check
10. `cargo +nightly fmt --all -- --check` - nightly Rust formatting check
11. `linter all` - all linters (markdown, lychee local links, YAML, TOML, clippy, rustfmt, shellcheck, cspell).
    `linter` is the torrust-linting binary on `PATH`; install it with the
    [`install-linter`](../install-linter/SKILL.md) skill
12. `./contrib/dev-tools/checks/lint-containerfile.sh` - hadolint check of the `Containerfile`
13. `cargo test --doc --workspace` - documentation tests

The steps that check staged content read it through `git` (`git diff --cached`,
`git show :<path>`), which reads the index that `GIT_INDEX_FILE` names when it is set. For
`git commit --all` and `git commit --only <paths>`, Git runs the hook with `GIT_INDEX_FILE`
naming the index it prepared for that commit, not `.git/index`, so a check that drops the
variable checks other content than the commit records. A check added to the hook that starts
`git` keeps `GIT_INDEX_FILE`: when it clears the variables that point `git` at another repository
(`GIT_DIR`, `GIT_WORK_TREE`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_COMMON_DIR`), as the frontmatter and agent-reply validators do, it leaves `GIT_INDEX_FILE`
set.

If the formatter changes the dictionary, the hook exits non-zero before the verification steps.
Stage `project-words.txt` and retry the commit. Run the formatter independently with:

```bash
./contrib/dev-tools/checks/format-project-words.sh
```

This is an interim action related to EPIC #2003 and may be replaced or refactored after its
automation design decision.

When the hook is not installed, the script is the only gate before a commit; when it is
installed, `git commit` runs every check itself, so do not run the script first (see the note
under [Git Hook (Recommended Setup)](#git-hook-recommended-setup)). When scripting the gate
without the hook, test the script's own exit code. Never pipe it into `tail`, `grep`, or another
filter inside an `&&` chain: the pipeline returns the filter's status, so a failing gate still
lets the commit run.

```bash
./contrib/dev-tools/git/hooks/pre-commit.sh > .tmp/pre-commit.log 2>&1; rc=$?
[ "$rc" -eq 0 ] && git commit -S
```

## Output Modes

The pre-commit script supports concise human output, verbose human output, and JSON output for
automation.

```bash
# Default: text + concise
./contrib/dev-tools/git/hooks/pre-commit.sh

# Explicit text + concise
./contrib/dev-tools/git/hooks/pre-commit.sh --format=text --verbosity=concise

# Text + verbose streaming command output
./contrib/dev-tools/git/hooks/pre-commit.sh --format=text --verbosity=verbose

# Compatibility alias
./contrib/dev-tools/git/hooks/pre-commit.sh --format=text --verbose

# Structured output (single JSON document to stdout)
./contrib/dev-tools/git/hooks/pre-commit.sh --format=json
```

Flag behavior:

- `--format=<text|json>` defaults to `text`
- `--verbosity=<concise|verbose>` defaults to `concise`
- `--verbose` is an alias for `--verbosity=verbose`
- Duplicate `--format`/`--verbosity` flags: last value wins
- Invalid values or unknown flags exit with code `2` and print usage guidance to stderr
- In `--format=json`, structured output remains JSON regardless of verbosity value
- Per-step logs are written to `TORRUST_GIT_HOOKS_LOG_DIR` (default: `/tmp`)

For restricted agent environments that cannot write outside the workspace, run with:

```bash
TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh
```

The `.tmp/` directory is git-ignored.
Because `.tmp/` is workspace-local, clean stale `pre-commit-*.log` files periodically.

## Check Tier Ownership

Check ownership is intentionally split by gate:

- Pre-commit: fast local gate (the ordered checks above, including staged frontmatter,
  dependency, formatting, lint, Containerfile, and documentation-test checks)
- Pre-push: nightly toolchain checks + workspace packaging check + full stable test suite (no duplicates of
  pre-commit; no E2E)
- CI: merge authority with full validation and E2E matrix jobs

E2E tests are intentionally excluded from both pre-commit and pre-push. They run only in CI.

> **MySQL tests**: MySQL-specific tests require a running instance and a feature flag:
>
> ```bash
> TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test --package bittorrent-tracker-core
> ```
>
> These are not run by the pre-commit script.

## Manual Checks (Cannot Be Automated)

Verify these by hand before committing:

- **Self-review the diff**: read through `git diff --staged` for debug artifacts or unintended changes
- **Documentation updated**: if public API or behaviour changed, doc comments and `docs/` pages reflect it
- **`AGENTS.md` updated**: if architecture or key workflows changed, the relevant `AGENTS.md` is updated
- **New technical terms in `project-words.txt`**: run the formatter after adding new jargon; the
  hook will also format it automatically and request restaging when needed
- **Branch name validation**: if the branch uses an issue-number prefix (e.g. `42-some-description`),
  verify that `docs/issues/open/` contains a matching spec file or directory. This prevents committing
  under a non-existent, closed, or wrong issue number.
  - **Future**: a `TODO` is recorded in `contrib/dev-tools/git/hooks/pre-commit.sh` to automate this
    check. Until then, AI agents must verify branch names manually (see "Checks Before The Commit" in the
    [`commit-changes`](../commit-changes/SKILL.md) skill).

## Before Opening a PR (Recommended)

Build the documentation before opening a PR with the two documentation-build steps that the
[`run-pre-push-checks`](../run-pre-push-checks/SKILL.md#automated-checks) skill lists. The full
commands are the two documentation steps in the `STEPS` array of
`contrib/dev-tools/git/hooks/pre-push.sh`; the hook runs them before every push when installed.

## Troubleshooting Output Modes

- Concise mode shows high-signal per-step summaries only. On failure, it prints the log path and
  a short failure tail.
- Verbose mode streams full command output to the terminal. Use this for deep local debugging.
- JSON mode emits one structured document to stdout; diagnostics and usage errors go to stderr.
- If concise output is too short for debugging, re-run the same command with
  `--format=text --verbosity=verbose`.

## Debugging Individual Linters

Run individual linters to isolate a failure:

```bash
linter markdown    # Markdown
linter lychee      # Local Markdown file and fragment links
linter yaml        # YAML
linter toml        # TOML
linter clippy      # Rust code analysis
linter rustfmt     # Rust formatting
linter shellcheck  # Shell scripts
linter cspell      # Spell checking
```

| Failure             | Fix                                     |
| ------------------- | --------------------------------------- |
| Unused dependency   | Remove from `Cargo.toml`                |
| Clippy warning      | Fix the underlying issue                |
| rustfmt error       | Run `cargo fmt`                         |
| Markdown lint error | Fix formatting per `.markdownlint.json` |
| Spell check error   | Add term to `project-words.txt`         |
| Test failure        | Fix the failing test or code            |
| Doc build error     | Fix Rust doc comment                    |
