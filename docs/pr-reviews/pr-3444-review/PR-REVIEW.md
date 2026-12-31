---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3444 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3444>.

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

All four findings come from the review of `coderabbitai[bot]` on the first pushed commit. The reviews of
other accounts on this pull request are listed in the Processing Log.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | `review-finding:pr-3444-f1` | `coderabbitai[bot]` | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | `review-finding:pr-3444-f2` | `coderabbitai[bot]` | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | `review-finding:pr-3444-f3` | `coderabbitai[bot]` | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | `review-finding:pr-3444-f4` | `coderabbitai[bot]` | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | `review-finding:pr-3444-f5` | `coderabbitai[bot]` | Minor (inferred) | correctness | RE_RAISE_OF:F2 | FIXED | RESOLVED |
| F6 | `review-finding:pr-3444-f6` | `coderabbitai[bot]` | Minor (inferred) | documentation | RE_RAISE_OF:F4 | FIXED | RESOLVED |
| F7 | `review-finding:pr-3444-f7` | `greptile-apps[bot]` | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | `review-finding:pr-3444-f8` | `coderabbitai[bot]` | Minor | link-integrity | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F9 | `review-finding:pr-3444-f9` | `coderabbitai[bot]` | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | `review-finding:pr-3444-f10` | `coderabbitai[bot]` | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | `review-finding:pr-3444-f11` | `coderabbitai[bot]` | Minor (inferred) | other | ORIGINAL | NO_ACTION | RESOLVED |

## Finding Details

### F1 - Use stable issue references in the ADR frontmatter

- PR number: 3444
- Source review ID: 6561793239
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099261880>
- Concern: The frontmatter of the new ADR listed the paths of the #3295 specification, its research file and the EPIC #2411 specification, which change when an issue is archived. The convention asks for `issue #NNNN` for issue specs.
- Solution: Valid. `docs/skills/semantic-skill-link-convention.md` says "Use `issue #NNNN` for issue specs (paths can change when moved to `closed/`)". Removed the three paths; `issue #3295` and `issue #2411` were already listed and cover them, the research file included, because it lives in the folder of #3295.
- Current-tree verification: `grep -c "docs/issues/" docs/adrs/20261230142741_remove_the_udp_ip_ban_and_ignore_requests_with_an_invalid_connection_id.md` on the frontmatter block (lines 1 to 14) finds no path; `"issue #3295"`, `"issue #2411"` and `"issue #1096"` are listed.
- Resolution reference: `docs(adrs): [#3295] name the issues, not their spec paths, in the frontmatter of the ban removal ADR`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099375143>

### F2 - Do not state that the ban stops replies after the 11th request

- PR number: 3444
- Source review ID: 6561793239
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099261894>
- Concern: The ADR said that the 11th request banned the IP and that the ban stopped the error replies after the 11th. The banning listener updates the counter asynchronously, so 11 replies were an observed result, not a bound, as case A13 of EPIC #2411 records.
- Solution: Valid. The ADR now says that an IP was banned once its counter passed 10, that a listener updated the counter after the error event with no order against the next request, and that the reproduction stopped the replies after the 11th while the code guaranteed no exact number. The same two statements in the #3295 specification ("What the ban does" and "What an invalid connection ID costs today") are corrected in the same commit.
- Current-tree verification: Read the three changed passages of the ADR ("What the ban did" and the bullet "The error reply reflects traffic") and the two of `docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md`; `handle_event` in `packages/udp-server/src/banning/event/handler.rs` increases the counter from the `UdpError` event, and `should_discard_request` in `packages/udp-server/src/server/launcher.rs` reads it before a request is processed.
- Resolution reference: `docs(adrs): [#3295] say that 11 replies before the ban were observed, not guaranteed`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099375500>

### F3 - Qualify the claim that the counters show the volume of invalid connection IDs

- PR number: 3444
- Source review ID: 6561793239
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099261904>
- Concern: The ADR said that the operator still sees the volume in the error counters. `udp_tracker_server_errors_total` groups by request kind, not by reason, the connection-ID counter leaves out scrapes, and statistics can be disabled per listener, so the invalid-ID scrape volume cannot be read. The reviewer asked for these limits in the ADR and in D8 of the specification.
- Solution: Valid. Rule 3 of the ADR no longer says that the operator sees the volume; rule 5 has a new point, "What the error counters do not show", with the three limits, and the point on the response counters refers to it. D8 of the specification states the same limits.
- Current-tree verification: Read rule 3 and rule 5 of the ADR and row D8 of the specification. `update_all_errors_counter` in `packages/udp-server/src/statistics/event/handler/error.rs` adds only the label `request_kind`; `update_connection_id_errors_counter` in the same file counts only `UdpRequestKind::Announce`; `src/bootstrap/jobs/udp_tracker_server.rs` reads `tracker_usage_statistics` of each UDP listener for the statistics listener.
- Resolution reference: `docs(adrs): [#3295] state what the error counters do not show for an invalid connection ID`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099375929>

### F4 - Preserve the labels of the banned-requests metric, or record the change

- PR number: 3444
- Source review ID: 6561793239
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099261915>
- Concern: The banned-requests counter has listener and client address labels. One zero sample without labels satisfies T8 and AC7, but a query filtered by those labels returns no series instead of zero. The reviewer asked to specify and test zero samples for the existing label combinations, or to record the label change explicitly.
- Solution: Valid; the second option is taken. The specification ("Decisions of 2026-12-30", T8 and AC7) and rule 5 of the ADR now say that each ban family reports one sample without labels, value `0`, that a query by label returns no series, as it already does on a tracker that has banned nothing, and that T8 tests that sample. Zero samples for every earlier label combination are not kept, because the client-side labels cannot be listed in advance and the families are removed in API v2. The specification marks this as part of D5 for the maintainer to confirm in this pull request.
- Current-tree verification: `From<ConnectionContext> for LabelSet` in `packages/udp-core/src/event.rs` gives the banned-requests counter the binding labels of the listener and `client_address_ip_family` and `client_address_ip_type`; `update_metric_for_banned_ips_total` in `packages/udp-server/src/banning/event/handler.rs` sets the gauge with `LabelSet::default()`. Read the changed passages of the specification and the ADR.
- Resolution reference: `docs(issues): [#3295] specify the labels of the ban metrics that stay at zero`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099376316>

### F5 - The counter is updated before or after the reply, not only after it

- PR number: 3444
- Source review ID: 6561947930
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#pullrequestreview-6561947930>
- Concern: A reply on the thread of F2 (<https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099388418>), submitted as its own review. The fix of F2 corrected the cutoff claim, but its new sentence said that the counter grew after the reply was already sent. `handle_error` publishes the `UdpError` event before `Processor::send_response` sends the reply, and the listener runs on its own, so the counter can be updated before or after the reply. The reviewer asked to base the explanation on the asynchronous listener.
- Solution: Valid. The sentence now says that the request path published the error event and then sent the reply, and that a listener updated the counter on its own, before or after that reply and with no order against the next request. The specification never had the wrong sentence.
- Current-tree verification: `handle_error` in `packages/udp-server/src/handlers/error.rs` calls `trigger_udp_error_event` before it returns the response, and `process_request` in `packages/udp-server/src/server/processor.rs` calls `send_response` afterwards. `grep -n "already sent" docs/adrs/20261230142741_remove_the_udp_ip_ban_and_ignore_requests_with_an_invalid_connection_id.md` finds nothing.
- Resolution reference: `docs(adrs): [#3295] say that the ban counter was updated independently of the error reply`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099569318>

### F6 - Name the label change as a breaking change of API v1

- PR number: 3444
- Source review ID: 6561950752
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#pullrequestreview-6561950752>
- Concern: A reply on the thread of F4 (<https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099390684>), submitted as its own review. The ADR and the specification describe the label change, but row D5 of the specification still said that API v1 has no breaking change. The reviewer asked to name the label removal as an API break and to update that statement.
- Solution: Valid. Row D5 keeps the maintainer's decision as he gave it and now adds that the review found one change a client of API v1 can still see, with a pointer to "Decisions of 2026-12-30". That section and rule 5 of the ADR name the change as a breaking change of API v1 for a client that selects the counter by a label, the only one that D5 leaves, proposed as accepted for 4.0.0; the consequences of the ADR list the effect on dashboards. It is a proposal: the maintainer has not confirmed it, and is asked to in this pull request.
- Current-tree verification: Read row D5 and the label paragraph of "Decisions of 2026-12-30" in `docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md`, and rule 5 and the "Dashboards change" consequence of the ADR: each names the breaking change.
- Resolution reference: `docs(issues): [#3295] name the label change of the banned-requests counter as a breaking change of API v1`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099569794>

### F7 - The replaced correction is missing from the Processing Log

- PR number: 3444
- Source review ID: 6562317344
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099706151>
- Concern: The entry of 15:09 UTC in the `Processing Log` replaced the earlier correction dated 15:04 UTC. The workflow says to restore prior entries and to append a correction, not to rewrite the record again. The reviewer asked to keep the earlier correction and to add the later explanation separately.
- Solution: Valid: the entry was replaced instead of followed. It is not put back in its place, because its date was itself wrong and lies before the entry of 15:08 UTC, and the validator requires the entries in order. A new entry at the end of the log says so and keeps the full text of the replaced entry.
- Current-tree verification: Read the entry of 15:20 UTC in the `Processing Log`: it quotes the replaced entry in full. `validate-audit-record.py --pr-number 3444 --base torrust/develop` reports `"status": "ok"`.
- Resolution reference: `docs(pr-reviews): [#3295] keep the text of the replaced correction in the audit of PR 3444`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099809567>

### F8 - Use links that survive the closure of the issue

- PR number: 3444
- Source review ID: 6562344934
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099729128>
- Concern: Two links in the body of the ADR ("What other trackers do" and References) pointed into `docs/issues/open/`. Archiving issue #3295 moves that folder and breaks them. The convention prefers the issue number over a file path in a long-lived artifact.
- Solution: Valid, and the same concern as F1 for the body of the ADR, which F1 did not cover. Both links are removed: the text names `research-other-trackers.md` in the folder of the specification of issue #3295, and the References entry links the GitHub issue and says that its specification is under `docs/issues/`.
- Current-tree verification: `grep -c "issues/open" docs/adrs/20261230142741_remove_the_udp_ip_ban_and_ignore_requests_with_an_invalid_connection_id.md` prints `0`.
- Resolution reference: `docs(adrs): [#3295] refer to issue 3295 by number, not by the path of its open spec, in the body of the ban removal ADR`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099809884>

### F9 - Qualify the comparison of the response counters

- PR number: 3444
- Source review ID: 6562344934
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099729138>
- Concern: The ADR and D8 of the specification said that the response counters are lower by the number of requests with an invalid connection ID. The ban also dropped valid requests of a banned IP; after the removal those are answered, so the total can rise.
- Solution: Valid. Rule 5 of the ADR and D8 now say that the response counters no longer include those requests, and that the totals can still rise because the valid requests that the ban dropped are answered again. The "Dashboards change" consequence says what the counters lose and what they gain.
- Current-tree verification: `should_discard_request` in `packages/udp-server/src/server/launcher.rs` drops a datagram of a banned IP before it is parsed, whatever the request is. Read rule 5 and the consequence in the ADR, and row D8 of the specification.
- Resolution reference: `docs(adrs): [#3295] say that the response counters can rise when the ban is removed`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099810154>

### F10 - The audit read as if the maintainer had confirmed the label change

- PR number: 3444
- Source review ID: 6562344934
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099729148>
- Concern: The `Solution` of F6 said "The maintainer confirms it in this pull request". The specification says that the maintainer still has to confirm it, and the pull request has no confirmation. The reply to F6 repeated the sentence.
- Solution: Valid: the sentence was meant as a request and read as a fact. The `Solution` of F6 now says that it is a proposal, that the maintainer has not confirmed it, and that he is asked to in this pull request. The reply to F6 (<https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099569794>) is edited in the same way.
- Current-tree verification: Read the `Solution` of F6 in this record and the edited reply to F6 on GitHub: both say that the maintainer has not confirmed the proposal.
- Resolution reference: `docs(pr-reviews): [#3295] record the label change as a proposal in the audit of PR 3444`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099810488>

### F11 - The audit validation was not shown as run

- PR number: 3444
- Source review ID: 6562449734
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3444#pullrequestreview-6562449734>
- Concern: A reply on the thread of F10 (<https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099817281>), submitted as its own review. The reviewer verified that the audit and the reply to F6 now describe the label change as a proposal, and said that the audit validation was unverified: it should be run after the reply URL is recorded.
- Solution: No change to the tree. The validation is a step of the review workflow and had been run before the record of round 3 was committed, with the reply URL of F10 in it; the record was pushed a few minutes after the reviewer's reply. The reply states the result, and the `Processing Log` records it.
- Current-tree verification: `validate-audit-record.py --pr-number 3444 --base torrust/develop` reported `{"status": "ok", "rows": 10, "log_entries": 5, "failures": 0}` before the commit `docs(pr-reviews): [#3295] record review round 3 of PR 3444`, and reports `"status": "ok"` again with this entry.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099910531>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3444#discussion_r5099910531>

## Processing Log

- 2026-12-30 14:48 UTC - Started audit. Review 6561793239 by `coderabbitai[bot]`, on the commit that added the ADR, holds four inline findings, F1 to F4; its body lists the same four and has no other request. The comment 8224303089 by `greptile-apps[bot]` is a summary with no finding, and the comment 8224251237 by `coderabbitai[bot]` is a review-limit notice with no finding. Review 6561754005 by `claude[bot]`, on the same commit, has no inline comment and is not processed in this record; it is left for the maintainer to decide. The four fixes, one commit each, were pushed before this entry. Replied to F1 to F4 on their threads and resolved the four threads.
- 2026-12-30 15:08 UTC - Two replies of `coderabbitai[bot]` on resolved threads arrived after the entry above, as reviews 6561947930 (on the thread of F2) and 6561950752 (on the thread of F4). Each accepts the fix and asks for one more correction: F5 and F6. Both fixes, one commit each, were pushed before this entry. Replied to F5 and F6 on their threads, which stay resolved. The updated summary of `greptile-apps[bot]` (comment 8224303089) reports no new finding.
- 2026-12-30 15:09 UTC - Correction of two mistakes in this record. The entry above is dated 15:08 UTC but was written at 15:01 UTC. A first correction, committed at 15:02 UTC and dated 15:04 UTC, was itself mis-dated and out of order; this entry replaces it. The first commit of this round's record also gave F5 and F6 the reviewer's reply comment as `Source URL`; the validator rejected it, because a reply to a finding is always attached to the first comment of its thread. `Source URL` of F5 and F6 is now the submitted review, and `Concern` names the reply comment.
- 2026-12-30 15:20 UTC - The entry of 15:09 UTC replaced an earlier correction instead of following it. That earlier entry cannot be put back in its place: its date, 15:04 UTC, was wrong (it was written at 15:02 UTC) and lies before the entry of 15:08 UTC, so the entries would be out of order. Its full text is kept here instead. It was dated "2026-12-30 15:04 UTC" and said: "Correction: the entry above is dated 15:08 UTC but was written at 15:01 UTC. The first commit of this round's record also gave F5 and F6 the reviewer's reply comment as `Source URL`; the validator rejected it, because a reply to a finding is always attached to the first comment of its thread. `Source URL` of F5 and F6 is now the submitted review, and `Concern` names the reply comment."
- 2026-12-30 15:25 UTC - Review 6562317344 by `greptile-apps[bot]` holds one inline finding, F7, and review 6562344934 by `coderabbitai[bot]` holds three, F8 to F10; both are on the commit that dated the correction. The four fixes, one commit each, were pushed before this entry; the entry of 15:20 UTC above is the fix of F7. Replied to F7 to F10 on their threads and edited the reply to F6, as F10 asked. `coderabbitai[bot]` resolved the thread of F8 after the reply; resolved the other three.
- 2026-12-30 15:35 UTC - Two replies on resolved threads arrived on the commit before the record of round 3. Review 6562446154 by `greptile-apps[bot]`, on the thread of F7, confirms the fix and asks for nothing. Review 6562449734 by `coderabbitai[bot]`, on the thread of F10, confirms the fix and says that the audit validation was unverified: F11. The validation had been run before the record of round 3 was committed and reported `ok` with 10 rows and 5 log entries; replied with that result. No file other than this record changes.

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
