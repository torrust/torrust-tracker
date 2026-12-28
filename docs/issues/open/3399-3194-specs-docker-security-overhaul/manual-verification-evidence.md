---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3399-3194-specs-docker-security-overhaul/ISSUE.md
last-updated-utc: "2026-12-28 12:20"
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

- Goal: the spec text matches the issue body.
- Status: `DONE`

#### Steps Performed

1. For each issue, saved the body with `gh-bot api repos/torrust/torrust-tracker/issues/<n> --jq .body`, removed
   carriage returns, blank lines and trailing spaces, and printed every issue line that is not a whole line of the spec
   (`grep -qxF`).

#### Observed Result

```text
issue 1457 comments: 0
missing lines for 1457:
issue 1458 comments: 0
missing lines for 1458:
issue 1461 comments: 0
missing lines for 1461:
  ABSENT: **Step-by-Step Guide: Integrating Image Signing with Cosign in a GitHub Workflow**
  ABSENT:    ```markdown
```

#### Conclusion

Met. The only differences are formatting needed by `linter markdown` in #1461: the bold title line became a `###`
heading (MD036) and the outer fence of the nested Markdown example was widened to four backticks (MD031, MD029, MD040).
No scope changed. The #1457 spec also adds a Subissues table, a progress log and references, outside the copied body.

### V3 - The pull request body has no closing keyword (M3)

- Goal: the body says `Related to #<n>` for each issue and this sub-issue, with no closing keyword.
- Status: `TODO` (recorded after the pull request is opened)

## Automatic checks

- `linter all`: first run failed in `cspell` on three words of the copied text (`libsecret`, `Qwen`, `untampered`); added
  them to `project-words.txt`; second run printed "All linters passed".
- `bash contrib/dev-tools/git/hooks/pre-commit.sh`: the first run exited 1 because the formatter had sorted
  `project-words.txt` and it was not staged; after staging it, the run exited 0 ("All pre-commit checks passed").

## Failures and Follow-up

None other than the two reruns above. `linter markdown` first failed on the copied text of #1461, fixed as V2 says.
