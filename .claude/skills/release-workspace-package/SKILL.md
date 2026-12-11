---
name: release-workspace-package
description: Release one workspace package, or a crate in its own Torrust repository, to crates.io. Use when asked to publish a crate or tag a package release.
metadata:
  author: torrust
  version: "1.1"
---

# Release a Workspace Package

The steps live in one place, the source of truth:
[`docs/release-process/workspace-packages.md`](../../../docs/release-process/workspace-packages.md).
This skill does not copy them. Read that document first and follow it in order. To release the
tracker binary instead, use [`release-new-version`](../release-new-version/SKILL.md).

## Decide the Variant

| The crate lives in                      | Variant                                      | Tag                      |
| --------------------------------------- | -------------------------------------------- | ------------------------ |
| the `torrust-tracker` workspace         | "Workspace Package" (`releases/pkg/**` flow) | `pkg/<crate-name>/v<semver>` |
| its own repository (for example `torrust-server-lib`) | "Standalone-Repository Crate"  | `v<semver>`              |

## Agent Checklist

- [ ] Identify the crate, the variant and the new version; confirm the package has its own
      explicit `version`.
- [ ] For a workspace package, recompute the MSRV floor and list the pin changes since the
      previous release of the package, as the "MSRV Floor" section of the document says.
- [ ] Prepare the version-bump PR (version, changelog entry) and the preconditions from the
      document, including the dry run.
- [ ] Do the agent steps of "Who Does What" in the document only. Publish only if cargo is
      authenticated and the maintainer approved.
- [ ] Hand the maintainer the exact commit SHA and the commands for the branch push and the
      signed tag, as the document lists them. Agents never push to upstream.
- [ ] Create no GitHub release for a package.

## Rules

- Publish only from the merged commit; tag that exact commit.
- Never move or delete a pushed tag; never republish a published version.
- If the document and this skill disagree, the document wins; fix this skill.

## Skill Links

Review this skill when changing:

- `docs/release-process/workspace-packages.md` — the process this skill drives.
- `.github/workflows/deployment-packages.yaml` — the workflow that publishes a workspace package.
