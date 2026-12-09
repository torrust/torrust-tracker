---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 601
spec-path: docs/issues/closed/601-live-demo-status/ISSUE.md
related-pr: null
last-updated-utc: "2026-12-09 19:00"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #601 - Live Demo Status: Down

> **Copied, not reviewed.** This spec was copied from GitHub issue #601 (body and its three comments) when the repository record was
> created (EPIC #3194, batch 1). It was **not reviewed against the code** and its scope was not changed. The issue is closed with this spec. A link to the tracker demo repository can be added to the README if the demo is enabled again; it was disabled some months ago until some policies are defined.
> Source: <https://github.com/torrust/torrust-tracker/issues/601>.

## Issue Body

There is a live demo for the Torrust services:

### New Tracker Demo

- HTTP tracker: https://http1.torrust-tracker-demo.com:443/announce
- UDP Tracker: udp://udp1.torrust-tracker-demo.com:6969/announce

### Old Tracker Demo

- HTTP Tracker: https://tracker.torrust-demo.com/announce
- UDP Tracker: udp://tracker.torrust-demo.com:6969/announce

### Index Demo

Index: https://index.torrust-demo.com/api

### Index GUI

Index: https://index.torrust-demo.com

This issue keeps track of the live demo status for the Tracker.

Relates to:

- https://github.com/torrust/torrust-index/issues/432
- https://github.com/torrust/torrust-index-gui/issues/437

**UPDATE**: We are moving info about the live demo to https://github.com/torrust/torrust-demo/issues

### Demo Repos

- Index+Tracker demo (old): https://github.com/torrust/torrust-demo
- Tracker demo (new): https://github.com/torrust/torrust-tracker-demo

## Comments

### josecelano, 2024-01-12T11:14:23Z

After a deployment (04/01/2023) the server is crashing periodically. Working to fix the issue:

- https://github.com/torrust/torrust-tracker/issues/582

### josecelano, 2024-01-12T15:56:50Z

> After a deployment (04/01/2023) the server is crashing periodically. Working to fix the issue:
>
> - [Error updating the tracker to the latest docker image in the live demo #582](https://github.com/torrust/torrust-tracker/issues/582)

This [PR](https://github.com/torrust/torrust-tracker/pull/595) fixed the problem. The live demo is running now but we have to fix [timeout issues](https://github.com/torrust/torrust-tracker/issues/603) to avoid similar problems in the future.

### josecelano, 2026-04-15T17:55:42Z

There is a new tracker demo in https://github.com/torrust/torrust-tracker-demo.
The old one is still available until we migrate the Index to Hetzner, too.
