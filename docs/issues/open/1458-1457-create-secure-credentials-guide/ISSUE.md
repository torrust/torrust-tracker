---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 1457
github-issue: 1458
spec-path: docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md
branch: "1458-1457-create-secure-credentials-guide"
related-pr: null
last-updated-utc: "2026-12-28 20:43"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #1458 - Docker Security Overhaul: Create Secure Credentials Guide

**Parent EPIC:** #1457 (Docker Security Overhaul).

> **Copied, not reviewed.** This spec was copied from GitHub issue #1458 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 5, sub-issue #3399). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author josecelano).
> Source: <https://github.com/torrust/torrust-tracker/issues/1458>.

## Issue Body

Write a guide on how to set up docker to store registry credentials safely. You'll only need this if you publish docker images manually. We are using workflows and storing a token as a GitHub secret.

Use:

- pass
- docker-credential-pass

To store registry credentials encrypted. The default behavior is base64.

```bash
# install dependencies
sudo apt install libsecret-1-0 gnupg2 pass

# install docker-credential-pass
wget https://github.com/docker/docker-credential-helpers/releases/download/v0.8.2/docker-credential-pass-v0.8.2.linux-amd64
sudo mv docker-credential-pass-v0.8.2.linux-amd64 /usr/local/bin/docker-credential-pass
sudo chmod +x /usr/local/bin/docker-credential-pass

# check
docker-credential-pass -v
```

```console
pass init
```

## Progress Tracking

### Progress Log

- 2026-12-28 12:00 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Copied the body of issue #1458 into this spec (EPIC #3194, batch 5, sub-issue #3399); no review against the code.
- 2026-12-28 20:27 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Correction of the entry above, written without reading a clock: the body of issue #1458 was copied into this spec at 18:07:12 UTC (commit time, `git log`). `last-updated-utc` was corrected to 18:07.
- 2026-12-28 20:43 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - `last-updated-utc` is the time of the last edit of this file, from the clock; it now says so, and it follows each later edit (the entry above said it was corrected to the time of the copy, which was not the rule).

## References

- Source issue: <https://github.com/torrust/torrust-tracker/issues/1458>
- Parent EPIC: #1457
