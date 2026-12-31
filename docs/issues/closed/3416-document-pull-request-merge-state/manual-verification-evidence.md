---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3416-document-pull-request-merge-state/ISSUE.md
last-updated-utc: "2026-12-30 16:45"
---

# Manual Verification Evidence

## Purpose

Record the reads of GitHub's live state that support the "Reading a Pull Request's Merge State" section
of `docs/github-rulesets.md`.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29 09:26 to 09:28 (reads of V1) and 2026-12-30 11:57 to 12:10 (repeat of V1,
  and V2)
- Artifact under test: `docs/github-rulesets.md` with the change "docs(rulesets): document how to read
  a pull request's merge state"
- Operating system / environment: Linux; `gh-bot` is a wrapper that runs `gh` with the token of the
  contributor account `josecelano-bot`
- Prerequisites and setup performed: none. The token has only the `public_repo` scope:

```text
$ gh-bot api -i user | grep -i '^x-oauth-scopes'
X-Oauth-Scopes: public_repo
```

## Verification Processes

### V1 - The Merge State Depends on the Token

- Goal: scenario M1, read the merge state of a pull request that changes a workflow file with a
  contributor token without the `workflow` scope and with no token.
- Initial state: #3393 and #3394 were open and changed files under `.github/workflows/`; #3392 was open
  and changed none.
- Status: `DONE`. No open pull request could be used for the repeat of 2026-12-30, so it uses closed ones.

#### Steps Performed

1. On 2026-12-29 at 09:26, list the workflow files that the pull requests change and read the merge
   state with no token.
2. On 2026-12-29 at 09:28, read the merge state of the same pull requests with the contributor token.
3. On 2026-12-29, the maintainer read #3394 with their own account and gave the output in the session.
4. On 2026-12-30 at 11:57, look for an open pull request that changes a workflow file, and read it
   with both.
5. On 2026-12-30 at 12:07, read the closed Dependabot pull requests #3408 and #3314 with both, each
   anonymous read less than two seconds after the read with the token.
6. On 2026-12-30, look for the contents (blob) of the workflow files of #3408 and #3314 on the 12
   branches of `torrust/torrust-tracker`.
7. On 2026-12-30, the independent task reviewer did the same comparison, with the contributor token,
   for the closed, unmerged pull requests from #2566 on that add or modify a workflow file. At 12:15
   the author of this record read the five that do not fit again, with the same result.

#### Observed Result

Step 1, with no token (`curl -s https://api.github.com/repos/torrust/torrust-tracker/pulls/<n>`):

```text
{"number":3393,"mergeable":true,"mergeable_state":"unstable"}
{"number":3394,"mergeable":true,"mergeable_state":"unstable"}
{"number":3392,"mergeable":true,"mergeable_state":"clean"}
{"number":3411,"mergeable":true,"mergeable_state":"unstable"}
```

Step 2, with the contributor token (`gh-bot api repos/torrust/torrust-tracker/pulls/<n>`; columns:
number, author, head repository, `mergeable_state`; two other columns are left out, and the tabs of
the outputs of this section are spaces here):

```text
3411  dependabot[bot]  torrust/torrust-tracker  unstable
3408  dependabot[bot]  torrust/torrust-tracker  unstable
3314  dependabot[bot]  torrust/torrust-tracker  unstable
3394  josecelano-bot  josecelano-bot/torrust-tracker  blocked
3393  josecelano-bot  josecelano-bot/torrust-tracker  blocked
```

Step 3, with the maintainer's account
(`gh pr view 3394 --repo torrust/torrust-tracker --json mergeable,mergeStateStatus`): `mergeable` was
`MERGEABLE` and `mergeStateStatus` was `UNSTABLE`.

Step 4: #3394 merged on 2026-12-29 at 12:35:11 and #3393 on 2026-12-30 at 08:18:00. The only open pull
request that changed a file under `.github/` was #2650, which has conflicts. Both reads gave the same
value, so it cannot show the difference:

```text
token: open  false  dirty  2bda86b138d4c1863486747d28b9af0510c83b3b
anon:  open  false  dirty  2bda86b138d4c1863486747d28b9af0510c83b3b
```

Step 5 (each pair was read twice, with the same values):

```text
#3408 12:07:19.941 token "closed","blocked"  | 12:07:21.403 anon "closed","unstable"
#3408 12:07:21.647 token "closed","blocked"  | 12:07:23.296 anon "closed","unstable"
#3314 12:07:23.287 token "closed","unstable" | 12:07:24.702 anon "closed","unstable"
#3314 12:07:24.948 token "closed","unstable" | 12:07:26.282 anon "closed","unstable"
```

Step 6. The timeline of each pull request shows that its branch, which was in
`torrust/torrust-tracker`, was deleted when it closed (#3408 on 2026-12-29 at 13:01:44, #3314 at
13:05:14):

```text
#3408 .github/workflows/coverage.yaml blob 853eadb83 on: (none)
#3408 .github/workflows/upload_coverage_pr.yaml blob 2dbaf2ccd on: develop
#3314 .github/workflows/security-scan.yaml blob 448894a04 on: develop
```

Step 7. 18 pull requests had a usable state; 15 more read `dirty` or `unknown`:

| Contents of the changed workflow files | Read `blocked`                                                                  | Did not read `blocked`                                            |
| -------------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| At least one file is on no branch      | 11: #3408, #3315, #3308, #3177, #3101, #3086, #3034, #3033, #3017, #2663, #2662 | 5: #3179 and #2787 (`unstable`), #2631, #2567 and #2566 (`clean`) |
| All the files are on a branch          | 0                                                                               | 2: #3314 and #2788                                                |

#### Conclusion

The result met the expected one: the contributor token read `blocked` where the other reads gave
`unstable`. The reads of 2026-12-29 were two minutes apart; those of step 5 were less than two seconds
apart, so the value depends on the token.

Most reads fit the missing `workflow` scope as the reason, and they do not prove it. GitHub's documentation
of the scope says that a workflow file can be committed without it when the same file, with the same
path and contents, is on another branch of the repository. The Dependabot pull requests read
`unstable` to the contributor token while their branches were in the repository. After the branches
were deleted, #3408, which has a file whose contents are on no branch, reads `blocked`, and #3314,
whose file has the contents of `develop`, still reads `unstable`. In step 7, 13 of the 18 pull requests
fit the same rule and 5 do not. Why they do not is unknown, so the document gives the scope as the
likely reason and says that the state cannot be predicted from the changed files.

### V2 - The Live Ruleset Matches the Document

- Goal: scenario M2, compare the live `pull_request` parameters with the row of ruleset 87085.
- Initial state: the row changed by this issue.
- Status: `DONE`

#### Steps Performed

1. On 2026-12-30 at 11:57, run `gh-bot api repos/torrust/torrust-tracker/rules/branches/develop`, once
   with `--jq '[.[].type] | join(",")'` and once selecting the `pull_request` rule.
2. Compare each parameter with the row.

#### Observed Result

```text
creation,pull_request,deletion,non_fast_forward,required_signatures
```

```json
{
  "parameters": {
    "allowed_merge_methods": ["merge", "squash", "rebase"],
    "dismiss_stale_reviews_on_push": true,
    "dismissal_restriction": { "allowed_actors": [], "enabled": false },
    "require_code_owner_review": false,
    "require_extra_approval_for_unattributed_changes": true,
    "require_last_push_approval": false,
    "required_approving_review_count": 0,
    "required_review_thread_resolution": false,
    "required_reviewers": []
  },
  "ruleset_id": 87085,
  "ruleset_source": "torrust/torrust-tracker",
  "ruleset_source_type": "Repository",
  "type": "pull_request"
}
```

The output is reformatted here; `gh` printed it on one line.

#### Conclusion

The result met the expected one. The parameters that are not off or empty are the merge methods,
`dismiss_stale_reviews_on_push` and `require_extra_approval_for_unattributed_changes`, and the row has
the three of them and the approval count of 0. The rule types are the ones that "Checking for Drift"
expects.

## Failures and Follow-up

None.
