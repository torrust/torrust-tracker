---
name: create-workspace-package
description: Create a new package or crate in the Cargo workspace. Use when adding a library, server, console tool, benchmark or developer tool.
metadata:
  author: torrust
  version: "1.0"
  semantic-links:
    related-artifacts:
      - Cargo.toml
      - deny.toml
      - packages/AGENTS.md
      - docs/packages.md
      - docs/templates/PACKAGE-README.md
      - docs/release-process/workspace-packages.md
      - .claude/skills/add-workspace-member/SKILL.md
      - .claude/skills/add-rust-dependency/SKILL.md
      - .claude/skills/create-adr/SKILL.md
      - .claude/skills/release-new-version/SKILL.md
---

# Create a Workspace Package

This skill is the ordered checklist for adding a crate to the Cargo workspace. Follow the steps in
order. The **Kinds** column says which crates a step applies to; skip the others.

Before the first step, read [the package design rule](../../../docs/packages.md#package-design-rule):
a package is highly cohesive, loosely coupled and usable on its own by a third-party project.

## Kinds

| Kind             | Where                                                           |
| ---------------- | --------------------------------------------------------------- |
| Library          | `packages/<name>/`                                              |
| Server           | `packages/<name>/`                                              |
| Unpublished tool | `packages/<name>/` (tool or benchmark, `publish = false`)       |
| Console tool     | `console/<name>/`                                               |
| Developer tool   | `contrib/dev-tools/<group>/<name>/`, or inside a skill's folder |

[`references/package-kinds.md`](references/package-kinds.md) holds the standard of each kind: crate
name, publication, license, README and tests.

## Checklist

| Step | What                                                                                                                                                                                                                                             | Kinds                                                                |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------- |
| 1    | Decide that a new package is the right boundary ([design rule](../../../docs/packages.md#package-design-rule)). For a new architectural boundary, write a root ADR with [`create-adr`](../create-adr/SKILL.md).                                   | All                                                                  |
| 2    | Choose the kind, layer, directory, crate name (prefixes in [package conventions](../../../docs/packages.md#package-conventions)), license, and whether it is publishable.                                                                        | All                                                                  |
| 3    | Create the directory and `Cargo.toml`: see [Manifest](#manifest).                                                                                                                                                                                | All                                                                  |
| 4    | Declare dependencies. External: [`add-rust-dependency`](../add-rust-dependency/SKILL.md). Workspace: `version` and `path`. Only a dev-dependency of the package on itself (step 10) has `path` alone.                                             | All                                                                  |
| 5    | Write `src/lib.rs` or `src/main.rs` with a crate-level doc comment that names purpose and layer, and at least one test (a doc test is enough for a simple utility crate).                                                                        | All                                                                  |
| 6    | Write `README.md` from [`PACKAGE-README.md`](../../../docs/templates/PACKAGE-README.md).                                                                                                                                                         | Publishable (others: a short free-form one)                          |
| 7    | Put the full text of the declared license in the package directory.                                                                                                                                                                              | Publishable                                                          |
| 8    | Add it to the workspace with [`add-workspace-member`](../add-workspace-member/SKILL.md): `members`, `default-members`, `.dockerignore`.                                                                                                          | All                                                                  |
| 9    | Enforce the layer in [`deny.toml`](../../../deny.toml): add the entry the layer needs. For each restricted crate it depends on, first check that the [layer rules](../../../docs/packages.md#layer-boundary-enforcement) permit the edge, and only then add the crate to its `wrappers`. A new kind of forbidden edge also goes in the tables of `docs/packages.md`. | A crate in a restricted layer, or one that depends on such a crate   |
| 10   | Add a `testing` feature only when rule A or D of the [test support ADR](../../../docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md) applies: see [Test support](#test-support).                                  | Server; library with a shared mock or fixture                        |
| 11   | Update the documents that name packages: [`artifacts-that-name-packages.md`](references/artifacts-that-name-packages.md).                                                                                                                        | All (each item when it applies)                                      |
| 12   | CI needs nothing by default. A dedicated job needs a path filter in its workflow and in `ci-gate`; a crate that depends on the root crate goes in the list of [`release-new-version`](../release-new-version/SKILL.md).                           | When it applies                                                      |
| 13   | Run every command in [Verification](#verification).                                                                                                                                                                                              | All                                                                  |
| 14   | Publish the first release with [the package release process](../../../docs/release-process/workspace-packages.md).                                                                                                                                | Publishable                                                          |

A package gets its own `docs/adrs/` collection with its first ADR that meets the criteria of the
[ADR placement ADR](../../../docs/adrs/20260830124000_place_adrs_by_decision_scope.md), not before.

## Manifest

- Inherit `authors`, `edition`, `repository`, `rust-version` and `homepage` with
  `.workspace = true`.
- Set an own `version = "0.1.0"`
  ([independent versioning](../../../docs/adrs/20260629000000_adopt_independent_package_versioning.md))
  and `[lints] workspace = true`.
- Publishable: `publish.workspace = true`, `license.workspace = true` (or the crate's own),
  `readme`, `description`, `keywords` (5 at most) and `categories`. Set no `documentation` field:
  crates.io then links the crate's docs.rs page.
- Not publishable: `publish = false` and `description`.

## Test Support

Rule A covers a server environment that other packages' tests start; rule D covers a mock or
fixture that other packages' tests use. When one applies, the ADR requires:

- the `testing` feature, with a comment that says what it gates;
- a path-only dev-dependency of the package on itself that enables the feature;
- the self entry in the `wrappers` of the package in `deny.toml`, only when it has a ban entry there;
- a `cargo machete` ignore entry when no target of the package names the crate.

## Verification

```sh
cargo metadata --no-deps --format-version 1 > /dev/null
cargo machete --with-metadata
cargo deny check bans
cargo test -p <crate>
cargo test --doc -p <crate>   # only for a crate with a library target
docker build --target recipe --file Containerfile .
linter all
./contrib/dev-tools/git/hooks/pre-commit.sh
```

For a publishable crate also run the packaging check of the pre-push hook:

```sh
cargo +stable package --workspace --no-verify --allow-dirty
```

`cargo package -p <crate>` is not a substitute: it builds against the versions of the workspace
dependencies that are on crates.io, which can be missing or older than the local ones.

`cargo test --doc` fails with `no library targets found` for a binary-only crate.

## Skill Links

Review this skill when one of these artifacts changes:

- `Cargo.toml`
- `deny.toml`
- `packages/AGENTS.md`
- `docs/packages.md`
- `docs/templates/PACKAGE-README.md`
- `docs/release-process/workspace-packages.md`
- `.claude/skills/add-workspace-member/SKILL.md`
- `.claude/skills/add-rust-dependency/SKILL.md`
- `.claude/skills/create-adr/SKILL.md`
- `.claude/skills/release-new-version/SKILL.md`
