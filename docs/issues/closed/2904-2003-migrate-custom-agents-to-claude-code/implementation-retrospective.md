---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/templates/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
---

# Implementation Retrospective — Migrate the custom agents to Claude Code (#2904)

## Purpose

Record evidence-based process improvements discovered while implementing issue #2904. This is a
blameless review of the implementation approach; it does not replace acceptance-criteria
verification.

## Outcome

The Copilot-era agents in `.github/agents/` are gone. Claude Code agents replace them in
`.claude/agents/` (`orchestrator`, `implementer`, `task-reviewer`, `pr-review-handler`,
`pr-reviewer`, `researcher`), led by an explicit orchestrator. Each agent writes a JSON reply file
checked by `agent-reply-validator`; the `task-reviewer` cannot finish without a valid file
(`agent-reply-guard`, a stop hook with a limit of 3 refusals). The rules that only a profile held
were moved to skills or dropped, with a reason, in `removed-profile-rules.md`. Scenario M6
(`manual-verification-evidence.md`, section V6) recorded the review rounds of the first three pull
requests handled by `pr-review-handler`: 4, 5 and 7 rounds against the 14 of the baseline (pull
request #2851), with the maintainer's decision on how far that comparison goes.

## What Went Well

1. Spec first, then one small pull request per task (T5 to T11). Each merged on its own and left
   `develop` consistent.
2. A task reviewer that had to verify before ticking a criterion. It caught a wrong model name in
   the T11 evidence that the implementing session had written.
3. Reply files and the validator turned "who did what" into a checked artifact instead of a claim.
4. Recording each review round in the audit record before replying kept the thread state and the
   resolution references reviewable.

## What Changed During Implementation

1. **The agent types were not always registered.** In the sessions that ran T5 to T11, the
   `task-reviewer`, `pr-review-handler` and `implementer` types were not available, so a
   general-purpose agent told to read the agent file stood in. The measurement of M6 therefore
   mixes real handler runs with stand-ins, and the evidence states which is which.
2. **The round count depends on its definition.** Counting one push of fixes per processing round
   gives 4, 5 and 7; counting audit-only pushes gives 18. The maintainer decided to keep the three
   pull requests and to state the scope (the agent ran 7 of the 16 rounds), and V6 records how to
   measure again.
3. **Model and pull-request subject are confounded.** The three measured pull requests ran on
   different models and had different subjects, so the comparison with #2851 is indicative, not a
   controlled result.
4. **A reviewer's review was missed.** A review with six findings went unnoticed until all review
   threads were listed before resolving; it was processed as a second round. The poller reports
   reviews; threads are the check that nothing was skipped.
5. **Reply-file timestamps.** The `created-utc` of two task-reviewer reply files is later than the
   commit that carries them. They are immutable, so the progress log records it.

## Root Cause

The plan assumed the agent types would be installed and that "review rounds" had one obvious
definition. Neither was checked before the measurement was designed, and "ready" was read from the
poller alone instead of from the list of threads.

## Improvements for Future Work

1. Before a task that depends on an agent type, check that the session has it registered, and
   record the stand-in in the evidence when it does not.
2. Define a measurement's unit (here, a round) in the specification before collecting data.
3. List all reviews and all review threads before declaring a pull request ready. A follow-up issue
   may add this to `wait-for-pr-review`.
4. Repeat the M6 measurement on later pull requests with the method of V6 ("Measuring again"),
   starting with the pull requests of the review handler's next real runs.

## Avoiding Overcorrection

The evidence does not justify new rules about which model runs which agent, or a stricter limit
than 3 rounds. Three pull requests are too few to conclude that the orchestrator-led flow lowers
the number of review rounds.

## Evidence

- Specification: `ISSUE.md` in this folder (progress log, tasks T5 to T12)
- `manual-verification-evidence.md`, section V6, and `evidence/m6-run-records.md`
- `removed-profile-rules.md`
- Reply files in `agent-replies/`
- Pull requests #3049, #3068, #3070, #3076, #3094, #3105 and #3112
