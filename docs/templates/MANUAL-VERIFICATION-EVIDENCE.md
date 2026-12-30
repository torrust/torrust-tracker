---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/{number}-{short-description}/ISSUE.md
last-updated-utc: "YYYY-MM-DD HH:MM"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands or interactions actually performed against the artifact;
do not invent commands, output, logs, or results.

## Preserving Verification Artifacts

`.tmp/` and other git-ignored paths are not part of the repository, so a path
there is not evidence once the run ends. Record everything a reviewer needs in
this issue folder:

- Embed small artifacts, such as a tracker configuration file, verbatim in
  this document.
- Store larger artifacts, such as full logs or captured responses, in an
  `evidence/` subfolder of the issue folder and link them from here.
- Record runtime outputs (database rows, responses, relevant log lines) inline
  in each process.

A local `.tmp/` path may still be mentioned to show where a run wrote its
files, but never as the only copy of something the evidence relies on.

## Environment and Prerequisites

- Date and time (UTC):
- Artifact under test: {Name PR-branch patches by their Conventional Commit subject, never by
  branch commit id: rebases onto `develop` rewrite ids. Commit ids are durable only for commits
  already on `develop`, tags, or external repositories.}
- Operating system / environment:
- Prerequisites and setup performed:

## Verification Processes

Add one section per manual verification process. A process may cover one or
more issue-spec scenarios when its steps and evidence clearly identify each
result.

Run steps that depend on the state an earlier step leaves one at a time,
waiting for each to finish; never issue them as one batch of parallel commands
or agent tool calls. If dependent steps ran concurrently, discard the run and
restart it. In issue #2505 two dependent probes ran as parallel tool calls, and
the run had to be discarded.

Record when each dependent step started and ended (for example with
`date -u +%T.%3N`), so the record itself shows the order. Name the command
behind every state claim and the point where it ran: write "`git diff --quiet
HEAD -- <file>` exited 0 after the restore", not "the file equals `HEAD`". In
PR #2553 a rerun stamped dependent steps in the same second, and an unnamed
"equals `HEAD`" check was later described with three different placements; each
cost a review round.

### V1 - {Scenario Name}

- Goal:
- Initial state:
- Status: `TODO` / `IN_PROGRESS` / `DONE` / `FAILED` / `BLOCKED`
- Accepted limitation: {Only for a `BLOCKED` reproduction or final recheck of a bug; delete it
  otherwise. The rule is in the "Accepted Limitations" section of `.claude/skills/fix-bug/SKILL.md`.
  Write `pending` until the maintainer answers.}
  - Accepted by: {maintainer}
  - Date (UTC): {YYYY-MM-DD}
  - Where: {URL of the comment, or a statement of where it was given outside GitHub}
  - Maintainer's words: {Only when it was given outside GitHub; delete it otherwise. The question that
    the maintainer was asked and the answer, both quoted, not paraphrased.}
  - What: {the result that could not be observed, and the reason}

#### Steps Performed

1. {Human-oriented action or exact command actually executed.}
2. {Next action or command.}

#### Observed Result

```text
{Actual relevant program output, response, or tracker log.}
```

#### Conclusion

{State whether the observed result met the issue scenario's expected result.}

## Failures and Follow-up

Record any failed or blocked process, diagnosis, remediation, and whether the
scenario was rerun.
