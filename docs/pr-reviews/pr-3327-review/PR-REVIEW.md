---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3327 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3327.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: follow-up branch and pull request #3344 for F22, a finding submitted
  on 2026-12-22 20:54 UTC and still unprocessed when the pull request merged on 2026-12-23 16:23 UTC.
  Recorded 2026-12-23 18:20 UTC, given in the session chat. This is a retrospective record: pull
  request #3344 (16:31:34 UTC) and the reply to F22 (16:31:45 UTC) were already published. The author asked: "Do you approve fixing F22 in PR
  3344, and may I push the two local commits plus the approval record to it, even though that makes
  your ACK stale?" The maintainer answered: "Yes, approve and push". Before the merge, the author had
  written that the fix for the open CodeRabbit comment "is committed locally and goes into the
  close-out PR", and "After you merge, tell me and I'll open the close-out PR"; the maintainer then
  wrote "PR 3327 has been merged".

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

F1 to F5 come from the inline threads of review 6465092882 by `da2ce7`, which requested changes at the head it reviewed.
F6 and F7 come from the inline threads of review 6465540463 by `coderabbitai[bot]`, and F8 to F10 from its body.
F11 to F13 come from the inline threads of review 6466483754 by `coderabbitai[bot]`, and F14 and F15 from its body.
F16 to F18 come from the inline threads of review 6466626176 by `da2ce7`, an approval at the head it reviewed.
F19 and F20 come from the inline threads of review 6467183865 by `da2ce7`, also an approval.
F21 comes from the inline thread of review 6468019144 by `da2ce7`, also an approval.
F22 comes from the inline thread of review 6468277031 by `coderabbitai[bot]`, processed after the merge.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3327-f1 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3327-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3327-f3 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3327-f4 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3327-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3327-f6 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3327-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3327-f8 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3327-f9 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3327-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3327-f11 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3327-f12 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3327-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3327-f14 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3327-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3327-f16 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3327-f17 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3327-f18 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3327-f19 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3327-f20 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3327-f21 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3327-f22 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Clients without the hybrid group can change group too

- PR number: 3327
- Source review ID: 6465092882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021212437
- Concern: `rustls` 0.23.49 ranks the groups in three tiers, so a client that lists `secp384r1` but not the hybrid group moves from `X25519` to `secp384r1`, with an extra round trip in TLS 1.3 when it sent no key share for it. The spec, the evidence and the pull request description named only the hybrid group. The maintainer should confirm the update with this in view.
- Solution: The Background and Risks sections, the evidence and the pull request description describe the three tiers. The probe script has three new probes, P5 to P7, and counts `ClientHello` messages. The maintainer then confirmed the update with the three tiers in view; the progress log of the spec records it.
- Current-tree verification: Read `NamedGroup::rank` in `rustls` 0.23.49. Ran `probe-tls-handshake.sh` with both binaries: for `X25519:P-256:P-384`, 0.23.47 chose `X25519` and 0.23.49 chose `secp384r1`, in TLS 1.3 and 1.2 (section V3 of the evidence).
- Resolution reference: docs(issues): [#3326] describe the three key exchange tiers of rustls 0.23.49
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021458439

### F2 - Finding 02 of the cryptography audit is out of date

- PR number: 3327
- Source review ID: 6465092882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021212456
- Concern: The update makes parts of finding 02 wrong: `prefer-post-quantum` is obsolete, the tests no longer install `ring`, and the hybrid group is no longer last.
- Solution: Added a dated note to finding 02 that says what changes with 0.23.49 and what stays open. The older sections were not rewritten.
- Current-tree verification: Read the crate documentation in `src/lib.rs` of `rustls` 0.23.49, which says that the feature is obsolete and has no effect, and read finding 02 in the current tree.
- Resolution reference: docs(issues): [#3326] note in cryptography finding 02 what rustls 0.23.49 changes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021374924

### F3 - The approval entry does not say where the decision was given

- PR number: 3327
- Source review ID: 6465092882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021212469
- Concern: The progress log records the approval of the spec without the place where the maintainer gave it.
- Solution: Added a progress log entry with the date, the place (the chat of his working session) and his words. The original entry stays as it was, because the log is append-only.
- Current-tree verification: Read the progress log of the spec.
- Resolution reference: docs(issues): [#3326] record where the maintainer approved the spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021375378

### F4 - Outbound HTTPS clients change their key shares

- PR number: 3327
- Source review ID: 6465092882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021212485
- Concern: With 0.23.49 the outbound clients send key shares for `X25519MLKEM768` and `secp384r1` by default, instead of only `X25519`. The spec did not mention it.
- Solution: Added a risk about the outbound clients. It says that this comes from the `rustls` source and was not observed at runtime.
- Current-tree verification: Read `PostQuantumAndClassical` in `src/client/client_conn.rs` of `rustls` 0.23.49: it selects the first post-quantum group and the first group that is not.
- Resolution reference: docs(issues): [#3326] record that outbound HTTPS clients change too
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021375817

### F5 - The progress log does not name the automatic verification

- PR number: 3327
- Source review ID: 6465092882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021212493
- Concern: The progress log has no line for `linter all`, the workspace tests and the pre-push checks.
- Solution: Added a progress log entry that names `linter all` and the pre-push hook of the first push, with its workspace test command.
- Current-tree verification: Read the JSON output of the pre-push hook of the first push: the step `Running all tests` has the status `pass`.
- Resolution reference: docs(issues): [#3326] log the automatic verification that ran
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021376271

### F6 - Cancelling the probe script leaves the tracker running

- PR number: 3327
- Source review ID: 6465540463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021584829
- Concern: A `SIGTERM` sent only to the script stops it before it stops the tracker, which then keeps the ports.
- Solution: An `EXIT` trap set right after the tracker starts stops and reaps it. `INT` and `TERM` exit through that trap.
- Current-tree verification: Sent `SIGTERM` to the script during a run: exit code 143, and `pgrep` found no tracker process.
- Resolution reference: docs(issues): [#3326] stop the TLS probe script when the tracker does not start or is cancelled
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021686119

### F7 - The probe script goes on when the tracker does not start

- PR number: 3327
- Source review ID: 6465540463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021584840
- Concern: When all the health checks fail, the script still runs every probe and can exit with 0.
- Solution: The script prints an error and exits with 1 before any probe when the tracker process is gone or the attempts are used up.
- Current-tree verification: Ran the script with a missing configuration file: exit code 1 and no probe. Ran it with both binaries: the groups and `ClientHello` counts match section V3 of the evidence.
- Resolution reference: docs(issues): [#3326] stop the TLS probe script when the tracker does not start or is cancelled
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5021686605

### F8 - The disposable script has no owner

- PR number: 3327
- Source review ID: 6465540463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#pullrequestreview-6465540463
- Concern: The spec says that the script stays with the evidence, but not who decides to keep or remove it.
- Solution: The spec names the implementer of the issue as the owner, and the implementer of the maintained test of finding 02 as the one who decides on the removal.
- Current-tree verification: Read the section `Disposable Verification Scripts` of the spec.
- Resolution reference: docs(issues): [#3326] name the owner of the TLS probe script
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#issuecomment-7961951256

### F9 - The linter run does not name its toolchains

- PR number: 3327
- Source review ID: 6465540463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#pullrequestreview-6465540463
- Concern: The progress log records `linter all` without the toolchains used.
- Solution: Added a progress log entry with the versions of the linters and of the stable and nightly Rust toolchains.
- Current-tree verification: Read the version output of each tool. The entry says that the versions were read after the runs.
- Resolution reference: docs(issues): [#3326] record the toolchains of the automatic verification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#issuecomment-7961951256

### F10 - Finding 02 omits pinning from the open work

- PR number: 3327
- Source review ID: 6465540463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#pullrequestreview-6465540463
- Concern: The note in finding 02 lists the provider selection and the test as open, but not pinning the group preference.
- Solution: The note lists pinning the group preference as open work.
- Current-tree verification: Read the note in finding 02.
- Resolution reference: docs(issues): [#3326] list pinning the group preference as open in finding 02
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#issuecomment-7961951256

### F11 - A stalled network command delays the cancellation of the probe script

- PR number: 3327
- Source review ID: 6466483754
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022298669
- Concern: Bash runs a trap only after the foreground command ends, so a stalled `curl` or `openssl` keeps the script and the tracker running after a `SIGTERM`. The reviewer proposed background jobs and waits that a signal can interrupt.
- Solution: Every network command has a time limit, so a cancellation waits for that limit at most. Background jobs were not added: a bounded delay is enough for a disposable script.
- Current-tree verification: Read the script: the health request has `--max-time 2`, each `openssl` call runs under `timeout 10`, and the announce has `--max-time 10`. Sent `SIGTERM` during a run: exit code 143, and `pgrep` found no tracker process.
- Resolution reference: docs(issues): [#3326] bound the TLS probe script's network commands and stop it on a failed probe
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022426666

### F12 - The health request of the probe script has no time limit

- PR number: 3327
- Source review ID: 6466483754
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022298679
- Concern: A tracker that accepts the connection and does not answer makes `curl` wait without limit, so the 50 attempts do not bound the readiness wait.
- Solution: The health request has `--max-time 2`.
- Current-tree verification: Read the readiness loop of the script.
- Resolution reference: docs(issues): [#3326] bound the TLS probe script's network commands and stop it on a failed probe
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022427050

### F13 - The probe script does not stop on a failed probe or announce

- PR number: 3327
- Source review ID: 6466483754
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022298691
- Concern: When `openssl` fails, the probe prints a `ClientHello` count of 0 and the script goes on. The announce returns the status of `cat`, not of `curl`.
- Solution: A probe stops the script with exit code 1 when `openssl` fails or prints no `ClientHello`. The announce stops it on the status of `curl`, read from `PIPESTATUS`, and `curl` runs with `-sS`.
- Current-tree verification: Ran a copy of the script with an unknown group in P2, and a copy with the announce sent to a closed port: both exited with 1 after the error message and left no tracker process.
- Resolution reference: docs(issues): [#3326] bound the TLS probe script's network commands and stop it on a failed probe
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022427477

### F14 - The confirmation entry overstates the extra round trip

- PR number: 3327
- Source review ID: 6466483754
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#pullrequestreview-6466483754
- Concern: The progress log entry of the confirmation implies that every affected TLS 1.3 client pays an extra round trip. Only a client that sent no key share for the preferred group does.
- Solution: Added a progress log entry that corrects the earlier one, which stays as it was because the log is append-only.
- Current-tree verification: Read the progress log and the `Risks and Trade-offs` section of the spec.
- Resolution reference: docs(issues): [#3326] correct the round trip wording of the confirmation entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#issuecomment-7963855214

### F15 - The probe script can take a foreign listener for the tracker

- PR number: 3327
- Source review ID: 6466483754
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#pullrequestreview-6466483754
- Concern: The readiness loop checks that the tracker is alive before the health request and not after it, so another process on the health port can make the script go on. The reviewer also asked the script to say that it cannot verify port ownership.
- Solution: The loop checks the tracker again after the health request succeeds. The script also compares the process that listens on the HTTPS port with the tracker and stops when they differ, so it verifies the owner of that port and needs no such statement.
- Current-tree verification: Ran the script with an HTTPS port on which the tracker does not listen: exit code 1 before any probe.
- Resolution reference: docs(issues): [#3326] bound the TLS probe script's network commands and stop it on a failed probe
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#issuecomment-7963855214

### F16 - Another process on the health port can pass for the tracker

- PR number: 3327
- Source review ID: 6466626176
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022416393
- Concern: A tracker that is about to fail is still alive when the loop checks it, so an answer from another process on the health port makes the script go on, and a second liveness check after the request does not help. The reviewer found that comparing the listener pid with the tracker pid does.
- Solution: The script compares the process that listens on the HTTPS port with the tracker and exits with 1 when they differ. The commit was pushed while the review was being posted, for F15, which raises the same point from another review.
- Current-tree verification: Ran the script with an HTTPS port on which the tracker does not listen: exit code 1 before any probe. A run with both binaries passed the check.
- Resolution reference: docs(issues): [#3326] bound the TLS probe script's network commands and stop it on a failed probe
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022552046

### F17 - The clocks of the recorded 0.23.49 run of V3 disagree

- PR number: 3327
- Source review ID: 6466626176
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022416401
- Concern: In the `rustls` 0.23.49 run of V3 the wall clock gains up to 0.81 s on the uptime, the record does not say why, and the later run that confirms it has no recorded output. `Verification Processes` also says that V3 ran the current version of the script, which has changed.
- Solution: Added section V4 with the full output of a run of both binaries with the current script, where the clocks agree. The evidence says that the cause of the gain in V3 is not known and that the output of the 17:56 run was not kept. `Verification Processes` says which version each section ran.
- Current-tree verification: Computed the difference between the wall clock and the uptime for every line of the V4 output: it varies by less than 0.02 s in each run. Read both clocks 300 times in a row: they stayed within 0.007 s.
- Resolution reference: docs(issues): [#3326] record a run of the current TLS probe script with clocks that agree
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022552404

### F18 - The risks do not name the server CPU cost

- PR number: 3327
- Source review ID: 6466626176
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022416409
- Concern: The maintainer was told about more server CPU, but the Risks section and the pull request description do not name it.
- Solution: The Risks section and the pull request description say that a `secp384r1` key exchange is expected to cost the server more CPU, and that it is not measured.
- Current-tree verification: Read the `Risks and Trade-offs` section of the spec and the pull request description on GitHub.
- Resolution reference: docs(issues): [#3326] name the server CPU cost of secp384r1 in the risks
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022552815

### F19 - An announce answered with an HTTP error does not stop the probe script

- PR number: 3327
- Source review ID: 6467183865
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022872773
- Concern: `curl` exits with 0 for any HTTP answer, so an announce that the tracker answers with HTTP 500 prints the code and the script exits with 0. The evidence says that the script stops on a failed announce.
- Solution: The announce uses `--fail-with-body`. The evidence says that a `failure reason` in an HTTP 200 answer still does not stop the script.
- Current-tree verification: Ran a copy of the script whose announce goes to a path that the tracker answers with HTTP 404: exit code 1. Ran the script with both binaries: exit code 0 and `http_code=200`.
- Resolution reference: docs(issues): [#3326] stop the TLS probe script on an HTTP error and say why a probe failed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5023258155

### F20 - A failed probe does not say why

- PR number: 3327
- Source review ID: 6467183865
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5022872789
- Concern: A refused connection, a closed connection and an unknown group print the same line, because the error output of `openssl` is discarded, and exit code 124 comes from `timeout`, not from `openssl`.
- Solution: A failed probe prints the last five lines of the error output of `openssl`. The message names the time limit for exit code 124 and a missing command for 127.
- Current-tree verification: Ran a copy of the script with an unknown group in P2: it printed the `SSL_CONF_cmd` message of `openssl` and exited with 1.
- Resolution reference: docs(issues): [#3326] stop the TLS probe script on an HTTP error and say why a probe failed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5023258539

### F21 - The evidence calls the script that V4 ran the current version

- PR number: 3327
- Source review ID: 6468019144
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5023558807
- Concern: The evidence says that V4 ran the current version of the script, but the script changed after V4, so the file says two things about which version is current. The reviewer said that the fix needs no push of its own.
- Solution: The sentence and the heading of V4 say "the third version", and the sentence says that the script changed once more after V4. The maintainer chose to push the fix in this pull request.
- Current-tree verification: Searched the evidence file for "current version": no match.
- Resolution reference: docs(issues): [#3326] name the version of the TLS probe script that V4 ran
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5023670048

### F22 - The probe script takes an HTTP error of the health check for readiness

- PR number: 3327
- Source review ID: 6468277031
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5023777529
- Concern: Without `--fail`, `curl` succeeds on an HTTP error, so the script could take the tracker for ready while the health check answers 503.
- Solution: The health request uses `--fail`. The change was merged to `develop` with pull request #3344, as `065e51aba`.
- Current-tree verification: Read the readiness loop of the script on `develop` after that merge: the health request has `--fail`. The evidence file records the runs of this version.
- Resolution reference: docs(issues): [#3326] do not take an HTTP error of the health check for readiness in the TLS probe script
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3344
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3327#discussion_r5046297713

## Processing Log

- 2026-12-22 17:45 UTC - Started audit. Late start: the replies to F2 to F5 were posted at 17:39, before this
  record existed.
- 2026-12-22 17:45 UTC - Recorded review 6465092882: F1 to F5 fixed. The threads of F2 to F5 were resolved at
  17:39. F1 was answered at 17:45 and stays open until the maintainer confirms the update.
- 2026-12-22 17:45 UTC - Rebased the branch on `develop`, because pull request #3287 had moved the folder of
  finding 02 and GitHub reported a conflict. The commit subjects did not change.
- 2026-12-22 18:03 UTC - Recorded review 6465540463: F6 to F10 fixed, pushed and answered. The threads of F6 and
  F7 were resolved after the replies.
- 2026-12-22 18:38 UTC - F1: the maintainer confirmed the update. The confirmation was recorded in the spec and
  pushed, a second reply was posted on the thread, and the thread was resolved. No unresolved
  thread remains.
- 2026-12-22 19:03 UTC - Recorded review 6466483754: F11 to F15 fixed, pushed and answered. The threads of F11
  to F13 were resolved after the replies. No unresolved thread remains.
- 2026-12-22 19:13 UTC - Recorded review 6466626176: F16 to F18 fixed, pushed and answered, and their threads
  resolved. No unresolved thread remains. `da2ce7` posted an `ACK` at 19:02 for the head that the
  review covers. The push of the third round landed in the same minute, so that `ACK` does not
  name the current head.
- 2026-12-22 20:10 UTC - Recorded review 6467183865: F19 and F20 fixed, pushed and answered, and their threads
  resolved. No unresolved thread remains. `da2ce7` had posted an `ACK` at 19:37 for the head that
  the review covers. The maintainer was told that a push makes it stale and answered "Push the
  fix" in his working session, so the current head needs a new `ACK`.
- 2026-12-22 20:45 UTC - Recorded review 6468019144: F21 fixed, pushed and answered, and its thread resolved. No
  unresolved thread remains. `da2ce7` had posted an `ACK` at 20:35 for the head that the review
  covers, and five rounds of fixes had been pushed. The maintainer was asked where the fix should
  go and answered "Push it now" in his working session, so the current head needs new `ACK`s.
- 2026-12-23 16:24 UTC - Recorded review 6468277031 after the merge: F22 is fixed on the close-out branch and its
  thread stays open until that branch is merged.
- 2026-12-24 12:41 UTC - Pull request #3344 was merged on 2026-12-24 at 12:24 UTC as `065e51aba`, so F22 is now `FIXED`. A
  second reply was posted on its thread, and the thread was resolved. No unresolved thread remains.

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
