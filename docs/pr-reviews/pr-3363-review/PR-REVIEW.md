---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3363 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3363.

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
| F1 | review-finding:pr-3363-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3363-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3363-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3363-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The summary says clients written in Go are not cut off, without a Go version

- PR number: 3363
- Source review ID: 6510109073
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5056922394
- Concern: The summary of `tls-1-3-client-support.md` lists clients written in Go as not cut off. A client built with Go 1.12 does not offer TLS 1.3 by default; Go 1.13 enables it by default. The reviewer asks to qualify the summary by Go version and configuration.
- Solution: Valid. The summary now says "clients built with Go 1.13 or later (the first release with TLS 1.3 on by default)", and the `anacrolix/torrent` row says that TLS 1.3 is not on by default in a build with Go older than 1.13 and that what such a build can negotiate was not read. The `GODEBUG=tls13=1` setting of Go 1.12 that the reviewer names is not added: the Go 1.12 release notes were not read for this file.
- Current-tree verification: Fetched <https://go.dev/doc/go1.13> through a subagent on 2026-12-25; it says "As announced in Go 1.12, Go 1.13 enables support for TLS 1.3 in the `crypto/tls` package by default." Read the summary and the row in the current tree.
- Resolution reference: docs(issues): [#3357] qualify the Go clients by Go version in the client evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5056982179

### F2 - The RFC 9325 row describes a MUST as a recommendation

- PR number: 3363
- Source review ID: 6510109073
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6510109073
- Concern: The RFC 9325 row of `tls-1-3-client-support.md` says implementations "should support TLS 1.3 and prefer it". The RFC says SHOULD for supporting TLS 1.3 and MUST for preferring it when implemented. The reviewer asks to separate the two levels.
- Solution: Valid. The row now gives the three levels: must support TLS 1.2, should support TLS 1.3 and, if they implement it, must prefer it. The same simplification was in the risk "The default goes further than RFC 9325" of `ISSUE.md`, and it is fixed in the same commit.
- Current-tree verification: Fetched <https://www.rfc-editor.org/rfc/rfc9325.html> through a subagent on 2026-12-25; section 3.1.1 says "Implementations MUST support TLS 1.2", "Implementations SHOULD support TLS 1.3" and "if implemented, MUST prefer to negotiate TLS 1.3 over earlier versions of TLS." `grep -n 9325` over the two files of the specification finds the two corrected places only.
- Resolution reference: docs(issues): [#3357] separate the requirement levels of RFC 9325 section 3.1.1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8075672451

### F3 - The aria2 row states that builds older than 1.35.0 lack TLS 1.3, with a source that does not say it

- PR number: 3363
- Source review ID: 6510109073
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6510109073
- Concern: The row "aria2, GnuTLS or OpenSSL builds" puts "Older than 1.35.0" under "No TLS 1.3 when" and is marked "Read". Its only source, the 1.35.0 NEWS file, records when TLS 1.3 support was added; it does not say that earlier builds cannot negotiate TLS 1.3. The reviewer asks to mark the behaviour of earlier builds as not verified.
- Solution: Valid. The "TLS 1.3 when" cell now says what the notes say, and the "No TLS 1.3 when" cell says "Not verified for builds older than 1.35.0: the notes do not say what they negotiate". No handshake with an aria2 build was run.
- Current-tree verification: Fetched <https://raw.githubusercontent.com/aria2/aria2/release-1.35.0/NEWS> through a subagent on 2026-12-25; its TLS lines are "Drop SSLv3.0 and TLSv1.0 and add TLSv1.3" and "TLSv1.3 support is added for GNUTLS and OpenSSL.", and nothing about earlier builds. Read the row in the current tree.
- Resolution reference: docs(issues): [#3357] mark aria2 builds older than 1.35.0 as not verified
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8075672451

### F4 - Finding 03 says the specification settles the points it leaves open, but some client compatibility stays open

- PR number: 3363
- Source review ID: 6510109073
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6510109073
- Concern: Finding 03 of the cryptography audit says the specification "settles the points this file leaves open". The specification settles policy points. It does not settle which clients lack TLS 1.3, which the finding lists as not verified, and the client evidence marks some clients as unknown.
- Solution: Valid. The paragraph now says that the specification settles the policy points (where the setting lives, its name and how it is applied) and that the client and proxy evidence it holds leaves some clients unknown.
- Current-tree verification: Read the paragraph after the sources note in `findings/03-minimum-tls-version-not-decided.md`, and the "Unknown" line of the summary of `tls-1-3-client-support.md`, in the current tree.
- Resolution reference: docs(issues): [#3286] say that the client evidence of finding 03 has gaps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8075672451

## Processing Log

- 2026-12-25 20:18 UTC - Started audit. Review 6510109073 by `coderabbitai[bot]` holds four findings: F1 in an inline thread, F2 to F4 in its body only, so they have no thread. The Greptile summary (comment of 2026-12-25 13:11 UTC) has no finding, and review 6507912561 of `claude[bot]` is an automatic notice with no request in it, so neither has a row.
- 2026-12-25 20:25 UTC - The four fixes and this record are pushed (round 1 of fixes). Replied to F1 in its thread and to F2, F3 and F4 in one conversation comment that names the review and each finding.
- 2026-12-25 20:26 UTC - `validate-audit-record.py --pr-number 3363 --base torrust/develop` reported 4 rows and 0 failures. Resolved the thread of F1.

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
