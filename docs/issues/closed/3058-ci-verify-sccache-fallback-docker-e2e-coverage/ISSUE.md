---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3058
spec-path: docs/issues/closed/3058-ci-verify-sccache-fallback-docker-e2e-coverage/ISSUE.md
branch: "3058-ci-verify-sccache-fallback-docker-e2e-coverage"
related-pr: 3190
last-updated-utc: "2026-12-28 10:19"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3058 - ci: verify the sccache startup fallback in docker-e2e and coverage after #3019

> **Copied, not reviewed.** This spec was copied from GitHub issue #3058 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue (author josecelano-bot) was closed on GitHub when it was copied,
> finished by PR #3190. `status: done` follows the state of the issue on GitHub; this spec does not check what
> PR #3190 changed.
> On 2026-12-25 the spec was moved from `docs/issues/open/` to `docs/issues/closed/`, because the issue is done (maintainer
> decision recorded in EPIC #3194).
> Source: <https://github.com/torrust/torrust-tracker/issues/3058>.

## Issue Body

## Goal

Finish the hosted verification of the sccache startup fallback (#3019, PR #3040) for the two jobs that pull requests to `develop` do not run: task T6b and evidence section V6 of the archived spec `docs/issues/closed/3019-ci-sccache-startup-fallback/`.

## What is still missing

- `testing.yaml` → `docker-e2e`: its sccache steps run the `enable-sccache` composite action only on a GitHub-hosted runner. In `torrust/torrust-tracker` that happens only for a push to a Dependabot branch (pull requests to `develop` skip the job, and other pushes use the self-hosted runner, where the sccache steps are skipped). No Dependabot branch push has run it since the merge of PR #3040 (2026-11-25 08:24 UTC).
- `coverage.yaml`: the run for the merge push passed and used the GitHub Actions cache backend without the fallback warning, but it had 0 hits: the cache service failed every write and many reads during that push (run 45575925023). A later push to `develop`, with the cache service healthy, should show hits.

## How to check

1. Find the first `Testing` run for a push to a `dependabot/...` branch after 2026-11-25 08:24 UTC, and the next `Coverage` run for a push to `develop`.
2. For each job: it passed, it has no `sccache disabled` warning annotation, and its `sccache stats` notice shows cache hits. The full stats in the job log report `cache_location: ghac`.
3. If a run shows many `cache_read_errors`/`cache_write_errors`, compare with other jobs of the same hour before blaming the change; on 2026-11-24 and 2026-11-25 the cache service was degraded for all jobs.
4. Record the run links and stats in V6 of `manual-verification-evidence.md`, set T6b and M6 to `DONE` in the archived spec, and open a docs PR.

## Notes

- No spec was drafted for this issue: it only collects evidence for an already specified and merged change, and the archived #3019 spec holds the plan.
- If a run fails with the action, that is a new bug: follow the `fix-bug` skill.

Refs #3019, PR #3040, PR #3046
