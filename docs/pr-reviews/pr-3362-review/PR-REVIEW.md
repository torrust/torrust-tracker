---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3362 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3362.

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
| F1 | review-finding:pr-3362-f1 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3362-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The `preferred` mode is not tested against a server with TLS

- PR number: 3362
- Source review ID: 6507915605
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5055203759
- Concern: The D10 test cases of the specification cover `preferred` only against a server without TLS, so the suite would pass if `preferred` always used plain text, although D4 says it encrypts when the server offers TLS. The reviewer asks for a `preferred` case against the fixture with TLS, with encryption checked from the server side.
- Solution: Added the row "`preferred`, No CA, Connects, encrypted" to the D10 table of cases against a container started with TLS. The sentence below the tables already requires "Connects, encrypted" to be asserted from the server side, so it covers the new row.
- Current-tree verification: ``grep -n '`preferred`   | No CA' docs/issues/open/3356-3286-database-tls-mode/ISSUE.md`` printed line 283, the new row, inside the table of cases against a container started with TLS. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] test the preferred mode against a server with TLS
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5055234206

### F2 - A CA file with several certificates is only partly used

- PR number: 3362
- Source review ID: 6508116782
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5055307838
- Concern: D1 accepts a `ca_cert_path` file with one or more CA certificates, but the driver loads it with a call that reads only the first certificate on the Linux OpenSSL backend, so a server that chains to a later CA fails verification, and the test plan has no case with two CAs. The reviewer asks to either split the file in the tracker and add each CA, or restrict the file to one certificate with a matching error, and in either case to add a two-CA `verify_full` case to D10.
- Solution: Restricted `ca_cert_path` to exactly one certificate: D1 says so, D7 adds a startup check that refuses any other number and names the path and the number found, and AC7, task T3, D9 and the risks follow. The error is in D7 and not in D3, because the configuration package does not read the file. No two-CA case was added to D10: such a file is refused before any connection, so the unit tests of T3 cover it. Splitting the file needs typed driver options instead of the URL parameters of D4, so the choice is left to the maintainer as open question Q1 of the specification.
- Current-tree verification: Read `sqlx-core-0.8.6/src/net/tls/tls_native_tls.rs` line 53 (`native_tls::Certificate::from_pem`) and `native-tls-0.2.18/src/imp/openssl.rs` lines 202 to 205 (`X509::from_pem`) in the local cargo registry; nothing was run against a database. `grep -n "exactly one" docs/issues/open/3356-3286-database-tls-mode/ISSUE.md` printed lines 96, 221, 465 and 565. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] limit ca_cert_path to one CA certificate
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5055333114

## Processing Log

- 2026-12-25 13:14 UTC - Started audit. One review with a finding so far: 6507915605 by `greptile-apps[bot]`, with one inline thread.
- 2026-12-25 13:17 UTC - Pushed the fix of F1, replied on its thread and resolved it. A GraphQL read of the thread returned `isResolved: true`.
- 2026-12-25 13:17 UTC - Review 6507901497 by `claude[bot]` is not processed in this round: the contributor was told about it and decides. The conversation comments by `coderabbitai[bot]` (review limit reached) and `greptile-apps[bot]` (summary of review 6507915605) carry no finding.
- 2026-12-25 13:40 UTC - Review 6508116782 by `coderabbitai[bot]` holds one finding, F2. Pushed its fix, replied on its thread and resolved it; the resolve call returned `isResolved: true`.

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
