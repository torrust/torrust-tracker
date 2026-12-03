# PR #3167 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3167.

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

Reviews processed: da2ce7 6174467474 (APPROVED; F1 to F4, inline; its body lists the same four findings and makes no other request). The `claude[bot]` review 6174153636 only says that its automated review is disabled for fork pull requests and has no row. The coderabbitai[bot] conversation comment 7385271120 is its status comment and has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3167-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3167-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3167-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3167-f4 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Six other trackers accept `event=empty`, not five (`ISSUE.md`)

- PR number: 3167
- Source review ID: 6174467474
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788285546
- Concern: The Background summary says five of the nine other trackers accept `event=empty`; the same item lists six (three accept any value, two accept exactly the two forms, aquatic accepts the word).
- Solution: Changed the sentence to "six accept `event=` and six accept `event=empty` (two different sets of six)". Also corrected the same number in the PR description.
- Current-tree verification: Counted the `none` cells of the `event=empty` column in the tracker table of `external-evidence.md`: opentracker, XBT Tracker, Ocelot, webtorrent `bittorrent-tracker`, the qBittorrent embedded tracker and aquatic, six rows. `grep -rn "five" docs/issues/drafts/http-announce-empty-event/` prints nothing.
- Resolution reference: docs(issues): correct the tracker count, the rustdoc statement and the release fact in the empty event spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788349796

### F2 - Six other trackers accept `event=empty`, not five (`external-evidence.md`)

- PR number: 3167
- Source review ID: 6174467474
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788285564
- Concern: The summary under the tracker table of `external-evidence.md` says five accept `event=empty`; the table has six such rows and the next sentence adds up to six.
- Solution: Changed the summary sentence to "six accept `event=` and six accept `event=empty` (two different sets of six)". Same mistake as F1 in a second file, so it has its own row.
- Current-tree verification: Same count as F1; read the summary paragraph of `external-evidence.md` after the change.
- Resolution reference: docs(issues): correct the tracker count, the rustdoc statement and the release fact in the empty event spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788350313

### F3 - Only the rustdoc of `Event` says "not present or empty"

- PR number: 3167
- Source review ID: 6174467474
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788285579
- Concern: The In Scope item says the rustdoc of `Event` and `Announce::event` "today says not present or empty". Only the rustdoc of `Event` does; that of `Announce::event` says "It can be `Started`, `Stopped` or `Completed`" and does not mention `empty`.
- Solution: Rewrote the In Scope item to describe each rustdoc as it is. The task (T5) is unchanged.
- Current-tree verification: Read `packages/http-protocol/src/v1/requests/announce.rs`: the doc comment of the `event` field of `Announce` and the doc comment of `enum Event`.
- Resolution reference: docs(issues): correct the tracker count, the rustdoc statement and the release fact in the empty event spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788350865

### F4 - The word `empty` is in no release tag

- PR number: 3167
- Source review ID: 6174467474
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788285598
- Concern: No tag contains the 2025 commit that added the word `empty`; at `v3.0.0` the parser matches the three events only, so the released tracker refuses both `event=` and `event=empty`. Saying so gives the maintainer one more fact for option A and open question 4.
- Solution: Added the fact to the 2025 row of the Decision History, to open question 4, and made option A read "No behavior change against `develop`".
- Current-tree verification: `git merge-base --is-ancestor 81675988c v3.0.0` exits non-zero; `git grep -n '"empty" =>' v3.0.0` prints nothing and `git grep -n '"started" => Ok' v3.0.0` finds `src/servers/http/v1/requests/announce.rs`.
- Resolution reference: docs(issues): correct the tracker count, the rustdoc statement and the release fact in the empty event spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3167#discussion_r4788351328

## Processing Log

- 2026-12-03 17:02 UTC - Started audit. Fetched the reviews, the inline comments and the four threads of da2ce7 review 6174467474 (all unresolved); checked each finding against the tree and committed the fixes in one signed commit. Nothing is pushed and no reply is posted yet.
- 2026-12-03 17:04 UTC - Pushed the fix commit to the fork; `git ls-remote` showed it as the branch head. Posted the four thread replies (the reply URLs above) and corrected "five" to "six" in the PR description through the REST API (`updated_at` 2026-12-03T17:04:55Z).
- 2026-12-03 17:05 UTC - `validate-audit-record.py --pr-number 3167` reported 4 rows and 0 failures. Resolved the four threads; a GraphQL refresh shows 4 threads and 0 unresolved.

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
