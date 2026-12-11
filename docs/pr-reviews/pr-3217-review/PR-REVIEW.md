---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- cspell:ignore unhashed pdftotext -->

# PR #3217 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3217.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3217-f1 | claude[bot] | Suggestion (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3217-f2 | claude[bot] | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3217-f3 | claude[bot] | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3217-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3217-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3217-f6 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3217-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3217-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3217-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3217-f10 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3217-f11 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3217-f12 | coderabbitai[bot] | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3217-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3217-f14 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3217-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3217-f16 | coderabbitai[bot] | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3217-f17 | coderabbitai[bot] | Minor (inferred) | correctness | RE_RAISE_OF:F10 | FIXED | RESOLVED |
| F18 | review-finding:pr-3217-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3217-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3217-f20 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3217-f21 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3217-f22 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3217-f23 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3217-f24 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The NIST dates may be misread: only 112-bit sets deprecated after 2030

- PR number: 3217
- Source review ID: 6280183523
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872608024
- Concern: The reviewer said that in NIST IR 8547 only 112-bit parameter sets such as RSA-2048 are deprecated after 2030, that P-256, Ed25519 and X25519 are only disallowed after 2035, and asked to recheck tables 2 and 4 before the wording reaches operator documents. It also said finding 07 gives a third version of the dates.
- Solution: Rechecked. The dates in the draft match the October 2026 edition, so they were kept. Finding 06 now quotes the table by parameter set, so a reader does not have to trust the summary. The sentence in finding 07 now says it is about symmetric strength (changed in the commit `docs(issues): cite the real query parameter fallback in finding 07`).
- Current-tree verification: Extracted the text of the PDF at the S1 URL with `pdftotext -layout`. Table 2: ECDSA `≥ 112 bits`, EdDSA `≥ 128 bits`, RSA `≥ 112 bits`, each with `Deprecated after 2030` and `Disallowed after 2035`. Table 4 gives the same two dates for the three key-establishment rows. Section 4.1.3 says the symmetric standards at the 112-bit security level will be disallowed in 2030.
- Resolution reference: docs(issues): quote the transition dates of NIST IR 8547 by parameter set in finding 06
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872846383

### F2 - Finding 07 cites a comment line, not the query parameter fallback

- PR number: 3217
- Source review ID: 6280183523
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872608038
- Concern: The citation `auth.rs:114` points at a comment inside `extract_bearer_token_from_header`; the fallback is in the `auth` middleware function.
- Solution: The citation now names the read of `params.token` at line 88 and the `(None, Some(token_from_get_param))` arm at line 95.
- Current-tree verification: `sed -n 80,100p packages/axum-rest-api-server/src/v1/middlewares/auth.rs` shows both lines; lines 113-114 are the comment.
- Resolution reference: docs(issues): cite the real query parameter fallback in finding 07
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872846898

### F3 - The dictionary gains an unused word

- PR number: 3217
- Source review ID: 6280183523
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872608055
- Concern: `unhashed` was added to `project-words.txt` but no file uses it.
- Solution: Removed the word.
- Current-tree verification: `grep -c unhashed project-words.txt` prints 0, and `grep -rni unhashed docs --exclude-dir=pr-3217-review` finds nothing. The word appears only in this audit record, which carries a file-local spelling exception for it. `linter cspell` passes.
- Resolution reference: chore(spelling): drop the unused word unhashed from the project dictionary
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872847427

### F4 - The inventory calls finding 07 documentation only

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627836
- Concern: Finding 07 also removes the token from the URL before the release, so `documentation only` hides a breaking change.
- Solution: The inventory row and the paragraph under it now name both parts.
- Current-tree verification: Read row 9 of the inventory table and the `REST API token comparison` section in `docs/issues/drafts/cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md`.
- Resolution reference: docs(issues): say in the inventory that finding 07 also removes the token from the URL
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872847815

### F5 - The summary says TLS is the only quantum-vulnerable part

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627855
- Concern: For MySQL without TLS, `sqlx-mysql` 0.8.6 encrypts the password with RSA for `sha256_password` and for the full authentication of `caching_sha2_password`. That path is outside TLS.
- Solution: The EPIC summary now names this path, and finding 05 describes it with the source lines and says that finding 01 removes the exposure when the mode requires TLS.
- Current-tree verification: Read `sqlx-mysql-0.8.6/src/connection/auth.rs` in the cargo registry: `encrypt_rsa` is called at lines 29 and 54, and returns the clear password when `stream.is_tls` (lines 140-143).
- Resolution reference: docs(issues): record the MySQL RSA path, the verification policy and the release criterion in the audit EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872848314

### F6 - The draft has no verification policy

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627868
- Concern: The draft has no automatic or manual verification, evidence tracking or implementation completion review, which issue and EPIC specs must include.
- Solution: Partly applied. The draft plans no implementation on purpose (the maintainer asked for a list of findings only), so it has nothing to verify. The Subissues section now says that each subissue spec follows the issue template in full, with those four parts.
- Current-tree verification: Read the `Subissues` section of `docs/issues/drafts/cryptography-audit-and-post-quantum-readiness/EPIC.md`.
- Resolution reference: docs(issues): record the MySQL RSA path, the verification policy and the release criterion in the audit EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872848785

### F7 - AC1 lets the pre-release changes be skipped

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627879
- Concern: AC1 accepts the watch list or a decision not to act, so the EPIC could pass without the changes the release plan requires.
- Solution: Added AC2: the changes the release plan puts before the release are done before it, and the watch list or a decision not to act does not satisfy it.
- Current-tree verification: Read the `Acceptance Criteria` section of `docs/issues/drafts/cryptography-audit-and-post-quantum-readiness/EPIC.md`.
- Resolution reference: docs(issues): record the MySQL RSA path, the verification policy and the release criterion in the audit EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872849256

### F8 - The reverse proxy statement ignores the proxy-to-tracker connection

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627894
- Concern: If the proxy connects to a tracker listener that has `tls_config`, the tracker's minimum version applies to that connection too.
- Solution: Finding 03 now distinguishes the two connections and says which one is affected.
- Current-tree verification: Read the paragraph after `Why keep the option` in finding 03.
- Resolution reference: docs(issues): distinguish the two connections of a reverse proxy in finding 03
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872849796

### F9 - Moving sqlx to rustls changes the trust store

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627902
- Concern: Finding 01 says that without `ca_cert_path` the system trust store is used, but the `tls-rustls-aws-lc-rs` feature of `sqlx` 0.8.6 loads bundled WebPKI roots.
- Solution: Finding 04 records the change and the choice its issue must make. Finding 01 now says that the system store applies to the current `native-tls` backend.
- Current-tree verification: Read `sqlx-core-0.8.6/Cargo.toml` in the cargo registry: `_tls-rustls-aws-lc-rs` lists `webpki-roots`; only `_tls-rustls-ring-native-roots` lists `rustls-native-certs`.
- Resolution reference: docs(issues): record that sqlx on rustls with aws-lc-rs uses bundled roots
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872850288

### F10 - Post-quantum certificates already exist for private hierarchies

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627913
- Concern: AWS Private CA issues ML-DSA certificates and `rustls` supports them with `aws-lc-rs`, so the title and the wait-for-third-parties proposal are too broad.
- Solution: The title no longer says they do not exist. The finding separates private hierarchies, where it cites the AWS announcement and the `rustls` source, from public certificates, which stay on the watch list. It says what was not tested.
- Current-tree verification: A subagent read the AWS announcement (title `AWS Private CA now supports post-quantum digital certificates`, 2025-11-10). `grep -n ML_DSA rustls-0.23.47/src/crypto/aws_lc_rs/sign.rs` finds the three ML-DSA signing schemes (lines 427-429); 0.23.47 is the version in `Cargo.lock`, and this file is identical in 0.23.46. The reviewer's version number 0.23.44 was not checked.
- Resolution reference: docs(issues): separate private and public post-quantum certificates in finding 06
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872850709

### F11 - Finding 08 cites the wrong lines for key generation

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627925
- Concern: The cited range is `ParseKeyError`; `Key::random` is at lines 153-160.
- Solution: The citation now points to `Key::random` at lines 153-160.
- Current-tree verification: `grep -n 'fn random' packages/tracker-core/src/authentication/key/peer_key.rs` gives line 153.
- Resolution reference: docs(issues): cite the key generator and account for supplied keys in finding 08
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872851186

### F12 - A fast hash is not enough for operator-supplied keys

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627942
- Concern: `POST /keys` accepts a supplied key and `Key::new` checks only its length and characters, so a supplied key can have low entropy and be guessed offline against a SHA-256 hash.
- Solution: Finding 08 limits the SHA-256 reasoning to generated keys and lists the options for supplied and existing keys.
- Current-tree verification: Read `Key::new` at `peer_key.rs:131-142`: it checks the length and the characters only.
- Resolution reference: docs(issues): cite the key generator and account for supplied keys in finding 08
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872851598

### F13 - Not every action is referenced by a version tag

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627948
- Concern: `dtolnay/rust-toolchain@stable` is a moving ref, not a version tag.
- Solution: Finding 10 now names both kinds with an example of each.
- Current-tree verification: `grep -n 'uses:' .github/workflows/testing.yaml` shows `dtolnay/rust-toolchain@stable` at line 57 and version tags elsewhere.
- Resolution reference: docs(issues): correct moving refs, provenance and the advisory check in finding 10
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872851964

### F14 - Release images get a default provenance attestation

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627955
- Concern: The release build uses `docker/build-push-action` with `push: true` and no `provenance` input, so the action adds a provenance attestation by default; the finding said none is produced.
- Solution: Finding 10 no longer says that no provenance is produced. It describes the workflow configuration, attributes the default behaviour to the review, and lists the published image as not checked.
- Current-tree verification: `sed -n 286,304p .github/workflows/container.yaml` shows the step with `push: true` and no `provenance`, `sbom` or `attests` input. No published image was inspected.
- Resolution reference: docs(issues): correct moving refs, provenance and the advisory check in finding 10
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872852406

### F15 - An advisory policy alone would not run

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627968
- Concern: The workflow and the pre-commit hook run only `cargo deny check bans`.
- Solution: The idea in finding 10 now includes running the advisories check.
- Current-tree verification: `grep -rn 'cargo deny' .github/workflows contrib/dev-tools/git/hooks` finds only `cargo deny check bans`, in `testing.yaml:162` and `pre-commit.sh:60`.
- Resolution reference: docs(issues): correct moving refs, provenance and the advisory check in finding 10
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872852855

### F16 - The health check response can carry a secret

- PR number: 3217
- Source review ID: 6280208479
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872627975
- Concern: The health report includes each service's `public_url`, which can be an `/announce/{key}` URL, so the claim that the response carries no secrets is wrong.
- Solution: Finding 11 now describes this field in the risk, adds masking as an idea, and lists what was not checked.
- Current-tree verification: `grep -rn public_url packages/axum-health-check-api-server/src` shows the field in `resources.rs:18` and its source in `handlers.rs:46`.
- Resolution reference: docs(issues): record that the health check response can disclose a tracker key
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872853358

### F17 - Finding 06 still says the tracker can do nothing with post-quantum certificates

- PR number: 3217
- Source review ID: 6280498514
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#pullrequestreview-6280498514
- Concern: After the F10 fix, the Problem section still said that the tracker can do nothing about post-quantum signatures in certificates, while the Ideas section says that support has not been tested.
- Solution: The Problem section now states the limitation: whether the tracker can load and serve such a certificate has not been tested.
- Current-tree verification: Read the Problem section of finding 06; the categorical sentence is gone.
- Resolution reference: docs(issues): say that post-quantum certificate support in the tracker is untested in finding 06
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4872978904

### F18 - The verification of F3 matches the audit record itself

- PR number: 3217
- Source review ID: 6280815415
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873113844
- Concern: The recorded command searches `docs` for the removed word, and this audit record now contains it, so the command no longer finds nothing.
- Solution: The verification of F3 checks the dictionary directly and excludes this audit record from the search of `docs`.
- Current-tree verification: Ran both commands of the corrected entry: the count in `project-words.txt` is 0 and the search with the exclusion prints nothing.
- Resolution reference: docs(pr-reviews): correct two verification entries in the PR #3217 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873200766

### F19 - The audit cites rustls 0.23.46 but the lock file has 0.23.47

- PR number: 3217
- Source review ID: 6280815415
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873113862
- Concern: `Cargo.lock` locks `rustls` 0.23.47, so the source inspection recorded for F10 did not verify the version the tracker uses.
- Solution: The inventory was made on a commit that locked 0.23.46; `develop` updated afterwards. The inventory now records the newer version and that the cited files are unchanged, finding 06 names 0.23.47, and the verification of F10 cites 0.23.47. The source list keeps the 0.23.46 documentation links, which are the pages that were read.
- Current-tree verification: `grep -A1 'name = "rustls"' Cargo.lock` shows 0.23.47. `diff -rq` of the two `src` trees in the local cargo registry lists nine files, none of them the three the draft cites; `cmp` on `src/server/hs.rs` and `diff` on the two `aws_lc_rs` files print nothing.
- Resolution reference: docs(issues): record that the lock file now has rustls 0.23.47 and the cited sources are unchanged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873201206

### F20 - The decision to publish the findings is recorded only for finding 01

- PR number: 3217
- Source review ID: 6281266178
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873480027
- Concern: The draft records the maintainer's decision to handle finding 01 in public; for the other ten it gives only the author's judgement, while `SECURITY.md` asks that vulnerabilities not be reported in public.
- Solution: The EPIC has a Publication paragraph that records what the maintainer said, for which finding, and that the author applied the criterion to the rest. It says that an explicit confirmation for the whole set is still to be recorded; the maintainer was asked for it.
- Current-tree verification: Read the `Release Plan` section of the EPIC.
- Resolution reference: docs(issues): record where the maintainer's decisions were given and the publication criterion
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873563212

### F21 - Finding 01 describes the remediation document's scope in terms the document does not use

- PR number: 3217
- Source review ID: 6281266178
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873480047
- Concern: `docs/security/vulnerability-remediation.md` scopes the confidential process to a vulnerability received through the coordinated-disclosure channel when the finding is not already public; the finding gave it another scope.
- Solution: Finding 01 attributes the criterion to the maintainer and quotes the document's own scope.
- Current-tree verification: `sed -n 12,15p docs/security/vulnerability-remediation.md` shows the scope sentence that the finding now repeats.
- Resolution reference: docs(issues): attribute the confidentiality criterion to the maintainer in finding 01
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873563690

### F22 - Two versions in the inventory's column are older than the lock file

- PR number: 3217
- Source review ID: 6281266178
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873480057
- Concern: `Cargo.lock` has `rand` 0.10.5 and `rustls` 0.23.47, and the column reads as current.
- Solution: The column header names the inventory's commit, and the header notes record both newer versions.
- Current-tree verification: `grep -A1 'name = "rand"' Cargo.lock` shows 0.10.5 for the 0.10 line. Read the header notes and the table header of the inventory.
- Resolution reference: docs(issues): mark the inventory's versions as those of its commit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873564156

### F23 - The recorded decisions have a date but no source

- PR number: 3217
- Source review ID: 6281266178
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873480064
- Concern: The decisions attributed to the maintainer carry a date but no link or channel.
- Solution: The Release Plan section names the source once for all of them: the working session of 2026-12-10, which has no public URL, so the draft is their first durable record.
- Current-tree verification: Read the `Release Plan` section of the EPIC.
- Resolution reference: docs(issues): record where the maintainer's decisions were given and the publication criterion
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#discussion_r4873564629

### F24 - The pull request description no longer matches the branch

- PR number: 3217
- Source review ID: 6281266178
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3217#pullrequestreview-6281266178
- Concern: The description counts 14 new words, states the release plan as it was before three decisions, and does not list the audit record.
- Solution: Edited the description: 13 words, the audit record listed, and the release plan as the EPIC has it.
- Current-tree verification: Read the description returned by the GitHub API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3217#issuecomment-7588658936
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3217#issuecomment-7588658936

## Processing Log

- 2026-12-10 13:09 UTC - Started audit. Two reviews hold findings: 6280183523 by `claude[bot]`, which the
  maintainer requested with a comment on the pull request, and 6280208479 by `coderabbitai[bot]`.
  The first review by `claude[bot]`, 6279750018, only says that automated review is disabled for
  a pull request from a fork; it holds no finding.
- 2026-12-10 13:09 UTC - Verified the 16 findings against the current tree and the dependency sources, and
  committed the fixes. Thread state is recorded as `RESOLVED` ahead of the replies; the reply
  URLs are filled in after the push.
- 2026-12-10 13:15 UTC - Pushed the fixes, replied on the 16 threads, recorded the reply URLs and resolved
  the threads. The validation script reports 16 rows and no failure.
- 2026-12-10 13:24 UTC - `coderabbitai[bot]` answered six threads (reviews 6280498514, 6280500381,
  6280500513, 6280502724, 6280505067 and 6280511818). One holds a new concern, recorded as F17.
  The other five accept the fixes and ask for the audit validation or a documentation check;
  both had already run, so they hold no finding. The F10 thread was already resolved when the
  follow-up arrived; the reply for F17 is posted on it.
- 2026-12-10 13:41 UTC - Second round: review 6280815415 by `coderabbitai[bot]` holds two findings on this
  record, F18 and F19. Correction: the `Current-tree verification` fields of F3 and F10 were
  rewritten in place. F3 had cited a search of `docs` that this record itself matches, and F10
  had cited `rustls` 0.23.46 as the locked version. Review 6280643811 and comment 4872971846 by
  the same reviewer accept the F12 fix and hold no finding.
- 2026-12-10 14:07 UTC - Third round: review 6281266178 by `da2ce7` approves the head and holds five
  findings, F20 to F24. Comment 4873233241 by `coderabbitai[bot]` accepts the F19 fix and holds
  no finding.
- 2026-12-11 07:54 UTC - The maintainer confirmed in the author's working session that all eleven findings
  are handled in public. The EPIC records it in the commit `docs(issues): record the
  maintainer's confirmation that all findings are public`, which closes the point F20 left
  open. Review 6281713370 by `da2ce7` approved the previous head and holds no finding.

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
