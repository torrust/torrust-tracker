---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 3286
spec-path: docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
epic-owner: null
last-updated-utc: "2027-01-02 13:13"
semantic-links:
  skill-links:
    - create-issue
    - add-rust-dependency
    - handle-secrets
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/add-rust-dependency/SKILL.md
    - .claude/skills/handle-secrets/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md
    - docs/security/README.md
    - docs/adrs/20270102085430_use_blake3_for_project_defined_cryptographic_hashing.md
---

<!-- skill-link: create-issue -->

# EPIC #3286 - Audit the tracker's cryptography and prepare it for post-quantum migration

> **Stage: preliminary inventory.** This EPIC lists the problems found and some ideas to solve
> them. It does not plan the work yet. It deviates from the EPIC template on purpose: there are
> no phases or detailed acceptance criteria, and no subissues are planned in advance. Each finding
> becomes an issue with its own spec when work on it starts; [Subissues](#subissues) lists those filed.

## Goal

Know every place where the tracker uses cryptography, decide for each one what to do, and do the
part that is ours to do.

## Why This Is Needed

On 2026-12-02 the NSA published a cybersecurity advisory that tells organizations to push
toward post-quantum cryptography now, with interim steps before the full transition (S3). The
advisory is addressed to organizations in general; only its algorithm list, CNSA 2.0, is the
guidance specific to national security systems. On 2026-12-03 NIST published a
statement that refers to recent reports from Anthropic and the NSA. It says that organizations
should "aggressively accelerate" their planned transition to post-quantum cryptography, that
NIST is assessing how long the quantum-vulnerable standards stay adequate, and that it will
soon release a revised and more aggressive deprecation timeline (S2). The statement names no
affected algorithm. The current official dates deprecate RSA, ECDSA, EdDSA and elliptic-curve
Diffie-Hellman after 2030 and disallow them after 2035 (S1).

The tracker is not a national security system, but it is a network server that operators run for
years. The first step every agency recommends is the same: an inventory of where cryptography is
used (S1, S3, S6). The tracker had none.

The advisory (S3) orders six actions, quick and wide-reaching ones first. Those that apply to the
tracker match findings of this EPIC:

- Action 1, inventory where cryptography is used and which algorithms each system uses: the
  [inventory](cryptography-inventory.md).
- Action 2, move TLS servers to TLS 1.3, enable post-quantum settings where available, configure a hybrid
  key exchange according to RFC 10024, remove weaker curves and deprecated Diffie-Hellman
  groups, and keep TLS 1.2 only where TLS 1.3 is not possible:
  [finding 03](findings/03-minimum-tls-version-not-decided.md) and
  [finding 02](findings/02-tls-provider-implicit-and-hybrid-not-preferred.md). No finding
  removes curves or groups yet; finding 02 records it as an open point.
- Action 3, root certificates of RSA 3072 bits or P-384, with 2048 bits only for legacy support:
  [finding 06](findings/06-documentation-recommends-rsa-2048-certificates.md).
- Action 5, after an upgrade use only the approved profile and do not leave classical defaults in place.
  The advisory does not define the approved profile beyond its appendix, which lists CNSA 2.0
  and, as an interim choice, CNSA 1.0. If it means CNSA 2.0, the hybrid group of finding 02 does
  not meet it either. The action also goes further than finding 02, which prefers the hybrid
  group but keeps the classical groups as a fallback for clients that do not support it. Keeping
  that fallback is the author's proposal, not a decision: a public tracker serves clients it does
  not control. The maintainer decides it when the specification for finding 02 is written.

The rest of the advisory is not listed above. Action 3 is mainly about standing up post-quantum
certificate authorities, and action 6 about isolating and monitoring systems that cannot be
upgraded: both are for the organizations that run infrastructure, not for the tracker's code.
Action 4, reissuing certificates, is finding 06; re-signing software does not apply yet, because
the tracker signs nothing ([finding 10](findings/10-build-and-release-supply-chain.md)). The
software updates of action 5 are, for the tracker, keeping `rustls` and `aws-lc-rs` current
(see the [Watch List](#watch-list)).

Its appendix restates the CNSA 2.0 parameters (ML-KEM-1024, ML-DSA-87, AES-256, SHA-384), which
this EPIC leaves out of scope (see [Out of Scope](#out-of-scope)). The advisory does not say which
algorithms the undisclosed research affects.

## What Was Found

The full list of places is in [cryptography-inventory.md](cryptography-inventory.md), made on
2026-12-09 at commit `5664eb176`. In short:

- The tracker has very little cryptography of its own. The quantum-vulnerable parts are TLS,
  which lives in dependencies (`rustls`, `aws-lc-rs`, `sqlx`, OpenSSL), and one path outside
  TLS: the MySQL driver encrypts the password with RSA when the connection has no TLS
  ([finding 05](findings/05-database-authentication-pulls-rsa-and-md5.md)).
- The most urgent problem is not about quantum computers: database connections do not require or
  verify TLS.
- Several other findings are not quantum-related either. They are here because the audit found
  them.

## Findings

One file per finding, in [findings/](findings/). Each file has the problem, where it is in the
code, the risk, ideas for the fix, the evidence, and what was not verified. The priority is the
author's proposal, not a decision.

| #   | Finding                                                                                                                     | Priority | Type of fix                          | Quantum |
| --- | --------------------------------------------------------------------------------------------------------------------------- | -------- | ------------------------------------ | ------- |
| 01  | [Database connections do not require or verify TLS](findings/01-database-tls-not-enforced.md)                               | High     | Our change                           | No      |
| 02  | [TLS provider chosen by accident; hybrid key exchange not preferred](findings/02-tls-provider-implicit-and-hybrid-not-preferred.md) | Medium   | Our change                           | Yes     |
| 03  | [The minimum TLS version is not a decision](findings/03-minimum-tls-version-not-decided.md) (#3357)                         | Medium   | Our change                           | Yes     |
| 04  | [The database driver uses a second TLS library (OpenSSL)](findings/04-database-driver-uses-openssl.md)                      | Low      | Switch a crate feature               | Partly  |
| 05  | [Database authentication pulls the `rsa` and `md-5` crates](findings/05-database-authentication-pulls-rsa-and-md5.md)       | Low      | Research, then wait upstream         | Partly  |
| 06  | [Documentation shows RSA-2048 certificates](findings/06-documentation-recommends-rsa-2048-certificates.md)                  | Low      | Documentation; wait for third parties | Yes     |
| 07  | [REST API token recipe gives 80 bits](findings/07-rest-api-token-recommendations.md)                                        | Low      | Documentation; an API change         | No      |
| 08  | [HTTP tracker authentication keys are stored in plain text](findings/08-http-tracker-keys-stored-in-plain-text.md)          | Medium   | Our change, with a migration         | No      |
| 09  | [UDP connection cookie construction](findings/09-udp-connection-cookie-construction.md)                                     | Low      | Research; maybe no change            | No      |
| 10  | [The build downloads unverified code; releases are not signed](findings/10-build-and-release-supply-chain.md) (#3354, the installer pin) | Medium   | Our change                           | No      |
| 11  | [The health check API has no TLS option](findings/11-health-check-api-has-no-tls.md)                                        | Low      | A decision; maybe no change          | No      |

## Release Plan

Decided by the maintainer on 2026-12-10. The next tracker release is not delayed by this audit.

Source of the decisions: the decisions that this EPIC attributes to the maintainer were given in
the working session between the maintainer and the agent that wrote the draft (Claude Code), on
2026-12-10 unless the text gives another date. That conversation has no public URL, so this file
is the first durable record of them. The maintainer accepted the draft in pull request #3217,
which merged on 2026-12-11. Later corrections go in this file.

Publication: the findings are public on purpose. On 2026-12-10, asked about finding 01, the
maintainer gave this criterion: the tracker code is public, and only vulnerabilities that are
not easy to detect by asking an AI model to analyse the code are kept confidential. He gave it
for finding 01. The author applied the same criterion to the other ten findings, because all of
them come from reading the public code and the public sources of its dependencies. The
maintainer then asked for this draft to be opened as a public pull request. On 2026-12-11 the
maintainer confirmed it for the whole set, in the same working session: all eleven findings
are handled in public.

- **Before the release:** findings 01, 03 and the API change of finding 07. Each one breaks
  something, and a major version is where a breaking change belongs:
  - Finding 01 adds a mandatory configuration field, which cannot wait for a minor schema
    version.
  - Finding 03 makes TLS 1.3 the default minimum, which changes behaviour for clients.
  - Finding 07 removes the admin token from the URL of the REST API.
- **After the release** (the maintainer names tracker 4.1.0 and configuration schema 3.1.0):
  the other findings, in the order decided then. None of them was judged critical: each needs a
  precondition (a position on the network path, read access to the database, a compromised
  third-party repository, or a future quantum computer), and none can be exploited remotely
  against a default installation. This judgement is the author's, from reading the code.
- **Also before the release** (maintainer, 2026-12-10), because both are small:
  - A short security section in the documentation, which says what is secure, what is not, and
    how to set the tracker up.
  - Pinning the installer that the container build downloads (part of
    [finding 10](findings/10-build-and-release-supply-chain.md)), which protects the release
    image itself.

## Scope

### In Scope

- The findings above.
- When the work is planned: a maintained cryptography inventory in `docs/security/`, and an ADR
  that says how the tracker chooses and replaces cryptographic algorithms. The usual name for
  that ability is cryptographic agility: replacing an algorithm without redesigning the system.
  The tracker follows NIST and IETF recommendations by choice where they fit.
  For new cryptographic hashes whose algorithm the tracker chooses, the default is
  [BLAKE3](../../../adrs/20270102085430_use_blake3_for_project_defined_cryptographic_hashing.md), which is
  not a standard of either body. Protocols and external formats still determine their
  own hashes.

### Out of Scope

- The info-hash algorithm. SHA-1 is fixed by BitTorrent v1 (S15). Support for BitTorrent v2
  (S16) is a feature of its own.
- The 64-bit size of the UDP connection ID. BEP 15 fixes it (S14).
- Compliance with CNSA 2.0 or FIPS 140 (confirmed by the maintainer, 2026-12-10). What they
  are, from the author's knowledge and not checked against the primary documents for this draft. The NSA advisory (S3) confirms the first point:
  - CNSA 2.0 is the list of algorithms the NSA requires for United States national security
    systems (military and classified networks). It accepts only the strongest parameter sets,
    so the hybrid group of finding 02 (`X25519MLKEM768`) does not meet it. S3 calls CNSA 2.0
    the post-quantum suite approved for national security systems, and its appendix lists
    ML-KEM-1024 for key establishment. "Military and classified networks" is the author's
    gloss.
  - FIPS 140 is the NIST standard for certifying a cryptographic library, not an algorithm.
    United States federal agencies must use certified libraries. Meeting it would mean building
    the tracker against the certified build of `aws-lc`.
  - An operator who needs either profile can ask for it later.
- Other Torrust repositories (index, deployer, demo). Each one needs its own inventory, done from
  its own checkout.
- Writing or vendoring cryptographic code. The tracker only configures audited libraries.

## Subissues

- Finding 01: [issue #3356](https://github.com/torrust/torrust-tracker/issues/3356),
  [specification](../../closed/3356-3286-database-tls-mode/ISSUE.md). Done: merged in PR #3393 on 2026-12-30.
- Finding 03: [issue #3357](https://github.com/torrust/torrust-tracker/issues/3357),
  [specification](../../closed/3357-3286-tls-1-3-default-minimum-version/ISSUE.md). Done: merged in PR #3396 on 2026-12-30.
- Finding 10, the installer pin: [issue #3354](https://github.com/torrust/torrust-tracker/issues/3354),
  [specification](../../closed/3354-3286-pin-cargo-binstall-in-container-build/ISSUE.md). Done.
- The security section of the [Release Plan](#release-plan), done:
  [issue #3353](https://github.com/torrust/torrust-tracker/issues/3353),
  [specification](../../closed/3353-3286-security-guide-for-operators/ISSUE.md).

A subissue, with its GitHub issue and its spec, is created when work on a
finding starts. The finding file is the input for that spec. On 2026-12-14 the specs for finding
01, finding 03, the installer pin of finding 10 and the security section in the documentation
are being drafted. The API change of finding 07 is planned as a subissue of EPIC #2993; that
subissue is not filed yet.

Each subissue spec follows the issue template in full when it is written: automatic
verification, manual verification, evidence tracking and an implementation completion review.
This EPIC has none of them because it plans no implementation.

## Sources

The findings cite these sources by ID. "Read" says how the source reached this draft, so a
reviewer knows how much to trust each line.

| ID  | Source                                                                                                                                                                                                                             | Read                                                         |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| S1  | [NIST IR 8547, Transition to Post-Quantum Cryptography Standards](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf), October 2026                                                                                        | PDF text, relevant sections, by a subagent                   |
| S2  | [NIST statement on implications of recent research on cryptographic security](https://www.nist.gov/pqc/nist-statement-implications-recent-research-cryptographic-security), 2026-12-03                                             | Page, as a summary; re-read on 2026-12-10 by a subagent |
| S3  | [NSA press release, 2026-12-02](https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/) and [NSA Cybersecurity Advisory PP-26-4956, Immediate Actions to Push Toward Post-Quantum](https://media.defense.gov/2026/Dec/01/2004039413/-1/-1/0/CSA_Immediate_Actions_Push_Toward_PQC.PDF), December 2026, version 1.0 | Read on 2026-12-22, all seven pages, from the PDF opened in a browser (automated fetches were refused). The press release was not read |
| S4  | [RFC 10024, Post-Quantum Traditional Hybrid Key Agreement Mechanisms for TLS 1.3](https://www.rfc-editor.org/info/rfc10024), August 2026                                                                                           | Page, abstract by the author, body by a subagent             |
| S5  | [NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard](https://csrc.nist.gov/pubs/fips/203/final), 2024-08-13                                                                                                  | Publication page and abstract                                |
| S6  | [CISA, NSA and NIST factsheet, Quantum-Readiness: Migration to Post-Quantum Cryptography](https://www.cisa.gov/resources-tools/resources/quantum-readiness-migration-post-quantum-cryptography), 2023-08-21                        | Page; the linked PDF was not read                            |
| S7  | [`rustls` 0.23.46 documentation, crate features](https://docs.rs/rustls/0.23.46/rustls/)                                                                                                                                           | Page, and the crate source                                   |
| S8  | [`rustls` 0.23.46, `CryptoProvider`](https://docs.rs/rustls/0.23.46/rustls/crypto/struct.CryptoProvider.html)                                                                                                                      | Page, and the crate source                                   |
| S9  | [`sqlx` 0.8.6, `MySqlSslMode`](https://docs.rs/sqlx/0.8.6/sqlx/mysql/enum.MySqlSslMode.html)                                                                                                                                       | Page                                                         |
| S10 | [`sqlx` 0.8.6, `PgSslMode`](https://docs.rs/sqlx/0.8.6/sqlx/postgres/enum.PgSslMode.html)                                                                                                                                          | Page                                                         |
| S11 | [`sqlx` 0.8.6 feature flags](https://docs.rs/crate/sqlx/0.8.6/features)                                                                                                                                                            | Page                                                         |
| S12 | [PostgreSQL documentation, SSL Support](https://www.postgresql.org/docs/current/libpq-ssl.html)                                                                                                                                    | Page                                                         |
| S13 | [RUSTSEC-2023-0071, `rsa`: Marvin Attack](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)                                                                                                                                   | Page                                                         |
| S14 | [BEP 15, UDP Tracker Protocol for BitTorrent](https://www.bittorrent.org/beps/bep_0015.html)                                                                                                                                       | Page                                                         |
| S15 | [BEP 3, The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)                                                                                                                                      | Page                                                         |
| S16 | [BEP 52, The BitTorrent Protocol Specification v2](https://www.bittorrent.org/beps/bep_0052.html)                                                                                                                                  | Page                                                         |
| S17 | [Rust standard library, `DefaultHasher`](https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html)                                                                                                                             | Page                                                         |
| S18 | [OWASP Session Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)                                                                                                         | First half of the page                                       |
| S19 | [GitHub Docs, secure use reference for GitHub Actions](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions)                                                       | Page                                                         |
| S20 | [Docker Docs, building best practices](https://docs.docker.com/build/building/best-practices/)                                                                                                                                     | Page                                                         |
| S21 | [SLSA 1.0, security levels](https://slsa.dev/spec/v1.0/levels)                                                                                                                                                                     | Page. It is retired; version 1.2 is current and was not read |
| S26 | [NIST SP 800-207, Zero Trust Architecture](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-207.pdf), August 2020 | PDF text, section 2.1 |

Background reading. These started the work and are not used as authority, except where a
finding says so:

| ID  | Source                                                                                                                                                 | Read                |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- |
| S22 | [a16z Frontier, What to make of the panic over AI and cryptography](https://a16zfrontier.substack.com/p/patch-the-planet), 2026-12-05                  | Page, by a subagent |
| S23 | [Sylvain Kerkour, Cryptographic Right Answers: Post-Quantum Edition](https://kerkour.com/post-quantum-cryptography-recommendations-rust), 2026-04-22   | Page                |
| S24 | [DigitalOcean, How DigitalOcean is Preparing for Post-Quantum Cryptography](https://www.digitalocean.com/blog/post-quantum-cryptography-at-digitalocean), updated 2026-12-03 | Page, by a subagent |
| S25 | [VALR, Quantum Computing, AI, and Digital Security](https://blog.valr.com/blog/quantum-ai-crypto-security), December 2026                              | Page, by a subagent |

## Watch List

Items the tracker cannot solve by itself.

| Item                                    | What we wait for                                                                 | What we do meanwhile                                   |
| --------------------------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------ |
| Post-quantum TLS certificates           | Certificate authorities that issue ML-DSA certificates, and `rustls` support     | Recommend no post-quantum key type yet (finding 06)    |
| NIST revised deprecation timeline       | The publication NIST announced on 2026-12-03                                     | Use the IR 8547 dates: deprecated 2030, disallowed 2035 |
| Guidance for post-quantum TLS           | The next revision of NIST SP 800-52                                              | Follow RFC 10024 (`X25519MLKEM768`)                    |
| `rustls` and `aws-lc-rs` releases       | Changes to default groups, new hybrid groups, security fixes                     | The dependency updater keeps them current              |
| `sqlx` TLS and authentication           | Post-quantum key exchange through its TLS backends; fixes in `rsa`               | Findings 04 and 05                                     |
| BitTorrent v2 info-hash (SHA-256)       | A decision to support BEP 52                                                     | Nothing; SHA-1 here is an identifier fixed by BEP 3    |
| Findings behind the NSA advisory        | Publication of which algorithms are affected                                     | Re-read the inventory when they are published          |

## Open Questions

Questions about one finding are in its file. These are about the EPIC as a whole:

1. **Answered (maintainer, 2026-12-10).** Do the findings that are not quantum-related stay in
   this EPIC? Yes. The exception is the API change of finding 07, which becomes a subissue of
   EPIC #2993.
2. **Answered (maintainer, 2026-12-10).** Are CNSA 2.0 and FIPS 140 out of scope? Yes. See
   [Out of Scope](#out-of-scope) for what they are.
3. **Open (asked 2026-12-22).** Does the wider audience of the NSA advisory change the
   [Release Plan](#release-plan)? The plan of 2026-12-10 leaves the hybrid key exchange of
   finding 02 until after the release. When it was decided, this file described the advisory as
   addressed to owners of national security systems. The plan's reason, that an attack needs a
   precondition such as a future quantum computer, does not depend on the audience. The
   maintainer decides whether the plan stays.

## Progress Tracking

### Workflow Checkpoints

- [x] Preliminary inventory and findings drafted in `docs/issues/drafts/`
- [x] Draft accepted by the maintainer and merged (pull request #3217)
- [x] GitHub epic issue created and issue number added to this spec (#3286)
- [ ] Subissues created as work starts on each finding

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

- 2026-12-09 17:49 UTC - Claude Code (Claude Fable 5.2) - Drafted the EPIC from a preliminary
  inventory at commit `5664eb176`. The code search was done by a subagent (Claude Haiku 5.5); the
  TLS provider, the cookie cipher, the database URL and the container build were checked by hand.
  Nothing was tested at runtime. - [cryptography-inventory.md](cryptography-inventory.md)
- 2026-12-09 17:55 UTC - Claude Code (Claude Fable 5.2) - Added the decisions table with the
  evidence for each decision and the list of sources with how each was read. Nineteen links were
  fetched and checked against the claim they support; claims the pages did not support were
  reworded or marked as missing evidence. - [Sources](#sources)
- 2026-12-10 09:23 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answer to open
  question 2: the database TLS gap is handled in public, as hardening. -
  [finding 01](findings/01-database-tls-not-enforced.md)
- 2026-12-10 11:55 UTC - Claude Code (Claude Fable 5.2) - Restructured the draft at the
  maintainer's request: the EPIC is now a short list of findings, each finding has its own file
  with its ideas and evidence, and the subissues, phases and detailed acceptance criteria were
  removed until the work is planned. Added source S26. - [Findings](#findings)
- 2026-12-10 12:09 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision for
  finding 01: the database TLS mode is mandatory, with no default. -
  [finding 01](findings/01-database-tls-not-enforced.md)
- 2026-12-10 12:11 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision for
  finding 01: the change goes into configuration schema 3.0.0, before the next major tracker
  release. - [finding 01](findings/01-database-tls-not-enforced.md)
- 2026-12-10 12:18 UTC - Claude Code (Claude Fable 5.2) - Recorded the release plan: finding 01
  goes before the release, the other findings after it. - [Release Plan](#release-plan)
- 2026-12-10 12:28 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision for
  finding 03: TLS 1.3 is the default minimum, with an option to allow TLS 1.2, before the
  release. - [finding 03](findings/03-minimum-tls-version-not-decided.md)
- 2026-12-10 12:35 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision for
  finding 07: the REST API stops accepting the token in the URL, before the release. -
  [finding 07](findings/07-rest-api-token-recommendations.md)
- 2026-12-10 12:39 UTC - Claude Code (Claude Fable 5.2) - Recorded more answers of the maintainer: the
  findings that are not quantum-related stay in the EPIC, and the security documentation
  section and the installer pin of finding 10 go before the release. Explained CNSA 2.0 and
  FIPS 140. - [Release Plan](#release-plan)
- 2026-12-10 12:42 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's confirmation that
  CNSA 2.0 and FIPS 140 are out of scope. - [Out of Scope](#out-of-scope)
- 2026-12-10 13:01 UTC - Claude Code (Claude Fable 5.2) - Applied the findings of the reviews of pull
  request #3217 (CodeRabbit and Claude). The audit record is
  `docs/pr-reviews/pr-3217-review/PR-REVIEW.md`. - [Findings](#findings)
- 2026-12-10 13:17 UTC - Claude Code (Claude Fable 5.2) - Re-read the NIST statement (S2) and corrected
  "Why This Is Needed" to say what it says: the recent reports come from Anthropic and the NSA,
  and no algorithm is named. Named cryptographic agility as the subject of the planned policy
  ADR. - [Why This Is Needed](#why-this-is-needed)
- 2026-12-10 14:02 UTC - Claude Code (Claude Fable 5.2) - Applied the review by `da2ce7` of pull request
  #3217: recorded where the maintainer's decisions were given and the publication criterion,
  attributed that criterion to the maintainer in finding 01, and marked the inventory's versions
  as those of its commit. - [Release Plan](#release-plan)
- 2026-12-11 07:54 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's confirmation that all
  eleven findings are handled in public. - [Release Plan](#release-plan)
- 2026-12-14 20:06 UTC - Claude Code (Opus 5.5) - Created the GitHub issue #3286 at the maintainer's request
  and moved the spec from `docs/issues/drafts/` to `docs/issues/open/`. - [Subissues](#subissues)
- 2026-12-17 09:43 UTC - Claude Code (Claude Opus 5.5) - Applied the review by `da2ce7` of pull request #3287.
  Corrections: the maintainer's request of 2026-12-14 to create the GitHub issue was given in the
  same working session as the earlier decisions. The checkpoint "Findings reviewed by the
  maintainer, one at a time" said more than the record shows and was replaced: the maintainer
  decided findings 01, 03, 07 and 10 individually, and kept the others in this EPIC as a group.
  Recorded the planned subissue of finding 07 in the specification of EPIC #2993. -
  [Release Plan](#release-plan)
- 2026-12-22 20:46 UTC - Claude Code (Claude Opus 5.5) - Read the NSA advisory PP-26-4956 (S3)
  at the maintainer's request; it was marked as not read. Correction: the advisory is addressed to
  organizations in general, not only to owners of national security systems. Recorded how its
  actions match findings 02, 03 and 06 and the inventory. - [Why This Is Needed](#why-this-is-needed)
- 2026-12-22 21:25 UTC - Claude Code (Claude Opus 5.5) - Applied the review by `da2ce7` of the previous entry's
  change. Keeping the classical groups is now marked as the author's proposal. Removing weaker
  groups is an open point of finding 02. Finding 06 cites the advisory. The text written while
  the advisory was unread now agrees with it. The actions left out are named. Open question 3
  asks whether the release plan stays. - [Open Questions](#open-questions)
- 2026-12-25 12:58 UTC - Claude Code (Claude Fable 5.2) - Filed the subissue of finding 03, #3357, and linked it from the
  findings table, the subissue list and the finding file. - [Subissues](#subissues)
- 2026-12-25 21:07 UTC - Claude Code (Claude Sonnet 5.6) - Implemented the installer pin of finding 10
  (subissue #3354) and listed it under "Subissues". - [Subissues](#subissues)
- 2026-12-25 21:12 UTC - Claude Code (Claude Fable 5.2) - The security section of the
  [Release Plan](#release-plan) is issue #3353. Its specification was merged with pull request
  #3360, and pull request #3381 adds the page, `docs/security/operator-guide.md`. -
  [specification](../../closed/3353-3286-security-guide-for-operators/ISSUE.md)
- 2026-12-29 12:25 UTC - Claude Code (Claude Opus 5.6) - The installer pin of finding 10 (#3354) merged in pull request
  #3391. Its spec is archived, and finding 10 says what is left. - [Subissues](#subissues)
- 2026-12-30 08:35 UTC - Claude Code (Claude Sonnet 5.6) - Finding 01 is done: PR #3393 merged and
  closed #3356. Archived its specification and updated the operator guide to match. - PR #3393
- 2026-12-30 11:50 UTC - Claude Code (Claude Opus 5.6) - Finding 03 is done: PR #3396 merged and closed #3357. Archived its
  specification and updated the operator guide to match. - PR #3396
- 2027-01-02 13:13 UTC - Correction at the maintainer's request during review of the BLAKE3 ADR.
  Moved the sentence about NIST and IETF recommendations from Out of Scope to In Scope.
  It now says the tracker follows them by choice where they fit. Recorded BLAKE3 as the
  default for new tracker-defined cryptographic hashes. - [Scope](#scope)

## Acceptance Criteria

Detailed criteria are written when the work is planned. The ones that already hold:

- [ ] AC1: Every finding is fixed, on the watch list, or has a recorded decision not to act.
- [ ] AC2: The changes that the [Release Plan](#release-plan) puts before the release are done
      before it. The watch list or a decision not to act does not satisfy this criterion for
      them.

## Risks and Trade-offs

Risks of one finding are in its file. These are general:

- **The inventory is preliminary.** Most of it comes from a text search by a small model, and the
  TLS conclusions come from reading `rustls` source. Nothing was tested at runtime. Each finding
  says what was not verified, and whoever starts work on it re-reads the code first.
- **The post-quantum algorithms are young.** This is why the idea in finding 02 is the hybrid
  group, where the classical algorithm still protects the traffic if ML-KEM fails.
- **The advisory does not name the affected algorithms.** If the undisclosed findings affect classical algorithms
  with classical computers, the hybrid group still protects key exchange, but certificates
  remain exposed and the tracker cannot fix that alone. This is on the watch list.

## References

- Inventory: [cryptography-inventory.md](cryptography-inventory.md)
- Findings: [findings/](findings/)
- Related security analysis: `docs/security/analysis/reports/2026-09-04_rest-api-token-timing.md`
