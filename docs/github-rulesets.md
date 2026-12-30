---
semantic-links:
  skill-links:
    - merge-pull-request
    - open-pull-request
  related-artifacts:
    - docs/adrs/20261013161419_stop_requiring_pull_request_rebases.md
    - .claude/skills/merge-pull-request/SKILL.md
    - contrib/dev-tools/git/github-merge.py
    - "issue #2507"
    - "issue #2525"
---

# GitHub Rulesets

GitHub repository settings are not in Git, so this document is the version-controlled record of the
rulesets that protect `torrust/torrust-tracker` and why each exists. Compare it with the live
configuration to detect a ruleset that was disabled, added, or changed without a record.

## Policy

- **Never disable a ruleset to merge a pull request.** A disabled ruleset is easily forgotten: in
  2026 the required-checks ruleset stayed disabled for months and took the force-push ban with it
  (issue #2507). No status check is required today, so a failing check never calls for disabling a
  ruleset: the maintainer decides from the CI state and the ACK (issue #2525).
- **No ruleset requires branches to be up to date.** Rebasing is recommended but not required
  ([ADR](adrs/20261013161419_stop_requiring_pull_request_rebases.md)); any required-checks rule
  keeps `strict_required_status_checks_policy` set to `false`.
- **Required checks must report on every pull request.** A skipped workflow reports nothing, and a
  required check that never reports blocks the merge forever. No status check is required today, by
  decision (issue #2525): checks are advisory, and the maintainer's signed ACK that names the head
  commit, with the merge flow, is the gate. Require a check again only if it reports on every pull
  request.
- **Change a ruleset and this document together.** Record the change, and the reason, in the same
  pull request or in the issue that authorized it.

## Active Rulesets

Repository role `2` in a bypass list is the Maintain role.

| ID       | Target                                                  | Rules                                                                                                                                                       | Bypass           | Why                                                                                                                                                                                                    |
| -------- | ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 87085    | All branches except `dependabot`, `releases`, `staging` | Deny create; deny delete; require a pull request (0 approvals, dismiss stale reviews on push, extra approval for unattributed changes, merge/squash/rebase) | None             | Changes reach `develop` and `main` only through pull requests. The maintainer merge tool's signed merge push is accepted because it merges an open pull request whose recorded base is the branch tip. |
| 25068452 | All branches except `dependabot`, `staging`             | Deny force push (`non_fast_forward`)                                                                                                                        | None             | Published history is never rewritten. Kept in its own ruleset so it is never switched off together with a checks rule.                                                                                 |
| 94133    | All branches                                            | Require signed commits                                                                                                                                      | None             | Every commit is attributable to a verified key; GitHub's "Update branch" commits are signed by GitHub and pass.                                                                                        |
| 86945    | `releases/**`                                           | Deny create; deny delete                                                                                                                                    | Maintain, always | Only maintainers create or delete release branches.                                                                                                                                                    |
| 94096    | `releases/**`                                           | Require deployment `dockerhub-torrust`; deny update                                                                                                         | None             | A release branch is immutable after creation and is published to Docker Hub.                                                                                                                           |
| 90587    | `staging/**`                                            | Deny create, update, delete, and force push                                                                                                                 | Maintain, always | Only maintainers drive the `develop` → `staging/main` → `main` release pipeline.                                                                                                                       |
| 87069    | Tags except `v*.*.*`                                    | Deny create                                                                                                                                                 | None             | Only version tags exist.                                                                                                                                                                               |
| 94135    | All tags                                                | Require signed; deny update, delete, and force push                                                                                                         | None             | Published tags are signed and immutable.                                                                                                                                                               |
| 94130    | `v*.*.*` tags                                           | Deny create                                                                                                                                                 | Maintain, always | Only maintainers create version tags.                                                                                                                                                                  |

Rulesets 94237 (force-push ban with 16 required checks, disabled since 2026-05-05), 19245352
(Copilot code review, created and disabled by GitHub), and 87098 (no rules) were deleted on
2026-10-14; their full definitions are kept with the issue #2507 evidence.

## Reading a Pull Request's Merge State

GitHub's `mergeStateStatus` (`mergeable_state` in the REST API) depends on the token that asks. It is
not a property of the pull request alone: two tokens can read different values at the same moment.

On 2026-12-29 pull request #3394, which changed a file under `.github/workflows/`, read `blocked` to
a contributor token with only the `public_repo` scope, and `unstable` to an anonymous read and to a
maintainer's account. Pull request #3367, which also changed a workflow file, read `BLOCKED` to its
author's token with every check passing, and the maintainer merge tool merged it with no error.

The likely reason is that the contributor token has no `workflow` scope. According to
[GitHub's documentation](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps),
a token needs that scope to add or update a workflow file, unless the same file with the same contents
is already on another branch of the repository. GitHub does not document that the merge state then
reads `blocked`, but the reads fit, including the exception: a Dependabot pull request that changes
workflow files read `unstable` to the same token while its branch was in this repository, and
`blocked` after the branch was deleted.

`BLOCKED` alone does not predict that the maintainer merge tool is refused, because the tool pushes a
signed merge commit and does not use the merge API. It is not a reason to ask for an approval or to
change a ruleset. Report the readiness checks of the
[`merge-pull-request`](../.claude/skills/merge-pull-request/SKILL.md#merge-readiness) skill instead.

Two other things look related to a blocked merge and do not gate it:

- **The automatic review request for the maintainers team.** [`.github/CODEOWNERS`](../.github/CODEOWNERS)
  assigns the files under `.github/` to `@torrust/maintainers`, so GitHub requests that team's review
  on every pull request that changes one of them, once it is not a draft. Ruleset 87085 does not
  require a review from code owners (`require_code_owner_review` is `false`).
- **The extra approval for unattributed changes.** Ruleset 87085 has
  `require_extra_approval_for_unattributed_changes` set to `true`, which is GitHub's default. According
  to [GitHub's documentation](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets),
  it adds one approval to a pull request that Copilot opens under its own identity, and it has no
  effect when the ruleset requires zero approvals, as this one does. The feature was in public preview
  on 2026-12-30, so it can change.

## Checking for Drift

List the live rulesets and the rules that apply to a branch:

```sh
gh api repos/torrust/torrust-tracker/rulesets --jq '.[] | "\(.id) \(.enforcement) \(.name)"'
gh api repos/torrust/torrust-tracker/rules/branches/develop --jq '[.[].type] | join(",")'
```

Every listed ruleset must be `active` and appear in the table above. For `develop`, the expected
rules are `creation,pull_request,deletion,non_fast_forward,required_signatures`.
