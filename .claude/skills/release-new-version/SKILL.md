---
name: release-new-version
description: "Release a new tracker version: version bump, staging branch, PR to main, tag, crate publication, merge-back. Use when asked to release or cut version vX.Y.Z."
metadata:
  author: torrust
  version: "1.2"
---

# Release New Version

Primary reference: [`docs/release-process/tracker.md`](../../../docs/release-process/tracker.md)

This skill releases the **tracker binary** only. To release a workspace package or a standalone crate,
use the [`release-workspace-package`](../release-workspace-package/SKILL.md) skill.

## Release Steps (Mandatory Order)

1. Stage `develop` → `staging/main`
2. Create release commit (bump version)
3. PR `staging/main` → `main`
4. Push `main` → `releases/vX.Y.Z`
5. Create signed tag `vX.Y.Z` on that branch
6. Verify deployment workflow + crate publication
7. Create GitHub release
8. Stage `main` → `staging/develop` (merge-back)
9. Bump next dev version, PR `staging/develop` → `develop`

Do not reorder these steps.

## Version Naming Rules

- Version in code: `X.Y.Z` (release) or `X.Y.Z-develop` (development)
- Git tag: `vX.Y.Z`
- Release branch: `releases/vX.Y.Z`
- Staging branches: `staging/main`, `staging/develop`

## Pre-Flight Checklist

Before starting:

- [ ] Clean working tree (`git status`)
- [ ] `develop` branch is up to date with `torrust/develop`
- [ ] All CI checks pass on `develop`
- [ ] Working version in manifests is `X.Y.Z-develop`
- [ ] MSRV floor recomputed, and the pin changes since the previous release listed for the
      release notes (step 1 of the primary reference)

## Commands

### 1) Stage develop → staging/main

```bash
git fetch --all
git push --force torrust develop:staging/main
```

### 2) Create Release Commit

```bash
git stash
git switch staging/main
git reset --hard torrust/staging/main
# Edit the `torrust-tracker` version in the root `Cargo.toml` and the
# `torrust-tracker` requirement of every manifest that depends on it
# (`packages/e2e-tools/Cargo.toml`, `packages/hung-component-tracker/Cargo.toml`;
# list them with `grep -rl --include=Cargo.toml '^torrust-tracker = ' packages`):
#   change X.Y.Z-develop → X.Y.Z
git add -A
git commit -S -m "release: version X.Y.Z"
git push torrust
```

Bump only the `torrust-tracker` version and every requirement on it (a pre-release such as
`3.0.1-develop` matches only a requirement that names a pre-release of `3.0.1`). Workspace packages version independently (see
[the ADR](../../../docs/adrs/20260629000000_adopt_independent_package_versioning.md)),
so do not edit their versions here.

### 3) PR staging/main → main

Create PR: "Release Version X.Y.Z" (title format)  
Base: `torrust/torrust-tracker:main`  
Head: `staging/main`  
Merge after CI passes.

### 4) Push releases/vX.Y.Z branch

```bash
git fetch --all
git push torrust main:releases/vX.Y.Z
```

### 5) Create Signed Tag

```bash
git switch releases/vX.Y.Z
git reset --hard torrust/releases/vX.Y.Z
git tag --sign vX.Y.Z
git push --tags torrust
```

### 6) Verify Deployment Workflow

Check the
[deployment workflow](https://github.com/torrust/torrust-tracker/actions/workflows/deployment.yaml)
ran successfully and that `torrust-tracker` X.Y.Z is on crates.io. The workflow publishes only
`torrust-tracker`; the dependency crates were already published independently by
`deployment-packages.yaml`.

### 7) Create GitHub Release

Create a release from tag `vX.Y.Z` after the deployment workflow passes. Record in its notes every
MSRV raise since the previous release, as step 7 of the primary reference says.

### 8) Merge-back: Stage main → staging/develop

```bash
git fetch --all
git push --force torrust main:staging/develop
```

### 9) Bump Next Dev Version

```bash
git stash
git switch staging/develop
git reset --hard torrust/staging/develop
# Edit the `torrust-tracker` version in the root `Cargo.toml` and the
# `torrust-tracker` requirement of every manifest that depends on it
# (`packages/e2e-tools/Cargo.toml`, `packages/hung-component-tracker/Cargo.toml`;
# list them with `grep -rl --include=Cargo.toml '^torrust-tracker = ' packages`):
#   change X.Y.Z → (next)X.Y.Z-develop (e.g. 3.0.0 → 3.0.1-develop)
git add -A
git commit -S -m "develop: bump to version (next)X.Y.Z-develop"
git push torrust
```

Create PR: "Version X.Y.Z was Released"  
Base: `torrust/torrust-tracker:develop`  
Head: `staging/develop`

## Failure Handling

- **Deployment workflow failed**: fix and rerun on same release branch
- **Crate already published**: do not republish; cut a patch release
- **Partial state (tag exists but branch doesn't)**: investigate before proceeding
