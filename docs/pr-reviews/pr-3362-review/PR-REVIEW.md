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
| F3 | review-finding:pr-3362-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3362-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3362-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3362-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3362-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3362-f8 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3362-f9 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3362-f10 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3362-f11 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3362-f12 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3362-f13 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3362-f14 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3362-f15 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3362-f16 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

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
- Solution: Restricted `ca_cert_path` to exactly one certificate: D1 says so, D7 adds a startup check that refuses any other number and names the path and the number found, and AC7, task T3, D9 and the risks follow. The error is in D7 and not in D3, because the configuration package does not read the file. No two-CA case was added to D10: such a file is refused before any connection, so the unit tests of T3 cover it. The choice between this rule and accepting several certificates was left to the maintainer as open question Q1 of the specification; F7 records its outcome.
- Current-tree verification: Read `sqlx-core-0.8.6/src/net/tls/tls_native_tls.rs` line 53 (`native_tls::Certificate::from_pem`) and `native-tls-0.2.18/src/imp/openssl.rs` lines 202 to 205 (`X509::from_pem`) in the local cargo registry; nothing was run against a database. `grep -n "exactly one" docs/issues/open/3356-3286-database-tls-mode/ISSUE.md` printed lines 96, 221, 465 and 565. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] limit ca_cert_path to one CA certificate
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5055333114

### F3 - The shape of the table is not in the section cited as decided

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5060432343
- Concern: The Background says the maintainer decided the `tls` table, the five modes and the optional `ca_cert_path` on 2026-12-10 in finding 01, section "Decided". That section holds only three points: public handling, a mandatory `mode` without a default, and schema 3.0.0 before the release. The shape is in "Ideas for the fix", item 1, and was approved with the draft on 2026-12-25.
- Solution: The Background lists the three decided points and, in a separate paragraph, cites "Ideas for the fix", item 1, and decision 4 for the shape.
- Current-tree verification: Read sections "Decided" and "Ideas for the fix" of `findings/01-database-tls-not-enforced.md` in the current tree. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] cite the right source for the shape of the tls table
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072528936

### F4 - Two existing tests load the packaged configurations

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5060432350
- Concern: Two tests in `src/bootstrap/config.rs` load both packaged container files and require success. With a mandatory `mode` and no `tls` table in the files they fail, and the specification does not mention them; the quickest way to make them pass is to write a mode into the files, which decision 1 rules out.
- Solution: D8 names both tests and their new expectation: each file alone fails with the missing-mode error of D3 and loads when the override variable supplies a mode. T4 names the tests.
- Current-tree verification: `grep -n` on `src/bootstrap/config.rs` printed `it_should_load_every_shipped_configuration_template` at line 285 and `it_should_state_the_default_shutdown_budgets_in_the_container_and_development_templates` at line 307; both list the MySQL and PostgreSQL container files. No test was run. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] name the two tests that load the packaged configurations
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072529168

### F5 - The persistence benchmark builds a ConnectionInfo

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5060432357
- Concern: D8 and "Out of Scope" say the persistence benchmark does not use the configuration and is not changed, but two of its files build a `ConnectionInfo`, so a new field stops it compiling; the mode it gets also matters for its numbers. The reverse slip: the tests under `tests/` build the REST API client's `ConnectionInfo`, not this one; the tests that build this one are in `packages/configuration/src/v3_0_0/`.
- Solution: D8 says the benchmark builds a `ConnectionInfo` for MySQL and PostgreSQL and gives both `preferred`, the driver default they run with today. "Out of Scope" now excludes only a change to what the benchmark measures. The list of call sites names the tests in `packages/configuration/src/v3_0_0/` and says the tests under `tests/` use a different type.
- Current-tree verification: `grep -rn ConnectionInfo` printed `driver_bench/database/mysql.rs` line 63 and `postgres.rs` line 57 in `packages/persistence-benchmark`, and `tests/scaffold.rs` and `tests/common/statistics.rs` importing `torrust_tracker_rest_api_client::connection_info::ConnectionInfo`. Nothing was compiled or run. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] give the persistence benchmark an explicit mode
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072529466

### F6 - The description names the wrong two points as the open proposals

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5060432361
- Concern: The pull request description says the approval included "the last two points, which were open proposals", but its last two bullets are not the two proposals; those are the packaged configurations and the refusal on `PGSSLROOTCERT`, `PGSSLCERT` and `PGSSLKEY`.
- Solution: The description was edited: it names the two proposals instead of counting them. No commit.
- Current-tree verification: Read the description back from the API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072529763

### F7 - The alternative offered in Q1 does not work with the locked driver

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5060432364
- Concern: Q1 and D7 say the tracker could split the CA file and add every CA through typed driver options. In `sqlx` 0.8.6 those options hold one root certificate input and each call overwrites it, so the alternative does not exist. The same sentence is in the description and in F2 of this record.
- Solution: The maintainer decided on 2026-12-28 to keep one certificate as a temporary limit (decision 5 of the specification). The open question is closed, and the alternative is removed from D7 and from the description. D7 says why no bundle can be accepted with `sqlx` 0.8.6 and gives two ways around the limit. The last sentence of the Solution of F2 in this record named the same alternative; it is corrected in the same commit as this entry, and the Processing Log records the change.
- Current-tree verification: Read `ssl_ca`, `ssl_ca_from_pem`, `ssl_root_cert` and `ssl_root_cert_from_pem` in the `sqlx` 0.8.6 driver sources (each sets the one field) and lines 145 to 154 of `sqlx-core-0.8.6/src/net/tls/tls_rustls.rs`. Nothing was run. `grep -n "typed driver options" docs/issues/open/3356-3286-database-tls-mode/ISSUE.md` printed nothing. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] record the one-certificate decision as a temporary limit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072530053

### F8 - The inline-certificate conversion applies to PGSSLROOTCERT, not to the URL

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6514319739
- Concern: D3 explains the rejection of PEM text with the conversion of `-----BEGIN` text into an inline certificate. That conversion applies to `PGSSLROOTCERT`; both URL parsers call `ssl_ca` or `ssl_root_cert`, which always take a file path, so PEM text would fail as a missing file.
- Solution: D3 gives the right reason: the field is a path, the URL parsers always take a file path, and PEM text would fail later as a missing file. It says the conversion is used for `PGSSLROOTCERT`.
- Current-tree verification: Read `src/options/parse.rs` and `src/options/mod.rs` of `sqlx-postgres-0.8.6` and `sqlx-mysql-0.8.6`: the URL parsers call `ssl_root_cert` and `ssl_ca`, which store `CertificateInput::File`, and `PGSSLROOTCERT` goes through `CertificateInput::from`. Nothing was run. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] correct why PEM text is rejected as a CA path
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983

### F9 - The driver documentation of Require differs from its code

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6514319739
- Concern: The driver's own comment on `Require` says a root CA file makes it verify like `VerifyCa`. The code does not. A sentence in D4 would protect whoever writes the operator page.
- Solution: D4 states the difference, says the operator page follows the table, and notes that D3 rejects `ca_cert_path` with `required`.
- Current-tree verification: Read the comment on `PgSslMode::Require` in `sqlx-postgres-0.8.6/src/options/ssl_mode.rs` and `maybe_upgrade` in `src/connection/tls.rs`, which accepts invalid certificates for every mode except `VerifyCa` and `VerifyFull`. Nothing was run. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] warn that the driver documentation of Require is wrong
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983

### F10 - The EPIC and finding 01 do not know the issue

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6514319739
- Concern: EPIC #3286 still says "None filed yet", and finding 01 says "No issue" and gives the default configurations an explicit mode, the opposite of decision 1.
- Solution: The "Subissues" section of the EPIC and the status of finding 01 link issue #3356 and the specification. Finding 01 notes that decision 1 of the specification differs from its idea for the default configurations. The specification's scope and task T7 say what is left for the end: the status of finding 01.
- Current-tree verification: `grep -n 3356` on `EPIC.md` and `findings/01-database-tls-not-enforced.md` printed the new lines. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] link the issue from finding 01 and the EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983

### F11 - The workflow that runs the TLS tests ignores the configuration package

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6514319739
- Concern: The database compatibility workflow runs only for `packages/tracker-core/**`, but the D4 mapping will live in `packages/configuration`.
- Solution: D10 says the implementation adds `packages/configuration/**` to the workflow's path filter. No workflow file changes in this pull request.
- Current-tree verification: Read the `paths` lists of `.github/workflows/db-compatibility.yaml`: `packages/tracker-core/**`, the workflow file and `.github/actions/enable-sccache/**`. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] run the database TLS tests for configuration changes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983

### F12 - The startup checks read outside the configuration package

- PR number: 3362
- Source review ID: 6514319739
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6514319739
- Concern: `packages/AGENTS.md` lets only `configuration` read files or the environment at startup. The checks of D6 and D7 live elsewhere; the specification should name the exception.
- Solution: D6 names the exception and its reason: the checks do not load configuration, they look at what the database driver is about to read. `packages/AGENTS.md` is not changed; the specification leaves that to the review of the implementation.
- Current-tree verification: Read the "Key Dependency Notes" of `packages/AGENTS.md`. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(issues): [#3356] name the exception to the startup-read rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146371983

### F13 - The research overlooks queries built with format!

- PR number: 3362
- Source review ID: 6528582868
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072448052
- Concern: The upgrade-cost note of the research says a text search found no `format!` query in `tracker-core`, but `bootstrap_legacy_schema` for MySQL and SQLite builds `count_query` with `format!` and passes it to `sqlx::query_scalar`, in production code.
- Solution: The note names the two production queries and says that tests of the SQLite stores also build statements with `format!`. The negative claim stays only for `persistence-benchmark`.
- Current-tree verification: `grep -rn "format!"` over `packages/tracker-core/src/databases` and `packages/persistence-benchmark/src` printed `count_query` at line 100 of `mysql/schema_migrator.rs` and line 98 of `sqlite/schema_migrator.rs`, none in the PostgreSQL migrator, and four `INSERT` statements inside the `mod tests` of SQLite store files. Nothing was compiled. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(research): [#3356] list the queries built with format! in tracker-core
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072573961

### F14 - The research says the decision is not applied to the specification

- PR number: 3362
- Source review ID: 6528592302
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6528592302
- Concern: The research document says its consequences for the specification are "not yet applied there" and refers to the specification's open question 1, but the specification now records the decision and has closed the question.
- Solution: The "Decision" section links the specification and says it records the decision and has the listed points. The second of the "two points" says the question is closed and the alternative removed.
- Current-tree verification: Read the "Decisions" and "Open Questions" sections of the specification in the current tree. `linter markdown` and `linter cspell` exited 0.
- Resolution reference: docs(research): [#3356] say that the specification now records the decision
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146489301

### F15 - The template-loading tests must change in the first task

- PR number: 3362
- Source review ID: 6528785859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072611389
- Concern: T1 makes `mode` mandatory while the two packaged files omit it, so the two tests of `src/bootstrap/config.rs` that require those files to load fail after T1, against the rule that the tests pass after each task. The plan changed them in T4.
- Solution: T1 now changes the two tests, and T4 keeps the comment in the two files and the compose files. The files still carry no mode.
- Current-tree verification: Read T1 and T4 in the implementation plan of the current tree. `linter markdown` exited 0. No test was run.
- Resolution reference: docs(issues): [#3356] change the template-loading tests in the first task
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#discussion_r5072646212

### F16 - AC12 names the EPIC's findings table

- PR number: 3362
- Source review ID: 6528785859
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3362#pullrequestreview-6528785859
- Concern: AC12 still requires the EPIC's findings table to link this issue, but the link is in the EPIC's list of subissues, and the plan no longer has a task for the table.
- Solution: AC12 requires that finding 01 and the EPIC's list of subissues link the issue, and that the status of finding 01 says the fix is implemented.
- Current-tree verification: Read AC12, task T7 and the scope list of the specification, and the "Subissues" section of the EPIC, in the current tree. `linter markdown` exited 0.
- Resolution reference: docs(issues): [#3356] align AC12 with where the EPIC links the issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3362#issuecomment-8146787953

## Processing Log

- 2026-12-25 13:14 UTC - Started audit. One review with a finding so far: 6507915605 by `greptile-apps[bot]`, with one inline thread.
- 2026-12-25 13:17 UTC - Pushed the fix of F1, replied on its thread and resolved it. A GraphQL read of the thread returned `isResolved: true`.
- 2026-12-25 13:17 UTC - Review 6507901497 by `claude[bot]` is not processed in this round: the contributor was told about it and decides. The conversation comments by `coderabbitai[bot]` (review limit reached) and `greptile-apps[bot]` (summary of review 6507915605) carry no finding.
- 2026-12-25 13:40 UTC - Review 6508116782 by `coderabbitai[bot]` holds one finding, F2. Pushed its fix, replied on its thread and resolved it; the resolve call returned `isResolved: true`.
- 2026-12-28 09:40 UTC - Pushed two commits that are not review fixes: the research on CA files and the maintainer's decision on the one-certificate limit. Before that push the pull request had two `ACK` comments on the earlier head, by `da2ce7` (2026-12-26) and `josecelano` (2026-12-28). They were read only together with the push, so the push made them stale; the maintainer was told.
- 2026-12-28 09:41 UTC - Found review 6514319739 by `da2ce7`, submitted on 2026-12-26 after the wait of the second round had ended: five inline findings (F3 to F7) and five in its body (F8 to F12).
- 2026-12-28 09:51 UTC - Pushed the fixes of F3 to F5 and F8 to F12, and edited the description for F6. F7 was fixed by the decision commit of the earlier push.
- 2026-12-28 09:52 UTC - Replied on the five threads of F3 to F7 and resolved them; each resolve call returned `isResolved: true`. Posted one conversation response for review 6514319739 that names F6 and F8 to F12.
- 2026-12-28 09:53 UTC - Found two reviews of the first push of the day: 6528582868 by `greptile-apps[bot]` with one inline finding (F13), and 6528592302 by `coderabbitai[bot]` with one finding in its body (F14).
- 2026-12-28 09:57 UTC - Pushed the fixes of F13 and F14, replied on the thread of F13 and resolved it (`isResolved: true`), and posted a conversation response for review 6528592302.
- 2026-12-28 09:58 UTC - Corrected the last sentence of the Solution of F2 in place: it said that splitting the CA file needs typed driver options, which F7 showed to be wrong. It now says the choice was left to the maintainer and points to F7.
- 2026-12-28 10:02 UTC - Pushed the audit commit of the third round.
- 2026-12-28 10:03 UTC - Found review 6528785859 by `coderabbitai[bot]`: one inline finding (F15) and one in its body (F16).
- 2026-12-28 10:05 UTC - Replied on the thread of F15 and resolved it (`isResolved: true`). The push of its fix, made just before, had not gone through, which was noticed afterwards: the reply came before the commit was in the pull request.
- 2026-12-28 10:09 UTC - Pushed the fixes of F15 and F16 and posted a conversation response for review 6528785859 that names F16 and the late push of F15.
- 2026-12-28 10:16 UTC - Review 6528835011 by `coderabbitai[bot]` (10:06 UTC) is its answer on the thread of F15: it did not find the cited commit at the head it read, which was the head before the late push. It holds no new finding. Replied on the thread that the commit is in the pull request since 10:09 UTC. The thread is resolved.
- 2026-12-28 10:18 UTC - Correction of the previous entry's stamp: the reply on the thread of F15 was posted at 10:14 UTC and the entry was written in the same minute, not at 10:16. Also recorded here: the maintainer wrote an `ACK` for the head "docs(issues): [#3356] align AC12 with where the EPIC links the issue" at 10:12 UTC. The audit commit of the fourth round was pushed at 10:13 UTC and the commit with the previous entry at 10:18 UTC, so that `ACK` is stale; the maintainer was told.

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
