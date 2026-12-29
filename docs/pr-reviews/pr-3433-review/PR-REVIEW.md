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
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived from free prose
- Reviewer: the author's GitHub login
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`, `documentation`, `maintainability`, `security`, `other`

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3433-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3433-f2 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F1 | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - ADR overstates Windows coverage for the three added codes

- PR number: 3433
- Source review ID: 56795187
- Reviewer finding ID: P2 ("Windows coverage is overstated")
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086775442>
- Concern: The amended ADR listed all four raw codes and then said "The Windows behaviour itself is covered by the `platform_windows` tests". That module only exercises `WSAEMSGSIZE`; the three new unit tests construct errors and check classification, not what Windows does after reporting them. A reader could mistake classifier coverage for proof that Windows clears each added code after one receive.
- Solution: Reworded the ADR's cross-platform note to say the Linux unit tests cover classification of all four codes, that the `platform_windows` tests cover the real Windows behaviour of `WSAEMSGSIZE` only, and that the three added ICMP-derived codes have classifier unit tests rather than Windows integration tests because the condition cannot be provoked on demand, pointing to issue #3413's manual-verification evidence for the reproduction limit. Accepted the finding; adapted the reviewer's suggested wording.
- Current-tree verification: `grep -n "platform_windows" packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md` shows the coverage claim is now limited to `WSAEMSGSIZE`; `linter all` exited 0 after the change.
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

## Processing Log

- 2026-12-29 14:12 UTC - Started audit for PR #3433. Greptile reviewed 4/5 with one P2 documentation finding (F1) on the ADR's Windows-coverage claim; no other reviewer has posted. Accepted F1 and fixed the ADR wording.
- 2026-12-29 14:18 UTC - Pushed the F1 fix as `docs(adrs): limit the Windows integration-coverage claim to WSAEMSGSIZE` (head `314f2588`). Replied to the thread (<https://github.com/torrust/torrust-tracker/pull/3433#discussion_r5086841242>) with the FIXED disposition and resolution reference, then resolved it (GraphQL `resolveReviewThread` returned `isResolved: true`). No unresolved actionable thread remains.
- 2026-12-29 14:22 UTC - CodeRabbit review `6546147944` (on the pre-fix commit `bfcd9cc5`) re-raised the F1 ADR-coverage point in its review body (no inline thread). Recorded it as F2 (`RE_RAISE_OF:F1`, `NON_RESOLVABLE`), already fixed on the current head by the F1 commit. Posted a consolidated reply (<https://github.com/torrust/torrust-tracker/pull/3433#issuecomment-8188599548>) naming the review ID and both finding IDs. No code change needed.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
