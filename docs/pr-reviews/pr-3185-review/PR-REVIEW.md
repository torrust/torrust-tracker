---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3185 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3185.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`
- Reviewer: the author's GitHub login
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`, `documentation`, `maintainability`, `security`, `other`

## Findings

Round 1: review 6257769636 by `coderabbitai[bot]` (3 inline findings, submitted 2026-12-09 09:46 UTC).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3185-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3185-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3185-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Provide MySQL-compatible repair commands

- PR number: 3185
- Source review ID: 6257769636
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854533746
- Concern: The upgrade note in the row 14 note of the #2583 spec gives repair commands that fail on MySQL, where `keys` and `key` are reserved words.
- Solution: The note now also gives the MySQL form with both identifiers quoted in backticks, as the MySQL store does.
- Current-tree verification: `grep -n 'On MySQL' docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md` prints the added sentence.
- Resolution reference: docs(issues): [#3095] answer the review of PR 3185 round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854717073

### F2 - Record the commands used for the reload run

- PR number: 3185
- Source review ID: 6257769636
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854533761
- Concern: Run 2 of V5 gave the responses but not the requests or the SQLite INSERT.
- Solution: V5 run 2 now lists the five commands (the DELETE, the two requests around the INSERT, the INSERT and the final stats request) before the output.
- Current-tree verification: `grep -n 'Commands, with' docs/issues/open/3095-peerkey-expiry-by-construction/manual-verification-evidence.md` prints the added lead-in.
- Resolution reference: docs(issues): [#3095] answer the review of PR 3185 round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854717553

### F3 - Correct the unit-test coverage claim

- PR number: 3185
- Source review ID: 6257769636
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854533767
- Concern: The test-design review said that the unit tests inspect the `Debug` output of the error for the key. Only the shared driver test does (`assert_holds_no_secret`); the unit test checks the message.
- Solution: The review now separates the two checks.
- Current-tree verification: `grep -n 'goes further' docs/issues/open/3095-peerkey-expiry-by-construction/test-design-review.md` prints the corrected sentence.
- Resolution reference: docs(issues): [#3095] answer the review of PR 3185 round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3185#discussion_r4854717985

## Processing Log

- 2026-12-09 09:59 UTC - Started audit: review 6257769636 (coderabbitai[bot], 3 inline findings, all documentation). The fixes are in the commit "docs(issues): [#3095] answer the review of PR 3185 round 1", made before this record; replies follow the push.
- 2026-12-09 10:02 UTC - Pushed the fix and audit commits to the fork, replied on the three threads of review 6257769636, resolved them (GraphQL refresh: 0 unresolved) and recorded the reply URLs in this record.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
