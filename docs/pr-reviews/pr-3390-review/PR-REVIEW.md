---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3390 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3390>.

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

| Finding ID | Review finding reference  | Reviewer           | Severity         | Category    | Relationship | Disposition | Thread state |
| ---------- | ------------------------- | ------------------ | ---------------- | ----------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3390-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3390-f2 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The reproduction script does not create its output directory

- PR number: 3390
- Source review ID: 6530278317
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3390#discussion_r5073815075>
- Concern: `evidence/repro.sh` writes its output to `ev/`, but neither the script nor the documented setup creates that directory. On a fresh checkout both redirects fail, the container is still started and removed, and no evidence is saved. The reviewer marked the finding `P2`.
- Solution: The script now runs `mkdir -p ev || exit 1` right after it sets `out`, as the reviewer suggested. `manual-verification-evidence.md` now says that the committed copy creates the directory itself and that, for the recorded runs, the directory was created by hand before the first case.
- Current-tree verification: `shellcheck docs/issues/open/3387-entry-script-user-id-check-never-rejects/evidence/repro.sh` exited 0. The script was run as `bash <path>/repro.sh recheck-1000 -e USER_ID=1000` from a new empty directory; `ls ev` then printed `uidbug-recheck-1000.txt`.
- Resolution reference: `docs(issues): [#3387] create the output directory in the reproduction script`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3390#discussion_r5073875620>

### F2 - The regression cases do not test the ends of the valid range

- PR number: 3390
- Source review ID: 6530278317
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3390#discussion_r5073815098>
- Concern: The regression cases reject `60001` but never check that `1` and `60000`, the limits of the chosen range, are accepted. A check that wrongly rejects either limit would pass the listed cases. The reviewer marked the finding `P2`.
- Solution: The regression test strategy of the specification has two new cases, R8 (`1`) and R9 (`60000`), both expected to run the given command as that uid. Task T2 now names cases R1 to R9 and expects R6 to R9 to pass in the red run. Both values were run on the current image and the result is recorded as section V9 of `manual-verification-evidence.md`.
- Current-tree verification: `grep -n '^| R[89] ' docs/issues/open/3387-entry-script-user-id-check-never-rejects/ISSUE.md` prints the two rows. `docker run --rm -e USER_ID=<value> torrust-tracker-3125:before id -u` printed `1` and `60000`, each with exit code 0.
- Resolution reference: `docs(issues): [#3387] add regression cases for both ends of the valid USER_ID range`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3390#discussion_r5073875824>

## Processing Log

- 2026-12-28 12:29 UTC - Started audit. Review 6530278317 by `greptile-apps[bot]` (submitted 2026-12-28T12:22:10Z, on the first commit of the branch) has two inline findings, F1 and F2, and an empty body. Its severity `P2` is not one of the audit's severity values, so both rows record `Minor (inferred)`.
- 2026-12-28 12:29 UTC - Not processed, no finding rows: the conversation comment by `coderabbitai[bot]` (<https://github.com/torrust/torrust-tracker/pull/3390#issuecomment-8150033333>) says only that its review limit was reached, and the conversation comment by `greptile-apps[bot]` (<https://github.com/torrust/torrust-tracker/pull/3390#issuecomment-8150070120>) is its summary. Review 6530252743 by `claude[bot]` was not read: this session processes reviews only from the reviewers the maintainer listed for it, and reported the review to the maintainer.
- 2026-12-28 12:29 UTC - Replied on both threads after the two fix commits were pushed (replies created 2026-12-28T12:29:21Z and 2026-12-28T12:29:23Z).
- 2026-12-28 12:31 UTC - Late start: this record was created after the two replies were posted, not before the first reply. `validate-audit-record.py --pr-number 3390 --base torrust/develop` exited 0 with 2 rows and 0 failures. Resolved both threads; a GraphQL refresh then listed 0 unresolved threads.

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
