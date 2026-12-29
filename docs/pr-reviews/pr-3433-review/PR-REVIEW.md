---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3433 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3433>.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A (pre-merge processing).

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
| F1 | review-finding:pr-3433-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3433-f2 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F1 | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3433-f3 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3433-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3433-f5 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - ADR overstates Windows coverage for the three added codes

- PR number: 3433
- Source review ID: 56795187
- Reviewer finding ID: P2 ("Windows coverage is overstated")
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086775442>
- Concern: The amended ADR listed all four raw codes and then said "The Windows behaviour itself is covered by the `platform_windows` tests". That module only exercises `WSAEMSGSIZE`; the three new unit tests construct errors and check classification, not what Windows does after reporting them. A reader could mistake classifier coverage for proof that Windows clears each added code after one receive.
- Solution: Reworded the ADR's cross-platform note to say the Linux unit tests cover classification of all four codes, that the `platform_windows` tests cover the real Windows behaviour of `WSAEMSGSIZE` only, and that the three added ICMP-derived codes have classifier unit tests rather than Windows integration tests because the condition cannot be provoked on demand, pointing to issue #3413's manual-verification evidence for the reproduction limit. Accepted the finding; adapted the reviewer's suggested wording.
- Current-tree verification: `grep -n "WSAEMSGSIZE\` only\|classifier unit tests, not Windows" packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md` prints lines 52-53, which read "cover the real Windows behaviour of `WSAEMSGSIZE` only. The three added ICMP-derived codes have / classifier unit tests, not Windows integration tests, ..." — the Windows integration claim is limited to `WSAEMSGSIZE` and the added codes are stated to have classifier unit tests only; `linter all` exited 0 after the change.
- Resolution reference: docs(adrs): limit the Windows integration-coverage claim to WSAEMSGSIZE
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086841242>

### F2 - ADR overstates Windows coverage for the three added codes (re-raise of F1)

- PR number: 3433
- Source review ID: 6546147944
- Reviewer finding ID: "Limit the Windows integration-coverage claim to oversized datagrams" (Minor)
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#pullrequestreview-6546147944>
- Concern: CodeRabbit raised the same point as F1 — `platform_windows` tests only `WSAEMSGSIZE`, so the ADR's expanded code list before the coverage claim implies Windows integration coverage that does not exist for the three added codes. CodeRabbit reviewed commit `bfcd9cc5`, before the F1 fix.
- Solution: No further change. The current tree already addresses this through the F1 fix (`docs(adrs): limit the Windows integration-coverage claim to WSAEMSGSIZE`): the ADR now limits the Windows integration claim to `WSAEMSGSIZE` and states the three added codes have classifier unit tests only. Recorded as a re-raise of F1.
- Current-tree verification: `grep -n "platform_windows\|classifier unit tests" packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md` shows the coverage claim is limited to `WSAEMSGSIZE` and the added codes are described as having classifier unit tests only.
- Resolution reference: docs(adrs): limit the Windows integration-coverage claim to WSAEMSGSIZE; <https://github.com/torrust/torrust-tracker/pull/3433#issuecomment-8188599548>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3433#issuecomment-8188599548>

### F3 - Audit record dropped template sections marked "copied verbatim"

- PR number: 3433
- Source review ID: 56798979
- Reviewer finding ID: P2 ("Required audit instructions are missing")
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086912756>
- Concern: The audit record shortened `## Status Values` and `## Completion Rules`, which `docs/templates/PR-REVIEW-TEMPLATE.md` marks "Copied verbatim into each audit record". The shortened versions dropped the rules for outdated threads, for missing resolve permission, and for a consolidated reply covering several review rounds.
- Solution: Restored both sections from the current `PR-REVIEW-TEMPLATE.md`.
- Current-tree verification: diffed each restored section against the template; `## Completion Rules` matched with no difference, and `## Status Values` matched except the template's `<!-- Guidance omitted from an audit record ... -->` comment and blank line, which the template directs records to omit.
- Resolution reference: docs(pr-reviews): restore verbatim audit template sections and correct F1 verification
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087047813>

### F4 - F1's recorded verification command did not show the cited line

- PR number: 3433
- Source review ID: 6546147944
- Reviewer finding ID: Minor ("Correct the recorded verification command")
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086912968>
- Concern: F1's Current-tree verification cited `grep -n "platform_windows" ...`, which does not print the line that limits Windows coverage to `WSAEMSGSIZE`; the recorded command did not establish the claim it was cited for.
- Solution: Replaced F1's verification with a `grep` whose pattern matches the limiting sentence, and quoted the matched text.
- Current-tree verification: ran the corrected `grep` in F1; it printed ADR lines 52-53, which carry the `WSAEMSGSIZE`-only Windows claim and the statement that the three added codes have classifier unit tests only.
- Resolution reference: docs(pr-reviews): restore verbatim audit template sections and correct F1 verification
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087048083>

### F5 - Placeholder reply URLs and premature RESOLVED in the intermediate commit

- PR number: 3433
- Source review ID: 6546435798
- Reviewer finding ID: P2 ("Audit records unfinished replies")
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087065086>
- Concern: In the intermediate commit `f57f4a5c`, the F3 and F4 entries still held `<REPLY_URL_F3>` and `<REPLY_URL_F4>` placeholders and F3 was marked `RESOLVED` before its thread was replied to or resolved.
- Solution: No further change to F3/F4 beyond what already landed. The placeholders were replaced with the real reply URLs and both threads were resolved in commit `docs(pr-reviews): record F3/F4 replies and resolutions for PR #3433` (head `856c9063`), which was the second push of the same round. The review landed on the first push, between the two. Recorded F5 for traceability.
- Current-tree verification: `grep -nc "Reply URL: <REPLY_URL" docs/pr-reviews/pr-3433-review/PR-REVIEW.md` returned `0`, so no reply-URL field is still a placeholder; the F3 and F4 entries now carry their `discussion_r5087047813` and `discussion_r5087048083` reply URLs, and the GraphQL thread query shows F3 and F4 `isResolved: true`.
- Resolution reference: docs(pr-reviews): record F3/F4 replies and resolutions for PR #3433; <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087092020>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087092020>

## Processing Log

- 2026-12-29 14:12 UTC - Started audit for PR #3433. Greptile reviewed 4/5 with one P2 documentation finding (F1) on the ADR's Windows-coverage claim; no other reviewer has posted. Accepted F1 and fixed the ADR wording.
- 2026-12-29 14:18 UTC - Pushed the F1 fix as `docs(adrs): limit the Windows integration-coverage claim to WSAEMSGSIZE` (head `314f2588`). Replied to the thread (<https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086841242>) with the FIXED disposition and resolution reference, then resolved it (GraphQL `resolveReviewThread` returned `isResolved: true`). No unresolved actionable thread remains.
- 2026-12-29 14:22 UTC - CodeRabbit review `6546147944` (on the pre-fix commit `bfcd9cc5`) re-raised the F1 ADR-coverage point in its review body (no inline thread). Recorded it as F2 (`RE_RAISE_OF:F1`, `NON_RESOLVABLE`), already fixed on the current head by the F1 commit. Posted a consolidated reply (<https://github.com/torrust/torrust-tracker/pull/3433#issuecomment-8188599548>) naming the review ID and both finding IDs. No code change needed.
- 2026-12-29 14:28 UTC - Two new findings about this audit record: F3 (greptile-apps[bot], the record had shortened the Status Values and Completion Rules sections that the template marks copied verbatim) and F4 (coderabbitai[bot], F1's recorded `grep` did not print the ADR line it was cited for). Restored both template sections from `PR-REVIEW-TEMPLATE.md` and corrected F1's verification command, committed as `docs(pr-reviews): restore verbatim audit template sections and correct F1 verification` (head `f57f4a5c`). Replied to both threads (F3 <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087047813>, F4 <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087048083>) and resolved them (GraphQL `resolveReviewThread` returned `isResolved: true` for both). No unresolved actionable thread remains.
- 2026-12-29 14:40 UTC - Greptile review `6546435798` landed on the intermediate commit `f57f4a5c` (before the reply-URL push) and flagged the placeholders and F3's premature `RESOLVED` (F5). The current head `856c9063` already carried the real reply URLs and both threads resolved. Replied to F5 (<https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5087092020>) explaining the two-push timing, resolved its thread (`isResolved: true`), and recorded F5. No code or ADR change.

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
