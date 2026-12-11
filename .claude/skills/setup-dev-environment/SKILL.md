---
name: setup-dev-environment
description: "Set up a development environment from scratch: system packages, Rust toolchain, storage folders, linter, git hooks, smoke tests. Use when onboarding or on a fresh machine or clone."
metadata:
  author: torrust
  version: "1.2"
---

# Set Up the Development Environment

Full setup guide for a fresh clone of `torrust-tracker`. Follow the steps in order.

Reference: [How to Set Up the Development Environment](https://torrust.com/blog/how-to-setup-the-development-environment)

## Step 1: System Dependencies

Install the required system packages (Debian/Ubuntu):

```bash
sudo apt-get install libsqlite3-dev pkg-config libssl-dev make
```

> For other distributions, install the equivalent packages for SQLite3 development headers, OpenSSL
> development headers, `pkg-config`, and `make`.

### Command-line tools used by manual verification skills

Some skills (for example `run-tracker-locally` and `manual-torrent-cleanup-e2e`) shell out to
these common tools. They are preinstalled on Ubuntu, including the GitHub `ubuntu-latest` runner
image used by `.github/workflows/copilot-setup-steps.yml`, so that workflow does not install them.

| Tool   | Debian/Ubuntu package | Used for                                             |
| ------ | --------------------- | ---------------------------------------------------- |
| `ss`   | `iproute2`            | Confirming a tracker process bound its UDP/TCP ports |
| `curl` | `curl`                | Calling the REST and health-check APIs               |
| `jq`   | `jq`                  | Filtering JSON API responses                         |
| `rg`   | `ripgrep`             | Filtering command output and searching the tree      |

Install any that are missing:

```bash
sudo apt-get install iproute2 curl jq ripgrep
```

Only tools missing from the default runner image (Rust cargo tools, `linter`, git hooks) belong in
`copilot-setup-steps.yml`.

## Step 2: Rust Toolchain

```bash
rustup show                        # Confirm toolchain is active
rustup update                      # Update to latest stable
rustup toolchain install nightly   # Required for docs generation
```

The project MSRV is the `rust-version` of the root `Cargo.toml` (**1.98** since 2026-12-11). It follows
the [calendar-based MSRV policy](../../../docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md), so read the
manifest for the current value. The nightly toolchain is needed only for
`cargo +nightly doc` and certain pre-commit hook checks.

## Step 3: Build

```bash
cargo build
```

This compiles all workspace crates and verifies that all dependencies resolve correctly.

## Step 4: Create Storage Directories

The tracker writes runtime data (databases, logs, TLS certs, config) to `storage/`, which is
git-ignored. Create the required folders once:

```bash
mkdir -p ./storage/tracker/lib/database
mkdir -p ./storage/tracker/lib/tls
mkdir -p ./storage/tracker/etc
```

## Step 5: Install the Linter Binary

```bash
cargo install --locked torrust-linting@0.2.0 --bin linter
```

See the `install-linter` skill for external tool dependencies (markdownlint, yamllint, etc.).

## Step 6: Install Additional Cargo Tools

```bash
cargo install cargo-machete   # Unused dependency checker
```

## Step 7: Install Git Hooks

Install the project pre-commit hook (one-time, re-run after hook changes):

```bash
./contrib/dev-tools/git/install-git-hooks.sh
```

The hook runs `./contrib/dev-tools/git/hooks/pre-commit.sh` automatically on every `git commit`.
If an AI agent runs the command manually, prefer:

```bash
./contrib/dev-tools/git/hooks/pre-commit.sh --format=json
```

Retry with `--format=text --verbosity=verbose` only when deeper diagnostics are needed.

## Step 8: Smoke Test

Run the tracker with the default development configuration to confirm the build works:

```bash
cargo run
```

Expected output includes lines like:

```text
{"timestamp":"…","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading extra configuration from default configuration file: `./share/default/config/tracker.development.sqlite3.toml` ..."}
{"timestamp":"…","level":"INFO","kind":"log","target":"UDP TRACKER","message":"Started on: udp://0.0.0.0:6969"}
{"timestamp":"…","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"Started on: http://0.0.0.0:7070"}
{"timestamp":"…","level":"INFO","kind":"log","target":"API","message":"Started on: http://0.0.0.0:1212"}
{"timestamp":"…","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"Started on: http://127.0.0.1:1313"}
```

The tracker writes these JSON records on standard error; see [docs/logging.md](../../../docs/logging.md).

Press `Ctrl-C` to stop.

## Step 9: Verify Full Test Suite

```bash
cargo test --doc --workspace
cargo test --tests --benches --examples --workspace --all-targets --all-features
```

Both commands must exit `0` before any commit.

## Custom Configuration (Optional)

To run with a custom config instead of the default template:

```bash
cp share/default/config/tracker.development.sqlite3.toml storage/tracker/etc/tracker.toml
# Edit storage/tracker/etc/tracker.toml as needed
TORRUST_TRACKER_CONFIG_TOML_PATH="./storage/tracker/etc/tracker.toml" cargo run
```

## Agent Skills in VS Code (Optional)

Enable `chat.useAgentSkills` in the VS Code settings to activate discovery of the repository skills
under `.claude/skills/`. See the [Agent Skills specification](https://agentskills.io/specification).

## Useful Development Tools

- **DB Browser for SQLite** — inspect and edit SQLite databases: <https://sqlitebrowser.org/>
- **qBittorrent** — BitTorrent client for manual testing: <https://www.qbittorrent.org/>
- **imdl** — torrent file editor (`cargo install imdl`): <https://github.com/casey/intermodal>
