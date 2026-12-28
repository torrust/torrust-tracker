---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3377 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3377.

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
| F1 | review-finding:pr-3377-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3377-f2 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3377-f3 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3377-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3377-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3377-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3377-f7 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3377-f8 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3377-f9 | da2ce7 | Suggestion (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3377-f10 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3377-f11 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3377-f12 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F10 | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3377-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3377-f14 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Case A10 says every error reply is larger than its request

- PR number: 3377
- Source review ID: 6510149773
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056957295
- Concern: the Effect column of case A10 said that each error reply is larger than its request, but a long malformed datagram, for example 1496 bytes with an invalid action, gets a short error reply, so the claim overstates the traffic increase.
- Solution: valid. The Effect column now says that a reply can be larger than its request: the reply is short, so it is larger than a short request and smaller than a long one. The Status column already said "up to about 2.6 times" with the empty datagram as its example, and keeps it. A progress-log entry of the EPIC records the round.
- Current-tree verification: `grep -o "A sender that forges[^|]*" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints the new text, and `grep -c "each larger than the request"` on the same file prints `0`.
- Resolution reference: docs(issues): [#2411] say that only a short UDP request gets a larger error reply in case A10
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056985722

### F2 - The audit recorded F1 as resolved before the reply existed

- PR number: 3377
- Source review ID: 6510189706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056992640
- Concern: at the commit "docs(pr-reviews): [#2411] add the review audit of PR 3377" the audit gave F1 the thread state `RESOLVED` while its thread was still unresolved and unanswered, and its Reply URL was the placeholder `REPLY_URL_PENDING`, which the audit validator rejects.
- Solution: valid for that commit. The next commit, "docs(pr-reviews): [#2411] record the reply to F1 of PR 3377", replaced the placeholder with the reply URL after the reply was posted and the thread was resolved, so the record and GitHub now agree. Next time the row keeps the thread state that GitHub shows until the reply and the resolution have happened.
- Current-tree verification: `grep -c '^- Reply URL: REPLY_URL_PENDING' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `0` (the search is limited to the Reply URL fields, because this entry names the placeholder); the GraphQL `reviewThreads` query shows the F1 thread (`PRRT_kwDOGp2yqc7I-IFP`) with `isResolved: true`; `validate-audit-record.py --pr-number 3377` reported no failures before this row was added.
- Resolution reference: docs(pr-reviews): [#2411] record the reply to F1 of PR 3377
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057002111

### F3 - The F2 verification search matches its own entry

- PR number: 3377
- Source review ID: 6510222488
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057020893
- Concern: the F2 entry said that `grep -c REPLY_URL_PENDING` on this record prints `0`, but the F2 entry itself names the placeholder twice, so the command prints `2` and a reader repeating the check gets a different result.
- Solution: valid. The F2 verification now limits the search to the Reply URL fields and says why. The same wrong claim was in the reply to F2 on GitHub, which cannot be edited into a record; the reply to F3 corrects it.
- Current-tree verification: `grep -c '^- Reply URL: REPLY_URL_PENDING' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `0`; the F3 thread (`PRRT_kwDOGp2yqc7I-RfX`) reports `isResolved: true` after the resolution.
- Resolution reference: docs(pr-reviews): [#2411] limit the F2 placeholder search of PR 3377 to the Reply URL fields
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057037935

### F4 - The review-basis sentence is not true of case A10

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5060442327
- Concern: the review-basis note says that a "Confirmed" status was read at `050726d46` (2026-10-05), but A10 is "Confirmed", names no other commit, and cites documentation that reached `packages/udp-protocol/src/request.rs` only with `620802b5b` on 2026-10-19.
- Solution: valid. The note now says that a "Confirmed" status was read at `050726d46` unless its row names another commit, and that A10's was read at `44514f59c`.
- Current-tree verification: `grep -c "and A10's was read at" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`; `git show 44514f59c:packages/udp-protocol/src/request.rs | sed -n 189p` prints the documentation line that A10 cites.
- Resolution reference: docs(issues): [#2411] address the review of PR 3377 by da2ce7 and add cases A12 and A13
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5072971556

### F5 - Two ban settings are still cited by line

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6514334056
- Concern: the review-basis note and the progress-log entry of 2026-12-25 20:08 say that the IP-ban code and rows are cited by symbol, but the `UDP IP banning` row still cited two ban settings by line, and #3295 removes those too.
- Solution: valid. The row now cites `default_max_connection_id_errors_per_ip` and `DEFAULT_IP_BANS_RESET_INTERVAL_IN_SECS` by symbol. The log entry is not rewritten; the fix makes it true.
- Current-tree verification: `grep -o "udp_tracker_server.rs:[0-9]*" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints only `udp_tracker_server.rs:27`, the `ConnectionIdValidationPolicy` enum, which #3295 keeps; both symbols exist in `packages/configuration/src/v3_0_0/udp_tracker_server.rs`.
- Resolution reference: docs(issues): [#2411] address the review of PR 3377 by da2ce7 and add cases A12 and A13
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8147643853

### F6 - The title of subissue 6 reads as decided

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6514334056
- Concern: the title "Stop replying to UDP datagrams that do not parse" reads as a decision, while the A10 note leaves open whether all such datagrams or only `Unsendable` ones lose the reply.
- Solution: valid. The title is now "Error replies to UDP datagrams that do not parse".
- Current-tree verification: `grep -c "Stop replying to UDP datagrams" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `0` and `grep -c "#\[To be assigned\] - Error replies to UDP datagrams that do not parse" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`.
- Resolution reference: docs(issues): [#2411] address the review of PR 3377 by da2ce7 and add cases A12 and A13
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8147643853

### F7 - Audit rows give a derived severity and a badge as stated values

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6514334056
- Concern: the source comments of F1 to F3 state no severity word, so the derived value is `Minor (inferred)`; and a priority badge that is not a finding ID is `N/A` in `Reviewer finding ID`.
- Solution: valid. Rows F1 to F3 now say `Minor (inferred)` and their `Reviewer finding ID` is `N/A`.
- Current-tree verification: the tracking rows of F1 to F3 in this record show `Minor (inferred)`, and the three detail entries show `Reviewer finding ID: N/A`; `validate-audit-record.py --pr-number 3377` reported no failures after the change.
- Resolution reference: docs(pr-reviews): [#2411] mark the Greptile severities of PR 3377 as inferred and their finding IDs as N/A
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8147643853

### F8 - No control row names A9 or A10

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6514334056
- Concern: the review-basis note says that the controls table lists what each case relies on, but no row names A9 or A10; a sentence that none applies would complete it.
- Solution: valid. The note now says that no row names A9, A10 or A12, because no existing control bounds them. A12 joined the list with F9: the ban is its cause, not a control.
- Current-tree verification: `grep -c "no row names A9, A10 or A12" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`.
- Resolution reference: docs(issues): [#2411] address the review of PR 3377 by da2ce7 and add cases A12 and A13
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8147643853

### F9 - Two effects of invalid connection IDs are not in the inventory

- PR number: 3377
- Source review ID: 6514334056
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6514334056
- Concern: a comment of the same reviewer (<https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8092859200>), posted three minutes after the review as an observation from it; the record anchors it to that review because a row needs a review or a thread as its source: the #3295 specification records two effects of requests with an invalid connection ID that the inventory does not list (a forged source address gets a third party banned; a 68-byte error reply goes to an unproven address). The reviewer left the choice to the maintainers.
- Solution: the maintainer decided on 2026-12-28, in the Claude Code session of this pull request, to add two rows. Cases A12 and A13 cite the #3295 specification and point to #3295 as the fix; row 5 of the subissue table and the `UDP IP banning` control name them. The EPIC's progress log records the decision.
- Current-tree verification: `grep -c "^| A1[23] |" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `2`; the two passages of `docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md` that the rows rely on (the local reproduction and "What an invalid connection ID costs today") give the 11th request, 36 bytes and 68 bytes as the rows do.
- Resolution reference: docs(issues): [#2411] address the review of PR 3377 by da2ce7 and add cases A12 and A13
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8147643853

### F10 - The audit lacked the findings of the latest review

- PR number: 3377
- Source review ID: 6529249190
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5072990607
- Concern: at the commit "docs(pr-reviews): [#2411] mark the Greptile severities of PR 3377 as inferred and their finding IDs as N/A" the audit listed only F1 to F3, while the progress log of the EPIC already said that the push addressed the review of `da2ce7`.
- Solution: valid for that commit. The next commit, "docs(pr-reviews): [#2411] record F4 to F9 of PR 3377", was pushed before this review was read and added the rows. They were written after the replies on purpose, so that each row cites a reply that exists (F2); between the two pushes the record is behind GitHub.
- Current-tree verification: `grep -c '^| F[0-9]* | review-finding:pr-3377-f[0-9]* | da2ce7 ' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `6`.
- Resolution reference: docs(pr-reviews): [#2411] record F4 to F9 of PR 3377
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073023765

### F11 - The reply bound of case A13 holds only for sequential requests

- PR number: 3377
- Source review ID: 6529263190
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073002531
- Concern: row A13 said that the ban stops the replies to one address after the 11th request, but the ban is checked before a request is processed and the counter grows only when the banning listener handles the error event, so requests admitted before that can still get a reply.
- Solution: valid. Row A13 now gives the bound for requests sent one after another (the 11th still gets a reply and bans the address) and says that more than 11 replies are possible. A progress-log entry of the EPIC records it.
- Current-tree verification: `grep -c "so more than 11 replies are possible" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`; in `packages/udp-server/src/server/launcher.rs` the call of `should_discard_request` comes before `processors.spawn`, and `handle_received_event` in `packages/udp-server/src/banning/event/listener.rs` is where the counter grows.
- Resolution reference: docs(issues): [#2411] give the reply bound of case A13 for sequential requests
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073205624

### F12 - The audit lacked the findings of the review by da2ce7

- PR number: 3377
- Source review ID: 6529263190
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#pullrequestreview-6529263190
- Concern: the same as F10, from the body of another review of the same commit: the audit omitted the five findings of `da2ce7` that the EPIC's progress log records.
- Solution: already fixed when the review was read, by the commit that F10 names.
- Current-tree verification: `grep -c '^| F[0-9]* | review-finding:pr-3377-f[0-9]* | da2ce7 ' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `6`.
- Resolution reference: docs(pr-reviews): [#2411] record F4 to F9 of PR 3377
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8148266825

### F13 - Case A13 still gave 11 replies as a bound

- PR number: 3377
- Source review ID: 6529593381
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073261422
- Concern: the fix of F11 said that, for requests sent one after another, the 11th gets a reply and later ones get none. The listener can handle the error event after the reply is sent, so the 12th request of a client that waits for each reply can pass the ban check too. The comment sits on the F11 entry of this record and names the EPIC row.
- Solution: valid. Row A13 now gives 11 replies as what the local reproduction of #3295 observed and says that the code guarantees no exact number. The Solution of F11 above keeps its text as the record of that round and is superseded by this entry. The maintainer approved this sixth round of fixes on 2026-12-28 in the Claude Code session of this pull request.
- Current-tree verification: `grep -c "the code guarantees no exact number" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1` and `grep -c "and later ones get none" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `0`; `handle_event` in `packages/udp-server/src/banning/event/handler.rs` increases the counter when the listener handles a `UdpError` event, apart from the request path.
- Resolution reference: docs(issues): [#2411] give 11 replies in case A13 as an observation, not a bound
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073729459

### F14 - The audit lacked F13 at the commit of its fix

- PR number: 3377
- Source review ID: 6530190876
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073744121
- Concern: at the commit "docs(issues): [#2411] give 11 replies in case A13 as an observation, not a bound" the EPIC's progress log recorded the second review of `coderabbitai[bot]`, while the audit still ended at F12. It is the situation of F10 with another finding, so it is an original finding and not a re-raise.
- Solution: valid for that commit. The next commit, "docs(pr-reviews): [#2411] record F13 of PR 3377", was pushed before this review was read and added the row. This entry is written after its reply too, but no fix waits for another push, so the record is complete at the commit that adds it.
- Current-tree verification: `grep -c '^| F13 |' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `1`.
- Resolution reference: docs(pr-reviews): [#2411] record F13 of PR 3377
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5073779268

## Processing Log

- 2026-12-25 20:22 UTC - Started audit. Review 6510149773 by `greptile-apps[bot]` holds one inline finding, F1; its summary comment (8075548691) repeats it and has no other request. The CodeRabbit comment 8075508381 is a review-limit notice with no finding, and review 6510139583 of `claude[bot]` is an automatic notice with no request in it, so neither has a row.
- 2026-12-25 20:26 UTC - The fix and this record are pushed. Replied to F1 on its thread and resolved the thread.
- 2026-12-25 20:31 UTC - Review 6510189706 by `greptile-apps[bot]`, on the commit that added this record, holds one inline finding, F2: the record gave F1 the state `RESOLVED` before the reply existed. The next commit had already fixed it. Replied to F2 on its thread and resolved the thread before writing this entry.
- 2026-12-25 20:39 UTC - Review 6510222488 by `greptile-apps[bot]` holds one inline finding, F3: the F2 verification search matched the F2 entry itself. Pushed the fix, replied to F3 (correcting the same claim in the reply to F2) and resolved the thread before writing this entry.
- 2026-12-28 10:44 UTC - Review 6514334056 by `da2ce7` (approval) holds one inline finding, F4, and four in its body, F5 to F8; its comment 8092859200 holds an observation, F9, which the maintainer decided to act on. F4, F5, F6, F8 and F9 share one commit, because they share one entry in the progress log of the EPIC. Pushed the fixes, replied to F4 on its thread and resolved it, and answered F5 to F9 in one conversation comment, before writing this entry. The `ACK` comments of `da2ce7` and `josecelano` name the head before these fixes, so they no longer cover the head.
- 2026-12-28 10:50 UTC - Review 6529249190 by `greptile-apps[bot]`, on the commit before the rows of F4 to F9 were pushed, holds one inline finding, F10: those rows were missing. The next commit had already added them. Replied to F10 on its thread and resolved the thread before writing this entry.
- 2026-12-28 11:09 UTC - Review 6529263190 by `coderabbitai[bot]` (submitted 2026-12-28 10:47 UTC on the same commit as F10) holds F11 inline and F12 in its body. It was read late: the wait for reviews returned Greptile's review first and was restarted without listing the other reviews. The push that recorded F10 made the maintainer's `ACK` of the head before it stale, and the push of the F11 fix made his next `ACK` stale. Pushed the F11 fix, replied on its thread and resolved it, and answered F11 and F12 in one conversation comment, before writing this entry.
- 2026-12-28 12:11 UTC - Review 6529593381 by `coderabbitai[bot]` holds one inline finding, F13. Five rounds of fixes had been pushed, so the work stopped and the maintainer approved a sixth. Listed every review of the pull request before acting: none other is unprocessed. Pushed the fix, replied to F13 on its thread and resolved it before writing this entry.
- 2026-12-28 12:17 UTC - Two reviews of the commit that fixed F13 arrived. Review 6530183200 by `coderabbitai[bot]` is a reply on the F13 thread: it confirms the new text of A13, says that the audit ended at F12 at that commit, and asks for nothing new, so it has no row; the thread stays resolved. Review 6530190876 by `greptile-apps[bot]` holds one inline finding, F14. Replied to F14 on its thread and resolved it before writing this entry.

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
