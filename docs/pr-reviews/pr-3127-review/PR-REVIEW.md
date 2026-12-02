---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3127 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3127.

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Review 6139298747 (`claude[bot]`) has no finding: it only says that automated review is disabled for a pull request from a fork. CodeRabbit's comment 7324354886 is a rate-limit notice with no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3127-f1 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3127-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3127-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3127-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3127-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3127-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3127-f7 | da2ce7 | Minor | other | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3127-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3127-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3127-f10 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3127-f11 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3127-f12 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3127-f13 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3127-f14 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3127-f15 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3127-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3127-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3127-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3127-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3127-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3127-f21 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3127-f22 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3127-f23 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3127-f24 | coderabbitai[bot] | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3127-f25 | coderabbitai[bot] | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3127-f26 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3127-f27 | coderabbitai[bot] | Major | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Dropping trace_style full breaks the cleanup skill's log checks

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670853
- Concern: The cleanup skill's configuration no longer sets `trace_style = "full"`, so its log is JSON, but its checks still looked for `peers=0` and `job=torrent_cleanup`, which match nothing in JSON.
- Solution: The checks use `jq` over the JSON records (`select(.peers == 0)` and `select(.job == "torrent_cleanup")`) and the expected text names the JSON fields.
- Current-tree verification: The two filters were run against the log of a real 4-second run and printed the cleanup records, the `peers` record and the job completion record.
- Resolution reference: fix(skills): [#2766] read the JSON records in the cleanup skill and correct the API address
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760791705

### F2 - The jq hint fails on cargo run output

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670863
- Concern: `cargo run` writes its status lines on the same stream before the first record, so a `jq` over the stream stops at the first line that is not JSON.
- Solution: The local-run skill's filter uses `-R 'fromjson?'`; the README and `docs/logging.md` say to run the built binary and give the same filter for streams with other lines.
- Current-tree verification: `grep -n "fromjson" docs/logging.md .claude/skills/run-tracker-locally/SKILL.md` finds the filter and the explanation.
- Resolution reference: docs(logging): [#2766] correct the logging page for cargo run, the container trace, the path field and the 3.0.0 baseline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760792182

### F3 - The path value in the example is not what the code writes

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670872
- Concern: The configuration crate records `path = ?path`, the `Debug` form, so the record carries the quotes inside the value.
- Solution: The example shows the real value, `"path":"\"tracker.toml\""`.
- Current-tree verification: A real run printed `"path":"\".tmp/v/cleanup.toml\""` (evidence R0 and the run of 2026-12-01).
- Resolution reference: docs(logging): [#2766] correct the logging page for cargo run, the container trace, the path field and the 3.0.0 baseline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760792666

### F4 - In a container the stream is not only JSON yet

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670877
- Concern: The entry script's `set -x` trace shares the stream with the JSON records, so the recipes stop at the first trace line.
- Solution: The page names the trace lines (issue #3125) and gives the filter that skips lines that are not JSON.
- Current-tree verification: `grep -n "3125" docs/logging.md` finds the paragraph.
- Resolution reference: docs(logging): [#2766] correct the logging page for cargo run, the container trace, the path field and the 3.0.0 baseline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760793171

### F5 - Text log samples remain in the profiling and benchmarking guides

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670886
- Concern: `docs/profiling.md` and `docs/benchmarking.md` still showed text log lines that the binary no longer writes.
- Solution: The samples are JSON records with the messages the code writes.
- Current-tree verification: `grep -n "Loading configuration file" docs/profiling.md` prints nothing; the benchmarking sample is the JSON form of `handlers/error.rs`.
- Resolution reference: docs(logging): [#2766] correct the remaining text log samples and document the removed subscriber setup
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760793776

### F6 - The pointer to the migration guide leads nowhere

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670893
- Concern: `logging.md` sends a reader to the migration guide, which had no word about the removed subscriber setup.
- Solution: The guide has a section that says what was removed and gives a minimal subscriber setup; the page names the section.
- Current-tree verification: `grep -n "no longer installs a subscriber" packages/configuration/docs/migrate-v2-to-v3.md docs/logging.md` finds both.
- Resolution reference: docs(logging): [#2766] correct the remaining text log samples and document the removed subscriber setup
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760794268

### F7 - AC10 is ticked by the change that implements it

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670904
- Concern: The implementer does not tick the acceptance criteria; the reviewer does.
- Solution: The two boxes ticked by this pull request are unticked. The completion review (a retrospective or a log line saying why none is needed) is recorded at the close-out, after the merge.
- Current-tree verification: `grep -c "\[x\] AC10" docs/issues/open/2766-2758-daemon-json-logging/ISSUE.md` prints 0.
- Resolution reference: docs(issues): [#2766] leave the acceptance criteria to the reviewer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760794846

### F8 - Items 4 and 5 describe the develop line, not the 3.0.0 release

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670909
- Concern: In the 3.0.0 release a configuration error panicked (exit 101) and the binary parsed no arguments.
- Solution: Items 4 and 5 name both baselines, the release and the development line before 4.0.0.
- Current-tree verification: `git show v3.0.0:src/bootstrap/config.rs | grep -n expect` finds the `expect` calls; the section names 3.0.0.
- Resolution reference: docs(logging): [#2766] correct the logging page for cargo run, the container trace, the path field and the 3.0.0 baseline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760795286

### F9 - The API binds 0.0.0.0:1212 in the development configuration

- PR number: 3127
- Source review ID: 6139753239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760670920
- Concern: The development configuration binds the API to `0.0.0.0:1212`, so the record reads that address.
- Solution: The sample record in the setup skill shows `http://0.0.0.0:1212`.
- Current-tree verification: `grep -n "1212" .claude/skills/setup-dev-environment/SKILL.md` shows `0.0.0.0:1212`.
- Resolution reference: fix(skills): [#2766] read the JSON records in the cleanup skill and correct the API address
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760795877

### F10 - The jq command of the local TLS run has no input

- PR number: 3127
- Source review ID: 6140043278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760892887
- Concern: The `jq` command shown after `cargo run` reads its own standard input, not the tracker's logs, so it cannot print the assigned port.
- Solution: The tracker's standard error is captured in `.tmp/local-tls.log`, and the `jq` command reads that file.
- Current-tree verification: `grep -n "local-tls.log" .claude/skills/run-tracker-locally/SKILL.md` finds the redirection and the `jq` command.
- Resolution reference: fix(skills): [#2766] capture the log of the local TLS run before reading it with jq
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760963544

### F11 - The container scenario is marked DONE

- PR number: 3127
- Source review ID: 6140043278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760892904
- Concern: M3 was marked DONE although V3 records 66 shell-trace lines on the container's stderr, so the expected result (JSON lines) is not met by the whole stream.
- Solution: M3 is `FAILED` in the status table and in V3, with the reason and #3125.
- Current-tree verification: `grep -n "^| M3" docs/issues/open/2766-2758-daemon-json-logging/ISSUE.md` shows `FAILED`.
- Resolution reference: docs(issues): [#2766] mark M3 as failed and M5 as blocked and record the commands and toolchain of the manual runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761228284

### F12 - The real-binary panic scenario is marked DONE

- PR number: 3127
- Source review ID: 6140043278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760892917
- Concern: M5 requires a panic through the tracker binary; V5 used a separate disposable program and says it did not exercise that path.
- Solution: M5 is `BLOCKED` in the status table and in V5: the shipped binary has no panic trigger.
- Current-tree verification: `grep -n "^| M5" docs/issues/open/2766-2758-daemon-json-logging/ISSUE.md` shows `BLOCKED`.
- Resolution reference: docs(issues): [#2766] mark M3 as failed and M5 as blocked and record the commands and toolchain of the manual runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761228933

### F13 - The evidence omits the commands and the toolchain

- PR number: 3127
- Source review ID: 6140043278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760892926
- Concern: The evidence omitted the commands that create the configurations, occupy the port and stop the tracker, and the Rust toolchain.
- Solution: A section "Setup, commands and toolchain" lists them, with the `rustc`, `cargo` and Docker versions.
- Current-tree verification: `grep -n "Setup, commands and toolchain" docs/issues/open/2766-2758-daemon-json-logging/manual-verification-evidence.md` finds it.
- Resolution reference: docs(issues): [#2766] mark M3 as failed and M5 as blocked and record the commands and toolchain of the manual runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761229373

### F14 - The JSON sentence of the crate docs holds only for the default style

- PR number: 3127
- Source review ID: 6140043278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4760892938
- Concern: With `trace_style` set to a text style the tracker writes text records, not JSON.
- Solution: The crate docs and the README say that JSON is the default `trace_style` and that `trace_style` can select a text style.
- Current-tree verification: `grep -n "can select a text style" src/lib.rs README.md` finds both.
- Resolution reference: docs(logging): [#2766] limit the JSON claim to the default style and correct the cookie error and subscriber examples
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761229882

### F15 - Four threads of review 6140043278 have no row and no reply

- PR number: 3127
- Source review ID: 6140337941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761139586
- Concern: Four of the five threads of CodeRabbit's review 6140043278 (F11 to F14) had no reply and no row, because the record held only the first.
- Solution: Rows F11 to F14 are added and each thread has a reply; a log entry corrects the earlier one, which said the review had one finding.
- Current-tree verification: `validate-audit-record.py --pr-number 3127` passes with 17 rows; `gh api graphql` shows no unresolved thread.
- Resolution reference: docs(pr-reviews): [#2766] add the findings of the second round to the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761230386

### F16 - A cookie error is a WARN record, hidden by trace_filter error

- PR number: 3127
- Source review ID: 6140337941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761139610
- Concern: `log_error` writes a cookie error with `tracing::warn!`, so the record is `WARN` and `trace_filter = "error"` hides it.
- Solution: The sample shows `"level":"WARN"` and the note says it needs `warn` or a more verbose filter.
- Current-tree verification: `grep -n "WARN" docs/benchmarking.md` finds the sample and the note.
- Resolution reference: docs(logging): [#2766] limit the JSON claim to the default style and correct the cookie error and subscriber examples
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761230798

### F17 - The subscriber snippet needs the json feature

- PR number: 3127
- Source review ID: 6140337941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761139624
- Concern: `SubscriberBuilder::json()` exists only with the `json` feature of `tracing-subscriber`, which is not a default feature.
- Solution: The guide names the dependency line with the `json` feature.
- Current-tree verification: `grep -n 'features = \["json"\]' packages/configuration/docs/migrate-v2-to-v3.md` finds it.
- Resolution reference: docs(logging): [#2766] limit the JSON claim to the default style and correct the cookie error and subscriber examples
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761231254

### F18 - T9 and AC8 read DONE although they rest on the blocked M5

- PR number: 3127
- Source review ID: 6140722053
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761456830
- Concern: The acceptance-criteria status and the task status still read DONE where they rest on M5, which is `BLOCKED` (and M3, which is `FAILED`).
- Solution: T9 is `BLOCKED` and AC8 is `TODO` in `ISSUE.md`, each with the reason; the reviewer decides when they close.
- Current-tree verification: `grep -n "^| T9 \|^| AC8 " docs/issues/open/2766-2758-daemon-json-logging/ISSUE.md` shows `BLOCKED` and `TODO`.
- Resolution reference: docs(issues): [#2766] keep T9 blocked and AC8 open while M5 has no run through the binary
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761959971

### F19 - The address filter drops the service name

- PR number: 3127
- Source review ID: 6140898957
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761603559
- Concern: If both the tracker and the API use TLS, the command prints two HTTPS addresses without saying which service each belongs to.
- Solution: The filter prints the `target` with each message, in the skill and in the recipe of `docs/logging.md`.
- Current-tree verification: The filter run on a real log prints `UDP TRACKER: Started on: udp://127.0.0.1:...` and the other services the same way.
- Resolution reference: docs(logging): [#2766] print the service name with each started address in the jq examples
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761661819

### F20 - The README redirection uses a binary the preceding steps do not build

- PR number: 3127
- Source review ID: 6140898957
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761603572
- Concern: On a fresh checkout `target/release/torrust-tracker` does not exist after the README's `cargo test` and `cargo run`.
- Solution: The README example is `cargo run 2> tracker.log`, with a note that cargo's own status lines go to the same stream and that `jq -R 'fromjson?'` skips them.
- Current-tree verification: `grep -n "cargo run 2> tracker.log" README.md` finds it.
- Resolution reference: docs(readme): [#2766] show the log redirection with cargo run
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761662360

### F21 - The F18 row says the finding had no inline thread

- PR number: 3127
- Source review ID: 6141280553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761910781
- Concern: Review 6140722053 carried F18 as inline comment 4761456830, which is resolved; the row recorded the review as its source, `NON_RESOLVABLE`, and the log said "no inline thread".
- Solution: The `Source URL` of F18 is the discussion of comment 4761456830 and its thread state is `RESOLVED`; a correction entry in the Processing Log names the earlier entry that said otherwise.
- Current-tree verification: `grep -n "discussion_r4761456830" docs/pr-reviews/pr-3127-review/PR-REVIEW.md` finds the source of F18.
- Resolution reference: docs(pr-reviews): [#2766] correct the source and the commit reference of earlier rows of the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761949494

### F22 - An entry cites a branch commit by id

- PR number: 3127
- Source review ID: 6141280553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761910802
- Concern: A Processing Log entry names a head by a branch commit id, which becomes a wrong reference after a rebase.
- Solution: The log is append-only, so a correction entry says to read that id as "the head of review 6140722053"; no new text names a branch commit id.
- Current-tree verification: The correction entry cites no commit id.
- Resolution reference: docs(pr-reviews): [#2766] correct the source and the commit reference of earlier rows of the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761949928

### F23 - The description says T9 and AC8 are DONE

- PR number: 3127
- Source review ID: 6141280553
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#pullrequestreview-6141280553
- Concern: The description said `ISSUE.md` had T8 to T10 and the acceptance criteria marked DONE with evidence, which no longer holds for T9 and AC8; the merge tool copies the description into the merge commit.
- Solution: The description says T8 and T10 are DONE, T9 is `BLOCKED` and AC8 is `TODO`, with the reason.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3127 --jq .body | grep "T9 is"` prints the corrected sentence.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3127#issuecomment-7327965359
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#issuecomment-7327965359

### F24 - F18's reply URL points to an issue comment

- PR number: 3127
- Source review ID: 6141400110
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761995900
- Concern: The row of F18 cites an inline discussion but its reply URL was an issue comment.
- Solution: The reply URL of F18 is the reply on discussion 4761456830, added in the fourth-round commit before this review was posted.
- Current-tree verification: `grep -n "discussion_r4761959971" docs/pr-reviews/pr-3127-review/PR-REVIEW.md` finds it; the validator passes.
- Resolution reference: docs(pr-reviews): [#2766] record the reply URLs of the fourth round of the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4762033590

### F25 - F21 and F22 still have PENDING reply URLs

- PR number: 3127
- Source review ID: 6141400110
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761995915
- Concern: The rows of F21 and F22 held `PENDING` instead of their reply URLs.
- Solution: Both rows hold the URLs of their replies, added in the fourth-round commit before this review was posted.
- Current-tree verification: `grep -c '^- Reply URL: PENDING' docs/pr-reviews/pr-3127-review/PR-REVIEW.md` prints 0.
- Resolution reference: docs(pr-reviews): [#2766] record the reply URLs of the fourth round of the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4762034217

### F26 - The audit cites a branch commit id

- PR number: 3127
- Source review ID: 6141400110
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761995924
- Concern: The F22 heading and an earlier log entry contain the id of a branch commit, which the pre-push scan reports.
- Solution: Both places say "its head" and name the review instead of the id; a log correction names the edited entry.
- Current-tree verification: The commit-id check of `open-pull-request` prints nothing for the record.
- Resolution reference: docs(pr-reviews): [#2766] remove the branch commit id from the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4762034845

### F27 - F23's resolution reference is a placeholder

- PR number: 3127
- Source review ID: 6141400110
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4761995932
- Concern: The F23 row still held `PENDING_F23`; a fix outside the tree cites the URL of the conversation response that states it.
- Solution: The row cites the conversation comment that states the description edit, added in the fourth-round commit before this review was posted.
- Current-tree verification: `grep -n "issuecomment-7327965359" docs/pr-reviews/pr-3127-review/PR-REVIEW.md` finds it in the resolution reference of F23.
- Resolution reference: docs(pr-reviews): [#2766] record the reply URLs of the fourth round of the review audit of pull request 3127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3127#discussion_r4762035349

## Processing Log

- 2026-12-01 20:15 UTC - Review 6139298747 (`claude[bot]`) and CodeRabbit's comment 7324354886 arrived; neither has a finding.
- 2026-12-01 20:40 UTC - da2ce7's review 6139753239 arrived with F1 to F9, each on an inline thread (one Major, six Minor, two Nits).
- 2026-12-01 20:46 UTC - Committed the fixes for F1 to F9 in four commits and created this record before the first reply.
- 2026-12-01 20:50 UTC - Pushed the fixes and the record, replied on the nine threads and resolved them.
- 2026-12-01 21:00 UTC - CodeRabbit's review 6140043278 arrived with F10; committed the fix and added the row before the reply.
- 2026-12-01 21:23 UTC - Correction of the entry of 20:58 UTC: CodeRabbit's review 6140043278 opened five inline threads, not one; F11 to F14 are the four that were missed. da2ce7's review 6140337941 (F15 to F17) pointed this out. Committed the fixes for F11 to F14, F16 and F17 and added the rows before the replies.
- 2026-12-01 21:49 UTC - da2ce7's approval 6140722053 of its head arrived with F18 in its body (a Minor, no inline thread), and his ACK in comment 7326751422. Committed the fix and added the row before the reply; the new commits make that ACK stale.
- 2026-12-01 22:01 UTC - CodeRabbit's review 6140898957 arrived with two inline findings (F19, F20); committed the fixes and added the rows before the replies.
- 2026-12-01 22:27 UTC - Correction of the entry of 21:49 UTC: F18 came as inline comment 4761456830 of review 6140722053 (now resolved), not without a thread; its row now names that discussion. Correction of the entries that name a head by a branch commit id: read them as "the head of review 6140722053". da2ce7's approval 6141280553 of the current head arrived with F21 to F23; the description was edited and the rows were added before the replies.
- 2026-12-01 22:36 UTC - CodeRabbit's review 6141400110 arrived with F24 to F27, written against an earlier snapshot: three were already fixed in the fourth-round commit. The fourth (F26) is a branch commit id in the F22 heading and in the entry of 21:49 UTC; both were edited in place to remove the id, which this entry discloses. Rows added before the replies.
- 2026-12-02 08:25 UTC - da2ce7's approval 6141765491 of its head arrived with one Nit (inline comment 4762255820): the check of F25 counted the word in prose, and the row of F22 called its entry the last of the log. Both statements of the rows were corrected in the next commit.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
