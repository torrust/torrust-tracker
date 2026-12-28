---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->
<!-- cspell:ignore rqfq pxmg -->

# PR #3367 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3367.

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
| F1 | review-finding:pr-3367-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3367-f2 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | NO_ACTION | SUPERSEDED |
| F3 | review-finding:pr-3367-f3 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3367-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3367-f5 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3367-f6 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3367-f7 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3367-f8 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3367-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3367-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3367-f11 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3367-f12 | da2ce7 | Suggestion (inferred) | security | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3367-f13 | da2ce7 | Suggestion (inferred) | security | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F14 | review-finding:pr-3367-f14 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3367-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3367-f16 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3367-f17 | greptile-apps[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3367-f18 | greptile-apps[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3367-f19 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3367-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The disclosure note gives the advisory the wrong date

- PR number: 3367
- Source review ID: 6508051599
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055277669
- Concern: The disclosure note at the top of the #3366 spec said pull request #3294 and the advisory both disclosed the fix on 2026-12-15, while the progress log records that the advisory was published on 2026-12-25. Greptile marked it P2; the severity is inferred from that badge.
- Solution: The note now says the fix was disclosed on 2026-12-15 through pull request #3294 and that advisory GHSA-rqfq-cwr6-pxmg was published on 2026-12-25. The same mistake was searched for in the security report, the spec's References and progress log, and the pull request body: the report's `date-disclosed: 2026-12-15` is the public pull request's date and stays; no other text dates the advisory to 2026-12-15.
- Current-tree verification: `grep -n "published on 2026-12-25" docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md` finds the disclosure note.
- Resolution reference: docs(issues): give the advisory its own publication date in the #3366 spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055305186

### F2 - The audit recorded F1 as resolved before its thread was resolved

- PR number: 3367
- Source review ID: 6508126477
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055312711
- Concern: At the commit `docs(pr-reviews): start the review audit of PR #3367` the audit recorded F1 with `Thread state=RESOLVED` while its GitHub thread was still unresolved; Greptile asked to record `OPEN` until the thread is resolved. Greptile marked it P2; the severity is inferred from that badge.
- Solution: No change. The concern was right for that commit: the record was pushed at 13:33 UTC and the F1 thread was resolved at 13:34 UTC, so for a minute the record stated an event before it happened. On the current tree the F1 thread is resolved, so `RESOLVED` matches the live state. For this finding the reply and the resolution were done before the record was written, so the record states them only after they happened.
- Current-tree verification: GraphQL `reviewThreads` for PR 3367 returns `isResolved: true` for thread `PRRT_kwDOGp2yqc7I6TCA` (comments 5055277669 and 5055305186), resolved by `josecelano-bot`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055324697
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055324697

### F3 - UDP documentation still claimed the cut on every platform

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5060444288
- Concern: The spec recorded AC3 as holding, while `request.rs`, the crate doc of `udp-server` and the register row of the inbound tolerance ADR still described the cut with no platform or called other platforms unverified.
- Solution: The three places name Linux and macOS for the cut and Windows for the drop. A sweep also changed the `handle_packet` test comment and added an amendment to the scrape-cap ADR. The AC3 evidence row names them, and a new progress-log entry says that the earlier statement was not right for AC3.
- Current-tree verification: `grep -rn "Other platforms are not verified" docs/adrs` prints nothing; the changed passages were read at the pushed head.
- Resolution reference: docs(udp): name the platforms on which a long datagram is cut
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5072042630

### F4 - The shutdown task inventory described the receive loop before the fix

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5060444292
- Concern: `task-inventory.md` said in two places that any receive error ends the UDP receive loop.
- Solution: Both passages now speak only of an error that is not tied to one datagram; the first says that the others drop the datagram, with a link to the ADR.
- Current-tree verification: Both passages were read against `classify_received` in `packages/udp-server/src/server/launcher.rs`.
- Resolution reference: docs(shutdown-process): say which UDP receive errors end the loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5072043241

### F5 - The affected range of the report was wider than the tagged sources support

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5060444296
- Concern: The report stated one range and one mechanism; releases before `v2.2.0` have a 65535-byte buffer, and `v2.2.0` to `v3.0.0-alpha.11` stall by another mechanism.
- Solution: The report has a table with one mechanism per range and says that no release was run. The affected-versions table of the spec matches it. The advisory keeps its single range; changing it is a maintainer decision.
- Current-tree verification: `git grep` for `MAX_PACKET_SIZE` and for the `recv_from` call in every release tag; the receive loops of six tags before `v3.0.0-alpha.1` were read, and those of `v3.0.0-alpha.11` and `v3.0.0`.
- Resolution reference: docs(security): state affected releases and user action for the UDP receive loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5072043820

### F6 - The report did not tell an operator what to do

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5060444303
- Concern: `docs/security/vulnerability-remediation.md` asks for the user action and the fixed versions; the report gave no next step and did not say that the version string cannot tell a fixed build.
- Solution: Added the section "What an operator should do", and the statement on earlier `develop` builds, the version string and scanners.
- Current-tree verification: Read `docs/security/analysis/reports/2026-12-15_udp-receive-loop-windows-oversized-datagram.md` at the pushed head.
- Resolution reference: docs(security): state affected releases and user action for the UDP receive loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5072044289

### F7 - The audit cited a commit of this branch by its id

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5060444309
- Concern: Two detail lines and two log entries of this record cited a branch commit by its short id.
- Solution: The detail lines name the commit by its subject. The log takes appended entries only, so an entry maps the id to the subject.
- Current-tree verification: The commit-id check of `open-pull-request` prints only that one id, which is in the two older log entries and in the entry that maps it.
- Resolution reference: docs(pr-reviews): correct two statements in the review audit of PR #3367
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5072044925

### F8 - The security record pointer ran into the next sentence

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: Without backticks and a full stop, the pointer above `classify_received` joined the next sentence in the rendered docs.
- Solution: It has the form used in `auth.rs`, followed by an empty doc line.
- Current-tree verification: Read the doc comment of `classify_received`.
- Resolution reference: docs(udp-server): format the security record pointer of classify_received
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F9 - The audit gave the wrong reason for skipping an automated notice

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: The log said that review 6508033758 was not processed because of its account; the workflow processes every reviewer.
- Solution: An appended log entry gives the right reason: the review holds only an automated notice with no finding.
- Current-tree verification: Read the body of review 6508033758 with the GitHub API.
- Resolution reference: docs(pr-reviews): correct two statements in the review audit of PR #3367
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F10 - The report did not link the comment where the hypothesis began

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: Comment 7629912820 on pull request #3230 already described the UDP receive loop on Windows.
- Solution: The report names that comment as the source and keeps the later review comment beside it.
- Current-tree verification: Read comment 7629912820 with the GitHub API: its first observation is the hypothesis.
- Resolution reference: docs(security): state affected releases and user action for the UDP receive loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F11 - The title had no issue reference

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: `open-pull-request` asks for `[#<issue>]` in the title of a pull request that closes an issue.
- Solution: The title now has `[#3366]`.
- Current-tree verification: The GitHub API returned the new title.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F12 - The report named one trigger; the fix and its ADR name two

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: Raised in the pull request comment https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8092985598, which calls itself an observation from the review named above. The report described only the oversized datagram. `WSAECONNRESET` reached the same code, does not depend on the buffer size and is not stopped by filtering on size.
- Solution: The report names both errors, has a column for each in the affected-releases table, and says that filtering by size stops only the first. It says that the second was read in the source and not reproduced.
- Current-tree verification: Read the receive loops of the tags named in F5.
- Resolution reference: docs(security): state affected releases and user action for the UDP receive loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F13 - Whether Windows has further receive errors of the same kind

- PR number: 3367
- Source review ID: 6514337333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6514337333
- Concern: Second point of the comment https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8092985598: the fix rests on the drop set being complete, which the reviewer could not check without a Windows host. The comment proposes a Windows test.
- Solution: Investigated by the probe recorded in manual-verification V3: on real Windows, WSAEMSGSIZE and WSAECONNRESET reach recv_from and are dropped, and WSAENETRESET (not in the drop set) could not be provoked (inconclusive). On 2026-12-28 the maintainer decided to record this openly rather than keep it private, and to extend the classifier to drop WSAENETRESET and other recoverable receive errors as a public hardening follow-up in its own issue and PR. The follow-up remains the disposition here.
- Current-tree verification: The probe builds with `cargo build`; its recorded Windows run is in manual-verification V3.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#issuecomment-8144925953

### F14 - The UDP receive-error ADR did not log its link change

- PR number: 3367
- Source review ID: 6528149236
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6528149236
- Concern: The path of the issue spec changed in the related artifacts of the ADR, and `create-adr` asks for each change of a link to be logged.
- Solution: The ADR has the banner and an `Amendments` entry.
- Current-tree verification: Read the "What may change" section of `create-adr` and the ADR.
- Resolution reference: docs(adrs): log the spec path change in the UDP receive-error ADR
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

### F15 - The metric note of the UDP datagram limit did not hold on Windows

- PR number: 3367
- Source review ID: 6528149236
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6528149236
- Concern: The register row said that a longer datagram cannot be told from a full one; on Windows the receive error identifies it.
- Solution: The cell states both cases, and the amendment entry of this pull request mentions it.
- Current-tree verification: Read `is_per_datagram_receive_error` and `classify_received` in `packages/udp-server/src/server/launcher.rs`.
- Resolution reference: docs(adrs): scope the UDP datagram metric note to each platform
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

### F16 - The second point of a comment had no row in the audit

- PR number: 3367
- Source review ID: 6528149236
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6528149236
- Concern: The log said that the second point of comment 8092985598 was handed to the maintainer, but no row carried it.
- Solution: F13 carries it, with the disposition `FOLLOW_UP`.
- Current-tree verification: The validation script reports 16 rows and no failure.
- Resolution reference: docs(pr-reviews): record the CodeRabbit review of PR #3367
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

### F17 - The V3 run could not be repeated or traced

- PR number: 3367
- Source review ID: 6531308394
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6531308394
- Concern: V3 recorded the probe result but not its toolchain, command or run URL, and the linked extract had no durable source, so a teammate could not repeat the Windows check or trace its output. The spec asks for the toolchain and run URL of each run.
- Solution: Committed the probe source under `evidence/receive-error-probe/` and rewrote V3 to record the stable toolchain, the `cargo run` command, the run URL and the full output; the check is now reproducible from this repository alone. The same change opens the WSAENETRESET result in V3.
- Current-tree verification: `linter markdown`, `linter cspell` and `linter lychee` pass; the committed probe builds with `cargo build`.
- Resolution reference: docs(issues): add the UDP receive-error probe and open the WSAENETRESET result
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5076819097

### F18 - V3 overstated the probe as an end-to-end confirmation

- PR number: 3367
- Source review ID: 6534029696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6534029696
- Concern: V3 called the probe an "end-to-end confirmation" that the loop keeps serving, but the probe reads from its own `UdpSocket` and prints the verdict of a copied classifier; it does not run the tracker's listener or check that a later request is answered.
- Solution: Reworded V3 and the issue progress-log entry to describe the probe as a socket-level check plus a check of a hand-kept copy of `is_per_datagram_receive_error`, and to attribute the listener-keeps-serving proof to the `platform_windows` integration test (V1 and V2).
- Current-tree verification: `linter markdown`, `linter cspell` and `linter lychee` pass.
- Resolution reference: docs(issues): describe the receive-error probe as a socket and classifier check
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5076891657

### F19 - The probe README did not name the directory to run it from

- PR number: 3367
- Source review ID: 6534150655
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6534150655
- Concern: The README Run block showed `cargo run` with no directory. From the repository root, Cargo builds the workspace's default package (the tracker), not the probe, so the V3 check could not be repeated from the documented steps.
- Solution: The Run block now says to run `cargo run` from the probe directory and warns that the repository root builds the default package instead.
- Current-tree verification: `linter markdown`, `linter cspell` and `linter lychee` pass; the probe builds and runs with `cargo run` from its directory.
- Resolution reference: docs(issues): run the probe from its directory and scope its verdict to the unconnected socket
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5077083775

### F20 - The probe's summary pooled the connected and unconnected sockets

- PR number: 3367
- Source review ID: 6534150655
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#pullrequestreview-6534150655
- Concern: The summary decided "the listener would stop" from either net-reset probe, but only the unconnected socket models the tracker. A connected-only `WSAENETRESET` (10052) would overstate what the probe establishes about the tracker.
- Solution: The summary now bases the tracker verdict on the unconnected probe alone and reports the connected probe's result on a separate line. The recorded run's observations are unchanged (both net-reset probes timed out); the extract's summary block is updated to the current wording.
- Current-tree verification: the probe builds and runs; the refined summary prints as shown in the extract.
- Resolution reference: docs(issues): run the probe from its directory and scope its verdict to the unconnected socket
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5077084041

## Processing Log

- 2026-12-25 13:28 UTC - Started audit. Greptile review 6508051599 has one inline finding (F1); its review body repeats it and adds no other request. CodeRabbit posted only its rate-limit notice. Review 6508033758 by `claude[bot]`, an account outside the watched reviewers, is not processed.
- 2026-12-25 13:34 UTC - Pushed the F1 fix and this record (head `5d1e8b3e4`, 13:33 UTC), replied on the F1 thread and resolved it.
- 2026-12-25 13:38 UTC - Greptile review 6508126477 on `5d1e8b3e4` raised F2. Replied on its thread and resolved it before updating this record.
- 2026-12-28 08:33 UTC - Correction to the entries above, after da2ce7 review 6514337333. The id `5d1e8b3e4` in the entries of 13:34 and 13:38 is the commit `docs(pr-reviews): start the review audit of PR #3367`. The first entry gives the wrong reason for not processing review 6508033758 by `claude[bot]`: every reviewer is processed, and that review holds only an automated notice with no finding.
- 2026-12-28 08:56 UTC - Processed da2ce7 review 6514337333 (F3 to F11) and comment 8092985598 (F12). The fixes were pushed at 08:55 UTC, the head being the commit `docs(pr-reviews): correct two statements in the review audit of PR #3367`; then the five threads got replies and were resolved, and one comment answers F8 to F12. The second point of comment 8092985598, whether Windows has further receive errors of this kind, is not changed here and was handed to the maintainer.
- 2026-12-28 09:07 UTC - Processed CodeRabbit review 6528149236 (F14 to F16), whose three findings are in the review body and have no thread, and gave the second point of comment 8092985598 its own row (F13).
- 2026-12-28 17:30 UTC - Processed Greptile review 6531308394 (F17): V3 recorded the probe result but not its toolchain, command, run URL or a durable source, so the Windows check could not be repeated. Committed the probe source under `evidence/receive-error-probe/` and rewrote V3 with the toolchain, command, run URL and full output (commit `docs(issues): add the UDP receive-error probe and open the WSAENETRESET result`), replied on the thread and resolved it. The maintainer decided on 2026-12-28 to record the WSAENETRESET result openly rather than keep it private and to handle the classifier hardening as a public follow-up; F13's solution now reflects that the probe answered the investigation.
- 2026-12-28 17:35 UTC - Processed Greptile review 6534029696 (F18): V3 overstated the probe as an end-to-end confirmation that the loop keeps serving. Reworded V3 and the issue progress-log entry to describe it as a socket-level check plus a check of a hand-kept copy of the classifier, crediting the `platform_windows` test (V1 and V2) for the listener-keeps-serving proof (commit `docs(issues): describe the receive-error probe as a socket and classifier check`), replied on the thread and resolved it.
- 2026-12-28 17:45 UTC - Processed CodeRabbit review 6534150655 (F19, F20), two inline findings on the committed probe: the README did not name the directory to run it from (F19), and the summary pooled the connected and unconnected sockets for the tracker verdict (F20). Fixed both in commit `docs(issues): run the probe from its directory and scope its verdict to the unconnected socket`, replied on both threads and resolved them.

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
