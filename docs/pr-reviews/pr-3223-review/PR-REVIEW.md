# PR #3223 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3223>.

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

Round 1: review 6299486034 by `coderabbitai[bot]` on the head `docs(issues): record the completion review of the num_want parity work (#3173)`. Both findings are inline threads; the review body holds no other actionable assertion.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3223-f1 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3223-f2 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Quote the URLs in the recorded curl commands

- PR number: 3223
- Source review ID: 6299486034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888365182
- Concern: the `curl` command lines in `evidence/recheck-http.txt` and `evidence/recheck-aria2-stopped.txt` are printed without quotes, so pasted into a shell the first unquoted `&` ends the command and the request loses `numwant=0` and `event=stopped`.
- Solution: valid. The recheck script passed each URL to `curl` as one quoted argument, so the recorded outputs are right, but the captured command text was printed without the quotes and could not be copied. Quoted all ten `curl` command lines of the two files (eight in `recheck-http.txt`, two in `recheck-aria2-stopped.txt`) and said so in `manual-verification-evidence.md`; the outputs are unchanged. The earlier V1 file `reproduction-http.txt` already had quoted URLs.
- Current-tree verification: `grep -c "^\$ curl -s http" docs/issues/open/3173-num-want-parity/evidence/*.txt` prints 0 for every file, and `grep -c "^\$ curl -s '"` prints 8 for `recheck-http.txt` and 2 for `recheck-aria2-stopped.txt`.
- Resolution reference: docs(issues): quote the curl URLs in the num_want recheck evidence (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888462374

### F2 - Keep M3 open until a real client uses UDP

- PR number: 3223
- Source review ID: 6299486034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888365202
- Concern: manual scenario M3 specifies a real client announcing and stopping over UDP, but the record marks it `DONE` on the strength of aria2 over HTTP and `tracker_client` over UDP, neither of which is that scenario.
- Solution: valid. aria2 1.37 has no UDP tracker support (its log says "udp is not supported yet") and no other UDP-capable client is installed here. Marked M3 `BLOCKED` in the verification plan, put task T6 back to `IN_PROGRESS`, reworded the V3 outcome to "Verified over HTTP, not verified with a real client over UDP", and logged it in the spec's progress log. The UDP run is left to a machine with Transmission or qBittorrent; the maintainer decides whether it is a merge condition.
- Current-tree verification: `grep -n "^| M3" docs/issues/open/3173-num-want-parity/ISSUE.md` shows `BLOCKED`; the `T6` row shows `IN_PROGRESS`; `manual-verification-evidence.md` section V3 states the UDP half is not verified.
- Resolution reference: docs(issues): keep manual scenario M3 open until a real UDP client runs it (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888462747

## Processing Log

- 2026-12-11 13:30 UTC - Review 6299486034 arrived (CodeRabbit, two inline threads); started this audit.
- 2026-12-11 13:36 UTC - F1 and F2 checked against the current tree, fixed in two commits, validated by the pre-commit gate.
- 2026-12-11 13:37 UTC - The two fix commits were pushed in one push (the audit commit followed, after a markdown lint fix of this file).
- 2026-12-11 13:39 UTC - Replied on both threads (13:39:31 and 13:39:33 UTC), resolved both, and ran `validate-audit-record.py`: `failures: 0`. A fresh GraphQL fetch shows both threads resolved and none unresolved.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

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
