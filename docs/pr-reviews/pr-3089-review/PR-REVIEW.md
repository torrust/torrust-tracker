---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3089 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3089.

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Findings F1 to F5 come from review 6116218806 by `coderabbitai[bot]` (five inline comments, each labelled Minor), and F6 from its review 6117121326 (one inline comment, Minor), which checked the audit at the head of the first push. The `claude[bot]` review (6116078377, automated review is disabled for fork pull requests), the `coderabbitai[bot]` summary comment (7284582890) and the maintainer's `ACK` comment (7285644771, which names the earlier head) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3089-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3089-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3089-f3 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3089-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3089-f5 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3089-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The reproduction script resolves its input paths after changing directory

- PR number: 3089
- Source review ID: 6116218806
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742215229
- Concern: `evidence/reproduce.sh` changed into the work directory before it used `dirname "$0"` and the binary path, so a relative invocation (the documented `bash evidence/reproduce.sh ...`) could not open the UDP probe and both probe invocations failed.
- Solution: The script now resolves its own directory, the binary and the work directory to absolute paths before it changes directory, and uses them afterwards, including both probe invocations.
- Current-tree verification: Ran `bash docs/issues/open/3000-2993-si-b-client-error-text-policy/evidence/reproduce.sh target/debug/torrust-tracker .tmp/t9-work` from the repository root, with relative paths: the three UDP probe sections printed their replies and no `python3: can't open file` line (`grep -c "can't open" .tmp/after-output2.txt` prints 0). The first T9 run of this branch had hit the same defect and was repeated with an absolute path.
- Resolution reference: docs(issues): [#3000] resolve the paths of the reproduction script and keep the logged events whole
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742871622

### F2 - The reproduction script cuts the database-failure events at 300 characters

- PR number: 3089
- Source review ID: 6116218806
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742215243
- Concern: `cut -c1-300` on the selected `ERROR` events removed the database error from the retained `after-output.txt`, so the evidence could not show that the event holds both the reply's request id and the full error, as `manual-verification-evidence.md` claims.
- Solution: The `ERROR` events (and the `500` lines of the REST scenario, which had the same cut) are kept whole, and `after-output.txt` was captured again with the script. The evidence file now says what the review round changed in the script and that `baseline-output.txt` keeps the lines the earlier script cut.
- Current-tree verification: In the new `evidence/after-output.txt` the three `ERROR` events of M4 end with `no such table: torrents` (`grep -c 'no such table: torrents'` prints 3) and each holds the `request_id` of one reply (HTTP announce, HTTP scrape, UDP announce), checked by `grep` for each id of the replies.
- Resolution reference: docs(issues): [#3000] resolve the paths of the reproduction script and keep the logged events whole
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742872379

### F3 - The health-check warning of the HTTP tracker records no source chain

- PR number: 3089
- Source review ID: 6116218806
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742215259
- Concern: `error = %err` formats a `reqwest::Error` with `Display`, which names the failure kind and the URL and leaves the cause (a refused connection, a TLS failure) in `Error::source()`. The client now receives the fixed sentence `the service did not answer`, so the warning is the only place an operator can find the cause.
- Solution: A new `error_chain` helper of `axum-server` walks `Error::source()` and joins the messages, and the warning of the HTTP tracker records the whole chain. The warning of the REST API server had the same defect and is fixed in the same commit; the UDP probe's warnings already carry the cause, because the `Display` of its error type includes the `io::Error` (`Failed to ... with error: {err:?}`). The client-facing sentence is unchanged.
- Current-tree verification: A test in each server drives a health check at a bound socket that never listens and captures the warning. Before the change it failed with `error=error sending request for url (http://127.0.0.1:<port>/health_check)` and no cause; after it, the warning holds `Connection refused` (`cargo test -q -p torrust-tracker-axum-http-server -p torrust-tracker-axum-rest-api-server it_should_log_the_cause` passes, and two unit tests of `error_chain` cover a chain of three errors).
- Resolution reference: fix(servers): [#3000] log the cause of a health check that gets no answer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742873028

### F4 - The authentication refusal assertion accepts a plain-text reply

- PR number: 3089
- Source review ID: 6116218806
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742215268
- Concern: `assert_authentication_error_response` read the body as text and looked for `authentication key`, so a plain-text reply with status 200 passed; the earlier `assert_bencoded_error` rejected a reply that was not a bencoded error.
- Solution: The assertion now decodes the failure reason with `failure_reason_of`, which checks the status and that the body is a bencoded error, and looks for the words `authentication key` in the decoded reason.
- Current-tree verification: `cargo test -q -p torrust-tracker-axum-http-server` passes (the authentication tests of the announce and scrape contracts use the assertion); `failure_reason_of` panics with `response body should be a valid bencoded error` for any body that does not decode, which the old assertion did not. A sweep of the workspace for the same pattern (`grep -rn 'to_lowercase().contains' packages/*/tests packages/*/src`) found no other body checked as plain text.
- Resolution reference: test(http-tracker): [#3000] keep the bencoded error check in the authentication refusal assertion
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742873592

### F5 - The SQLite driver tests accept either error variant for each failure

- PR number: 3089
- Source review ID: 6116218806
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742215287
- Concern: The tests of the missing-table cases accepted `InvalidQuery` or `ServerError`, so the old, wrong classification would still pass although the ADR (rule 11) requires a database-server failure to become `ServerError`. The unreadable-row cases should have their own expected variant.
- Solution: Each case now states the one variant it expects, through a `failure_variant` helper of the SQLite test fixture: `ServerError` for a missing table and `InvalidQuery` for an unreadable value. The same either-variant assertion existed in 12 places of four files (`whitelist_store.rs`, `auth_key_store.rs`, `torrent_metrics_store.rs`, `mod.rs`); all were fixed, not only the three the review names, and the tests that held one case were renamed after the variant they expect.
- Current-tree verification: First changed every assertion to accept `ServerError` alone: the 9 unreadable-row cases failed (they return `InvalidQuery`) and the missing-table cases passed, which fixed the expected variant of each case; after the rewrite `cargo test -q -p torrust-tracker-core --lib databases` passes (98 passed) and `grep -rn 'InvalidQuery { .. } | Error::ServerError' packages` prints nothing.
- Resolution reference: test(tracker-core): [#3000] expect one error variant for each SQLite failure case
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742874328

### F6 - The audit at the pushed head holds no reply URLs

- PR number: 3089
- Source review ID: 6117121326
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742916105
- Concern: At the head of the first push of the round the audit marked the five threads `RESOLVED` while each finding still held `Reply URL: PENDING`, and the log said no reply existed, so the record lacked the reply evidence the validator requires.
- Solution: The record was pushed first because the replies cite the pushed fixes and a reply URL exists only after the reply; the next commit recorded exactly one reply URL for each of F1 to F5 and the thread state after confirming it with GraphQL. The `no reply exists yet` log entry stays, because the record is append-only and the entry was true when written.
- Current-tree verification: `grep -c PENDING docs/pr-reviews/pr-3089-review/PR-REVIEW.md` printed 0 at the pushed head, and `validate-audit-record.py --pr-number 3089` (run with the bot token inline) printed `{"status": "ok", "rows": 5, "log_entries": 4, "failures": 0}`; GraphQL showed `isResolved` true for all five threads.
- Resolution reference: docs(pr-reviews): [#3000] record the replies and thread state of the pull request 3089 review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3089#discussion_r4742932221

## Processing Log

- 2026-11-30 17:16 UTC - Review 6116218806 (five findings) arrived; each finding was checked against the tree and all five are still valid (F1 and F2 I had hit myself during the final recheck). Fixes committed locally, one signed commit per concern, the last at 17:16 UTC: `test(tracker-core): [#3000] expect one error variant for each SQLite failure case` (F5), `test(http-tracker): [#3000] keep the bencoded error check in the authentication refusal assertion` (F4), `fix(servers): [#3000] log the cause of a health check that gets no answer` (F3), `docs(issues): [#3000] resolve the paths of the reproduction script and keep the logged events whole` (F1, F2).
- 2026-11-30 17:18 UTC - Started this audit record, before any reply to the review was posted (no reply exists yet).

- 2026-11-30 17:23 UTC - Pushed (17:23:07 UTC) the five fixes and the two audit commits (head `5cf452d4d` at the time of the push; the branch can be rebased later). Posted the five replies at 17:23:43 to 17:23:57 UTC, one on each thread (F1 to F5), each with the disposition, the verification and the commit subject.
- 2026-11-30 17:24 UTC - Refreshed the thread data with GraphQL: all five threads are resolved, by `coderabbitai[bot]` (`viewerCanResolve` is `false` for the bot identity of this pull request), so I resolved none myself. No unresolved actionable thread remains.

- 2026-11-30 17:28 UTC - Pushed (17:28:11 UTC) the audit commit with the reply URLs and the spec log entry. Review 6117121326 of `coderabbitai[bot]` (17:27:29 UTC, one inline comment on the audit at the earlier head) arrived; its concern, `Reply URL: PENDING` in the five rows, was already fixed by that commit. Replied on the thread at 17:28:48 UTC (F6).
- 2026-11-30 17:29 UTC - Refreshed the thread data with GraphQL: all six threads are resolved, by `coderabbitai[bot]`, so I resolved none myself. No unresolved actionable thread remains.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
