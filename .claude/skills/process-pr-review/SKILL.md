---
name: process-pr-review
description: "Process every pull-request review finding, from any reviewer, person or bot: fix, reply, record. Use when addressing PR review feedback, even after merge or on a replaced PR."
metadata:
  author: torrust
  version: "1.17"
  semantic-links:
    related-artifacts:
      - docs/issues/closed/2219-2003-unify-pr-review-processing/ISSUE.md
      - docs/templates/PR-REVIEW-TEMPLATE.md
      - docs/templates/REVIEW-FINDINGS.md
      - .claude/skills/fetch-review-threads/SKILL.md
      - .claude/skills/resolve-review-threads/SKILL.md
      - .claude/skills/wait-for-pr-review/SKILL.md
      - .claude/skills/process-pr-review/scripts/validate-audit-record.py
      - contrib/dev-tools/git/github-merge.py
---

# Processing Pull-Request Reviews

The PR author owns one tracked audit record at
`docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md`. Reviewers, including
repository review agents, deliver findings through GitHub only and create no
repository artifact. Process all authors through this workflow; author
classification adds context but never changes the audit or resolution requirements.

Who runs it: in Claude Code, the [`pr-review-handler`](../../agents/pr-review-handler.md) agent runs
this workflow for one review round, on a pinned model, when the session that owns the pull request
delegates the round to it ([`wait-for-pr-review`](../wait-for-pr-review/SKILL.md) says what the
session keeps). Any session can also run the workflow itself.

## Purpose

Process every review finding correctly, efficiently, traceably, and deterministically: handle
every actionable suggestion, reply to every resolvable thread, and record each finding's progress
through resolution. The normalized audit data also supports continuous improvement: identify
recurring errors, review-process patterns, and automation or guardrail candidates so common
feedback is prevented earlier and future review processing consumes fewer tokens.

## Prerequisites

- Target pull request number and permission to push its branch and reply to its
  review threads.
- GitHub CLI (`gh`) and the `fetch-review-threads` and
  `resolve-review-threads` helper skills.
- Ability to run focused validation for any proposed fix.
- To wait for the next review round without being told, use the
  [`wait-for-pr-review`](../wait-for-pr-review/SKILL.md) skill, which runs this workflow on each event.

## Workflow

Start this workflow, and create the audit record `PR-REVIEW.md` from
`docs/templates/PR-REVIEW-TEMPLATE.md` (not from an earlier audit), when the first `review` or
`comment` on the pull request (a submitted review, or a PR, review or inline comment) that needs a
reply or a fix arrives, before the first reply. If a reply was already posted
without it, create the record now from the template and log the late start in the Processing Log.
A row's reply URL exists only after replying: create the record, reply, then fill in the reply URLs.

After you create the record and before you push it, add this sentence, with the record's real path, to
the description of the pull request that carries the record. For a follow-up after a merge, that is the
follow-up, not the merged pull request: its record is pushed before it is opened, so open it with the
sentence in the description. If the record is already pushed to an open pull request, add the sentence
before the next push. It tells an automated scope check why the file is in the diff (on trial,
issue #3339):

> The review audit `docs/pr-reviews/pr-<N>-review/PR-REVIEW.md` is in scope of this pull request: the repository's `process-pr-review` workflow requires it on every pull request with review findings, whatever issue the pull request links.

If CodeRabbit's "Out of Scope Changes" check fails because of the record, keep the file, give the flag its
own row and answer `NO_ACTION`, because this skill requires the file. If the description did not have the
sentence, add it before the next push. If it did, do not reword it, and tell the maintainer, because that
flag can end the trial. A finding about what the record says is processed like any other.

1. **Fetch the source of truth.** Use `fetch-review-threads`' GitHub CLI-backed Rust tool to
   collect all threads, including resolved and outdated threads. Also fetch each
   submitted review and its review-specific comments by review ID, and process every review
   except those that carry only your own thread replies, as the review loop does
   ([`wait-for-pr-review`](../wait-for-pr-review/SKILL.md#the-review-loop), step 1). REST comment
   responses are supplementary: GraphQL thread data is authoritative for thread
   identity and resolution state.
2. **Record the reviewer and normalize.** Record the GitHub login of each finding's
   author as its `Reviewer`, for example `da2ce7` or `coderabbitai[bot]`, and
   `unknown` when GitHub shows no author. The author is the account of the comment or
   review body the finding comes from, as GitHub shows it: an inline Copilot comment
   is `Copilot`, a finding in its review body is `copilot-pull-request-reviewer[bot]`.
   Read every review body and every inline comment in full, and do not shorten the
   bodies when you list them: one inline comment can hold several findings, for
   example one under each bold title. Split each review body and each inline comment into
   one row per independently actionable assertion; do not make a row for a summary
   or verdict that contains no request. Preserve the source review ID and URL.
   Treat Copilot's collapsed `Suppressed comments` as findings only when their
   full content is retrievable and contains an independently actionable
   assertion. Otherwise record no row and retain the review summary only as
   non-actionable context.
3. **Assign and deduplicate findings.** Use a reviewer-provided finding ID when
   present and it does not collide with an existing audit finding ID. When a
   later review reuses an existing ID for a different finding, assign the next
   audit-local `F<ordinal>` and record the reviewer's original ID in the detail
   entry. Otherwise assign `F<ordinal>` in source-review and source-order order.
   Assign the immutable repository reference
   `review-finding:pr-<PR_NUMBER>-<FINDING_ID>`, lowercasing the finding ID in
   the reference. Before action, compare a new item with all earlier findings
   against the current tree. A later item requesting the same current-tree
   change is a re-raise: keep its source row and record
   `RE_RAISE_OF:<FindingId>`.
   Every re-raise has its own tracking row and detail entry; never collapse it
   into the original finding.
4. **Categorize for future analysis.** For every new audit row, assign exactly one
   primary category: `link-integrity`, `formatting`, `metadata`, `testing`,
   `correctness`, `documentation`, `maintainability`, `security`, or `other`.
   Categorize the concern rather than its proposed fix; use `other` only when no
   listed category fits. Do not backfill or reinterpret historical audit records.
5. **Decide against the current tree.** Re-derive every reply claim from the
   current tree with file inspection or a focused command. Record one of
   `FIXED`, `NO_ACTION`, `SUPERSEDED`, or `FOLLOW_UP`, the verification performed,
   and a concise independent summary. Never close a row with an undocumented
   disposition. If a Processing Log was rewritten in place, restore its prior
   entries, append a correction that names the rewritten content, and do not
   rewrite the record again.
6. **Implement and validate fixes.** Make each independent fix in its own GPG
   signed Conventional Commit after focused validation. Cite the unique commit
   subject, not a branch SHA, because the branch can be rebased.

   Before the push, look for an `ACK` on the current head. The merge tool reads the comments and
   the review bodies, so list both:

   ```bash
   head=$(gh api repos/torrust/torrust-tracker/pulls/<PR_NUMBER> --jq '.head.sha')
   for list in issues/<PR_NUMBER>/comments pulls/<PR_NUMBER>/reviews; do
     gh api "repos/torrust/torrust-tracker/$list?per_page=100" --paginate --jq '
       .[] | .user.login as $author | (.body // "") | split("\n")[]
       | select(contains("ACK") and contains("'"${head:0:6}"'"))
       | select((startswith("> ") or startswith("    ")) | not)
       | "\($author): \(.)"'
   done
   ```

   If it lists an `ACK`, push anyway, and tell the maintainer that the push makes it stale (see step 9).
   An agent that runs the round for another session names the stale `ACK` in its report instead.

   After each push, recheck the pull request body against the branch diff and commit history, as
   [Post-creation Validation](../open-pull-request/SKILL.md#post-creation-validation)
   requires, including the body of an already-open pull request that carries an
   approved follow-up; the maintainer merge tool copies the body into the merge commit. After an
   edit of the body without a push, read it back from GitHub too.
7. **Reply before resolving.** Reply once the fixes are pushed, as the review loop does
   ([`wait-for-pr-review`](../wait-for-pr-review/SKILL.md#the-review-loop), step 2). For each
   resolvable inline thread, reply with the disposition, current-tree verification, and
   resolution reference, then use `resolve-review-threads` to resolve it. If a code
   or documentation change fixed the concern, record `Disposition=FIXED` and
   `Thread state=RESOLVED` even when GitHub marks the original thread outdated
   after the push. For a duplicate, superseded, or no-change thread, reply exactly
   `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
   `Thread state=SUPERSEDED`, then
   resolve it. In a post-merge review, record `NO_ACTION` only when the
   maintainer has approved declining the follow-up work. Read `isResolved`
   first: a resolved thread is never `OPEN`, and GitHub also returns
   `viewerCanResolve=false` for it. If the thread is unresolved and the current
   identity cannot resolve it (`isResolved` and `viewerCanResolve` are both
   `false`, as for a contributor without write access who is not the PR author),
   still reply, keep the disposition established from the current tree (`FIXED`,
   `NO_ACTION`, `SUPERSEDED`, or `FOLLOW_UP`), set only `Thread state=OPEN`, and
   leave the resolution to the reviewer or PR author. Permission says nothing
   about whether the concern was fixed. A general PR comment never replaces the per-thread reply.

   When one thread holds several findings, post one reply that answers each finding by its ID,
   with its own disposition, verification and resolution reference, and cite that reply in the row
   of each. Inside it, the line of a finding without a change has the `Superseded by` form. Resolve
   the thread when every finding in it is answered. When the comment starts with a `[<Severity>]`
   bracket, every row from it has that severity, because the validator compares them.
8. **Consolidate review bodies.** A PR conversation response may cover multiple
   review rounds only when it names every review ID and every finding ID with its
   disposition and resolution reference. Store its durable URL in each related
   row.
9. **Verify completion.** Run `scripts/validate-audit-record.py` (see
   [Validation Script](#validation-script)) and fix every reported failure. Refresh GraphQL
   thread data and show no unresolved
   actionable thread. Update the audit progressively and commit it separately
   from product fixes. The order of a round is: push the fixes, reply, resolve the threads (step 7),
   then commit the audit record. It holds the reply URLs and the thread states that GitHub shows after
   the resolution. Push it at once, also when that push holds nothing else. So a round with fixes has two pushes:
   the fixes, which the replies cite, and then the audit record, which cites the replies. Look for an
   `ACK` before this push too, with the command of step 6.
   An audit commit pushed after a reviewer's `ACK` makes that `ACK` stale (see
   [An ACK Names One Commit](../merge-pull-request/SKILL.md#an-ack-names-one-commit)).
   Keep the commit and tell the maintainer that the head needs new `ACK`s. Never
   rewrite history to protect an `ACK`, and never hold back the audit record or any other commit
   that belongs in the pull request for that reason.

## Statements in Your Own Records

The audit, the evidence file, spec progress logs, replies, and commit bodies are reviewed like the
change itself. In PR #2553 two of the five rounds with findings (rounds 4 and 5) found nothing but statements in
these records that went further than what had run, and most findings of rounds 3 to 5 were of that kind. Issue #2503 plans the full author self-audit gate; until it
lands, follow these rules:

- **Stamp an event only after it happened.** Write a log entry about a push, reply, or resolution
  after the event, and take its time from `git log --format=%cI`, the command's own output, or the
  GitHub `created_at` or timeline time. Never write "and pushed" in an entry made before the push.
- **State only what ran.** A Solution, a reply, or a commit body describes the commands that ran
  and their output. Do not add interpretation the output cannot show, and do not describe a check
  that the evidence does not name.
- **Do not prove that text is gone with a search that the record itself matches.** The audit record
  usually quotes the removed text, so a search of the whole repository finds it there once the record
  is committed. Check the file that had the text, or exclude `docs/pr-reviews/` from the search and
  say so.
- **Check text that a script wrote** before you commit or post it. Search it for unfilled
  placeholders, such as `{now}` or `<PR_NUMBER>`, and read the changed lines in `git diff`.
- **Sweep for the same mistake.** When a finding corrects one of your own statements, search all
  your records on the branch, and your open replies, for other instances of the same mistake, and
  fix them in the same round.

## Reviews Submitted After Merge

A merged pull request is immutable delivery history. Review feedback submitted after merge is not
authorization to create a branch, modify `develop`, or open a follow-up pull request.

Feedback submitted before merge but not yet replied to, resolved, or audited when the pull request
merged follows the same workflow: the merged branch can no longer carry its fixes or audit record.
Record both the review submission time and the merge time during triage.

When a review body, inline thread, or comment arrives after the pull request merged, or was still
unprocessed when it merged:

1. **Stop after read-only triage.** Verify the merge time, review submission time, current target
   branch, thread state, and whether each finding remains live on the current target branch. Do not
   edit, branch, commit, push, reply, or resolve yet.
2. **Ask the maintainer.** Report the post-merge workflow gap and propose explicit dispositions: no
   action, audit-only recording, an existing issue/branch handoff, or a new follow-up branch and
   pull request. Obtain approval before choosing one. A pre-merge review-processing request does
   not authorize post-merge remediation. The maintainer may give the approval wherever he works (the
   session chat or a GitHub comment). Git is the source of truth (`AGENTS.md`, policy 9), so record the
   approval in the repository: in the Ownership section of the original audit (or of the new audit,
   step 3), in the first commit of the follow-up branch, with the chosen disposition, the date and
   time from `date -u`, where it was given (`session chat`, or the URL of a comment he wrote) and his
   words, not your paraphrase. Take no action outside the local branch (push, pull request, reply,
   resolve) before that commit exists; a local branch and local commits are not outward actions. A
   GitHub comment is optional: it may mirror the approval for readers of the pull request, and it is
   never required and never the source.
3. **Preserve the original audit.** Normalize every late finding into the merged PR's existing
   audit, including independently actionable review-body assertions. Use collision-safe audit IDs
   and retain reviewer-provided IDs in detail entries when reassigned. When the merged PR has no
   audit, the follow-up branch creates `docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md` with
   the approval record of step 2 in its Ownership section.
4. **Implement only the approved follow-up.** Branch from the latest target branch, not from the
   merged PR head. Keep independent fixes and audit updates in coherent signed commits. Link the
   follow-up PR to the merged PR and to the issue that owns the remaining work; use issue-closing
   keywords only when the follow-up fully resolves that issue.
5. **Reply with follow-up evidence.** Reply on the merged PR's resolvable threads with the approved
   disposition and follow-up PR or merged-commit reference. Do not claim `FIXED` on the target
   branch before the follow-up merges; record `Disposition=FOLLOW_UP` and `Thread state=OPEN` while
   it remains open. A review-body finding without a thread remains `NON_RESOLVABLE`.
6. **Close the loop after merge.** After the follow-up merges, update the original audit with the
   durable merge reference, change completed dispositions to `FIXED`, reply if needed, then resolve
   addressed threads. Refresh GraphQL and record zero unresolved actionable threads.

If the maintainer declines follow-up work, record `NO_ACTION` with the reason only when the
maintainer approved that audit update, recorded as step 2 says. Do not silently turn a late review into a new project.

## Reviews on a Closed, Superseded Pull Request

A pull request can be closed without merging and replaced by another that carries the same
changes, for example after its source branch is renamed. A review can still arrive on the closed
pull request, or be left unprocessed when it closed. The closed pull request cannot carry fixes or
an audit, so its findings are handled on the replacement:

1. **Triage read-only first.** Record the close time, each review's submission time, and the
   replacement pull request. Check every finding against the replacement's current tree.
2. **Fix on the replacement branch.** Use the normal pre-merge workflow: one signed commit per
   independent fix.
3. **Audit in the replacement's record.** Add the closed pull request's findings to
   `docs/pr-reviews/pr-<REPLACEMENT>-review/PR-REVIEW.md`, alongside the replacement's own
   findings:
   - Set each detail entry's `PR number` to the pull request where the finding was raised.
   - Build the reference from that number too, for example `review-finding:pr-<CLOSED>-f1`.
   - Keep finding IDs unique across the whole audit, assigning new IDs on collision as usual.
   - Say in the `## Findings` introduction which rows came from the closed pull request and why.
4. **Validate with both comment sets.** The validation script reads review comments for one pull
   request. Concatenate both pull requests' comments and pass them with `--comments-file`; the
   script accepts several concatenated JSON arrays:

   ```bash
   { gh api repos/torrust/torrust-tracker/pulls/<CLOSED>/comments --paginate
     gh api repos/torrust/torrust-tracker/pulls/<REPLACEMENT>/comments --paginate
   } > .tmp/pr-<REPLACEMENT>-review-comments.json
   python3 .claude/skills/process-pr-review/scripts/validate-audit-record.py \
     --pr-number <REPLACEMENT> --comments-file .tmp/pr-<REPLACEMENT>-review-comments.json
   ```

5. **Reply and resolve on the closed pull request.** Reply on each of its threads with the
   disposition, the fixing commit subject, and a link to the replacement pull request, then
   resolve the thread. A finding that no longer applies to the replacement tree is
   `NO_ACTION`/`SUPERSEDED` with the prescribed `Superseded by` reply.

## Required Audit Fields

Every new normalized finding has the following 19 fields. This list is the
canonical roster; the skeleton in `PR-REVIEW-TEMPLATE.md` must match its field
names and order exactly.

### Tracking Row Fields

- Finding ID
- Review finding reference
- Reviewer
- Severity
- Category
- Relationship
- Disposition
- Thread state

### Detail-Entry Heading Field

- Summary

### Detail-Entry Fields

- PR number
- Source review ID
- Reviewer finding ID
- Source URL
- Concern
- Solution
- Current-tree verification
- Resolution reference
- Follow-up PR URL
- Reply URL

Record a post-merge approval URL once in the audit's Ownership section, rather
than repeating it in each detail entry. `Reviewer finding ID` is optional: record
the original ID when reassigned; otherwise use `N/A`. Record each finding as one compact
tracking row plus one matching detail entry carrying the remaining narrative and
source-metadata fields, as laid out in the audit template. The immutable
repository reference is
`review-finding:pr-<PR_NUMBER>-<FINDING_ID>`, with a lowercase finding ID; use it
when another repository artifact needs to cite the finding. GitHub identifiers
remain source metadata, not the canonical finding reference. Never change the
reference after assigning it. Historical audit records remain unchanged and do
not need review-finding references.
Reviewer is the author's GitHub login, or `unknown` when GitHub shows no author;
records created before issue #3037 have an `Author class` column (`Copilot`,
`Human`, or `Unknown`) in its place and remain valid. Category is `link-integrity`,
`formatting`, `metadata`, `testing`, `correctness`, `documentation`,
`maintainability`, `security`, or `other`. Severity is `Blocker`, `Major`,
`Minor`, `Nit`, or `Suggestion`; mark a severity inferred from free prose as
inferred. `FIXED` resolution references are unique Conventional Commit subjects;
when the fix lives outside the repository tree (for example a PR or issue body
edit), use the durable URL of the PR conversation response that states it.
`NO_ACTION`, `SUPERSEDED`, and `FOLLOW_UP` resolution references are durable
reply URLs. Never use a branch SHA. Record a follow-up pull request only in the
separate Follow-up PR URL field, using `N/A` when it does not apply. Historical
records remain valid without the analysis fields.

## Validation Script

`scripts/validate-audit-record.py` mechanically checks the audit record against GitHub review
comments and branch history. Run it before every audit commit and before resolving any thread,
once the reply URLs of its rows are recorded:

```bash
python3 .claude/skills/process-pr-review/scripts/validate-audit-record.py \
  --pr-number <PR_NUMBER>
```

It fetches review comments with `gh` unless `--comments-file` is given; it always needs `gh` to list
pull-request commits, so a run is not offline even with `--comments-file`. It merges the repo-level
comment listing with each review's own comment listing, because a reply can be visible on its review
before it appears in the repo-level listing. A comments file is a snapshot, and every reply a row
cites is looked up in it, so capture the file after the last of those replies is posted: a capture
taken before the replies reports them as missing. The default `--audit-file` path and the
`<base>..HEAD` range both resolve against the working directory, and no option points `git log` at
another checkout, so run the script from the root of the checkout whose `HEAD` carries the audited
branch. It accepts a `Resolution reference` commit subject from three sources: the commits of the
audited pull request, the commits of every pull request in a `Follow-up PR URL` field (both fetched
with `gh api repos/<owner>/<repo>/pulls/<n>/commits`, which works after merge), and `<base>..HEAD`
for commits not pushed yet (`--base` defaults to `develop`). Because the pull-request commit lists
decide for pushed fixes, the result does not depend on how recent a local `develop` is. A failed
commit listing exits 2 and names the endpoint; it never falls back to `<base>..HEAD`.
It checks every row whose finding ID is audit-local (`F1`) or reviewer-provided
(`OPS-001`: uppercase letters and digits in hyphen-separated groups). It fails when:

- the `## Findings` section is missing, or one of its table data rows does not parse as a
  tracking row (for example a padded or lowercase finding ID);
- a tracking row has no detail entry, or a detail entry has no tracking row;
- a row's `Source review ID` does not match the review that owns its `Source URL`;
- a discussion-anchored row cites zero or several reply URLs, cites a reply that does not exist,
  or cites a reply posted on a different thread than its source comment;
- a `Resolution reference` names a commit subject that is in none of those three sources;
- a row's `Severity` differs from the `[Severity]` bracket of its source comment; or
- Processing Log entries are not in chronological order.

Every failure is a claim in the merged record that the bytes contradict, so treat a non-zero exit
as blocking. The script does not verify prose claims such as `Current-tree verification`
sentences, nor that a `Concern` states what its source comment reports, nor that each Processing
Log stamp is the time of the event it records (see
[Statements in Your Own Records](#statements-in-your-own-records)) and no later than the commit
that adds the entry; check those by hand.

The script is a Python prototype. Like the other Python developer tools in this repository, it is
intended to be migrated to Rust; keep its behaviour as the reference when doing so.

## Advisory Reviewer Finding Format

The [review finding template](../../../docs/templates/REVIEW-FINDINGS.md) is
advisory: never reject a review for omitting it. For a formatted inline finding, require the first
line `[<Severity>][<FindingId>] <summary>`, with severity limited to `Blocker`, `Major`, `Minor`,
`Nit`, or `Suggestion`. Each independently actionable finding gets its own inline thread. A
re-raised finding uses the original finding ID and states the re-raise in its body. Review bodies
contain only the round verdict or summary; do not duplicate detailed inline findings there.

## Retiring or Replacing Review Workflow Documents

When a PR retires, renames, replaces, or supersedes a review-workflow document, do not rely on file
movement alone as evidence that the workflow contract survived. Before resolving the review finding,
record an inventory of every normative rule in the retiring artifact. For each rule, record one of:

- `PRESERVED`: the destination document and section that now owns the rule;
- `DROPPED`: the explicit reason the rule is no longer part of the workflow contract.

Resolve the finding only after the inventory is checked against the current tree and any preserved
rule is present in its named destination. Keep historical audit records unchanged; the inventory
guards live workflow behavior, not archival prose.

## Rename Migration Verification

When a review finding concerns a rename-only or move-with-limited-edits migration, verify the rename
mechanically before accepting the migration as pure. The verification record must name:

- the selected merge base or comparison commit;
- the old repository path;
- the new repository path;
- the reviewed expected zero-context patch for that file.

Compare the actual zero-context patch with the reviewed expectation and fail the verification when
they differ. The approved patch may be empty only when the actual patch is also empty. Use a
failure-propagating comparison such as:

```sh
actual_patch=$(git diff -U0 "<base>:<old-path>" "HEAD:<new-path>")
test "$actual_patch" = "$(cat "<approved-zero-context-patch>")"
```

Record the command, base, paths, expected-patch artifact or inline expectation, and result in the
audit detail before resolving the finding.

## Completion Checklist

- [ ] GraphQL data collected for all review threads
- [ ] Review bodies and inline comments split into independent findings
- [ ] Re-raises mapped to their original finding before action
- [ ] The sentence about the audit record is in the description of the pull request that carries the
      record
- [ ] Every action verified against the current tree, validated, and committed
- [ ] `scripts/validate-audit-record.py` exits `0` against the committed audit
- [ ] The PR-branch commit-id check in [`open-pull-request`](../open-pull-request/SKILL.md)
      printed nothing before each push that changed the audit
- [ ] Every resolvable thread replied to before resolution
- [ ] Every superseded thread has the prescribed reply and audit state
- [ ] Consolidated responses that cover multiple review rounds name every covered review and
      finding ID with its disposition and resolution reference, with the durable response URL in
      each related row
- [ ] Final GraphQL fetch reports no unresolved actionable thread
- [ ] Audit committed separately from product fixes
- [ ] For feedback submitted after merge or unprocessed at merge: maintainer approval recorded
      before any mutating action
- [ ] For an approved post-merge follow-up: branch based on the current target branch and original
      audit (or the audit the follow-up created) updated through follow-up merge
- [ ] For a review on a closed, superseded pull request: fixes and audit on the replacement pull
      request, and every closed-pull-request thread replied to and resolved
