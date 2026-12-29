# Standard of Each Package Kind

Used by [`create-workspace-package`](../SKILL.md).

## All Kinds

- Own `version`, starting at `0.1.0`.
- `[lints] workspace = true`.
- A crate-level doc comment that names purpose and layer.
- At least one test.
- No `.gitignore` of its own.

## By Kind

| Property          | Library                   | Server                                | Unpublished tool          | Console tool              | Developer tool               |
| ----------------- | ------------------------- | ------------------------------------- | ------------------------- | ------------------------- | ---------------------------- |
| Directory         | `packages/`               | `packages/`                           | `packages/`               | `console/`                | `contrib/dev-tools/`         |
| Crate name        | `torrust-tracker-<dir>`   | `torrust-tracker-<dir>`               | `torrust-tracker-<dir>`   | `torrust-tracker-<name>`  | `<dir>`, no prefix           |
| Publication       | publishable               | publishable                           | `publish = false`         | publishable               | `publish = false`            |
| Manifest metadata | full                      | full                                  | `description`, `keywords` | full                      | `description`                |
| License           | workspace (AGPL)          | workspace (AGPL)                      | workspace                 | chosen per tool           | none                         |
| License text file | yes                       | yes                                   | no                        | yes                       | no                           |
| README            | template                  | template, design decisions if any     | short, free form          | template and user manual  | optional                     |
| `default-members` | by use (below) | by use (below) | no                        | no                        | no                           |
| `.dockerignore`   | not needed                | not needed                            | not needed                | not needed                | its own `!` line             |
| `deny.toml`       | if in a restricted layer  | banned crate with `wrappers`          | if it uses a restricted crate | if it uses a restricted crate | if it uses a restricted crate |
| `testing` feature | for a shared mock/fixture | for a server environment (rule A)     | no                        | no                        | no                           |
| Package Catalog   | main table                | main table                            | main table, _(unpublished)_ | "Console tools"         | "Workspace developer tools" or "Skill-owned tools" |

The library and server names follow the prefixes in
[package conventions](../../../../docs/packages.md#package-conventions). A library that other
projects use as a client may add a `-lib` suffix to keep the plain name free for the tool.

A library or a server is a default member only when it is part of the tracker or its tests, as
[`add-workspace-member`](../../add-workspace-member/SKILL.md) decides: a library that only a console
tool uses is not.

Only a tool may depend on the root crate `torrust-tracker`.

## License Text

Every publishable package carries the full text of the license its `Cargo.toml` declares, because
`cargo publish` packs only the package directory. A package that is not published carries none: the
root `LICENSE` covers it. A license text for code derived from another project is kept as well.

## Developer Tools

The code of the AI harness is planned to move to its own Cargo workspace
([draft](../../../../docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md)). For a
crate that moves, the workspace membership, inherited metadata, `.dockerignore` line and the
`cargo run -p <tool>` calls in hooks and CI change. Update this standard then.
