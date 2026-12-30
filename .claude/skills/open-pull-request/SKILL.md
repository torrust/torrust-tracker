---
name: open-pull-request
description: "Open a pull request from a feature branch with the GitHub CLI: fork base and head, title and body conventions, checks after. Use when asked to open a PR or submit a branch for review."
metadata:
  author: torrust
  version: "1.6"
---

# Open a Pull Request

## CLI vs MCP Decision Rule

- **Inner loop (fast local branch work):** prefer GitHub CLI (`gh pr create`).
- **Outer loop (cross-system coordination):** use MCP tools for structured/authenticated access.

## Pre-flight Checks

Before opening a PR:

- [ ] Working tree is clean: `git status --short` has no output. **Do not open a PR while any tracked or untracked change is present.** Commit the intended changes, or deliberately discard/stash unrelated changes first.
- [ ] Upstream target repository confirmed from workspace metadata (`Cargo.toml` → `repository`)
- [ ] Branch is based on a recent upstream `develop` (`<upstream-remote>/develop`): run `git fetch <upstream-remote>`, then check `git log --oneline HEAD..<upstream-remote>/develop`. Rebasing before opening the PR is recommended and is required when the branch conflicts with `develop` (see [Keeping the branch up to date](#keeping-the-branch-up-to-date)).
- [ ] Branch is pushed to your fork remote
- [ ] Commits are GPG signed (`git log --show-signature -n 1`)
- [ ] All pre-commit checks passed (`linter all`, `cargo machete`, tests)
- [ ] PR body claims are aligned with the actual commit range (`<upstream-remote>/develop..HEAD`)
- [ ] If manual verification used temporary local-only patches, PR body explicitly says they are not included
- [ ] PR body paragraphs are written as single continuous lines (no hard line wrapping)

### Required pre-flight order

Run these checks immediately before `gh pr create` or an equivalent MCP creation request:

```bash
git status --short
git fetch <upstream-remote>
git log --oneline HEAD..<upstream-remote>/develop
```

Stop if the first command prints any path: restore a clean working tree first, so no uncommitted changes are accidentally omitted from, or confused with, the proposed commit range. If the final command prints commits, rebase on the fetched upstream `develop` before creating the PR unless that would be a bottleneck; the rebase is required when the branch conflicts with `develop`. A clean working tree is required both before rebasing and before opening the PR.

### Keeping the branch up to date

Rebasing onto the latest upstream `develop` is **recommended, not required**, as recorded in the
[ADR to stop requiring pull-request rebases](../../../docs/adrs/20261013161419_stop_requiring_pull_request_rebases.md).
A rebase detects integration problems before merge; the requirement was dropped only to reduce CI
CPU consumption and runner costs. Rebase:

- when opening a PR;
- when you know `develop` has changed since your last push; and
- in general, whenever you can and it is not a bottleneck or a problem.

Skip a recommended rebase that would be a bottleneck or a problem, for example when a queue of open
PRs would rerun expensive CI after every merge, or when an in-progress review round cites the
current commit ids. A rebase or other update is **required** only when:

1. the branch conflicts with `develop`;
2. it needs a change that landed on `develop` later, or a reviewer asks for the combination to be
   tested before merge; or
3. the maintainer merge tool refuses it because GitHub's recorded base is stale and its own
   refresh is unavailable (see the `merge-pull-request` skill).

```bash
# Identify the upstream remote (commonly "torrust"; verify with git remote -v)
UPSTREAM_REMOTE=torrust  # replace if your remote has a different name

git fetch $UPSTREAM_REMOTE
git rebase $UPSTREAM_REMOTE/develop

# Then push (use --force-with-lease when rewriting history)
git push --force-with-lease <fork-remote> <branch-name>
```

Because a rebase rewrites the branch's commit ids and rebases still happen, no durable reference may
cite a PR-branch commit by id. Durable references are repository artifacts (issue specs, evidence
files, review audits), the PR body, which the maintainer merge tool copies into the merge commit,
and review replies, which stay on GitHub after the branch is rewritten.
Cite the Conventional Commit subject instead; ids are durable only once on `develop`. The rule holds
whether or not the branch is ever rebased: an id cited during a normal review round becomes wrong at
the next rebase. Run this check from the repository root before every push that changes an issue
spec, evidence file, or review audit, and before pushing after a rebase:

```bash
UPSTREAM_REMOTE=torrust  # replace if your remote has a different name

(
git fetch -q "$UPSTREAM_REMOTE" "refs/heads/develop:refs/remotes/$UPSTREAM_REMOTE/develop" || exit 1
git diff -z --name-only --diff-filter=d "$UPSTREAM_REMOTE/develop"...HEAD |
  xargs -0 -r grep -IohE '\b[0-9a-f]{7,40}\b' | sort -u |
  while read -r token; do
    git rev-parse -q --verify "$token^{commit}" >/dev/null 2>&1 || continue
    git merge-base --is-ancestor "$token" "$UPSTREAM_REMOTE/develop" ||
      echo "PR-branch commit id: $token"
  done
)
```

After a successful fetch, empty output means the current working-tree text of changed files
yielded no token that resolved to a local commit outside `develop`. Check unresolved references
separately. The output is the result, not the exit status: when no changed file holds a hexadecimal
token, `grep` matches nothing and `xargs` exits 123, so a caller that sets `pipefail` sees a failure
on a clean branch.
The subshell stops the scan if the fetch fails without closing an interactive shell. On success,
the fetch updates the remote-tracking ref used by the scan, even when the remote's configured fetch
mapping excludes `develop`. A stale local copy can put commits that landed on `develop` since the
last fetch into the diff and report the ids they cite. The check scans every changed text file, not
only the issue folder, so it also covers review audits and evidence files.
It keeps all-digit tokens, because an abbreviated commit id can be all digits. It reports a token
only when it resolves to a local commit outside `develop`, so `develop` commits, info-hashes,
checksums, GitHub review or comment IDs, and decimal values pass without a manual read. It skips
ids it cannot resolve: commits that exist only on another fork, ambiguous abbreviations, and tokens
that name a blob or a tree, whose error message it discards. It covers only the worktree; the PR
body and review replies are a manual read.

<!-- markdownlint-disable-next-line MD028 -->

> Important:
>
> - Never push directly to `develop` or `main`.
> - Always open the PR in the **upstream repository**, not in your fork.
> - For merges into `develop` or `main`, the PR head must be a fork branch (`<fork-owner>:<branch>`), not an upstream branch.
> - Remote names vary by contributor (`josecelano`, `origin`, `torrust`, `upstream`, etc.); resolve remotes dynamically.
>
> Resolve upstream from `Cargo.toml` (`repository = "https://github.com/torrust/torrust-tracker"`) and use that value for `gh pr create --repo ...`.

## Commit History and Pull-Request Scope

These rules apply to every branch and pull request.

- **Keep intermediate commits.** Do not squash, fixup, or rewrite a branch's history to hide steps
  that were later superseded. The sequence of a mistake and its correction is deliberately
  preserved as training material for humans and AI agents. Never propose squashing as a cleanup.
- **Rebasing** onto `develop` follows [Keeping the branch up to date](#keeping-the-branch-up-to-date).
- **Other rewrites** of an unmerged pull request's history, such as splitting a commit that mixes
  independent changes or rewording a commit message that does not describe its diff, are allowed
  but not ideal; agents may do them on their own judgment. Prefer a new commit on top when it
  achieves the same result, especially during a review round, whose cited commit ids a rewrite
  invalidates. A rewrite may separate or reorder steps but must keep every one of them, including
  superseded steps and corrections. After it, confirm the final tree is unchanged unless the
  rewrite intends a change, and push with `--force-with-lease`. Replace every old commit id in
  repository artifacts and the PR body with the commit's Conventional Commit
  subject, not with its new id, which a later rewrite can change too. Review comments cannot be
  edited, so map the ids they cite to commit subjects in the pull request's review audit. Say in
  the PR body that the history was rewritten. Never rewrite `develop`, `main`, or merged history.
- **Minor improvements ride along.** Minor process, skill, or documentation improvements learned
  while doing the work may ride along in the PR that produced them, even when unrelated to the PR's
  runtime change, as long as each lives in its own commit with the right Conventional Commits type
  (`docs(...)`, `chore(...)`). Splitting them into separate PRs is unnecessary bureaucracy for
  changes that will be merged immediately; do not propose it by default. Substantial changes (new
  agents, ADRs, workflow redesigns) still get their own issue and PR.

## Title and Description Convention

### Body Formatting for GitHub

Before opening the PR, review and reformat the body text following the `write-markdown-docs`
checklist for GitHub surfaces:

- Write each paragraph as a **single continuous line** — do not hard-wrap at any fixed column width
- Use GitHub Flavored Markdown (GFM) conventions
- Check for accidental `#NUMBER` autolinks (only use `#NUMBER` for intentional issue/PR references)

### Title

The maintainer merge tool (`contrib/dev-tools/git/merge-pull-request.sh`, which runs the vendored
`contrib/dev-tools/git/github-merge.py`) copies the PR title verbatim into the merge commit
subject, so the title becomes permanent `develop` history:

```text
PR title:      feat(tracker-core): [#42] add peer expiry grace period
Merge subject: Merge torrust/torrust-tracker#123: feat(tracker-core): [#42] add peer expiry grace period
```

- Write the title as a single Conventional Commits line (`type(scope): summary`, the types in the
  `commit-changes` skill) that reads well as that subject.
- Do not put the PR number in the title; the merge tool prepends it.
- Include an issue reference `[#<issue>]` only for the issue the PR implements or closes, so the
  merge commit links that issue; a merely related or already-closed issue belongs in the PR body
  (`Related to #N`).

Examples:

- `feat(tracker-core): [#42] add peer expiry grace period`
- `docs(agents): [#1697] set up basic AI agent configuration`

PR body must include:

- Summary of changes
- Files/packages touched
- Validation performed
- Issue link, unless the PR is for work without an issue (see [Issue Linking Rules](#issue-linking-rules))

PR body must not include:

- Claims about code changes that are not present in the branch diff
- Ambiguous wording that mixes temporary local verification patches with committed implementation

## Issue Linking Rules

GitHub auto-closes an issue when a merged PR body contains `Closes #N`, `Fixes #N`, or `Resolves #N`.
Choose the correct keyword based on what the PR contains:

| PR type                                                                                 | Keyword to use  | Example            |
| --------------------------------------------------------------------------------------- | --------------- | ------------------ |
| **Spec-only** — PR contains only the issue spec document, no implementation             | `Related to #N` | `Related to #1780` |
| **Related** — PR informs the issue or implements part of it, without resolving it       | `Related to #N` | `Related to #1780` |
| **Implementation** — PR implements the issue (whether or not it also includes the spec) | `Closes #N`     | `Closes #1780`     |

> **Rule:** only use `Closes`/`Fixes`/`Resolves` when the PR fully resolves the issue. The last
> implementation PR of an issue does, also when it leaves a known gap, if each known gap is recorded as
> a follow-up: in a specification that is updated, in a new draft, or in an issue created with its open
> specification. A gap that only a GitHub comment or an issue body names is not recorded.
> A spec-only PR does **not** resolve the issue — use `Related to #N` to avoid auto-closing it.
> Exception: the spec-only PR that records a legacy issue which is already done (the `create-issue` skill, "Legacy
> Issues") puts the spec in `docs/issues/closed/` and says `Closes #N`, because merging it closes the issue.

A PR for work without an issue, such as a trivial dependency update, has no issue link. When that work is
a draft specification, the body says that no GitHub issue exists yet, and it says `Related to #N` only for
the parent EPIC or another related issue, as
[create-issue](../create-issue/SKILL.md#keep-an-approved-draft-without-an-issue) describes.

The keyword closes the issue wherever it appears in the body, including a sentence that only
mentions it (for example "the link will change to `Closes #N` later"): the merge tool copies the
whole body into the merge commit. The branch commit messages land on `develop` too, and GitHub acts
on a keyword in any of them. A negated mention closes the issue too: the body of PR #2613 said "Does
not close #2606" and closed #2606 on merge. So does an adjective, because `closed` is one of the
keywords: "see the closed #N spec" closes #N. Do not write a closing keyword followed by an issue
reference anywhere in the title, the body or a commit message of a PR that must not close that issue;
write "Related to #N" and describe the remaining work without the keyword. Before creating or editing
the title or body, and before pushing commits, scan them. The pattern covers the reference forms
GitHub accepts after a keyword (`#N`, `owner/repo#N`, and an issue URL), with or without a colon. It
guards the keyword with `(^|[^[:alnum:]_])` instead of `\b`, because `\b` is not portable across
`grep -E` implementations. Define it once and reuse it:

```bash
PATTERN='(^|[^[:alnum:]_])(close[sd]?|fix(e[sd])?|resolve[sd]?):?[[:space:]]+([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+#[0-9]+|#[0-9]+|https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/issues/[0-9]+)'
grep -niE "$PATTERN" <body-file>
```

Commit messages are wrapped, so a line-based `grep` misses a keyword whose reference wraps to the
next line. Fold the newlines before scanning the messages, and print the matches with `-o`, because
the folded input is a single line. The `--COMMIT--` line keeps the messages apart, so a keyword that
ends one message cannot match a reference that starts the next:

```bash
git log --format='%B%n--COMMIT--' <upstream-remote>/develop..HEAD | tr '\n' ' ' | grep -oiE "$PATTERN"
```

A commit message that matches cannot be fixed after the merge. Reword it before the merge, using the
[history rules](#commit-history-and-pull-request-scope).

The merge commit subject carries the PR title (`Merge <ref>: <title>`), so a title that pairs a
keyword with an issue closes it the same way. Scan the title with the same pattern:

```bash
gh pr view <pr-number> --json title --jq .title | grep -niE "$PATTERN"
```

### Identifying the PR type

Before writing the PR body, check the diff:

```bash
git diff <upstream-remote>/develop...HEAD --name-only
```

- Diff touches only `docs/issues/` → spec-only → use `Related to #N` (`Closes #N` only for the closed spec of a legacy issue that is already done; a draft without an issue follows the paragraph under the table)
- Diff touches source code, tests, or other non-spec files → implementation → use `Closes #N`
- Diff touches both spec and implementation → combined → use `Closes #N`

A `Closes #N` above holds only when the PR fully resolves the issue (see the rule under the table,
which also covers a known gap recorded as a follow-up): a PR that implements one slice of an issue
that later PRs finish, or that only informs the issue, uses `Related to #N`.

## Option A (Preferred): GitHub CLI

```bash
gh pr create \
  --repo <upstream-owner>/<upstream-repo> \
  --base develop \
  --head <fork-owner>:<branch-name> \
  --title "<title>" \
  --body "<body>"
```

Example upstream resolution from `Cargo.toml`:

```bash
UPSTREAM_REPO=$(grep '^repository\s*=\s*"https://github.com/' Cargo.toml | sed -E 's#.*github.com/([^\"]+).*#\1#')
gh pr create --repo "$UPSTREAM_REPO" --base develop --head <fork-owner>:<branch-name> --title "<title>" --body "<body>"
```

If successful, `gh` prints the PR URL.

## Option B: GitHub MCP Tools

When MCP pull request management tools are available, create the PR with:

- `base`: `develop`
- `head`: `<fork-owner>:<branch-name>`
- Capture and share the resulting PR URL.

## After Opening: Record the PR Number

When the issue spec records the pull request (for example `related-pr`, a slice table or the progress
log), fill in the number, commit it and push it right after opening the PR, before the reviews and
the `ACK`. The number does not exist earlier, and a later push makes an `ACK` stale. If the commit was
left out, push it anyway: never hold it back to protect an `ACK`.

## After Opening: Run the Review Loop

Opening the pull request does not end the task. Unless the contributor said otherwise, do not stop
and do not ask them to tell you when to look. Run the review loop in
[`wait-for-pr-review`](../wait-for-pr-review/SKILL.md).

The loop waits for the reviewers without spending tokens and watches the CI checks, fixing the ones
that fail. It processes each review with
[`process-pr-review`](../process-pr-review/SKILL.md), pushes fixes, and waits again.

The loop stops and asks the contributor at the limits that skill defines: more than 5 rounds of
review fixes, or more than 5 head commits with failed checks. That many rounds usually point at a
problem with the agent or the harness, not with the code.

## Post-creation Validation

- [ ] PR targets `torrust/torrust-tracker:develop`
- [ ] Head branch is correct
- [ ] CI workflows started
- [ ] The issue spec records the PR number, when it has a place for it, and that commit is pushed
- [ ] Issue linked with the correct keyword (`Related to` for a spec-only PR or one that does not resolve the issue, `Closes` for a PR that resolves it, including the closed spec of a legacy issue that is already done), or the PR is for work without an issue, and the body of a draft specification says that no issue exists yet
- [ ] Title, body and branch commit messages scanned with the closing-keyword commands from [Issue Linking Rules](#issue-linking-rules); every match is an issue this PR closes
- [ ] PR body still matches branch diff and commit history after final rebases/edits
- [ ] The review loop is running (or the contributor said not to run it)

Quick body-accuracy verification:

```bash
gh pr view <pr-number> --repo <upstream-owner>/<upstream-repo> --json body
git diff --name-only <upstream-remote>/develop...HEAD
git log --oneline <upstream-remote>/develop..HEAD
```

## Troubleshooting

- `fatal: ... does not appear to be a git repository`: push to correct remote (`git remote -v`)
- `A pull request already exists`: open existing PR URL instead of creating new
- Permission errors on upstream: use `owner:branch` fork syntax
