---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3201-3194-specs-closed-legacy-issues/ISSUE.md
last-updated-utc: "2026-12-09 20:24"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-09 19:03
- Artifact under test: the branch `3194-batch-1-closed-specs` (the two closed specs and this sub-issue's spec), cut from `torrust/develop` at `149802c33`
- Operating system / environment: Linux, bash; issues read with `gh-bot issue view --json body,comments` (saved to the session scratchpad)
- Prerequisites: #1775 and #601 were open and had no folder in `docs/issues/` when the batch started

## Verification Processes

### V1 - Open each spec by its path (M1)

- Goal: folder name, `github-issue`, `spec-path` and `epic` agree with the issue.
- Status: `DONE`

#### Steps Performed

1. `ls -d docs/issues/closed/1775-* docs/issues/closed/601-*`
2. `head -12 docs/issues/closed/<folder>/ISSUE.md | grep -E "^(epic|github-issue|spec-path|status)"` for each
3. The frontmatter validator over both closed folders and this folder (stable toolchain): `cargo run -q --package frontmatter-validator --bin frontmatter-validator -- <the three folders>`

#### Observed Result

```text
docs/issues/closed/1775-remove-legacy-tracker-client-binaries
status: done
epic: 669
github-issue: 1775
spec-path: docs/issues/closed/1775-remove-legacy-tracker-client-binaries/ISSUE.md
docs/issues/closed/601-live-demo-status
status: done
epic: null
github-issue: 601
spec-path: docs/issues/closed/601-live-demo-status/ISSUE.md
validator exit code: 0
```

#### Conclusion

Met. #1775 sets `epic: 669`, the parent named in its body; #601 names none, so `epic: null`.

### V2 - Compare the bodies with the issues (M2)

- Goal: the spec text matches the issue body and comments.
- Status: `DONE`

#### Steps Performed

1. Saved the issues with `gh-bot issue view <n> --repo torrust/torrust-tracker --json number,title,state,author,body,comments`.
2. For each issue, normalized the body (and, for #601, the three comments) by removing trailing spaces and blank lines and mapping `*` list markers to `-`, then listed every line absent from the spec with `grep -vxFf <spec> <issue text>`.

#### Observed Result

```text
missing lines for 1775: (none)
missing lines for 601: (none)
comment lines missing from the #601 spec: (none)
```

#### Conclusion

Met. The only differences from the issue text are whitespace, the `*` to `-` list marker, a blank line, and the `## Issue Body` and `## Comments` headings (needed to keep `linter all` green); no scope changed.

### V3 - The pull request body carries the closing keywords (M3)

- Goal: the body has `Closes #1775` and `Closes #601`, and the title has no keyword.
- Status: `DONE`

#### Steps Performed

1. Before creating the pull request, scanned the body file with the `open-pull-request` pattern: `grep -niE "$PATTERN" pr.md`.

#### Observed Result

```text
5:Closes #1775
7:Closes #601
```

#### Conclusion

Met for the body file used to create the pull request. The same scan on the opened pull request is recorded in the progress log of the sub-issue spec.

## Failures and Follow-up

`linter all` first failed on markdown rules (blank lines, a heading level, a list marker, trailing spaces) in the copied text; fixed by whitespace and heading changes only, then `linter all` passed.
