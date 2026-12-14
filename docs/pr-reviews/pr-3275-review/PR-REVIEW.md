---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3275 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3275.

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

Round 1, on the head `docs(issues): [#3268] record the verification and the progress of SI-2`: CodeRabbit review 6336427463 (four inline threads, all valid). The review of `claude[bot]` (6336307261, 2026-12-14 17:48 UTC) holds no finding: its body says only that automated review is disabled for forks, so it has no row. The maintainer is told.

Round 2, on the head `docs(pr-reviews): [#3268] record the replies of review round 1 of PR 3275`: CodeRabbit review 6336694222 (two inline threads on this audit, both valid).

Round 3, on the head `docs(pr-reviews): [#3268] correct the account reason and the verification command of the audit of PR 3275`: CodeRabbit review 6336837590 holds one pre-merge check about this audit file (no inline thread). The reviews 6336755886 and 6336807735 of CodeRabbit have an empty body and no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3275-f1 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3275-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3275-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3275-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3275-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3275-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3275-f7 | coderabbitai[bot] | Suggestion | other | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The inventory's `issue-spec` marker points at the spec of #3268

- PR number: 3275
- Source review ID: 6336427463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917640000
- Concern: The frontmatter of the inventory had `issue-spec` pointing at `ISSUE.md` of #3268, a path that moves when that issue closes, although the inventory lives in the EPIC folder.
- Solution: The marker now points at `EPIC.md`, the primary spec of the folder the file lives in, as its three baseline siblings do; `write-markdown-docs` keeps `issue-spec` for a document inside the issue's own folder and rewrites it when the spec moves. The suggested `issue: #3268` is for artifacts outside the folder.
- Current-tree verification: `sed -n 3p docs/issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md` prints the `EPIC.md` path.
- Resolution reference: docs(issues): [#3268] correct the inventory, the verification evidence and the catalogue after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917727745

### F2 - The inventory omits the UDP bind DEBUG lines

- PR number: 3275
- Source review ID: 6336427463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917640027
- Concern: The debug capture has `UdpSocket::bind (binding)` and `UdpSocket::bind (bound)`, which log `bind_addr` and `local_addr`, but the inventory did not list them; it also did not say that the other DEBUG lines of the capture are third-party or request-handling lines.
- Solution: Added four rows to the UDP table (`bind (binding)`, `bind (bound)`, `start_receive_loop::task (listening...)`, `run_udp_server (cancelled: stop admitting requests)`) with source, fields and the SI-6 and SI-8 target state, and listed the DEBUG lines that stay out of scope (third-party crates, the UDP probe client, per-request handlers) in "Not in this inventory".
- Current-tree verification: `grep -n 'UdpSocket::bind' docs/issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md` shows the two rows; `grep -n 'UdpSocket::bind' packages/udp-server/src/server/bound_socket.rs` prints lines 33 and 39, which hold the two calls.
- Resolution reference: docs(issues): [#3268] correct the inventory, the verification evidence and the catalogue after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917728248

### F3 - The sample count and line references of V1 are wrong

- PR number: 3275
- Source review ID: 6336427463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917640041
- Concern: V1 said the capture has 254 timestamp-starting lines and called the sample indices line numbers; the capture has 142 such lines, and the sample numbers are indices into that list.
- Solution: V1 says 142 records (the 254 lines include the configuration dump), says the sample gives indices, and the table gives each as `index (file line)` so the check is reproducible.
- Current-tree verification: A script listing the lines that match `^20\d\d-` prints 142 and maps the ten indices to the file lines 159, 170, 181, 200, 211, 217, 247, 255, 262 and 283.
- Resolution reference: docs(issues): [#3268] correct the inventory, the verification evidence and the catalogue after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917728776

### F4 - The catalogue says a failed startup logs no lifecycle line

- PR number: 3275
- Source review ID: 6336427463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917640057
- Concern: The sentence after the stop table said a startup that fails does not log a lifecycle line, but lines logged before the failure stay in the log (a UDP bind failure follows `Starting UDP tracker instance`).
- Solution: The sentence says the failure itself is reported by the `startup_failure` record and that the lifecycle lines logged before it stay in the log.
- Current-tree verification: `grep -n 'startup_failure. record and exits' docs/logging.md` shows the new text.
- Resolution reference: docs(issues): [#3268] correct the inventory, the verification evidence and the catalogue after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917729202

### F5 - The audit gives the account of `claude[bot]` as the reason for skipping its review

- PR number: 3275
- Source review ID: 6336694222
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917846012
- Concern: The Findings paragraph and the first Processing Log entry said the review of `claude[bot]` was skipped because the account is not a listed reviewer; the skill processes every review, and the review has no row because its body holds no finding.
- Solution: The Findings paragraph says the review holds no finding (its body says only that automated review is disabled for forks), without the account reason. The first Processing Log entry is not rewritten; a dated correction is appended at the end of the log.
- Current-tree verification: `grep -n 'claude\[bot\]' docs/pr-reviews/pr-3275-review/PR-REVIEW.md` shows the paragraph without the account reason and the appended correction entry.
- Resolution reference: docs(pr-reviews): [#3268] correct the account reason and the verification command of the audit of PR 3275
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917924924

### F6 - The source verification command of F2 does not find the calls

- PR number: 3275
- Source review ID: 6336694222
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917846038
- Concern: The second `grep` of the Current-tree verification of F2 searched the source file for `bound_socket.rs:3`, which it does not contain, so it printed nothing and exited 1.
- Solution: The command searches for `UdpSocket::bind` and prints lines 33 and 39.
- Current-tree verification: `grep -n 'UdpSocket::bind' packages/udp-server/src/server/bound_socket.rs` prints lines 33 and 39.
- Resolution reference: docs(pr-reviews): [#3268] correct the account reason and the verification command of the audit of PR 3275
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#discussion_r4917925308

### F7 - The audit record is out of scope of the pull request

- PR number: 3275
- Source review ID: 6336837590
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3275#pullrequestreview-6336837590
- Concern: The failed pre-merge check "Out of Scope Changes" asks to remove `docs/pr-reviews/pr-3275-review/PR-REVIEW.md` from the pull request, or to state in the description which requirement of #3268 or #2387 it implements.
- Solution: The file stays: `process-pr-review` requires an audit record for every pull request, as for PR 3270. It implements no requirement of #3268 or #2387, and the pull request description now says so. The diff does not change.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3275 --jq '.body|contains("review audit that")'` prints `true`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3275#issuecomment-7709328874
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3275#issuecomment-7709328874

## Processing Log

- 2026-12-14 17:58 UTC - Started audit before the first reply. Review 6336427463 by `coderabbitai[bot]` has four inline findings (F1 to F4), all valid. Review 6336307261 by `claude[bot]` is not from a listed reviewer account, holds no finding and has no row.
- 2026-12-14 18:01 UTC - Pushed the round 1 fixes (`docs(issues): [#3268] correct the inventory, the verification evidence and the catalogue after review round 1`), replied to F1 to F4, recorded the reply URLs and resolved the four threads. F1: the marker points at `EPIC.md` instead of the suggested `issue: #3268`, with the reason in the reply.
- 2026-12-14 18:11 UTC - Round 2: CodeRabbit review 6336694222 on `docs(pr-reviews): [#3268] record the replies of review round 1 of PR 3275`, findings F5 and F6, both valid. Correction of the first entry above: the account of `claude[bot]` is not a reason for leaving its review out; it has no row because its body holds no finding (F5). F6: the verification command of F2 is corrected in its detail entry.
- 2026-12-14 18:14 UTC - Pushed the round 2 fixes (`docs(pr-reviews): [#3268] correct the account reason and the verification command of the audit of PR 3275`), replied to F5 and F6 and recorded the reply URLs; GitHub shows the six threads resolved.
- 2026-12-14 18:19 UTC - Round 3: CodeRabbit review 6336837590 on `docs(pr-reviews): [#3268] correct the account reason and the verification command of the audit of PR 3275`, one pre-merge check, row F7. The description of the pull request was edited and the conversation response posted (the fix is outside the repository tree). The reviews 6336755886 and 6336807735 have an empty body.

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
