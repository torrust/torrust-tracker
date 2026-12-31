---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3445 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3445.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3445-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3445-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3445-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3445-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3445-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3445-f6 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3445-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3445-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3445-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3445-f10 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3445-f11 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3445-f12 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3445-f13 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The amendment list of the secrecy ADR omitted the earlier amendment

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100808278
- Concern: This pull request added an `## Amendments` section to the secrecy ADR with only its own entry. The amendment of 2026-11-24 stayed only as an inline note in the Agreement, so the section did not give the complete history.
- Solution: Valid. The `create-adr` skill says to collect older inline amendment notes into the section, with their original dates, oldest first. The 2026-11-24 entry is now first; the inline note stays.
- Current-tree verification: Read the Amendments section and the inline note of the Agreement in `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md`; a search for `amend` in the file finds the banner, that note and the section. The pre-commit hook passed on the commit.
- Resolution reference: docs(adrs): [#3388] collect the 2026-11-24 amendment of the secrecy ADR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100870648

### F2 - The operator guide said too broadly that the query form is refused

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100808292
- Concern: The guide said that a client that sends the token in the URL is refused. A request with a valid header and a `token` query parameter is served and the parameter is ignored, so an operator could expect the server to reveal a client that still puts its token in the URL.
- Solution: Valid. The guide now says that a request is refused when the token is only in the URL, that next to a valid header the query token is ignored and not reported, and that the operator has to check that no client still adds it. Sweep for the same claim: `docs/containers.md`, the client error text ADR and the release note of the EPIC already say "no header" or "only"; the sentences that the server does not accept the token in the URL are true and stay.
- Current-tree verification: `auth.rs` looks for the query parameter only when the header holds no token; the unit cases of a valid header next to a query token are served. The pre-commit hook passed on the commit.
- Resolution reference: docs(security): [#3388] say that a query token next to a valid header is ignored, not refused
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5100870942

### F3 - "Changes no status" was wrong for a duplicated `token` parameter

- PR number: 3445
- Source review ID: 6563679985
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6563679985
- Concern: EPIC #144 said that removing the query parameter changes no status. A duplicated `token` parameter used to answer `400`; it now answers `500` without a header, or is served with a valid one. The finding is in the review body, so it has no thread.
- Solution: Valid. EPIC #144 now says that the refusal uses the status and body shape of every v1 authentication failure, and names the duplicated parameter. Sweep for the same claim: the 2026-12-30 amendment of the secrecy ADR made it too and is corrected in the same commit. That entry was added by this pull request and is not on `develop`, so editing it rewrites no published history.
- Current-tree verification: Read both texts after the change. `manual-verification-evidence.md` of the specification records that the duplicate is no longer a `400`. The pre-commit hook passed on the commit.
- Resolution reference: docs: [#3388] say which status changes when the query token is refused
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8228595893

### F4 - No request of the request log test was served with the token in its URL

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5107822153
- Concern: The two requests of `packages/axum-rest-api-server/tests/request_logging.rs` that carry `?token=` sent no header. Since the middleware refuses the query form, both stopped in the middleware, so the test no longer captured what a handler logs when the token is in the URL, and the served half of AC5 rested on the manual run V5.
- Solution: Valid. Both requests now also send the header, and a third request sends the token only in the query. The test asserts that the statistics request is served and the third refused, and that both are logged with a redacted URI. Task T5 and the evidence file of the specification record the change, and the token inventory is recounted (40 lines) in "docs(issues): [#3388] record the review fixes of 2026-12-31 and recount the token inventory".
- Current-tree verification: `cargo test -p torrust-tracker-axum-rest-api-server --test request_logging` passed (1 test). Its log lines showed `200 OK` for the statistics request, `409 Conflict` for the key delete with the header, and `500 Internal Server Error` for the request with the parameter only. The pre-push script passed (6 of 6 steps).
- Resolution reference: test(axum-rest-api-server): [#3388] log a served and a refused request with the token in the URL
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5108031664

### F5 - A progress-log entry reported the checks of the second rebase before they ended

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5107822161
- Concern: The entry of 2026-12-30 18:16 in the progress log of the specification says that the pre-push and pre-commit checks passed after each rebase. From the commit and push times, it was written before the pre-push run after the second rebase could end.
- Solution: Valid. The commit with the entry has the committer time 18:17:06 UTC; the saved output of the pre-push run has the modification time 18:19:47 UTC and shows 6 of 6 steps passed in 1m 49s; GitHub records the push at 18:21:59 UTC. The log is append-only, so a new entry of 2026-12-31 gives these times and says that the old entry stated a result that did not exist yet. Sweep for the same mistake: the other entries of the progress log and the Processing Log of this record were compared with the commit author times, the reply times, and the creation and merge times of issue #3388 and of pull requests 3392 and 3445; no other entry is ahead of its event.
- Current-tree verification: Read the new entry in `docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md`. The times come from `git log --format='%cI %aI %s'`, `ls -l --time-style=full-iso` on the saved output, and the `head_ref_force_pushed` event of the pull request timeline.
- Resolution reference: docs(issues): [#3388] correct when the checks of the second rebase ended
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5108031874

### F6 - The author ticked the acceptance criteria that a reviewer ticks

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5107822168
- Concern: The commit "docs(issues): [#3388] record the implementation and its verification" ticked all fourteen acceptance criteria. The issue template says that a reviewer ticks a criterion once it is verified and that the author leaves them unticked; `implement-task` and `commit-changes` say the same.
- Solution: Valid. The fourteen criteria are unticked. The author's results stay in the Acceptance Verification table, the checkpoint "Reviewer validated acceptance criteria and updated checkboxes" stays open, and a progress-log entry records the change.
- Current-tree verification: The Acceptance Criteria section of the specification has 14 unticked and no ticked item. `docs/templates/ISSUE.md` (the paragraph above the criteria), `implement-task` (Boundaries) and `commit-changes` (the first check before staging) were read for the rule.
- Resolution reference: docs(issues): [#3388] leave the acceptance criteria unticked for a reviewer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#discussion_r5108032076

### F7 - The description did not say why the two amended ADR decisions still stand

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: The `create-adr` skill says that a pull request that patches an ADR in place states in its description why the decision still stands. The description named the two amendments without that reason. The finding is in the review body, so it has no thread.
- Solution: Valid. The Changes section of the description now says for each ADR why the decision stands and what the patch changes. The fix is in the description, so the resolution reference is the reply.
- Current-tree verification: Read the description back from GitHub after the edit: it holds the sentence "Both are patched in place because their decisions still stand" and the reason for each ADR. The audit sentence and CodeRabbit's summary block are still in it.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F8 - The description said "one sentence" for the Constraints of EPIC #144, which gained three

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: The description said that this pull request adds one sentence to the Constraints of EPIC #144. The diff of the specification adds three. The finding is in the review body, so it has no thread.
- Solution: Valid. The description now says three sentences and what they are: the exception to "v1 stays additive-only" and the status of the refusal. The fix is in the description, so the resolution reference is the reply.
- Current-tree verification: `git diff torrust/develop...HEAD -- docs/issues/open/144-api-v2-correct-response-codes/EPIC.md` adds three sentences to the bullet "v1 stays additive-only". Read the description back from GitHub after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F9 - Two `last-updated-utc` stamps were older than the last edit

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: `last-updated-utc` was older than the last edit in the specification of EPIC #144 and in `manual-verification-evidence.md` of this issue. The finding is in the review body, so it has no thread.
- Solution: Valid. The stamp of EPIC #144 is 17:09 of 2026-12-30, the author time of the commit that last edited it. The stamp of the evidence file was set to 18:16 of 2026-12-30, the time of the progress-log entry of its last edit (the author time of that commit is 18:17:06, so the commit body is one minute off); the evidence file was then edited again in this round and its stamp is the time of that edit.
- Current-tree verification: `git log --format='%aI %s' -- <file>` for both files, compared with their frontmatter.
- Resolution reference: docs(issues): [#3388] set two last-updated stamps to the time of the last edit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F10 - A comment line of the request log test had 146 characters

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: Line 5 of `packages/axum-rest-api-server/tests/request_logging.rs` had 146 characters; `rustfmt.toml` sets 130, and rustfmt does not wrap comments. The finding is in the review body, so it has no thread.
- Solution: Valid. The module comment is wrapped again.
- Current-tree verification: `awk 'length > 130'` on the file prints nothing. `rustfmt.toml` has `max_width = 130`.
- Resolution reference: style(axum-rest-api-server): [#3388] wrap a comment line of the request log test at 130 characters
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F11 - Finding 07 of the cryptography audit still had the status "Not started"

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: Finding 07 of EPIC #3286, which the operator guide links, still had the status "Not started" and said that the query form is accepted. The fix of finding 01 was recorded in that finding by the issue that implemented it. The finding is in the review body, so it has no thread.
- Solution: Valid. The status row of finding 07 and a new line under Decided name issue #3388 as the fix of the token recipe and of the API change, and say that the example token is unchanged. As for finding 01, the sections that describe the tree at the time of the audit (Problem, Where, Related work) are not rewritten; the new line says so.
- Current-tree verification: Read the finding after the change; the relative link to the specification of this issue resolves (the pre-commit hook runs the link check). The commit that recorded the fix of finding 01, "docs(issues): [#3356] say that the fix of finding 01 is implemented", changed only the status row.
- Resolution reference: docs(issues): [#3388] say that the fix of finding 07 of the cryptography audit is implemented
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F12 - The operator guide created a token of 16 bytes and the README one of 32

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: `docs/security/operator-guide.md` showed `gpg --armor --gen-random 1 16` and the README, since this pull request, 32 bytes. One size would be clearer. The finding is in the review body, so it has no thread.
- Solution: Valid. The guide now creates 32 bytes, as the README does, and keeps the audit's recommendation of 16 bytes (128 bits) or more as the reason.
- Current-tree verification: A search for `gen-random` outside `docs/issues/` and `docs/pr-reviews/` finds the README and the guide, both with 32.
- Resolution reference: docs(security): [#3388] create a token of 32 bytes in the operator guide, as the README does
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

### F13 - `TOKEN_PARAM_NAME` is public and had no comment that the server refuses it

- PR number: 3445
- Source review ID: 6572520790
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3445#pullrequestreview-6572520790
- Concern: `TOKEN_PARAM_NAME` in `packages/rest-api-client/src/v1/client.rs` is public and used only by tests; a comment could say that the server refuses the parameter. The finding is in the review body, so it has no thread.
- Solution: Valid. The constant has a documentation comment: the server refuses a request that sends the token only in this parameter, and the client does not add it itself. A second commit, "docs(rest-api-client): [#3388] say that the client does not add the token parameter itself", corrects the first wording, which said that the client never sends the parameter: the client sends the query parameters its caller gives it.
- Current-tree verification: A search for `TOKEN_PARAM_NAME` finds its definition and two uses, both in `packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs`. The documentation build of the pre-push script passed.
- Resolution reference: docs(rest-api-client): [#3388] say that the server refuses the parameter that TOKEN_PARAM_NAME names
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3445#issuecomment-8250651244

## Processing Log

- 2026-12-30 17:13 UTC - Started audit. Review 6563679985 by `coderabbitai[bot]` (submitted 2026-12-30 17:06:38 UTC on the commit "docs(issues): [#3388] record where the query form is still sent outside the repository") has two inline threads, F1 and F2, and one additional comment in its body, F3. Comments 8224656892 of `coderabbitai[bot]` and 8224729075 of `greptile-apps[bot]` (no actionable issues) hold no finding. Review 6561970672 of `claude[bot]` is an automatic notice that fork pull requests are not reviewed, with no request in it. None of the three has a row. The three fixes were committed and pushed, the replies posted on the two threads and, for F3, as a pull request comment, and both threads resolved (`resolveReviewThread` returned `isResolved: true` for each).
- 2026-12-31 09:54 UTC - Review 6572520790 by `da2ce7` (submitted 2026-12-31 09:23:43 UTC on the commit "docs(issues): [#3388] record the two rebases and the operator guide section they changed", state `APPROVED`) has three inline threads, F4 to F6, and six items in its body, F7 to F13: its first Nit holds two assertions and is split into F7 and F8. Comment 8250011795 of `da2ce7` holds three observations on code that this pull request does not change, addressed to the maintainers, and has no row; comments 8249981612 and 8250007091 are `ACK` comments. The fixes were committed and pushed (GitHub received the push at 09:53 UTC), the description was edited for F7 and F8, the replies were posted on the three threads (09:53 UTC) and, for F7 to F13, as the pull request comment 8250651244 (09:54 UTC). The push made the two `ACK` comments on the earlier head stale.
- 2026-12-31 09:55 UTC - Resolved the three threads of F4, F5 and F6 after the replies (`resolveReviewThread` returned `isResolved: true` for each). A new GraphQL fetch shows no unresolved thread on the pull request.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
