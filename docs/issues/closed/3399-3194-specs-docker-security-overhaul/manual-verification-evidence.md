---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3399-3194-specs-docker-security-overhaul/ISSUE.md
last-updated-utc: "2026-12-29 13:08"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28 18:04
- Artifact under test: branch `3399-batch-5-docker-security-specs`, cut from `torrust/develop` at `2bd1ef710`
- Operating system / environment: Linux, bash; issues read with `gh-bot api repos/torrust/torrust-tracker/issues/<n>`
- Prerequisites: #1457, #1458 and #1461 were open, had no comments and had no folder in `docs/issues/` when the batch
  started; `docs/issues/closed/` already held `1459-docker-security-overhaul`,
  `1460-1457-add-hadolint-to-container-workflow` and `1463-1457-use-rust-slim-builder-image`. The sub-issues of #1457
  that GitHub links, from `gh-bot api repos/torrust/torrust-tracker/issues/1457/sub_issues`: #1458 (open), #1459
  (closed), #1460 (closed), #1461 (open), #1463 (closed).

## Verification Processes

### V1 - Open each spec by its path (M1)

- Goal: folder name, `github-issue`, `spec-path` and `epic` agree with the issue.
- Status: `DONE`

#### Steps Performed

1. `ls -d docs/issues/open/{1457,1458,1461}-*`
2. `grep -E "^(doc-type|github-issue|spec-path|epic|status):"` over each primary file
3. The frontmatter validator over the four folders (the three specs and this sub-issue), with the files staged:
   `cargo run -q --package frontmatter-validator --bin frontmatter-validator -- docs/issues/open/{1457,1458,1461,3399}-*`

#### Observed Result

```text
docs/issues/open/1457-docker-security-overhaul
docs/issues/open/1458-1457-create-secure-credentials-guide
docs/issues/open/1461-1457-implement-image-signing
-- docs/issues/open/1457-docker-security-overhaul/EPIC.md
doc-type: epic
status: in-progress
epic: null
github-issue: 1457
spec-path: docs/issues/open/1457-docker-security-overhaul/EPIC.md
-- docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md
doc-type: issue
status: planned
epic: 1457
github-issue: 1458
spec-path: docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md
-- docs/issues/open/1461-1457-implement-image-signing/ISSUE.md
doc-type: issue
status: planned
epic: 1457
github-issue: 1461
spec-path: docs/issues/open/1461-1457-implement-image-signing/ISSUE.md
validator exit code (no output): 0
```

#### Conclusion

Met. #1458 and #1461 set `epic: 1457`, the parent GitHub links; #1457 has `epic: null`.

### V2 - Compare the bodies with the issues (M2)

- Goal: the spec text matches the issue body, in order.
- Status: `DONE`

#### Steps Performed

1. First pass (line presence): for each issue, saved the body with `gh-bot api repos/torrust/torrust-tracker/issues/<n> --jq .body`
   and printed every issue line that is not a whole line of the spec (`grep -qxF`). It printed only two lines of #1461
   (the bold title line and the opening fence of the nested example). That check cannot detect added lines or reordering
   (finding of the Greptile review of PR #3402), so the second pass follows.
2. Second pass (ordered comparison): saved each issue body (carriage returns and trailing spaces removed), extracted the
   copied body of its spec (the text between `## Issue Body` and the next `##` heading that is not part of the copy:
   `## Subissues` in the EPIC, `## Progress Tracking` in the issues), and ran `diff -B <issue body> <spec body>`.

3. Third pass, without `diff -B` (finding of the CodeRabbit review 6535994021 of PR #3402: `-B` ignores blank lines). The
   plain `diff` of the issue body against the copied body prints only blank lines at the two ends, where the spec puts
   a blank line after `## Issue Body` and before the next heading:

```text
=== 1457
0a1
> 
9a11
> 
diff exit 1
=== 1458
0a1
> 
25a27
> 
diff exit 1
=== 1461
0a1
> 
11c12
< **Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow**
---
> ### Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow
308c309
<    ```markdown
---
>    ````markdown
326c327
<    ```
---
>    ````
diff exit 1
```

   Stripping the blank lines at the two ends of both texts, and nothing else, and running `diff` again:

```text
=== 1457
diff exit 0
=== 1458
diff exit 0
=== 1461
11c11
< **Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow**
---
> ### Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow
308c308
<    ```markdown
---
>    ````markdown
326c326
<    ```
---
>    ````
diff exit 1
```

   The only remaining differences are the three formatting lines of #1461 described below; no blank line inside a copied
   body was added or removed.

#### Observed Result

```text
=== 1457: diff -B (issue vs spec body, ignoring blank-line differences)
diff exit 0
=== 1458: diff -B (issue vs spec body, ignoring blank-line differences)
diff exit 0
=== 1461: diff -B (issue vs spec body, ignoring blank-line differences)
11c12
< **Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow**
---
> ### Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow
308c309
<    ```markdown
---
>    ````markdown
326c327
<    ```
---
>    ````
diff exit 1
```

#### Conclusion

Met. The copied bodies of #1457 and #1458 are identical to the issues (`diff` exit 0, also without `-B` once the blank lines at the two ends are stripped). #1461 differs by exactly the
three lines `linter markdown` required: the bold title line became a `###` heading (MD036) and the outer fence of the
nested Markdown example was widened to four backticks, opening and closing (MD031, MD029, MD040). No added, removed or
reordered line, no scope change. The #1457 spec also adds a Subissues table, a progress log and references, outside the
copied body.

### V3 - The pull request body has no closing keyword (M3)

- Goal: the body says `Related to #<n>` for each issue and this sub-issue, with no closing keyword.
- Status: `DONE`

#### Steps Performed

1. After creating PR #3402 (2026-12-28), read its title and body with
   `gh-bot api repos/torrust/torrust-tracker/pulls/3402 --jq .title` and `--jq .body` and scanned them with the
   `open-pull-request` pattern (`grep -niE "$PATTERN"`); scanned the commit messages with
   `git log --format='%B%n--COMMIT--' torrust/develop..HEAD | tr '\n' ' ' | grep -oiE "$PATTERN"`; counted the
   `Related to #` lines of the body.

#### Observed Result

```text
title grep=1
body grep=1
Related lines: 1
11:Related to #3399, #3194, #1457, #1458 and #1461.
commit grep=1
```

#### Conclusion

Met: no match for a closing keyword in the title, body or commit messages (grep exit code 1), and the body names the
three issues and both sub-issue and EPIC in one `Related to` line.

### V4 - Check the merged result (AC1 to AC3)

- Goal: the merged `develop` holds the three specs, their frontmatter agrees with the issues, their bodies still match
  the issues, and the EPIC lists the five children of #1457.
- Status: `DONE`

#### Steps Performed

1. At 2026-12-29 13:08 UTC, ran this script against `4e92cc03c`, the merge of PR #3402:

```bash
M=4e92cc03c
# Strip carriage returns, trailing spaces and the blank lines at the two ends.
trim() { tr -d '\r' | sed 's/[[:space:]]*$//' | sed '/./,$!d' | tac | sed '/./,$!d' | tac; }
for n in 1457 1458 1461; do
  f=$(git ls-tree -r --name-only "$M" docs/issues | grep -E "/$n-[^/]+/(ISSUE|EPIC)\.md$")
  echo "== $f"
  git show "$M:$f" | grep -E '^(status|epic|github-issue|spec-path):'
  git show "$M:$f" | grep -oF 'not reviewed against the code'
  diff <(gh-bot api "repos/torrust/torrust-tracker/issues/$n" --jq .body | trim) \
    <(git show "$M:$f" | awk '/^## Issue Body$/{p=1;next} /^## (Subissues|Progress Tracking)$/{p=0} p' | trim)
  echo "diff exit $?"
done
git show "$M:docs/issues/open/1457-docker-security-overhaul/EPIC.md" | grep -oE '^\| [0-9] \| #[0-9]+'
```

#### Observed Result

```text
== docs/issues/open/1457-docker-security-overhaul/EPIC.md
status: in-progress
epic: null
github-issue: 1457
spec-path: docs/issues/open/1457-docker-security-overhaul/EPIC.md
not reviewed against the code
diff exit 0
== docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md
status: planned
epic: 1457
github-issue: 1458
spec-path: docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md
not reviewed against the code
diff exit 0
== docs/issues/open/1461-1457-implement-image-signing/ISSUE.md
status: planned
epic: 1457
github-issue: 1461
spec-path: docs/issues/open/1461-1457-implement-image-signing/ISSUE.md
not reviewed against the code
11c11
< **Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow**
---
> ### Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow
308c308
<    ```markdown
---
>    ````markdown
326c326
<    ```
---
>    ````
diff exit 1
| 1 | #1458
| 2 | #1459
| 3 | #1460
| 4 | #1461
| 5 | #1463
```

#### Conclusion

Met. The bodies of #1457 and #1458 are identical to the issues, #1461 differs only by the three formatting lines of V2,
and the Subissues table of the EPIC has the five children.

## Automatic checks

- `linter all`: first run failed in `cspell` on three words of the copied text (`libsecret`, `Qwen`, `untampered`); added
  them to `project-words.txt`; second run printed "All linters passed".
- `bash contrib/dev-tools/git/hooks/pre-commit.sh`: the first run exited 1 because the formatter had sorted
  `project-words.txt` and it was not staged; after staging it, the run exited 0 ("All pre-commit checks passed").

## Failures and Follow-up

None other than the two reruns above. `linter markdown` first failed on the copied text of #1461, fixed as V2 says.
