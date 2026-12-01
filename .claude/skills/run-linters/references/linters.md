# Linter Documentation

This document provides detailed documentation for each linter used in the Torrust Tracker project.

## Overview

The project uses the `linter` binary from
[torrust/torrust-linting](https://github.com/torrust/torrust-linting) as a unified wrapper around
all linters.

Install: `cargo install --locked torrust-linting@0.2.0 --bin linter`

## Rust Linters

### clippy

**Tool**: Rust's official linter.  
**Config**: `[workspace.lints.rust]` and `[workspace.lints.clippy]` in `Cargo.toml`, inherited by every member crate through `[lints] workspace = true`  
**Run**: `linter clippy`

Warnings are treated as errors: `[workspace.lints.rust]` denies `warnings`.
Do not suppress warnings with `#[allow(...)]` unless absolutely necessary.

**Critical lint levels** (from `[workspace.lints]` in `Cargo.toml`):

- `warnings` — all warnings are errors
- `unused` — unused items are errors
- `rust_2018_idioms` — enforces Rust 2018 idioms
- `future_incompatible`
- the clippy `all`, `pedantic`, `complexity`, `correctness`, `perf`, `style` and `suspicious` groups
  are denied; `nursery` is configured as `warn`, but the higher-priority denied `warnings` group
  makes its warnings errors

### rustfmt

**Tool**: Rust code formatter.  
**Config**: `rustfmt.toml`  
**Run**: `linter rustfmt`  
**Auto-fix**: `cargo fmt`

Key formatting settings:

- `max_width = 130`
- `group_imports = "StdExternalCrate"`
- `imports_granularity = "Module"`

## Documentation Linters

### markdownlint

**Tool**: markdownlint  
**Config**: `.markdownlint.json`  
**Run**: `linter markdown`

### cspell (Spell Checker)

**Tool**: cspell  
**Config**: `cspell.json`  
**Dictionary**: `project-words.txt`  
**Run**: `linter cspell`

Add technical terms to `project-words.txt` (one per line), then run
`./contrib/dev-tools/checks/format-project-words.sh`. The formatter uses `LC_ALL=C sort -u`;
the pre-commit hook runs it automatically and requests restaging if it changes the dictionary.

### lychee (Local Link Checker)

**Tool**: lychee
**Config**: `lychee.toml`
**Run**: `linter lychee`

`linter all` runs lychee in offline mode, validating maintained local Markdown file links and
fragments without making external network requests.

## Configuration Linters

### yamllint

**Tool**: yamllint  
**Config**: `.yamllint-ci.yml`  
**Run**: `linter yaml`

Expected: 2-space indentation, no trailing whitespace, newline at EOF.

### taplo

**Tool**: taplo  
**Config**: `.taplo.toml`  
**Run**: `linter toml`  
**Auto-fix**: `taplo fmt **/*.toml`

## Script Linters

### shellcheck

**Tool**: shellcheck  
**Run**: `linter shellcheck`

Checks all shell scripts. Use `[[ ]]` over `[ ]`, quote variables (`"$var"`), and avoid `eval`.
