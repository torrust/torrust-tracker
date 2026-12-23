---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3333-3194-specs-recent-bugs-and-chores/ISSUE.md
last-updated-utc: "2026-12-23 18:20"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-22 18:55
- Artifact under test: branch `3333-batch-2-recent-specs`, cut from `torrust/develop` at `b957f476a`
- Operating system / environment: Linux, bash; issues read with `gh-bot issue view --json body,comments`
- Prerequisites: the six issues had no folder in `docs/issues/` when the batch started; #2986 and #3095 already had one

## Verification Processes

### V1 - Open each spec by its path (M1)

- Goal: folder name, `github-issue` and `spec-path` agree with the issue.
- Status: `DONE`

#### Steps Performed

1. `ls -d docs/issues/open/{3124,3069,3085,2941,3058,2332}-*`
2. `grep -E "^(github-issue|spec-path|epic|status):"` over each `ISSUE.md`
3. The frontmatter validator over the seven folders, run again on tracked files (the first run, made before `git add`, read no file; see Failures and Follow-up): `cargo run -q --package frontmatter-validator --bin frontmatter-validator -- <folders>`

#### Observed Result

```text
docs/issues/open/3124-shared-cli-output-contract-crate
status: planned
epic: null
github-issue: 3124
spec-path: docs/issues/open/3124-shared-cli-output-contract-crate/ISSUE.md
docs/issues/open/3069-ci-pr-coverage-upload-not-running
status: planned
epic: null
github-issue: 3069
spec-path: docs/issues/open/3069-ci-pr-coverage-upload-not-running/ISSUE.md
docs/issues/open/3085-fix-project-dictionary-formatter-test-root
status: planned
epic: null
github-issue: 3085
spec-path: docs/issues/open/3085-fix-project-dictionary-formatter-test-root/ISSUE.md
docs/issues/open/2941-remove-uncommon-codepoints-allow-udp-protocol
status: planned
epic: null
github-issue: 2941
spec-path: docs/issues/open/2941-remove-uncommon-codepoints-allow-udp-protocol/ISSUE.md
docs/issues/open/3058-ci-verify-sccache-fallback-docker-e2e-coverage
status: planned
epic: null
github-issue: 3058
spec-path: docs/issues/open/3058-ci-verify-sccache-fallback-docker-e2e-coverage/ISSUE.md
docs/issues/open/2332-docs-index-omits-existing-areas-and-templates
status: planned
epic: null
github-issue: 2332
spec-path: docs/issues/open/2332-docs-index-omits-existing-areas-and-templates/ISSUE.md
validator exit code (rerun at 2026-12-22 20:21 UTC, head `16c234613`, no output): 0
```

#### Conclusion

Met. No issue names an explicit parent EPIC, so `epic: null` in all six.

### V2 - Compare the bodies with the issues (M2)

- Goal: the spec text matches the issue body.
- Status: `DONE`

#### Steps Performed

1. For each issue, saved the body with `gh-bot issue view <n> --repo torrust/torrust-tracker --json body` (all six have no comments).
2. Removed trailing spaces and blank lines and listed every issue line absent from the spec with `grep -vxFf <spec> <issue>`.

#### Observed Result

```text
missing lines for 3124: 0
missing lines for 3069: 5
missing lines for 3085: 0
missing lines for 2941: 1
missing lines for 3058: 0
missing lines for 2332: 0
```

#### Conclusion

Met. The only differences are formatting needed for `linter all`: in #3069 four bold labels (and "What the tree says") became `###` headings, and in #2941 the line starting with `#2931` begins with "Issue #2931". No scope changed.

### V3 - The pull request body has no closing keyword (M3)

- Goal: the body says `Related to #<n>` for each issue and this sub-issue, with no closing keyword.
- Status: `DONE`; the scan of the opened pull request is in the progress log of the sub-issue spec.

#### Steps Performed

1. Scanned the body file with the `open-pull-request` pattern: `grep -niE "$PATTERN" pr.md`.

#### Observed Result

```text
(no match, grep exit code 1)
```

#### Conclusion

Met for the body file. The same scan on the opened PR #3334 (created 2026-12-22 19:02 UTC, head `05aa2ff01`), run at 2026-12-22 20:21 UTC with `gh-bot api repos/torrust/torrust-tracker/pulls/3334` for the title and body and `git log torrust/develop..HEAD` for the commits, matched nothing; `grep -c '^Related to #'` on the body returned 7.

### V4 - Check the merged result (AC1 and the copied bodies of AC3)

- Goal: the merged `develop` holds one folder per issue of AC1, and each spec holds its issue body (AC3). `github-issue`, `spec-path` (AC2) and the "copied, not reviewed" note are not checked here.
- Status: `DONE`

#### Steps Performed

1. At 2026-12-23 16:32 UTC, checked `torrust/develop` at `e2691317e` (the merge of PR #3334).
2. At 2026-12-23 16:42 UTC, ran the same checks again with the script below, which lists the folders of the eight issues and then
   every non-blank line of each current issue body that is absent from its spec at that commit:

```bash
for n in 3124 3069 3085 2941 3058 2332 2986 3095; do
  git ls-tree -d -r --name-only e2691317e docs/issues | grep -E "^docs/issues/[a-z]+/$n-[^/]+$"
done
for n in 3124 3069 3085 2941 3058 2332; do
  f=$(git ls-tree -r --name-only e2691317e docs/issues/open | grep -E "/$n-[^/]+/ISSUE.md$")
  gh-bot api "repos/torrust/torrust-tracker/issues/$n" --jq .body | tr -d '\r' | grep -v '^[[:space:]]*$' |
    while IFS= read -r line; do
      git show "e2691317e:$f" | grep -cF -- "$line" >/dev/null || echo "$n absent: $line"
    done
  echo "$n checked"
done
```

#### Observed Result

Output of the run of step 2:

```text
docs/issues/open/3124-shared-cli-output-contract-crate
docs/issues/open/3069-ci-pr-coverage-upload-not-running
docs/issues/open/3085-fix-project-dictionary-formatter-test-root
docs/issues/open/2941-remove-uncommon-codepoints-allow-udp-protocol
docs/issues/open/3058-ci-verify-sccache-fallback-docker-e2e-coverage
docs/issues/open/2332-docs-index-omits-existing-areas-and-templates
docs/issues/closed/2986-2392-replace-testenv-listener-start-sleep
docs/issues/closed/3095-peerkey-expiry-by-construction
3124 checked
3069 absent: **What the tree says** (at `develop` `faf291a82`)
3069 absent: **When it changed**
3069 absent: **What the run records say**
3069 absent: **Smallest fix**
3069 absent: **To keep it from recurring**
3069 checked
3085 checked
2941 checked
3058 checked
2332 checked
```

Each of the six issues has one folder, in `docs/issues/open/`; #2986 and #3095 have only their earlier folder in
`docs/issues/closed/`. The only absent lines are the five bold labels of #3069 that became headings (V2). The #2941 line
of V2 is found, because this check matches a line anywhere inside a spec line.

#### Conclusion

Met.

## Failures and Follow-up

`linter markdown` first failed on the copied text (MD036 in #3069, MD018 in #2941); fixed by the heading and wording changes above, then `linter all` passed.

The pre-commit frontmatter validator requires a non-empty `branch` string for a spec in `docs/issues/open/`. The first run of V1 exited 0 only because a directory argument covers tracked files and I ran it before `git add`, so it read no file (the validator has no non-strict mode: strictness follows the folder). The pre-commit run, with the files staged, reported the missing `branch`. Each copied spec therefore sets `branch` to its own folder name, the name an implementation branch would use by the `create-issue` convention; no such branch exists yet. Rerun with the files tracked at 2026-12-22 20:21 UTC the validator exits 0; as a control, blanking `branch` in one spec made it exit 1 with "`branch` must not be empty" (the change was reverted with `git checkout`).
