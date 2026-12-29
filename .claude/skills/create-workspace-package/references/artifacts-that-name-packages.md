# Artifacts That Name Packages

Used by step 11 of [`create-workspace-package`](../SKILL.md). Edit each artifact whose condition
applies to the new package.

| Artifact                                                                                                                         | Applies when                                                                                                    |
| -------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Root `Cargo.toml` `members`                                                                                                      | Always                                                                                                          |
| Root `Cargo.toml` `default-members`                                                                                              | The crate is part of the tracker or its tests (tested inside the container image)                               |
| `.dockerignore` allow line                                                                                                       | The crate is outside `packages/`, `console/`, `src/`, `tests/`                                                  |
| `docs/packages.md` Package Catalog                                                                                               | Always (the table that matches the kind)                                                                        |
| `docs/packages.md` directory trees (`packages/`, `console/`, `contrib/`)                                                         | A directory is added under one of them                                                                          |
| `packages/AGENTS.md` layer diagram and per-layer notes                                                                           | The package belongs to a layer; a tool is added to the "not part of these layers" sentence                      |
| `deny.toml` `[bans].deny` entries and `wrappers` lists                                                                           | The package is in a restricted layer, depends on a restricted crate, or has a self dev-dependency for `testing` |
| `docs/packages.md` forbidden-edge tables                                                                                         | A new `deny.toml` entry adds a new kind of forbidden edge                                                       |
| `docs/media/packages/dependencies-workspace-packages.md`                                                                         | The package has normal dependencies on, or dependents among, workspace packages or external `torrust-*` crates  |
| `Cargo.toml` and README ("Where it fits") of dependent packages                                                                  | Another package depends on the new one                                                                          |
| `src/AGENTS.md` container table                                                                                                  | The root application wires the package's container                                                              |
| `tests/AGENTS.md`, `docs/architecture/` pages                                                                                    | They describe the area the package takes over                                                                   |
| `.claude/skills/release-new-version/SKILL.md`                                                                                    | The package depends on the root crate `torrust-tracker` (the skill names those manifests)                       |
| `.github/workflows/db-benchmarking.yaml`, `db-compatibility.yaml` and `contrib/dev-tools/checks/ci-gate/src/change_detection.rs` | The package needs a dedicated CI job group or path filter                                                       |
| `project-words.txt`                                                                                                              | The name or its docs add a word `cspell` does not know                                                          |
| A root ADR                                                                                                                       | The package is a new architectural boundary                                                                     |

No per-package edit is needed in the `Containerfile`, coverage configuration, workspace-wide
workflows, or the link-check globs.
