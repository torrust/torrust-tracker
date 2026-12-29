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
| F5 | review-finding:pr-3363-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3363-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3363-f7 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3363-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3363-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3363-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3363-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3363-f12 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3363-f13 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3363-f14 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3363-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3363-f16 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3363-f17 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3363-f18 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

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

### F5 - The warning of D3 cannot name its listener where D3 places it

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5060433631
- Concern: D3 logs the warning "for that listener" when the TLS configuration is built, which happens in `make_rust_tls`. That function receives only `&TlsConfig`, so it does not know its listener; with `"1.2"` on both listeners the two warnings could not be told apart. `docs/logging.md` ("Spans") asks lifecycle lines to log `service_role` and `instance_index` as event fields. The reviewer asks D3 to say where the warning is logged, the "No wiring changes" row of D1 to be adjusted if a function gains a parameter, and AC7 to ask for the identity.
- Solution: Valid. D3 now says that the bootstrap job of each listener logs the warning right after `make_rust_tls` returns, with the event fields `service_role` and `instance_index`, and that both jobs take the message from one place. No function gains a parameter, and the D1 row says so. AC7 asks for the two fields, and T5 names the place.
- Current-tree verification: Read `make_rust_tls` in `packages/axum-server/src/tls.rs` (one parameter, `&TlsConfig`), its two callers in `src/bootstrap/jobs/http_tracker.rs` and `tracker_apis.rs`, which log `service_role` and `instance_index` as event fields in their own lines, and the "Spans" section of `docs/logging.md`. Read D3, the D1 row, AC7 and T5 in the current tree.
- Resolution reference: docs(issues): [#3357] say where the TLS 1.2 warning is logged so that it names its listener
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5072518111

### F6 - `docs/logging.md` is missing from the planned documentation

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5060433634
- Concern: `docs/logging.md` says that a clean start logs no `WARN` except those of its list, and that a new lifecycle line updates the catalogue and "Changes in 4.0.0" in the same pull request. The In Scope list and T6 do not name that document.
- Solution: Valid. The In Scope list names `docs/logging.md` with its two places, and T5, the task that adds the warning, says that the same pull request updates them.
- Current-tree verification: Read "The lifecycle logging convention" and the list "Warnings a clean run may log" in `docs/logging.md`. Read the In Scope list and T5 in the current tree.
- Resolution reference: docs(issues): [#3357] add docs/logging.md to the planned documentation
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5072518386

### F7 - AC11 is ticked by the author of the change

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5060433637
- Concern: The issue template and the `commit-changes` skill say that a reviewer ticks a criterion and the author leaves it unticked. AC11 was ticked by the author.
- Solution: Valid. AC11 is unticked. Its evidence stays in the verification table, with the status `DONE`.
- Current-tree verification: Read `docs/templates/ISSUE.md` ("the author of the work leaves the criteria unticked"). `grep -n AC11` on the specification shows the line `- [ ] AC11`, and `sed -n '/^## Acceptance Criteria/,/^## /p' | grep -c '^- \[x\]'` prints 0: no acceptance criterion is ticked.
- Resolution reference: docs(issues): [#3357] untick AC11, which a reviewer ticks
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5072518680

### F8 - The description counts seven new dictionary words; the diff adds nine

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: The pull request description says `project-words.txt` gains seven words. The diff adds nine: two were added with the audit record.
- Solution: Valid. The description now says ten words: seven for the evidence file and three for the audit record. The third, `untick`, was added in this round, because this record cites a commit subject that uses it. The fix is outside the repository tree.
- Current-tree verification: `git diff torrust/develop...HEAD -- project-words.txt` adds 10 lines with the commit that adds this entry; it added 9 when the review was written.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F9 - `last-updated-utc` of the specification is older than its last change

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: The frontmatter of `ISSUE.md` says 19:45, but the file last changed at 20:14 UTC on 2026-12-25.
- Solution: Valid. The stamp is set from `date -u` in the last commit of this round that changes the file, together with a progress-log entry about the two reviews. The stamp of the EPIC file is refreshed too.
- Current-tree verification: `git log -1 --format=%cI -- docs/issues/open/3357-3286-tls-1-3-default-minimum-version/ISSUE.md` and the `last-updated-utc` line give the same minute.
- Resolution reference: docs(issues): [#3357] refresh the last-updated stamps and log the two reviews
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F10 - The stage note of the audit EPIC still says there are no subissues

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: Lines 28-29 of `EPIC.md` say "there are no subissues", above the new "Filed" list.
- Solution: Valid. The note now says that no subissues are planned in advance and that the Subissues section lists those filed.
- Current-tree verification: Read the stage note and the Subissues section of `EPIC.md` in the current tree.
- Resolution reference: docs(issues): [#3286] correct the stage note of the audit EPIC, which has a subissue now
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F11 - The summary and the list of unverified points omit the older aria2 and Go builds

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: Lines 36 and 109 of `tls-1-3-client-support.md` do not name the older aria2 and Go builds that their rows now leave unverified.
- Solution: Valid. The "Unknown" line of the summary and the "Not verified" list name both.
- Current-tree verification: Read both places in the current tree.
- Resolution reference: docs(issues): [#3357] list the older aria2 and Go builds as unknown in the client evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F12 - D1 could show the environment override

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: D1 could show the environment override. Number-like overrides arrive as numbers (`packages/configuration/src/secret_options.rs:193`), so an unquoted `1.2` would probably be refused.
- Solution: Accepted. D1 has an "Environment override" point with the variable of the REST API and the reviewer's warning, marked as not run. T1 gains a unit test that sets the field with an override, and the documentation is to show the form that works.
- Current-tree verification: Read the test `it_should_not_print_a_numeric_database_password_that_comes_from_an_environment_override` in `packages/configuration/src/secret_options.rs` and the prefix `TORRUST_TRACKER_CONFIG_OVERRIDE_` in `packages/configuration/src/v3_0_0/mod.rs`. No override of the new field was run: the field does not exist yet.
- Resolution reference: docs(issues): [#3357] cover the environment override of min_tls_version in D1 and T1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F13 - T6 could name the TLS section of the REST API server crate

- PR number: 3363
- Source review ID: 6514321570
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#pullrequestreview-6514321570
- Concern: T6 could name the TLS section of `packages/axum-rest-api-server/src/lib.rs:111`.
- Solution: Accepted. T6 names the "Setup SSL" section of that file.
- Current-tree verification: Read the section in `packages/axum-rest-api-server/src/lib.rs`. `grep -rn tls_config packages/*/src/lib.rs` finds no other crate documentation outside the configuration package.
- Resolution reference: docs(issues): [#3357] name the TLS section of the REST API server crate in T6
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#issuecomment-8146331547

### F14 - The progress entry cites findings that the audit record does not hold yet

- PR number: 3363
- Source review ID: 6528693992
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5072536275
- Concern: The new progress entry of the specification says the findings of `da2ce7` are in `PR-REVIEW.md`, but at the reviewed commit that file holds only the four findings of `coderabbitai[bot]`. The reviewer marks it `P2`; the severity here is inferred from that.
- Solution: Valid for the reviewed commit. The eight fix commits of round 2 were pushed before the update of this record, because the first commit attempt of the update failed the spelling check. The commit named below, pushed four minutes later, adds F5 to F13.
- Current-tree verification: The tracking table has the rows F5 to F13 with `da2ce7` as reviewer, and `validate-audit-record.py --pr-number 3363 --base torrust/develop` reported 13 rows and 0 failures before this entry was added.
- Resolution reference: docs(pr-reviews): [#3357] add the second review round of PR #3363 to its audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5072546396

### F15 - D1 promises an environment override that fails for an HTTP tracker

- PR number: 3363
- Source review ID: 6531305205
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074636553
- Concern: D1 says the field can also be set with a `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variable and gives the REST API as an example. `http_trackers` is a list, and the repository's analysis of a flat service configuration found that an override of a list item by its index fails. T1 could pass with the REST API example alone. The reviewer asks to limit the promise to the REST API or to plan indexed-list support.
- Solution: Valid. D1 now says the override works for the REST API and not for an HTTP tracker, names the existing limitation and its record, and says this issue does not change it. T1 tests the override of the REST API and records what the indexed override of an HTTP tracker does. Indexed-list support is not planned here: it is a change of the configuration loader for every listener field, outside this issue.
- Current-tree verification: Read `docs/issues/closed/2067-1978-analyze-flat-service-configuration/analysis.md`: it says the override `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_TRACKERS__0__BIND_ADDRESS` fails because the environment path is merged as a map and `http_trackers` must be a sequence. The override was not run for this pull request. Read D1 and the T1 row in the current tree.
- Resolution reference: docs(issues): [#3357] limit the environment override of min_tls_version to the REST API
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074718943

### F16 - Scenario M4 does not check the identity fields of the warning

- PR number: 3363
- Source review ID: 6531305205
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074636567
- Concern: M4 expects one warning per listener but does not ask for `service_role` and `instance_index`, so two warnings without the fields would pass M4 and fail AC7.
- Solution: Valid. The expected result of M4 now says that each warning carries the `service_role` and `instance_index` of its listener, and names AC7.
- Current-tree verification: Read the M4 row and AC7 in the current tree: both name the two fields.
- Resolution reference: docs(issues): [#3357] check the identity fields of the warning in scenario M4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074719236

### F17 - The aria2 row lists 1.35.0 as enough whatever its TLS library

- PR number: 3363
- Source review ID: 6531305205
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074636582
- Concern: aria2 1.35.0 built with OpenSSL 1.0.x cannot negotiate TLS 1.3, but the row gives 1.35.0 or later as the condition. The reviewer asks to add the version of the TLS library.
- Solution: Valid. The row now requires 1.35.0 or later built with a library that has TLS 1.3 (OpenSSL 1.1.1 or later, GnuTLS 3.6.4 or later) and lists 1.35.0 or later built with an older library as not able to. The library versions are those of the library table of the same file.
- Current-tree verification: Read the row and the OpenSSL and GnuTLS rows of the library table in the current tree. No aria2 build was run.
- Resolution reference: docs(issues): [#3357] qualify aria2 1.35.0 by the version of its TLS library
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074719511

### F18 - "Configuration file only" leaves out the complete configuration in an environment variable

- PR number: 3363
- Source review ID: 6531448552
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074746530
- Concern: The fix of F15 says an HTTP tracker gets the setting from the configuration file only. The loader also accepts the complete configuration through `TORRUST_TRACKER_CONFIG_TOML`, so the wording would tell deployments configured through the environment that they must use a file. Review 6531513510 by the same reviewer repeats the point in the thread of F15 and has no row of its own.
- Solution: Valid. D1 now says an HTTP tracker gets the setting from the complete configuration, which is the configuration file or the `TORRUST_TRACKER_CONFIG_TOML` variable, and that only the per-value override is unavailable for it.
- Current-tree verification: Read `src/bootstrap/config.rs`: its documentation lists `TORRUST_TRACKER_CONFIG_TOML` as a configuration source that "contains the same contents as the `tracker.toml` file". Read D1 in the current tree. The tracker was not started with that variable for this pull request.
- Resolution reference: docs(issues): [#3357] name TORRUST_TRACKER_CONFIG_TOML as a source of the HTTP tracker setting
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074851218

## Processing Log

- 2026-12-25 20:18 UTC - Started audit. Review 6510109073 by `coderabbitai[bot]` holds four findings: F1 in an inline thread, F2 to F4 in its body only, so they have no thread. The Greptile summary (comment of 2026-12-25 13:11 UTC) has no finding, and review 6507912561 of `claude[bot]` is an automatic notice with no request in it, so neither has a row.
- 2026-12-25 20:25 UTC - The four fixes and this record are pushed (round 1 of fixes). Replied to F1 in its thread and to F2, F3 and F4 in one conversation comment that names the review and each finding.
- 2026-12-25 20:26 UTC - `validate-audit-record.py --pr-number 3363 --base torrust/develop` reported 4 rows and 0 failures. Resolved the thread of F1.
- 2026-12-28 09:47 UTC - Round 2. Review 6510182173 by `coderabbitai[bot]` (2026-12-25 20:26 UTC) is its answer in the thread of F1 and has no finding, so it has no row. Review 6514321570 by `da2ce7` (2026-12-26 12:17 UTC) holds nine findings: F5 to F7 in inline threads, and four nits and two suggestions in its body, F8 to F13. It was processed two days late: the session that owns the pull request was not running when it arrived.
- 2026-12-28 09:51 UTC - The eight fix commits of round 2 were pushed at 09:50 UTC, before this record's update, whose first commit attempt failed the spelling check on `untick`. Replied to F5, F6 and F7 in their threads and to F8 to F13 in one conversation comment that names the review and each finding. The pull request description was corrected for F8 and now also names the change of D3.
- 2026-12-28 09:51 UTC - `validate-audit-record.py --pr-number 3363 --base torrust/develop` reported 13 rows and 0 failures. Resolved the threads of F5, F6 and F7.
- 2026-12-28 09:54 UTC - The update of this record for round 2 was pushed at 09:53 UTC. Review 6528693992 by `greptile-apps[bot]`, made on the push of 09:50 UTC, holds one finding, F14, about that gap. Replied in its thread.
- 2026-12-28 09:54 UTC - `validate-audit-record.py --pr-number 3363 --base torrust/develop` reported 14 rows and 0 failures. Resolved the thread of F14.
- 2026-12-28 13:41 UTC - No review arrived after the entry above. The branch was rebased on `develop`, because the merge of pull request #3362 conflicted with it in the "Subissues" section of the EPIC; the section now lists finding 01 and finding 03 in the format that pull request introduced. The rebase changes the head, so the `ACK` comments of `da2ce7` (2026-12-26) and of the maintainer (2026-12-28 09:38 UTC and 10:13 UTC) name commits that are no longer the head.
- 2026-12-28 13:54 UTC - Round 3. Review 6531305205 by `coderabbitai[bot]` (2026-12-28 13:49 UTC), made on the rebased head, holds three findings in inline threads, F15 to F17. Their three fix commits and this update of the record are pushed together; the replies and the thread states follow in a later entry.
- 2026-12-28 13:58 UTC - The push of round 3 was made at 13:57 UTC. Replied to F15, F16 and F17 in their threads and resolved the three threads. The pull request description was corrected for F15.
- 2026-12-28 14:07 UTC - Round 4. Review 6531448552 by `coderabbitai[bot]` (2026-12-28 14:00 UTC), made on the first push of round 3, holds one finding in an inline thread, F18. Review 6531513510 by the same reviewer (14:05 UTC) is its answer in the thread of F15: it accepts the fix and repeats F18, so it has no row. The fix commit and this update of the record are pushed together; the replies follow in a later entry.
- 2026-12-28 14:10 UTC - The push of round 4 was made at 14:10 UTC. Replied to F18 in its thread and resolved it. Answered review 6531513510 in the thread of F15 (https://github.com/torrust/torrust-tracker/pull/3363#discussion_r5074851467); that thread stayed resolved. The pull request description was corrected for F18.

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
