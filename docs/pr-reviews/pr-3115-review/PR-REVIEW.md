---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3115 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3115.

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
- Author class: `Copilot`, `Human`, `Unknown`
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

F1 to F3 come from CodeRabbit's review 6137042471 (COMMENTED on the first head, "docs(issues): [#2387] sync the drafts with the JSON logs of #2766"), in source order. CodeRabbit is a bot other than Copilot, so its author class is `Unknown`; severities are CodeRabbit's own labels. F4 to F11 come from da2ce7's review 6137569881 (APPROVED on the head "docs(pr-reviews): [#2387] record the review audit of PR 3115", with eight inline comments), in source order. da2ce7's reviews may come from the maintainer's AI agent, so the author class is `Human` for the account. F12 to F15 come from da2ce7's review 6139253121 (APPROVED on the head "docs(pr-reviews): [#2387] record round 2 of the review audit of PR 3115", with four inline comments). The `claude[bot]` review 6136952402 only says automated review is disabled for forks and has no findings.

| Finding ID | Review finding reference | Author class | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | ------------ | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3115-f1 | Unknown | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3115-f2 | Unknown | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3115-f3 | Unknown | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3115-f4 | Human | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3115-f5 | Human | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3115-f6 | Human | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3115-f7 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3115-f8 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3115-f9 | Human | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3115-f10 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3115-f11 | Human | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3115-f12 | Human | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3115-f13 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3115-f14 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3115-f15 | Human | Nit | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - SI-12 AC1 cannot be checked on JSON output

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609060
- Concern: CodeRabbit noted that the SI-12 finding says AC1 and AC4 are checked on the JSON output, but the JSON record has no span fields, so AC1 (every lifecycle span has only the identity fields) cannot be seen there.
- Solution: AC1 is checked on a `full` style capture at `debug`, where spans show their fields, and AC4 on the JSON output; the finding line and both acceptance criteria say so.
- Current-tree verification: `grep -n "AC1\|AC4" docs/issues/drafts/2387-si-12-*/ISSUE.md` shows the finding line, the two criteria, the Progress Log line and the verification rows.
- Resolution reference: docs(issues): [#2387] check SI-12 AC1 on a text capture and AC4 on JSON
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758683444

### F2 - SI-2 records #2766 as closed while it is open

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609070
- Concern: CodeRabbit noted that the SI-2 dependency line says #2766 is closed, while the issue is open and `docs/logging.md` does not exist yet, which contradicts the EPIC rule that holds SI-2 until #2766 closes.
- Solution: The line now says #2766 is open at this recheck, that it creates `docs/logging.md`, and that SI-2 starts only after #2766 closes.
- Current-tree verification: `grep -n "Depends on" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows the new line.
- Resolution reference: docs(issues): [#2387] record #2766 as open and the real record kinds in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758683912

### F3 - SI-2 lists record kinds that develop does not emit

- PR number: 3115
- Source review ID: 6137042471
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758609096
- Concern: CodeRabbit noted that SI-2 lists the kinds `startup_failure`, `help` and `panic`, while the inspected source emits only `log` and `usage_error`. The kinds `startup_failure`, `help` and `panic` come with PR 3114 of #2766, which was still open.
- Solution: The text now says `develop` emits `log` and `usage_error` (`src/bin/http_health_check.rs`), that PR 3114 adds the others, and that the catalogue lists the kinds that exist when SI-2 runs. I verified the emitters with `git grep` on `torrust/develop`.
- Current-tree verification: `grep -n "usage_error" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows the corrected sentence.
- Resolution reference: docs(issues): [#2387] record #2766 as open and the real record kinds in SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4758684453

### F4 - drafts keep context that PRs 3083 and 3103 made stale

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021780
- Concern: da2ce7 noted that SI-16 still says a configuration failure happens before logging starts and that SI-2, SI-9, SI-13 and SI-18 cite sources and text that #2766 removed or changed, under an intro that dates the comparison to 2026-11-24.
- Solution: SI-16 now says the configuration step of `src/bootstrap/logging.rs` logs `Logging initialized`, that `main` installs the logging first and that a configuration failure is logged as `startup_failure`; SI-2, SI-9, SI-13 and SI-18 drop the removed sources and describe the tests as reading JSON fields; the new bullets sit under a dated lead-in.
- Current-tree verification: `grep -n "c5d7f8017\|Logging initialized" docs/issues/drafts/2387-si-{2,16}-*/ISSUE.md` shows the lead-in and the rewritten finding.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760066378

### F5 - decisions.md still has SI-2 creating the logging page

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021794
- Concern: da2ce7 noted that D11 and D12 say SI-2 creates `docs/logging.md`, against the EPIC and the SI-2 draft, and that `last-updated-utc` stayed at 2026-11-24.
- Solution: D11 and D12 say #2766 creates the page and SI-2 and every sub-issue extend it; `last-updated-utc` is updated.
- Current-tree verification: `grep -n "created by #2766" docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md` shows both lines.
- Resolution reference: docs(issues): [#2387] say that #2766 creates docs/logging.md in D11 and D12
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760067228

### F6 - the audit log cites a branch commit id

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021810
- Concern: da2ce7 noted that the processing log cites the id of a branch commit, which the `open-pull-request` commit-id check reports, and that a grep claim says three places while it prints six lines.
- Solution: The log says "the head was the second fix commit", and the finding line names what the grep prints.
- Current-tree verification: `grep -n "second fix commit\|Progress Log line" docs/pr-reviews/pr-3115-review/PR-REVIEW.md` shows both edits.
- Resolution reference: docs(pr-reviews): [#2387] record round 2 of the review audit of PR 3115
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760068151

### F7 - message is not renamed by the formatter

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021815
- Concern: da2ce7 noted that the formatter does not rename `message`: the `field_` prefix applies to the four keys it owns and to a name an earlier field took.
- Solution: The reserved-key sentence in SI-2, SI-8, SI-9, SI-16 and SI-18 says so and keeps the guidance not to use the five names.
- Current-tree verification: `grep -n "is not renamed" docs/issues/drafts/2387-si-*/ISSUE.md` shows the five drafts.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760068728

### F8 - two of the four readers named in SI-11 do not read the message field

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021823
- Concern: da2ce7 noted that `Docker::logs` only returns stderr and `shutdown_policy.rs` asserts that `Started on:` is absent, and that the risk line repeats "as #2766 defines it" and names one parser.
- Solution: The bullet names `logs_parser.rs` and `health.rs` as the readers of `message`, the other two as what they do, and `parse_records`; the risk line names the readers that #2766 left.
- Current-tree verification: `grep -n "parse_records" docs/issues/drafts/2387-si-11-*/ISSUE.md` shows the bullet and the risk line.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760069296

### F9 - Changes in 4.0.0 is listed as present and as an addition

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021838
- Concern: da2ce7 noted that the SI-2 scope says the page already has the section and then lists it as an addition.
- Solution: The scope ends with "entries in the section Changes in 4.0.0".
- Current-tree verification: `grep -n "entries in the section" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows it.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760069912

### F10 - the usage_error cited comes from another binary

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021847
- Concern: da2ce7 noted that `usage_error` was cited from the health check binary while the daemon's own record belongs to PR 3114.
- Solution: PR 3114 is merged, so the sentence lists the kinds on `develop` `c5d7f8017` (`log`, `startup_failure`, `usage_error`, `help`, `panic`) and cites `Kind` in `src/bootstrap/logging/record.rs`.
- Current-tree verification: `grep -n "c5d7f8017" docs/issues/drafts/2387-si-2-*/ISSUE.md` shows the sentence.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760070564

### F11 - SI-15 states the type of configuration twice with different force

- PR number: 3115
- Source review ID: 6137569881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4759021854
- Concern: da2ce7 noted that two SI-15 bullets state the type of `configuration` with different force.
- Solution: One bullet carries the condition (a JSON string unless this issue changes the formatter) and the other is removed.
- Current-tree verification: `grep -n "JSON string" docs/issues/drafts/2387-si-15-*/ISSUE.md` shows one bullet.
- Resolution reference: docs(issues): [#2387] bring the recheck bullets in line with the code after #2766
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760071105

### F12 - the audit log still cites a branch commit id

- PR number: 3115
- Source review ID: 6139253121
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760314997
- Concern: da2ce7 noted that the processing log still names the branch commit a1887db17 in two lines, which the `open-pull-request` commit-id check reports.
- Solution: Both lines name the audit commit by its subject, not by an id.
- Current-tree verification: `grep -n "audit commit" docs/pr-reviews/pr-3115-review/PR-REVIEW.md` shows both lines.
- Resolution reference: docs(pr-reviews): [#2387] record round 3 of the review audit of PR 3115
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760384009

### F13 - the job field is read from the abort records

- PR number: 3115
- Source review ID: 6139253121
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760315008
- Concern: da2ce7 noted that the SI-13 bullet says the `job` field comes from the final error record, while `assert_aborted_after_the_deadline` reads it from each abort record and only `incomplete_components` comes from the final error line.
- Solution: The bullet says the `job` field of each `Job was aborted after the shutdown deadline` record and the `incomplete_components` field of the final error record.
- Current-tree verification: `grep -n "final error record" docs/issues/drafts/2387-si-13-*/ISSUE.md` shows it.
- Resolution reference: docs(issues): [#2387] correct three recheck bullets after the review of PR 3115
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760384598

### F14 - the SI-9 scope still names timeout_seconds text

- PR number: 3115
- Source review ID: 6139253121
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760315019
- Concern: da2ce7 noted that the In Scope item of SI-9 still says tests that read `timeout_seconds=`, while the tests use `has_field("timeout_seconds", …)`.
- Solution: The scope item names the `timeout_seconds` field and the `has_field` call.
- Current-tree verification: `grep -n "has_field" docs/issues/drafts/2387-si-9-*/ISSUE.md` shows the item.
- Resolution reference: docs(issues): [#2387] correct three recheck bullets after the review of PR 3115
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760385198

### F15 - the one place to add a field is flat_record

- PR number: 3115
- Source review ID: 6139253121
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760315025
- Concern: da2ce7 noted that since PR 3114 `FlatJson::format_event` and `standalone_record` both build records through `flat_record`, so a field added in `FlatJson` alone would miss the help, usage-error, startup-failure and panic records.
- Solution: SI-22 names `flat_record` as the one place and says why.
- Current-tree verification: `grep -n "flat_record" docs/issues/drafts/2387-si-22-*/ISSUE.md` shows it.
- Resolution reference: docs(issues): [#2387] correct three recheck bullets after the review of PR 3115
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3115#discussion_r4760385696

## Processing Log

- 2026-12-01 18:03 UTC - The poller returned CodeRabbit's review 6137042471 (COMMENTED, submitted 18:02:32Z) with three inline findings, F1 to F3, on the first head. Two earlier returns of the poller were a `claude[bot]` fork notice and a CodeRabbit "review in progress" comment, neither with a finding.
- 2026-12-01 18:09 UTC - Fixed F1 to F3 in two commits, pushed them (pre-push hook passed; the head was the second fix commit), replied on the three threads (replies posted by 18:08:42 UTC by `date -u`) and resolved them (`resolveReviewThread` returned `true` for each). The audit was written after the replies and the resolutions, against the skill's order, because the reply URLs are needed in the rows; it rides in the next push.
- 2026-12-01 18:34 UTC - da2ce7's review 6137569881 (APPROVED, submitted 18:34:24Z, on the head of the first audit commit) carried eight inline comments, F4 to F11. The poller reported the approval and I did not read the inline comments until the maintainer asked whether the PR was ready (about 19:40 UTC), so the findings waited about an hour.
- 2026-12-01 19:54 UTC - Fixed F4 to F11 in two commits, pushed them (pre-push hook passed), replied on the eight threads (replies posted by 19:54:37 UTC by `date -u`) and resolved them. This commit also corrects F6. Their ACK of the first audit commit does not cover the new head.
- 2026-12-01 20:12 UTC - da2ce7's review 6139253121 (APPROVED, submitted 20:12:56Z, on the head of the second audit commit) carried four inline comments, F12 to F15, in the same minute as the maintainer's ACK of that head. The poller returned the maintainer's comment first; I read the inline comments from the poller's next return.
- 2026-12-01 20:18 UTC - Fixed F13 to F15 in one commit and pushed it (pre-push hook passed), replied on the four threads (replies posted by 20:18:32 UTC by `date -u`) and resolved them. This commit also fixes F12. The ACKs of the earlier heads do not cover the new head.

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
