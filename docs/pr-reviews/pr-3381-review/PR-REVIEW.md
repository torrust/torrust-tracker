---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3381 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3381.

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

| Finding ID | Review finding reference  | Reviewer           | Severity         | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------- | ------------------ | ---------------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3381-f1 | coderabbitai[bot] | Major | security | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3381-f2 | coderabbitai[bot] | Minor | security | RE_RAISE_OF:F1 | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The reverse proxy note does not require a private HTTP tracker port

- PR number: 3381
- Source review ID: 6510404472
- Reviewer finding ID: 583480f5f658fb7c8af3f422
- Source URL: https://github.com/torrust/torrust-tracker/pull/3381#discussion_r5057178068
- Concern: The note of the Caddy example in `docs/containers.md` tells the operator to set
  `on_reverse_proxy = true`, but not that the HTTP tracker port must then be reachable only from
  the proxy. With the setting, the tracker takes the peer address from the right-most value of
  the `X-Forwarded-For` header and does not check that the request came from the proxy. The
  `docker run` examples of the same document publish port `7070` on `0.0.0.0`. An operator who
  combines them lets any client reach the port and announce any address as a peer. The reviewer
  names the reverse proxy bullet of `docs/security/operator-guide.md` as a second place with the
  same gap.
- Solution: The finding is valid: `resolve_remote_client_addr` in
  `packages/http-protocol/src/v1/services/peer_ip_resolver.rs` returns the right-most
  `X-Forwarded-For` value when the mode is `Enabled` and reads nothing else about the sender.
  Added the prerequisite to the note of the Caddy example (make the port reachable only from the
  proxy; do not publish it on `0.0.0.0`; publish it on a private interface, or not at all when
  Caddy reaches `tracker:7070` over the container network) and to the reverse proxy bullet of
  the guide. The `docker run` examples themselves are unchanged: they show a tracker without a
  proxy.
- Current-tree verification: `grep -n "reachable only from the proxy" docs/containers.md docs/security/operator-guide.md`
  prints one line in each file.
- Resolution reference: docs(security): [#3353] require a proxy-only HTTP tracker port before enabling reverse proxy mode
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3381#discussion_r5073601904

### F2 - The Caddy instructions leave backend isolation implicit

- PR number: 3381
- Source review ID: 6510404472
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3381#pullrequestreview-6510404472
- Concern: The same concern as F1, in the body of the same review under "Architecture Findings",
  which says it is also flagged inline: the guide should make proxy-only reachability a
  prerequisite for enabling the option.
- Solution: The change made for F1 answers it. The finding has no thread of its own, so its
  thread state is `NON_RESOLVABLE`.
- Current-tree verification: the same as F1.
- Resolution reference: docs(security): [#3353] require a proxy-only HTTP tracker port before enabling reverse proxy mode
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3381#issuecomment-8149414325

## Processing Log

- 2026-12-28 11:51 UTC - Started audit. Review 6510404472 (`coderabbitai[bot]`,
  2026-12-25T21:17:12Z) has one inline finding, F1, and one finding in its body, F2, which asks
  for the same change. `greptile-apps[bot]` left a summary comment (2026-12-25T21:13:08Z) with no
  finding. Review 6510377093 comes from `claude[bot]`; it is not processed here, as the
  maintainer decided on 2026-12-25 for the same account on pull request 3360, and he was told
  about this one on 2026-12-28 in the working session of this pull request. The maintainer wrote
  an `ACK` on the head before this change; he decided on 2026-12-28, in the same session, that the
  fix and two earlier local commits are pushed although the push makes that `ACK` stale.
- 2026-12-28 11:56 UTC - Pushed the fix of F1 and F2 with the two earlier commits. Replied on the
  thread of F1 (2026-12-28T11:56:08Z) and resolved it; the resolution answered
  `isResolved: true`. One conversation comment (2026-12-28T11:56:10Z) answers the finding in the
  body of review 6510404472 and names F2 with its disposition. A GraphQL read of the review
  threads before the resolution showed one thread, unresolved. This record was committed after
  the replies.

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
