---
semantic-links:
  skill-links:
    - create-adr
    - handle-secrets
  related-artifacts:
    - docs/adrs/20261007085634_inject_the_udp_connection_cookie_cipher.md
    - docs/adrs/20260727180000_shared_services_across_tracker_instances.md
    - docs/adrs/20270102085430_use_blake3_for_project_defined_cryptographic_hashing.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md
    - docs/security/operator-guide.md
    - packages/configuration/src/v3_0_0/udp_tracker.rs
    - packages/configuration/src/v3_0_0/udp_tracker_server.rs
    - packages/udp-core/src/connection_cookie.rs
    - packages/udp-core/src/crypto/cookie_cipher.rs
    - packages/udp-core/src/container.rs
    - packages/udp-server/src/handlers/mod.rs
---

<!-- skill-link: create-adr -->

<!-- cspell:ignore bigcup blacksquare bmod cdot circ dfrac displaystyle forall frac hookrightarrow lceil leftarrow lfloor mapsto mathbb mathbf mathcal mathrm mathsf mathtt notin oplus pmod qquad rceil rfloor setminus sqcup subseteq widetilde xleftarrow xrightarrow -->

# Define the UDP Connection ID by a Lifetime and a Clock Quantum

## Scope

Root ADR. The decision defines protocol behavior: what a UDP connection ID is, and for how long the
tracker accepts it. It also defines what the shared configuration option `cookie_lifetime`
guarantees and adds an option for the clock quantum, and it changes the `udp-core` cookie API and
the time values that `udp-server` passes to it. The
[placement rule](20260830124000_place_adrs_by_decision_scope.md) asks for a root ADR for each of
these, although most of the code is in one package.

## Description

BEP 15 connection IDs stop a client from announcing or scraping for an address it does not control.
The tracker sends the client a 64-bit value, and the client returns it with every announce and
scrape. The tracker stores nothing about it, so it has to recognize a valid ID from three things:
the 64 bits, the address of the sender and the time.

The code builds this value from the client socket address and the issue time, encrypted with
Blowfish under a random key that is new on every start (see
[Inject the UDP Connection-Cookie Cipher](20261007085634_inject_the_udp_connection_cookie_cipher.md)).
An ID is valid for 120 seconds by default.

This ADR gives the connection ID a formal definition. Two parameters, a minimum lifetime $`L`$ and a
clock quantum $`q`$, determine its behavior, and an operator can set both. Two tiers share them: the
tracker uses the one that is built on a 256-bit-keyed message authentication code (MAC), and the
other one is built on a block cipher. The definition gives the connection ID these properties:

- **A defined lifetime and jitter.** While the parameters do not change, an ID is accepted for at
  least $`L`$ after it is issued. It expires after at most $`(\lceil L / q \rceil + 1)\,q`$, and the
  moment of expiry varies by at most one quantum. With a MAC, an expired ID keeps the small chance
  that a forged one has.
- **Stated forgery bounds.** The probability that a forged ID, or an ID replayed from another
  address, is accepted follows from the parameters. For the MAC that the tracker uses, Section 8.4
  of the specification states it without a proof, and a minimum tag length of 48 bits gives it an
  upper limit. For the block-cipher tier, a theorem bounds it. That bound depends on the lifetime,
  the quantum, the number of requests and the strength of the two primitives.
- **Live reconfiguration.** The lifetime can change while the tracker runs, without a new key. The
  new value applies at once, also to issued IDs whose key the tracker still holds. In the tracker's
  tier, the number of bits that an ID has for the tick limits an increase.
- **One key without rotation.** The MAC that the tracker uses has no birthday bound, so its key does
  not have to rotate, and no limit on the request rate depends on the lifetime. The block-cipher
  tier rotates its keys in bounded epochs. There, the IDs that clients already hold keep their full
  lifetime, provided that rotations keep the required distance.

Finding 09 of the cryptography audit proposed to
[research the construction first](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md#ideas-for-the-fix),
starting with a written threat model, and named a keyed MAC over the address and a time window as an
idea. This ADR records that work for the new construction, and the tracker's tier follows that idea.
Section 5 of the [specification](#specification) has the adversary model and the proofs for the
block-cipher tier, and Section 8.4 has the MAC variants.

## Agreement

The tracker defines its UDP connection ID by the $`(L, q)`$ construction in the
[specification](#specification) below, and it uses the explicit-tick MAC, $`\Pi_{\mathrm{TMAC}}`$
(Section 8.4). The construction replaces the one in `connection_cookie.rs` when it is implemented;
this ADR changes no code.

1. **Two parameters define an ID.** $`L`$ is the guaranteed minimum lifetime and $`q`$ is the clock
   quantum, with $`0 < q \le L`$. An ID is bound to the tick in which it was issued, and it is
   accepted while that tick is at most $`W = \lceil L / q \rceil`$ ticks old. The configuration
   option `cookie_lifetime` is $`L`$. If it changes while the tracker runs, the new value applies at
   once to every ID whose key the tracker still holds, also to those already issued (Proposition 1).
   After a decrease, an ID issued earlier is guaranteed only the new lifetime, counted from the
   moment of issue. An increase can make an expired ID valid again, but not when a key rotation has
   already discarded its key (Section 7.2). The tracker's tier does not rotate its key, so this
   exception concerns only the block-cipher tier.
2. **Time is a count of ticks on a monotonic clock** that starts with the process (Section 2). A
   tick is an integer, and at most $`W + 1`$ ticks are accepted at any moment.
3. **The client address enters through a keyed cryptographic PRF** over a canonical encoding of IP
   address and port (Section 1.3). In $`\Pi_{\mathrm{TMAC}}`$, the PRF is the MAC, and its input is
   the address and the tick. In the block-cipher tier, it computes the tweak (Section 3.1). In every
   tier, this function is keyed BLAKE3, as
   [Use BLAKE3 for Project-Defined Cryptographic Hashing](20270102085430_use_blake3_for_project_defined_cryptographic_hashing.md)
   decides. An IPv4-mapped IPv6 address and its IPv4 address are the same endpoint.
4. **The tracker uses the explicit-tick MAC, $`\Pi_{\mathrm{TMAC}}`$** (Section 8.4). An ID consists
   of the low $`b`$ bits of the tick and a tag of $`64 - b`$ bits. The tag is a truncated,
   256-bit-keyed MAC over the address and the whole tick. The number
   $`b = \lceil \log_2 (W_{\mathrm{key}} + 1) \rceil`$ is set when the tracker starts, and a live
   change of $`L`$ keeps it. Here, $`L_{\mathrm{key}}`$ is the largest lifetime of the listeners
   that share the key at the start, and $`W_{\mathrm{key}} = \lceil L_{\mathrm{key}} / q \rceil`$.
   For every quantum, the tracker verifies an ID with one MAC evaluation, in constant time. One key
   serves all listeners for the life of the process.
5. **The quantum is an operator setting, and its default is one second.** It belongs to the key and
   not to a listener, so all listeners that share the key have the same quantum. Applied to these
   listeners, the specification gives the following rules:
   - The condition $`0 < q \le L`$ has to hold for the lifetime of every listener, so the quantum is
     at most the smallest lifetime.
   - A change of the quantum needs a new key or a restart (Proposition 1). The tracker keeps one key
     for the life of the process, so the tracker needs a restart.
   - The quantum and the largest lifetime together fix the number of tick bits of the tracker's
     tier, and so the length of its tag.
   - The moment of expiry varies by at most one quantum.
6. **The tag has a minimum length of 48 bits, which is a constant and not a setting.** It applies to
   all listeners that share the key. Let $`m`$ be this minimum in bits. For settings with
   $`0 < q \le L`$ for every listener, the service that issues and verifies the IDs exists if and
   only if the tag has at least this length:

   $`\displaystyle \text{the service exists} \iff 64 - b \ge m, \qquad b = \left\lceil \log_2\!\left(W_{\mathrm{key}} + 1\right) \right\rceil, \quad W_{\mathrm{key}} = \left\lceil \frac{L_{\mathrm{key}}}{q} \right\rceil.`$

   Because $`64 - m`$ and $`2^{64 - m} - 1`$ are integers, the logarithm and the rounding can be
   removed step by step. What remains is a condition on the two settings and the constant:

   $`\displaystyle 64 - b \ge m \iff \left\lceil \frac{L_{\mathrm{key}}}{q} \right\rceil \le 2^{64 - m} - 1 \iff L_{\mathrm{key}} \le \left(2^{64 - m} - 1\right) q.`$

   The meaningful values of $`m`$ are the integers from 1 to 63, which are the lengths that a tag
   can have (Section 8.4). An ID always has at least one tick bit, because
   $`W_{\mathrm{key}} \ge 1`$. So $`m = 63`$ admits only $`q = L`$ for every listener, and
   $`m = 64`$ would admit no configuration.

   The package that implements the construction defines the 48 bits as its default, in one named
   constant, and the tracker takes this default. Another value needs a change of the constant and a
   new build. The construction does not require this: the minimum could be a runtime value, and the
   interface of the package may accept one. The tracker does not offer it as configuration, for
   these reasons:

   - Every deployment of a build has the same lower limit for the tag, so the limit can be
     documented and tested as a property of the build.
   - The lifetime and the quantum remain the two settings. They say how long an ID is valid and how
     exactly it expires, and the length of the tag follows from them. An operator has no third value
     to weigh against them.
   - The constant does not exclude a long lifetime. The condition limits only the ratio of the
     largest lifetime to the quantum, so a longer quantum admits a longer lifetime. The quantum
     itself can be as long as the smallest lifetime.

   These rules go with the minimum:

   - The largest lifetime, the quantum and the minimum are checked together at startup, when the
     configuration is read, and again when the service is constructed. Both checks use the same
     constant.
   - A configuration that does not satisfy the condition is refused at startup. The tracker does not
     serve it with a shorter tag. An operator can then choose a shorter lifetime or a longer
     quantum.
   - A live increase of a lifetime stays within the tick bits that were fixed at the construction.
     The length of the tag does not change, so it cannot fall below the minimum.
7. **The block-cipher tier $`\Pi`$ remains specified and available behind the same parameters.** The
   tracker does not use it. It is the Liskov–Rivest–Wagner (LRW) tweakable block cipher over
   Blowfish (Section 3), and its keys rotate in bounded epochs (Section 7). Accepted ticks are
   divided between the current and the previous key at the rotation tick, so a rotation adds one
   accepted `(key, tick)` pair instead of doubling the accepted set. The bucketed MAC,
   $`\Pi_{\mathrm{BMAC}}`$ (Section 8.4), also remains specified.

With the defaults, $`L = 120\text{ s}`$ and $`q = 1\text{ s}`$, an ID lives for more than 120 and at
most 121 seconds. The tick takes $`b = 7`$ bits, so one forged ID is accepted with a probability of
$`2^{-57}`$ (57.0 bits), and the lifetime can be raised to 127 seconds while the tracker runs.
Section 8.5 compares the tiers at this lifetime for this quantum and for one of 60 seconds. The tag
of 57 bits is nine bits longer than the minimum. With the default quantum, the build admits a
largest lifetime of $`2^{16} - 1 = 65{,}535`$ seconds (18 hours, 12 minutes and 15 seconds),
computed from the condition in item 6.

The quantum is a trade-off, so the best value depends on the deployment. A finer quantum makes the
moment of expiry more exact and takes bits from the tag, and a coarser one does the reverse. Section
6 shows this for the block-cipher tier at a lifetime of 120 seconds, and it marks one second as the
balanced value.

The reason for the construction is that lifetime, jitter and forgery resistance are stated
quantities. Each one can be computed from the parameters before a deployment and compared between
parameters. Theorem 1 gives, for fixed parameters, the exact interval in which the block-cipher tier
accepts an ID, and $`\Pi_{\mathrm{TMAC}}`$ accepts it in the same interval, so a test can check it.
After the interval, an ID of the tracker's tier has only the chance of a forged one.

The reason for the tier is that the block-cipher tier couples the request rate to the lifetime. One
key set may process only $`q_{\max}`$ operations, and its rotations have to be at least
$`(W + 1) q`$ apart, so Section 7.1 requires $`R_{\max} \cdot (W + 1) q < q_{\max}`$. The longer the
lifetime, the lower the request rate that one key set can serve, summed over all listeners that
share it. For $`q_{\max} = 2^{26}`$ and $`q = 1\text{ s}`$, the limit is about 554,000 operations
per second at a lifetime of 120 seconds, and about 18,600 at one hour. The explicit-tick MAC has no
birthday bound. It therefore needs no rotation and no limit on the request rate that depends on the
lifetime, and it verifies an ID with one MAC evaluation in constant time.

The costs of the explicit-tick MAC are known and accepted: the tick takes bits from the tag, so the
forgery bound depends on the lifetime; the low bits of the tick are readable in the ID; a live
increase of the lifetime has an upper limit; and the forgery bound is stated without a proof and
rests on the MAC being a PRF (see [Negative](#negative)).

The specification keeps the keyed function abstract and names several functions that can take this
role (Sections 3.1, 8.2 and 8.4). The BLAKE3 decision that item 3 cites selects keyed BLAKE3 for the
tags of the MAC variants and for the tweak of the block-cipher tier. It leaves the lifetime, the
clock quantum and the layout of the ID to this ADR.

This ADR leaves these choices open:

- for the block-cipher tier, the rotation cap $`q_{\max}`$, the maximum epoch duration
  $`T_{\mathrm{rot}}`$ and the rate cap $`R_{\max}`$ (Section 7.1);
- in the block-cipher tier, how listeners that share one key and have different lifetimes share the
  rotation state (see [Relation to Earlier Decisions](#relation-to-earlier-decisions)).

### Relation to Earlier Decisions

- [Inject the UDP Connection-Cookie Cipher](20261007085634_inject_the_udp_connection_cookie_cipher.md)
  stands in its main point: key material is an ordinary value, created from a cryptographically
  secure random number generator, injected into every service that uses it, redacted in `Debug`
  output and wiped on drop. Some of its clauses describe one Blowfish cipher. The block-cipher tier
  would change them, because it uses a pair of keys and rotates it. For the MAC key of the tracker's
  tier, they mean this:
  - The services still create one key, once, for the life of the process, and the key type still has
    no mutation API, because the key does not rotate.
  - The key type owns a MAC key instead of a Blowfish cipher. Its crate-private operations compute
    and compare a tag instead of encrypting and decrypting a block.
  - Its
    [deviation from the secrecy ADR](20261007085634_inject_the_udp_connection_cookie_cipher.md#deviation-from-the-secrecy-adr)
    rests on the type of the Blowfish cipher and the cost of its key schedule. It has to be judged
    again for the BLAKE3 key when the construction is implemented.
- [Shared Services Across Tracker Instances](20260727180000_shared_services_across_tracker_instances.md)
  keeps the cookie lifetime as a setting of each listener, and all UDP listeners of a process share
  one key. The lifetime stays a setting of the listener. The quantum belongs to the key, because the
  number of a tick has a meaning only together with the quantum. The record asks for a global
  setting where a setting affects something that listeners share, so the quantum is one setting for
  all UDP listeners. The number of tick bits belongs to the key too: it follows from the quantum and
  the largest lifetime, and listeners with a shorter lifetime use the same number. All UDP listeners
  therefore have the same tag length, and one minimum applies to it. In the block-cipher tier, the
  operation count of an epoch, the grace period after a rotation and the rate cap belong to the key
  as well. The tracker's tier has none of them.
- [Separate Configuration Value Invariants from Consistency Validation](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md)
  says where the quantum is checked. That it is greater than zero is a rule for one value, so the
  type of the option enforces it. The condition that the quantum is not longer than a lifetime and
  the condition on the tag length relate two options, the quantum and the `cookie_lifetime` of every
  UDP listener, so they are consistency checks. The minimum tag length is a constant and not an
  option, so it needs no value rule in the configuration. The service checks the tag length again at
  its construction, because tests and standalone servers can build it without reading a
  configuration.

### Alternatives Considered

- **Keep the present construction.** Not chosen: the new one adds a guaranteed minimum lifetime, a
  bounded jitter, a bound for forgery and for replay from another address that can be computed from
  the parameters, and changes of the lifetime without a new key.
- **Use the block-cipher tier $`\Pi`$ for the tracker.** Its forgery bound uses all 64 bits of the
  ID and has a proof, and the token layout sets no upper limit for a live increase of the lifetime.
  Not chosen: its key rotation couples the request rate to the lifetime (Section 7.1), and it has
  the constraints of Blowfish that Section 8.1 lists. $`\Pi_{\mathrm{TMAC}}`$ has neither, and for
  the listener with the largest lifetime, its forgery bound is less than one bit weaker.
- **Use the bucketed MAC $`\Pi_{\mathrm{BMAC}}`$ for the tracker.** It has no birthday bound either,
  it spends no bits on the tick, and the lifetime can change to any value from the quantum up. Not
  chosen: it needs one MAC evaluation per accepted tick, up to 121 with the defaults, and
  $`\Pi_{\mathrm{TMAC}}`$ needs one.
- **Specify only the MAC-only tiers.** Not chosen: the $`\Pi`$ tier has a proven bound and a live
  increase without a limit from the token layout, at a verification cost that does not depend on the
  quantum. It stays available for a deployment that needs these properties.
- **Specify only the $`\Pi`$ tier.** Not chosen: a deployment that needs constant-time verification,
  or no birthday bound, needs a variant without a 64-bit block cipher (Sections 8.1 and 8.4). The
  tracker uses such a variant.
- **Use an algebraic universal hash for the address in the $`\Pi`$ tier.** It would satisfy the LRW
  theorem. Not chosen: with a cryptographic PRF, an observed collision reveals the tweak difference
  of that pair of addresses, but neither the key nor the tweak of any other address (Section 5.4).
- **Accept every tick under both keys after a rotation of the $`\Pi`$ tier.** Not chosen: it doubles
  the accepted set and costs one bit of forgery resistance. Dividing the ticks at the rotation tick
  adds one pair (Section 7.3).
- **Offer the minimum tag length as an operator setting.** The construction allows it. Not chosen:
  one value for a build and two settings for an operator are enough (item 6 of the
  [Agreement](#agreement)).
- **Use an ID longer than 64 bits.** Not possible: BEP 15 fixes the size.

### Consequences

#### Positive

- `cookie_lifetime` is a guaranteed minimum: while the tracker runs and the setting is not lowered,
  a client can use an ID for at least the lifetime that was set when the ID was issued.
- The forgery bound can be recomputed for any parameters, and the cost of a finer quantum is known:
  half the quantum costs at most one bit. An operator can weigh a quantum before a deployment, and
  the default needs no configuration.
- The tag of the tracker's tier has at least 48 bits, so one forged ID is accepted with a
  probability of at most $`2^{-48}`$. This holds for every configuration that the tracker serves, in
  every deployment of a build, and a live change of a lifetime does not affect it.
- The lifetime can change while the tracker runs, up to the limit that the tick bits set.
- One key serves all listeners for the life of the process. The tracker needs no rotation, no count
  of operations and no limit on the request rate that depends on the lifetime.
- Verifying an ID costs one MAC evaluation in constant time, whatever the quantum is.
- The wire format does not change: the ID is still an opaque 64-bit value for the client. A
  restart already invalidates every issued ID, so an upgrade needs no migration.
- The text that a client receives for an invalid or expired ID does not change. It is the same
  sentence for every reason
  ([Tell Clients What They Can Act On](20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)).

#### Negative

- EPIC #3286 puts writing cryptographic code out of its scope, and this construction composes
  library primitives in first-party code.
- The tick takes $`b`$ bits of the ID, and only the other $`64 - b`$ bits resist forgery. A longer
  lifetime or a finer quantum therefore weakens the forgery bound, in steps of whole bits. The
  largest lifetime decides for all listeners that share the key: with the default quantum, one
  listener with a lifetime of one hour leaves 52 bits for each of them.
- The bound of the block-cipher tier also depends on the lifetime and the quantum. For the listener
  with the largest lifetime, the tracker's tier loses less than one bit against it: 57.0 bits
  against 57.1 with the defaults (Section 8.5). A listener with a shorter lifetime can lose more,
  because it uses the same number of tick bits.
- An operator can weaken the forgery bound with a finer quantum or a longer lifetime, but only down
  to the minimum tag length of 48 bits. A quantum of one millisecond at a lifetime of 120 seconds
  would leave 47 bits, so it is refused.
- The tracker does not start when the configuration yields a tag below the minimum. All listeners
  share the length of the tag, so the lifetime of one listener can be the cause.
- The minimum tag length cannot be changed by configuration. Another value needs a change of the
  constant and a new build.
- The low $`b`$ bits of the tick are readable in the ID. They show the time since the start of the
  process, modulo $`2^b`$ ticks. The tag covers the whole tick, so an ID with other tick bits is a
  forged ID.
- $`L`$ can grow while the tracker runs only up to $`W \le 2^b - 1`$. A longer lifetime needs more
  tick bits. That is a new token layout, and IDs of the old layout are not valid in it.
- The forgery bound of the tracker's tier is stated in Section 8.4 without a proof, and it rests on
  the MAC being a PRF. The proofs of Section 5 are for the block-cipher tier.
- A change of the quantum needs a new key or a restart, so an operator cannot change it while the
  tracker runs.
- A decrease of `cookie_lifetime` while the tracker runs also shortens the life of the IDs that
  clients already hold. An ID that is too old for the new value expires at once, and its client has
  to connect again.
- A `cookie_lifetime` shorter than the quantum is not a valid configuration. A lifetime of less than
  one second therefore needs a quantum below the default, and one of more than 65,535 seconds needs
  a quantum above it. Listeners whose largest lifetime is more than 65,535 times their smallest one
  cannot share a key, because no quantum suits them all.
- Ticks of a monotonic clock have a meaning only inside one process. Several processes that share
  keys need synchronized ticks and a skew tolerance (Section 8.3).
- The package that implements the construction needs a BLAKE3 crate as a new direct dependency. The
  BLAKE3 decision leaves the choice of the crate and its features to the implementation.
- The signatures of `make` and `check`, the variants of `ConnectionCookieError` and the time values
  that `udp-server` passes change, with their tests and benchmarks. The construction of the shared
  services can fail, so its signature changes too.
- The $`\Pi`$ tier has constraints that do not fall on the tracker while it uses the explicit-tick
  MAC:
  - It has more parts than a single key: a pair of keys, an operation count, a previous key with a
    grace period, and a rate cap that acts before any cryptographic work.
  - It has the constraints of Blowfish that Section 8.1 lists. The specification sends deployments
    with local cache-timing attackers in scope to the MAC-only tiers.
  - An increase of the lifetime does not bring back every expired ID. When the previous key is
    discarded after a rotation, the IDs that were issued under it stay invalid. The rotation limits
    of Section 7.1 depend on the lifetime, so they have to hold for the new value too.

### Affected Code

These places change when the construction is implemented:

- [`connection_cookie.rs`](../../packages/udp-core/src/connection_cookie.rs): `make`, `check`,
  `gen_remote_fingerprint`, `ConnectionCookieError` and the module documentation.
- [`crypto/cookie_cipher.rs`](../../packages/udp-core/src/crypto/cookie_cipher.rs): the key type,
  which holds a MAC key.
- [`container.rs`](../../packages/udp-core/src/container.rs): the creation of the key that the
  services share, together with the quantum and the number of tick bits that belong to it, and the
  check of the minimum tag length at the construction.
- [`services/`](../../packages/udp-core/src/services/): the connect, announce and scrape services,
  which issue and check IDs.
- [`handlers/mod.rs`](../../packages/udp-server/src/handlers/mod.rs) and
  [`server/processor.rs`](../../packages/udp-server/src/server/processor.rs) in `udp-server`:
  `CookieTimeValues`, `CookieValidationContext` and the lifetime that is passed to them.
- [`udp_tracker.rs`](../../packages/configuration/src/v3_0_0/udp_tracker.rs): the documentation of
  `cookie_lifetime`.
- [`udp_tracker_server.rs`](../../packages/configuration/src/v3_0_0/udp_tracker_server.rs): the
  option for the quantum, with its default, in the configuration that every UDP listener shares.
- [`v3_0_0/mod.rs`](../../packages/configuration/src/v3_0_0/mod.rs) in the configuration package:
  the consistency checks of the quantum against the `cookie_lifetime` of every UDP listener, with
  the condition on the tag length.
- [`connection_cookie_benchmark.rs`](../../packages/udp-core/benches/connection_cookie_benchmark.rs):
  the benchmark of issuing and checking.

The documents that describe the connection ID change with the code: the
[operator guide](../security/operator-guide.md), the
[cryptography inventory](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md)
and
[finding 09](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md).

## Specification

This is the formal specification of the $`(L, q)`$-parameterized stateless 64-bit UDP connection ID
(LRW-Blowfish). Section and theorem numbers in it are its own.

### Abstract

This document specifies a stateless, fixed-width (64-bit) UDP connection ID construction designed to prevent source-address spoofing and amplification/reflection attacks in UDP protocols that require a single-round-trip address-verification cookie (e.g., BEP 15). The construction is parameterized by a minimum guaranteed cookie lifetime $`L`$ and a clock quantization quantum $`q`$ ($`0 < q \le L`$), and is instantiated as the Liskov–Rivest–Wagner (LRW) tweakable block cipher over a 64-bit block cipher (Blowfish) with a keyed 64-bit cryptographic pseudorandom function (PRF) over a canonical address encoding.

This specification is self-contained. It defines the formal syntax, algorithms, algebraic rationale, wire-protocol sentinel handling, lifetime and jitter theorems, concrete time- and query-bounded multi-query forgery and cross-address replay bounds, bounded-epoch key rotation with zero-loss tick partitioning and rotation-thrashing resistance, implementation constraints, and direct $`(L, q)`$ mappings to MAC-only alternatives.

This specification addresses two deployment tiers under the same $`(L, q)`$ parameterization:

- **$`\Pi`$ (LRW-Blowfish, Sections 3–7):** Attains the exact $`O(1)`$-verification online forgery bound $`p_{\mathrm{forge}} = (\lceil L / q \rceil + 1) / 2^{64}`$ via a 64-bit tweakable block cipher, serving as a provably secure drop-in hardening for cipher-based UDP endpoints under bounded-epoch key rotation.
- **$`\Pi_{\mathrm{BMAC}}`$ and $`\Pi_{\mathrm{TMAC}}`$ (MAC-only mappings, Section 8.4):** Recommended for greenfield, constant-time, or post-quantum deployments that wish to retire legacy 64-bit block ciphers—eliminating Blowfish S-box cache-timing side-channels and the $`2^{32}`$ birthday rotation bound—while preserving identical $`(L, q)`$ lifetime and jitter guarantees.

### 1. Notation and Preliminaries

#### 1.1 Basic Notation

| Symbol | Meaning |
| :--- | :--- |
| $`n = 64`$ | Token and block-cipher block width in bits |
| $`\{0,1\}^m`$, $`\{0,1\}^*`$ | Binary strings of length $`m`$, and finite binary strings |
| $`\mathbb{Z}_{2^m}`$ | Integer set $`\{0, 1, \dots, 2^m - 1\}`$ |
| $`x \oplus y`$ | Bitwise exclusive-OR of equal-length bitstrings |
| $`x \parallel y`$ | Bitstring concatenation |
| $`\lfloor x \rfloor`$, $`\lceil x \rceil`$ | Floor and ceiling functions on $`\mathbb{R}`$ |
| $`x \xleftarrow{R} S`$ | Uniform independent random sampling from finite set $`S`$ |
| $`\bot`$ | Distinguished empty / uninitialized value |
| $`t_{\mathrm{time}}`$ | Adversary worst-case running-time bound (distinct from clock tick $`t(\tau)`$) |
| $`\mathsf{be}_m : \mathbb{Z}_{2^m} \xrightarrow{\sim} \{0,1\}^m`$ | Fixed-width $`m`$-bit big-endian bijection (with inverse $`\mathsf{be}_m^{-1}`$) |

All integer arithmetic is exact unless explicitly reduced modulo $`2^m`$. Comparisons and subtractions on unsigned tick values must be checked against underflow (Sections 3.3 and 8.4).

#### 1.2 Cryptographic Advantage Definitions

For a probabilistic adversary $`\mathcal{B}`$ running in worst-case time at most $`t_{\mathrm{time}}`$ (in a fixed RAM model of computation, inclusive of program description size) and making at most $`q_{\mathrm{tot}}`$ total oracle queries:

- **Strong Pseudorandom Permutation ($`\pm\mathrm{PRP}`$):** For a block cipher $`E : \mathcal{K}_E \times \{0,1\}^n \to \{0,1\}^n`$ with inverse $`D = E^{-1}`$ and a uniformly random permutation $`\pi \xleftarrow{R} \mathrm{Perm}(\{0,1\}^n)`$:

  $`\displaystyle \mathbf{Adv}^{\pm\mathrm{PRP}}_E(\mathcal{B}) := \left| \Pr\!\left[k \xleftarrow{R} \mathcal{K}_E : \mathcal{B}^{E_k, D_k} = 1\right] - \Pr\!\left[\pi \xleftarrow{R} \mathrm{Perm}(\{0,1\}^n) : \mathcal{B}^{\pi, \pi^{-1}} = 1\right] \right|.`$

  Define $`\mathbf{Adv}^{\pm\mathrm{PRP}}_E(t_{\mathrm{time}}, q_{\mathrm{tot}}) := \sup_{\mathcal{B}} \mathbf{Adv}^{\pm\mathrm{PRP}}_E(\mathcal{B})`$ over all adversaries running in time at most $`t_{\mathrm{time}}`$ and making at most $`q_{\mathrm{tot}}`$ total queries to $`(E_k, D_k)`$.

- **Pseudorandom Function ($`\mathrm{PRF}`$):** For a keyed function $`F : \mathcal{K}_F \times \{0,1\}^* \to \{0,1\}^n`$ and a uniformly random function $`R : \{0,1\}^* \to \{0,1\}^n`$:

  $`\displaystyle \mathbf{Adv}^{\mathrm{PRF}}_F(\mathcal{B}) := \left| \Pr\!\left[k \xleftarrow{R} \mathcal{K}_F : \mathcal{B}^{F_k} = 1\right] - \Pr\!\left[R \xleftarrow{R} \mathrm{Func}(\{0,1\}^*, \{0,1\}^n) : \mathcal{B}^{R} = 1\right] \right|.`$

  Define $`\mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}, q_{\mathrm{tot}}) := \sup_{\mathcal{B}} \mathbf{Adv}^{\mathrm{PRF}}_F(\mathcal{B})`$ over all adversaries running in time at most $`t_{\mathrm{time}}`$ and making at most $`q_{\mathrm{tot}}`$ queries to $`F_k`$.

- **Strong Tweakable Pseudorandom Permutation ($`\pm\widetilde{\mathrm{PRP}}`$):** For a tweakable block cipher $`\widetilde{E} : \mathcal{K} \times \mathcal{A} \times \{0,1\}^n \to \{0,1\}^n`$ with inverse $`\widetilde{D}_K(a, \cdot) = \widetilde{E}_K(a, \cdot)^{-1}`$ and an independent family of uniformly random permutations $`\widetilde{\Pi} = \{\Pi_a\}_{a \in \mathcal{A}}`$ where each $`\Pi_a \xleftarrow{R} \mathrm{Perm}(\{0,1\}^n)`$:

  $`\displaystyle \mathbf{Adv}^{\pm\widetilde{\mathrm{PRP}}}_{\widetilde{E}}(\mathcal{B}) := \left| \Pr\!\left[K \xleftarrow{R} \mathcal{K} : \mathcal{B}^{\widetilde{E}_K, \widetilde{D}_K} = 1\right] - \Pr\!\left[\widetilde{\Pi} : \mathcal{B}^{\widetilde{\Pi}, \widetilde{\Pi}^{-1}} = 1\right] \right|.`$

- **Almost-XOR-Universal Hash Family ($`\epsilon\text{-}\mathrm{AXU}_2`$):** A keyed family $`\mathcal{H} = \{h_k : \mathcal{A} \to \{0,1\}^n\}_{k \in \mathcal{K}_H}`$ is $`\epsilon\text{-}\mathrm{AXU}_2`$ if

  $`\displaystyle \forall\, a_1, a_2 \in \mathcal{A}\ (a_1 \ne a_2),\quad \forall\, \delta \in \{0,1\}^n:\qquad \Pr_{k \xleftarrow{R} \mathcal{K}_H}\!\big[h_k(a_1) \oplus h_k(a_2) = \delta\big] \le \epsilon.`$

#### 1.3 Canonical Injective Address Encoding

Let $`\mathcal{A}`$ denote the set of normalized socket endpoints `(ip, port)`, where IPv4-mapped IPv6 addresses (`::ffff:a.b.c.d`) received on dual-stack UDP sockets are first canonicalized to their corresponding IPv4 address `(a.b.c.d, port)`. Address octets $`\mathrm{ip}_4 \in \{0,1\}^{32}`$ and $`\mathrm{ip}_6 \in \{0,1\}^{128}`$ are encoded in standard network byte order (big-endian, RFC 791 / RFC 8200), ensuring host-endianness independence. Define $`\mathsf{Enc}_{\mathrm{addr}} : \mathcal{A} \hookrightarrow \{0,1\}^*`$ by:

```math
\mathsf{Enc}_{\mathrm{addr}}(a) := \begin{cases} \mathtt{0x04} \parallel \mathrm{ip}_4 \parallel \mathsf{be}_{16}(p) \in \{0,1\}^{56}, & \text{if } a = (\mathrm{ip}_4, p) \in \{0,1\}^{32} \times \mathbb{Z}_{2^{16}}, \\ \mathtt{0x06} \parallel \mathrm{ip}_6 \parallel \mathsf{be}_{16}(p) \in \{0,1\}^{152}, & \text{if } a = (\mathrm{ip}_6, p) \in \{0,1\}^{128} \times \mathbb{Z}_{2^{16}}. \end{cases}
```

**Injectivity.** Because the address-family tags $`\mathtt{0x04}`$ and $`\mathtt{0x06}`$ are distinct and each variant has a unique fixed bit length (56 bits for IPv4, 152 bits for IPv6), $`\mathsf{Enc}_{\mathrm{addr}}(a_1) = \mathsf{Enc}_{\mathrm{addr}}(a_2) \iff a_1 = a_2`$. Canonicalizing IPv4-mapped IPv6 addresses ensures that a dual-stack socket maps the same network endpoint to a single element of $`\mathcal{A}`$.

### 2. Parameterization and Quantized Monotonic Clock

The scheme is governed by two strictly positive real parameters $`\mathcal{P} = (L, q) \in \mathbb{R}_{>0}^2`$ satisfying $`0 < q \le L`$:

- **$`L`$ (minimum lifetime):** lower bound on the duration for which an honestly issued cookie remains valid for its original address.
- **$`q`$ (quantum / fineness):** discrete clock tick duration.

From $`(L, q)`$, define the integer window width $`W`$ and maximum accepted tick cardinality $`N`$:

```math
W := \left\lceil \frac{L}{q} \right\rceil \in \mathbb{Z}_{\ge 1}, \qquad N := W + 1 \in \mathbb{Z}_{\ge 2}.
```

Let $`\tau \in \mathbb{R}_{\ge 0}`$ denote elapsed monotonic time since process initialization (e.g., `Instant::elapsed()`), immune to wall-clock adjustments and NTP steps. Within the non-wrapping operational domain $`\tau < 2^{64} q`$ (for example, at $`q = 1\ \mu\text{s}`$, $`2^{64} q \approx 5.85 \times 10^5`$ years), define the quantized tick function:

```math
t(\tau) := \left\lfloor \frac{\tau}{q} \right\rfloor \in \mathbb{Z}_{2^{64}}.
```

At elapsed time $`\tau`$, the **active tick acceptance set** is

```math
\mathcal{T}(\tau) := \big\{\, t_0 \in \mathbb{Z}_{2^{64}} : t_0 \le t(\tau) \;\land\; t(\tau) - t_0 \le W \,\big\},
```

whose cardinality is

```math
N(\tau) := |\mathcal{T}(\tau)| = \min\!\big(t(\tau) + 1,\; W + 1\big) \le N.
```

Once the process has run for at least $`W \cdot q`$ (so $`t(\tau) \ge W`$), the acceptance set stabilizes at $`\mathcal{T}(\tau) = \{t(\tau) - W, \dots, t(\tau)\}`$ with exact size $`N(\tau) = W + 1 = N`$.

### 3. Cryptographic Construction ($`\Pi`$)

#### 3.1 Underlying Primitives

1. **Block cipher:** $`E : \mathcal{K}_E \times \{0,1\}^{64} \to \{0,1\}^{64}`$ with inverse $`D = E^{-1}`$, instantiated as Blowfish with key space $`\mathcal{K}_E = \{0,1\}^{\kappa_E}`$ where $`\kappa_E \in \{128, 256\}`$ ($`\kappa_E = 256`$ recommended).
2. **Keyed PRF:** $`F : \mathcal{K}_F \times \{0,1\}^* \to \{0,1\}^{64}`$ with key space $`\mathcal{K}_F = \{0,1\}^{\kappa_F}`$, instantiated as keyed SipHash-2-4 ($`\kappa_F = 128`$) or 64-bit truncated keyed BLAKE3 / HMAC-SHA-256 ($`\kappa_F = 256`$; see Section 8.2).
3. **Tweak hash:** For $`k_{\mathrm{fp}} \in \mathcal{K}_F`$, define $`h_{k_{\mathrm{fp}}} : \mathcal{A} \to \{0,1\}^{64}`$ by

```math
h_{k_{\mathrm{fp}}}(a) := F_{k_{\mathrm{fp}}}\!\big(\mathsf{Enc}_{\mathrm{addr}}(a)\big).
```

#### 3.2 LRW Tweakable Block Cipher

For key pair $`K = (k_{\mathrm{enc}}, k_{\mathrm{fp}}) \in \mathcal{K} := \mathcal{K}_E \times \mathcal{K}_F`$, tweak $`a \in \mathcal{A}`$, and 64-bit blocks $`x, c \in \{0,1\}^{64}`$, define the Liskov–Rivest–Wagner (LRW) tweakable block cipher $`\widetilde{E}_K`$ and its inverse $`\widetilde{D}_K`$:

```math
\widetilde{E}_K(a, x) := E_{k_{\mathrm{enc}}}\!\big(x \oplus h_{k_{\mathrm{fp}}}(a)\big) \oplus h_{k_{\mathrm{fp}}}(a), \qquad \widetilde{D}_K(a, c) := D_{k_{\mathrm{enc}}}\!\big(c \oplus h_{k_{\mathrm{fp}}}(a)\big) \oplus h_{k_{\mathrm{fp}}}(a).
```

**Invertibility:** For every $`K \in \mathcal{K}`$, $`a \in \mathcal{A}`$, and $`x \in \{0,1\}^{64}`$, writing $`h := h_{k_{\mathrm{fp}}}(a)`$:

```math
\widetilde{D}_K\!\big(a, \widetilde{E}_K(a, x)\big) = D_{k_{\mathrm{enc}}}\!\Big(\big(E_{k_{\mathrm{enc}}}(x \oplus h) \oplus h\big) \oplus h\Big) \oplus h = D_{k_{\mathrm{enc}}}\!\big(E_{k_{\mathrm{enc}}}(x \oplus h)\big) \oplus h = (x \oplus h) \oplus h = x.
```

#### 3.3 Formal Algorithms

The stateless connection ID scheme $`\Pi = (\mathsf{Setup}, \mathsf{Issue}, \mathsf{Verify})`$ is defined as follows.

1. **$`\mathsf{Setup}(L, q) \to \mathsf{st}`$**
   - Assert $`0 < q \le L`$; abort otherwise.
   - $`W \leftarrow \lceil L / q \rceil`$.
   - Sample $`k_{\mathrm{enc}} \xleftarrow{R} \mathcal{K}_E`$ and $`k_{\mathrm{fp}} \xleftarrow{R} \mathcal{K}_F`$ independently from a CSPRNG.
   - Set $`K \leftarrow (k_{\mathrm{enc}}, k_{\mathrm{fp}})`$ and return $`\mathsf{st} = (K, L, q, W)`$.

2. **$`\mathsf{Issue}(\mathsf{st}, a, \tau) \to c \in \{0,1\}^{64}`$**
   - $`t \leftarrow \lfloor \tau / q \rfloor`$.
   - $`h \leftarrow h_{k_{\mathrm{fp}}}(a)`$.
   - $`c \leftarrow E_{k_{\mathrm{enc}}}\!\big(\mathsf{be}_{64}(t) \oplus h\big) \oplus h`$.
   - Return $`c`$.

3. **$`\mathsf{Verify}(\mathsf{st}, a, c, \tau) \to \{0, 1\}`$**
   - $`t \leftarrow \lfloor \tau / q \rfloor`$.
   - $`h \leftarrow h_{k_{\mathrm{fp}}}(a)`$.
   - $`t_0 \leftarrow \mathsf{be}_{64}^{-1}\!\big(D_{k_{\mathrm{enc}}}(c \oplus h) \oplus h\big)`$.
   - Return $`1`$ if $`t_0 \le t \land (t - t_0) \le W`$; otherwise return $`0`$.

*(Implementation note: checking `t0 <= t && (t - t0) <= W` — equivalently `t.checked_sub(t0).is_some_and(|d| d <= W)` — prevents unsigned integer underflow when $`t(\tau) < W`$ immediately after startup and rejects all values $`t_0 > t(\tau)`$.)*

#### 3.4 Design Rationale: Double-Sided XOR

Write $`k := k_{\mathrm{enc}}`$ and $`h := h_{k_{\mathrm{fp}}}`$. With LRW's outer XOR, replaying $`c = E_k(\mathsf{be}_{64}(t) \oplus h(a)) \oplus h(a)`$ under $`b \ne a`$ presents

```math
c \oplus h(b) = E_k\!\big(\mathsf{be}_{64}(t) \oplus h(a)\big) \oplus \big(h(a) \oplus h(b)\big)
```

to $`D_k`$. Whenever $`h(a) \ne h(b)`$, the input to $`D_k`$ is perturbed before decryption, so $`D_k \circ E_k`$ cannot cancel and the recovered tick is pseudorandom (see Theorem 2 and Theorem 3). Exact cancellation $`h(a) = h(b)`$ occurs only on a full 64-bit collision of the keyed PRF (probability $`2^{-64}`$, independent of $`W`$), or on an internal LRW input collision after $`\Theta(2^{32})`$ queries (Section 5.4).

#### 3.5 Wire-Protocol Reserved Sentinels

Protocols using 64-bit connection IDs often designate reserved sentinel values $`\mathcal{R} \subset \{0,1\}^{64}`$:

- **Header-disambiguated sentinels (e.g., BEP 15):** In BEP 15, the magic initial connection ID `0x0000041727101980` appears exclusively in `connect` requests (`action = 0`) and is disambiguated from issued connection IDs (`action` $`\in \{1, 2\}`$) by the packet header. Moreover, under a pseudorandom permutation, an accidental output in any small set $`\mathcal{R}`$ occurs with negligible probability $`|\mathcal{R}| / 2^{64}`$ per `(address, tick)` pair, so no exclusion logic is required.
- **Strictly forbidden sentinels:** In protocols without a separate packet-type field that strictly forbid emitting $`c \in \mathcal{R}`$ (e.g., reserving `0`), note that $`\widetilde{E}_K(a, \mathsf{be}_{64}(t))`$ is deterministic for fixed $`(a, t)`$—naively re-invoking $`\mathsf{Issue}`$ within the same tick returns the identical sentinel value. Strict exclusion therefore requires either rejecting $`c \in \mathcal{R}`$ in $`\mathsf{Verify}`$ (incurring a transient single-tick retry with probability $`|\mathcal{R}| / 2^{64}`$), cycle-walking over $`\widetilde{E}_K(a, \cdot)`$ (when $`\mathsf{be}_{64}(t) \notin \mathcal{R}`$ for all valid ticks $`t`$), or applying a domain-separated fallback tweak.

### 4. Correctness, Lifetime Bounds, and Live Parameter Updates

#### Theorem 1 (Correctness, Lifetime Bounds, and Jitter)

Let $`\mathsf{st} = (K, L, q, W) \leftarrow \mathsf{Setup}(L, q)`$ with $`0 < q \le L`$ and $`W = \lceil L / q \rceil`$. Fix any address $`a \in \mathcal{A}`$ and issue instant $`\tau_0 \ge 0`$ with $`t_0 = \lfloor \tau_0 / q \rfloor`$ and fractional phase $`r := \tau_0 - t_0 q \in [0, q)`$. Let $`c = \mathsf{Issue}(\mathsf{st}, a, \tau_0)`$. Within the non-wrapping domain $`\tau < 2^{64} q`$:

1. **Exact acceptance interval:** $`\mathsf{Verify}(\mathsf{st}, a, c, \tau) = 1 \iff \tau \in \big[t_0 q,\; (t_0 + W + 1) q\big)`$.
2. **Exact realized lifetime:** Measured forward from $`\tau_0`$, the expiration instant is $`\tau_{\mathrm{exp}}(\tau_0) = (t_0 + W + 1) q`$, giving lifetime

   $`\displaystyle \ell(\tau_0) := \tau_{\mathrm{exp}}(\tau_0) - \tau_0 = (W + 1) q - r \in \big(W q,\; (W + 1) q\big].`$

3. **Guaranteed minimum lifetime:** For all $`\tau \in [\tau_0,\, \tau_0 + W q]`$, $`\mathsf{Verify}(\mathsf{st}, a, c, \tau) = 1`$, and $`L_{\min} := W q \ge L`$.
4. **Strict maximum lifetime:** For all $`\tau \ge \tau_0 + (W + 1) q`$, $`\mathsf{Verify}(\mathsf{st}, a, c, \tau) = 0`$, so $`L_{\max} := (W + 1) q`$.
5. **Maximum expiration jitter:** $`L_{\max} - L_{\min} = (W + 1) q - W q = q`$.

**Proof.** By invertibility of $`\widetilde{E}_K`$ (Section 3.2), $`\mathsf{Verify}(\mathsf{st}, a, c, \tau)`$ recovers the exact integer $`t_0 = \lfloor \tau_0 / q \rfloor`$. Hence it outputs $`1`$ if and only if $`t_0 \le \lfloor \tau / q \rfloor \le t_0 + W`$. Because $`t_0`$ and $`W`$ are integers, this inequality holds if and only if

```math
t_0 \le \frac{\tau}{q} < t_0 + W + 1 \iff t_0 q \le \tau < (t_0 + W + 1) q,
```

establishing (1). Subtracting $`\tau_0 = t_0 q + r`$ yields $`\ell(\tau_0) = (W + 1) q - r`$. Since $`r \in [0, q)`$, we have $`W q < \ell(\tau_0) \le (W + 1) q`$, establishing (2). In particular, $`\tau_0 + W q = t_0 q + W q + r < (t_0 + W + 1) q`$, so every $`\tau \in [\tau_0, \tau_0 + W q]`$ is accepted, and $`W = \lceil L / q \rceil \ge L / q`$ implies $`W q \ge L`$, establishing (3). Conversely, $`\tau \ge \tau_0 + (W + 1) q = (t_0 + W + 1) q + r \ge (t_0 + W + 1) q`$ falls outside the half-open interval, establishing (4). Subtracting (3) from (4) gives (5). $`\blacksquare`$

#### Proposition 1 (Live Parameter Reconfiguration)

- **Changing $`L \mapsto L'`$ (fixed $`q`$):** Requires only replacing $`W \leftarrow \lceil L' / q \rceil`$ in $`\mathsf{Verify}`$. Because the token encoding and tick units are unchanged, no key rotation is needed. Specifically, increasing $`L' > L`$ immediately widens the acceptance window (re-admitting previously issued cookies within the last $`W'`$ ticks, even if temporarily rejected under the narrower $`W`$), whereas decreasing $`L' < L`$ immediately truncates the remaining lifetime of in-flight cookies to $`(W' + 1) q - r`$ (immediately expiring cookies issued more than $`W'`$ ticks earlier).
- **Changing $`q \mapsto q'`$:** Alters the interpretation of $`t_0`$ in every stored ciphertext. It therefore requires either rotating to a fresh key pair $`(K_{\mathrm{new}}, q')`$ while verifying the previous pair under $`(K_{\mathrm{prev}}, q)`$ through its grace period, or restarting the process (invalidating outstanding cookies).

### 5. Formal Security Analysis

#### 5.1 Adversarial Forgery and Cross-Address Replay Model

Consider the security game $`\mathsf{Exp}^{\mathrm{forge}}_{\Pi}(\mathcal{B})`$ played between a challenger running $`\mathsf{st} \leftarrow \mathsf{Setup}(L, q)`$ and an adaptive adversary $`\mathcal{B}`$ running in time at most $`t_{\mathrm{time}}`$ with non-decreasing query timestamps $`\tau`$:

- **Issue oracle $`\mathcal{O}_{\mathrm{Issue}}(a, \tau)`$:** Returns $`c = \mathsf{Issue}(\mathsf{st}, a, \tau)`$ and records $`(a, t(\tau), c)`$ in a log $`\mathcal{L}`$. $`\mathcal{B}`$ makes at most $`q_I`$ queries to $`\mathcal{O}_{\mathrm{Issue}}`$, capturing both honest client handshakes (attacker-chosen $`a`$) and passively observed cookies (third-party $`a`$).
- **Verify oracle $`\mathcal{O}_{\mathrm{Verify}}(b, c, \tau)`$:** Returns $`v = \mathsf{Verify}(\mathsf{st}, b, c, \tau)`$. $`\mathcal{B}`$ makes at most $`q_V`$ queries to $`\mathcal{O}_{\mathrm{Verify}}`$, capturing forged or replayed datagrams from arbitrary source addresses $`b`$.

Let $`q_{\mathrm{tot}} := q_I + q_V < 2^{64}`$. A verify query $`(b, c, \tau)`$ is **trivial** if there exists an earlier record $`(b, t', c) \in \mathcal{L}`$ for the *same* address $`b`$ such that $`t' \in \mathcal{T}(\tau)`$; otherwise it is **non-trivial**. The adversary wins ($`\mathsf{Exp}^{\mathrm{forge}}_{\Pi}(\mathcal{B}) = 1`$) if any non-trivial query to $`\mathcal{O}_{\mathrm{Verify}}`$ returns $`1`$.

This single winning condition captures all three attack classes:

1. **Blind forgery:** fabricating $`c`$ without having queried $`\mathcal{O}_{\mathrm{Issue}}`$.
2. **Cross-address replay:** submitting $`c`$ obtained for $`a`$ under a different address $`b \ne a`$.
3. **Expired-cookie replay:** resubmitting $`c`$ previously obtained for $`b`$ at an expired tick $`t' \notin \mathcal{T}(\tau)`$.

#### 5.2 Tweak Hash and Strong TPRP Bounds

##### Lemma 1 (Computational $`2^{-64}\text{-}\mathrm{AXU}_2`$ Property)

For any adversary $`\mathcal{B}`$ running in time at most $`t_{\mathrm{time}}`$ and making at most $`q_{\mathrm{tot}}`$ queries to the tweak hash, replacing $`F_{k_{\mathrm{fp}}}`$ with a uniformly random function $`R : \{0,1\}^* \to \{0,1\}^{64}`$ incurs distinguishing advantage at most $`\mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}', q_{\mathrm{tot}})`$ where $`t_{\mathrm{time}}' = t_{\mathrm{time}} + O(q_{\mathrm{tot}})`$ (accounting for the linear reduction overhead of applying $`\mathsf{Enc}_{\mathrm{addr}}`$ and forwarding up to $`q_{\mathrm{tot}}`$ queries). Moreover, the resulting tweak hash $`h_R(a) := R(\mathsf{Enc}_{\mathrm{addr}}(a))`$ is exactly $`2^{-64}\text{-}\mathrm{AXU}_2`$.

**Proof.** For any $`a_1 \ne a_2 \in \mathcal{A}`$, injectivity of $`\mathsf{Enc}_{\mathrm{addr}}`$ (Section 1.3) implies $`\mathsf{Enc}_{\mathrm{addr}}(a_1) \ne \mathsf{Enc}_{\mathrm{addr}}(a_2)`$. Therefore $`R(\mathsf{Enc}_{\mathrm{addr}}(a_1))`$ and $`R(\mathsf{Enc}_{\mathrm{addr}}(a_2))`$ are independent and uniform on $`\{0,1\}^{64}`$, so for every $`\delta \in \{0,1\}^{64}`$,

```math
\Pr\!\big[h_R(a_1) \oplus h_R(a_2) = \delta\big] = 2^{-64}. \qquad \blacksquare
```

##### Theorem 2 (Strong TPRP Security of LRW; Liskov–Rivest–Wagner 2002)

For any adversary $`\mathcal{B}`$ running in time at most $`t_{\mathrm{time}}`$ and making at most $`q_{\mathrm{tot}}`$ total queries to $`(\widetilde{E}_K, \widetilde{D}_K)`$, letting $`t_{\mathrm{time}}' = t_{\mathrm{time}} + O(q_{\mathrm{tot}})`$:

```math
\mathbf{Adv}^{\pm\widetilde{\mathrm{PRP}}}_{\widetilde{E}}(\mathcal{B}) \le \mathbf{Adv}^{\pm\mathrm{PRP}}_E(t_{\mathrm{time}}', q_{\mathrm{tot}}) + \mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}', q_{\mathrm{tot}}) + \frac{3 q_{\mathrm{tot}}^2}{2^{64}}.
```

**Proof sketch.** By two standard hybrids (each adding $`O(q_{\mathrm{tot}})`$ reduction overhead to forward up to $`q_{\mathrm{tot}}`$ queries and evaluate the companion primitive): (i) replace $`F_{k_{\mathrm{fp}}}`$ with a uniformly random function $`R`$, costing at most $`\mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}', q_{\mathrm{tot}})`$ and yielding a $`2^{-64}\text{-}\mathrm{AXU}_2`$ tweak hash by Lemma 1; (ii) replace $`(E_{k_{\mathrm{enc}}}, D_{k_{\mathrm{enc}}})`$ with a uniformly random permutation pair $`(\pi, \pi^{-1})`$, costing at most $`\mathbf{Adv}^{\pm\mathrm{PRP}}_E(t_{\mathrm{time}}', q_{\mathrm{tot}})`$. For any $`\epsilon\text{-}\mathrm{AXU}_2`$ hash combined with an ideal permutation $`\pi`$, the LRW strong TPRP theorem bounds the distinguishing advantage from an independent family of uniformly random permutations $`\widetilde{\Pi} = \{\Pi_a\}_{a \in \mathcal{A}}`$ by at most $`3 q_{\mathrm{tot}}^2 \epsilon`$. Substituting $`\epsilon = 2^{-64}`$ completes the bound. $`\blacksquare`$

#### 5.3 Multi-Query Forgery and Cross-Address Replay Bound

##### Theorem 3 (Forgery and Cross-Address Replay Security)

For any adversary $`\mathcal{B}`$ in $`\mathsf{Exp}^{\mathrm{forge}}_{\Pi}(\mathcal{B})`$ running in time at most $`t_{\mathrm{time}}`$ and making at most $`q_I`$ issue queries and $`q_V`$ verify queries with $`q_{\mathrm{tot}} = q_I + q_V < 2^{64}`$ and non-decreasing timestamps, letting $`t_{\mathrm{time}}' = t_{\mathrm{time}} + O(q_{\mathrm{tot}})`$:

```math
\Pr\!\big[\mathsf{Exp}^{\mathrm{forge}}_{\Pi}(\mathcal{B}) = 1\big] \le \frac{q_V \cdot \big(\lceil L / q \rceil + 1\big)}{2^{64} - q_I} + \mathbf{Adv}^{\pm\mathrm{PRP}}_E(t_{\mathrm{time}}', q_{\mathrm{tot}}) + \mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}', q_{\mathrm{tot}}) + \frac{3 q_{\mathrm{tot}}^2}{2^{64}}.
```

**Proof.** Proceed via a sequence of games $`\mathbf{G}_0, \mathbf{G}_1, \mathbf{G}_2, \mathbf{G}_3`$. In the computational reductions below, the $`O(q_{\mathrm{tot}})`$ additive term in $`t_{\mathrm{time}}' = t_{\mathrm{time}} + O(q_{\mathrm{tot}})`$ accounts for the linear overhead of forwarding up to $`q_{\mathrm{tot}}`$ oracle queries, simulating the companion primitive, and maintaining the issue log $`\mathcal{L}`$.

- **Game $`\mathbf{G}_0`$:** The real game $`\mathsf{Exp}^{\mathrm{forge}}_{\Pi}(\mathcal{B})`$.
- **Game $`\mathbf{G}_1`$:** Replace $`F_{k_{\mathrm{fp}}}`$ with a uniformly random function $`R : \{0,1\}^* \to \{0,1\}^{64}`$. By a direct reduction to the PRF game,

  $`\displaystyle \big|\Pr[\mathbf{G}_0 = 1] - \Pr[\mathbf{G}_1 = 1]\big| \le \mathbf{Adv}^{\mathrm{PRF}}_F(t_{\mathrm{time}}', q_{\mathrm{tot}}).`$

- **Game $`\mathbf{G}_2`$:** Replace $`(E_{k_{\mathrm{enc}}}, D_{k_{\mathrm{enc}}})`$ with a uniformly random permutation pair $`(\pi, \pi^{-1})`$. By a direct reduction to the $`\pm\mathrm{PRP}`$ game,

  $`\displaystyle \big|\Pr[\mathbf{G}_1 = 1] - \Pr[\mathbf{G}_2 = 1]\big| \le \mathbf{Adv}^{\pm\mathrm{PRP}}_E(t_{\mathrm{time}}', q_{\mathrm{tot}}).`$

- **Game $`\mathbf{G}_3`$:** Replace the LRW construction over $`(\pi, R)`$ with an ideal independent family of uniformly random permutations $`\widetilde{\Pi} = \{\Pi_a\}_{a \in \mathcal{A}}`$ over $`\{0,1\}^{64}`$, so $`\mathcal{O}_{\mathrm{Issue}}(a, \tau)`$ returns $`\Pi_a(\mathsf{be}_{64}(t(\tau)))`$ and $`\mathcal{O}_{\mathrm{Verify}}(b, c, \tau)`$ accepts iff $`\mathsf{be}_{64}^{-1}(\Pi_b^{-1}(c)) \in \mathcal{T}(\tau)`$. By the information-theoretic LRW bound (Theorem 2),

  $`\displaystyle \big|\Pr[\mathbf{G}_2 = 1] - \Pr[\mathbf{G}_3 = 1]\big| \le \frac{3 q_{\mathrm{tot}}^2}{2^{64}}.`$

- **Bounding $`\Pr[\mathbf{G}_3 = 1]`$ via an always-$`0`$ verify oracle:** Define $`\mathbf{G}_3'`$ identically to $`\mathbf{G}_3`$ except that $`\mathcal{O}_{\mathrm{Verify}}(b, c, \tau)`$ always returns $`0`$ for every non-trivial query (and $`1`$ for trivial queries). Games $`\mathbf{G}_3`$ and $`\mathbf{G}_3'`$ proceed identically until the first non-trivial verify query $`\mathcal{O}_{\mathrm{Verify}}(b_i, c_i, \tau_i)`$ for which the event

  $`\displaystyle \mathsf{Bad}_i :\iff \mathsf{be}_{64}^{-1}\!\big(\Pi_{b_i}^{-1}(c_i)\big) \in \mathcal{T}(\tau_i)`$

  occurs. Hence $`\Pr[\mathbf{G}_3 = 1] = \Pr\!\big[\bigcup_{i=1}^{q_V} \mathsf{Bad}_i \text{ in } \mathbf{G}_3'\big]`$.

  In $`\mathbf{G}_3'`$, the outputs of all non-trivial verify queries are identically $`0`$ and leak no information about $`\widetilde{\Pi}`$. For each fixed $`i \in \{1, \dots, q_V\}`$, let $`T_{b_i}^{\mathrm{all}} \subseteq \mathbb{Z}_{2^{64}}`$ be the set of ticks queried to $`\mathcal{O}_{\mathrm{Issue}}(b_i, \cdot)`$ across the full execution of $`\mathbf{G}_3'`$ (with corresponding output set $`S_{b_i}^{\mathrm{all}} := \{\Pi_{b_i}(\mathsf{be}_{64}(t')) : t' \in T_{b_i}^{\mathrm{all}}\}`$, satisfying $`|T_{b_i}^{\mathrm{all}}| = |S_{b_i}^{\mathrm{all}}| \le q_I`$). Partition $`\mathcal{T}(\tau_i)`$ into $`\big(\mathcal{T}(\tau_i) \setminus \{t(\tau_i)\}\big) \sqcup \{t(\tau_i)\}`$:

  1. **Past ticks $`\mathcal{T}(\tau_i) \setminus \{t(\tau_i)\}`$ (size at most $`W`$):** Because timestamps are non-decreasing, no issue query after query $`i`$ has tick strictly less than $`t(\tau_i)`$, and by non-triviality no earlier issue query in $`\mathcal{T}(\tau_i)`$ returned $`c_i`$. Thus $`\mathsf{be}_{64}^{-1}(\Pi_{b_i}^{-1}(c_i)) \in \mathcal{T}(\tau_i) \setminus \{t(\tau_i)\}`$ requires $`c_i \notin S_{b_i}^{\mathrm{all}}`$. Sampling the unqueried entries of $`\Pi_{b_i}`$ uniformly after $`\mathbf{G}_3'`$ finishes, $`\Pi_{b_i}^{-1}(c_i)`$ is uniform over $`\{0,1\}^{64} \setminus \mathsf{be}_{64}(T_{b_i}^{\mathrm{all}})`$ of size at least $`2^{64} - q_I`$, giving probability at most $`\dfrac{W}{2^{64} - q_I}`$.

  2. **Current tick $`\{t(\tau_i)\}`$ (size $`1`$):** Partition on whether $`t(\tau_i)`$ is queried in $`\mathcal{O}_{\mathrm{Issue}}(b_i, \cdot)`$:
     - *Queried before query $`i`$:* probability $`0`$ by non-triviality.
     - *Queried for the first time at some later issue query $`j_i`$:* conditioned on the transcript strictly prior to $`j_i`$, $`c_i`$ is fixed and $`\Pi_{b_i}(\mathsf{be}_{64}(t(\tau_i)))`$ is uniform over at least $`2^{64} - (j_i - 1) > 2^{64} - q_I`$ unallocated codomain elements, so $`\Pr[\Pi_{b_i}(\mathsf{be}_{64}(t(\tau_i))) = c_i] \le \dfrac{1}{2^{64} - q_I}`$.
     - *Never queried in $`\mathcal{O}_{\mathrm{Issue}}(b_i, \cdot)`$:* probability $`0`$ if $`c_i \in S_{b_i}^{\mathrm{all}}`$, and at most $`\dfrac{1}{2^{64} - |T_{b_i}^{\mathrm{all}}|} \le \dfrac{1}{2^{64} - q_I}`$ if $`c_i \notin S_{b_i}^{\mathrm{all}}`$.

     Because these sub-cases are mutually exclusive, $`\Pr\!\big[\mathsf{be}_{64}^{-1}(\Pi_{b_i}^{-1}(c_i)) = t(\tau_i)\big] \le \dfrac{1}{2^{64} - q_I}`$.

  Summing (1) and (2) gives $`\Pr[\mathsf{Bad}_i] \le \dfrac{W + 1}{2^{64} - q_I} = \dfrac{\lceil L / q \rceil + 1}{2^{64} - q_I}`$. A union bound over $`i \in \{1, \dots, q_V\}`$ yields

  $`\displaystyle \Pr[\mathbf{G}_3 = 1] \le \frac{q_V \cdot \big(\lceil L / q \rceil + 1\big)}{2^{64} - q_I}.`$

Combining the game hops by the triangle inequality completes the proof. $`\blacksquare`$

##### Corollary 1 (Single-Probe Online Forgery Security)

For a single verification attempt ($`q_V = 1`$) by a computationally bounded adversary in the regime $`q_{\mathrm{tot}} \ll 2^{32}`$, treating $`E`$ and $`F`$ as ideal primitives:

```math
p_{\mathrm{forge}} = \frac{\lceil L / q \rceil + 1}{2^{64}}, \qquad \lambda_{\mathrm{online}} := -\log_2 p_{\mathrm{forge}} = 64 - \log_2\!\left(\left\lceil \frac{L}{q} \right\rceil + 1\right)\ \text{bits}.
```

**Scaling law.** Forgery resistance depends strictly on the dimensionless ratio $`L / q`$: halving $`q`$ (2× finer expiration) or doubling $`L`$ (2× longer lifetime) asymptotically decreases $`\lambda_{\mathrm{online}}`$ by exactly **1 bit**.

#### 5.4 Remark: LRW Birthday Collision Anatomy

The $`3 q_{\mathrm{tot}}^2 / 2^{64}`$ term reflects internal collisions at the input to $`E_{k_{\mathrm{enc}}}`$:

```math
\mathsf{be}_{64}(t_1) \oplus h(a_1) = \mathsf{be}_{64}(t_2) \oplus h(a_2) \iff \mathsf{be}_{64}(t_1) \oplus \mathsf{be}_{64}(t_2) = h(a_1) \oplus h(a_2).
```

Such a collision produces ciphertexts $`c_1, c_2`$ satisfying $`c_1 \oplus \mathsf{be}_{64}(t_1) = c_2 \oplus \mathsf{be}_{64}(t_2)`$, which is observable to an attacker after $`\Theta(2^{32})`$ issued cookies. It leaks the pairwise tweak difference $`\Delta := h(a_1) \oplus h(a_2) = \mathsf{be}_{64}(t_1) \oplus \mathsf{be}_{64}(t_2)`$, allowing translation of any subsequent cookie $`c'`$ issued to $`a_1`$ at tick $`t'`$ into a valid cookie $`c^* := c' \oplus \Delta`$ for $`a_2`$ at tick $`t^* := \mathsf{be}_{64}^{-1}(\mathsf{be}_{64}(t') \oplus \Delta)`$ whenever $`t^* \in \mathcal{T}(\tau)`$.

Because $`h(a) = F_{k_{\mathrm{fp}}}(\mathsf{Enc}_{\mathrm{addr}}(a))`$ uses a cryptographic PRF rather than an algebraic universal hash (e.g., $`\mathrm{GF}(2^{64})`$ multiplication), observing $`\Delta`$ for $`(a_1, a_2)`$ does **not** expose $`k_{\mathrm{fp}}`$ or any tweak $`h(b)`$ for $`b \notin \{a_1, a_2\}`$. Nevertheless, bounding the number of queries per key pair well below $`2^{32}`$ is mandatory (Section 7).

### 6. Quantitative Tradeoff Table ($`L = 120\text{ s}`$)

The table below evaluates Section 4 and Corollary 1 at $`L = 120\text{ s}`$ across representative clock quanta $`q`$.

| Quantum $`q`$ | Window $`W`$ | Accepted ticks $`N`$ | Realized lifetime $`\ell(\tau_0)`$ | Max jitter | Single-probe $`p_{\mathrm{forge}}`$ | Security $`\lambda_{\mathrm{online}}`$ |
| :--- | ---: | ---: | :--- | :--- | :--- | ---: |
| `120 s` *(coarsest)* | `1` | `2` | `(120, 240] s` | `120 s` | $`2 / 2^{64}`$ | **63.0 bits** |
| `60 s` | `2` | `3` | `(120, 180] s` | `60 s` | $`3 / 2^{64}`$ | **62.4 bits** |
| `10 s` | `12` | `13` | `(120, 130] s` | `10 s` | $`13 / 2^{64}`$ | **60.3 bits** |
| `1 s` *(balanced)* | `120` | `121` | `(120, 121] s` | `1 s` | $`121 / 2^{64}`$ | **57.1 bits** |
| `100 ms` | `1,200` | `1,201` | `(120.0, 120.1] s` | `100 ms` | $`1{,}201 / 2^{64}`$ | **53.8 bits** |
| `1 ms` *(ms precision)* | `120,000` | `120,001` | `(120.000, 120.001] s` | `1 ms` | $`120{,}001 / 2^{64}`$ | **47.1 bits** |

### 7. Bounded-Epoch Key Rotation Protocol

Because the LRW term $`3 q_{\mathrm{tot}}^2 / 2^{64}`$ approaches $`1`$ at $`q_{\mathrm{tot}} \approx 2^{32}`$, high-volume deployments must rotate key pairs well before the birthday bound. A naive dual-key grace period that accepts every tick in $`\mathcal{T}(\tau)`$ under both $`K_{\mathrm{cur}}`$ and $`K_{\mathrm{prev}}`$ doubles the acceptance set to $`2N`$ (losing 1 full bit of forgery resistance). Partitioning accepted ticks at the rotation tick $`t_{\mathrm{rot}}`$ eliminates that loss.

#### 7.1 Rotation State, Rate Coupling, and Spacing Invariant

Maintain state:

```math
\mathsf{st}_{\mathrm{rot}} = \big(K_{\mathrm{cur}},\; K_{\mathrm{prev}},\; t_{\mathrm{rot}},\; q_{\mathrm{epoch}},\; L,\; q,\; W\big),
```

initialized with $`K_{\mathrm{prev}} \leftarrow \bot`$, $`t_{\mathrm{rot}} \leftarrow 0`$, and $`q_{\mathrm{epoch}} \leftarrow 0`$. Configure a rotation cap $`q_{\max} \ll 2^{32}`$ (for example, $`q_{\max} \in [2^{24}, 2^{26}]`$, keeping $`3 q_{\max}^2 / 2^{64} \in [3 \cdot 2^{-16},\, 3 \cdot 2^{-12}]`$) and optionally a maximum wall-duration $`T_{\mathrm{rot}}`$ between rotations.

**Minimum epoch spacing invariant (rotation-thrashing DoS prevention).** Because $`\mathsf{st}_{\mathrm{rot}}`$ retains only a single retiring key slot $`K_{\mathrm{prev}}`$, consecutive rotations at instants $`\tau_{\mathrm{rot}, 1} < \tau_{\mathrm{rot}, 2}`$ must satisfy

```math
t_{\mathrm{rot}, 2} \ge t_{\mathrm{rot}, 1} + W + 1
```

(guaranteed across all fractional tick phases whenever $`\tau_{\mathrm{rot}, 2} - \tau_{\mathrm{rot}, 1} \ge (W + 1) q`$) so that every cookie issued under the prior $`K_{\mathrm{prev}}`$ expires naturally before $`K_{\mathrm{prev}}`$ is overwritten. Deployments must therefore configure $`T_{\mathrm{rot}} \ge (W + 1) q`$ and enforce a pre-cryptographic rate cap $`R_{\max}`$ (e.g., a sliding-window or leaky-bucket limiter allowing fewer than $`q_{\max}`$ counted operations within any $`(W + 1) q`$ interval, so $`R_{\max} \cdot (W + 1) q < q_{\max}`$). Without this coupling, an unauthenticated packet flood counting toward $`q_{\mathrm{epoch}}`$ can trigger a second rotation before the grace period finishes—inducing **rotation-thrashing denial-of-service** against honest in-flight cookies.

*Sizing example:* At $`L = 120\text{ s}`$ and $`q = 1\text{ s}`$ ($`(W + 1) q = 121\text{ s}`$), choosing $`q_{\max} = 2^{26} \approx 6.71 \times 10^7`$ (per-epoch LRW birthday term $`3 q_{\max}^2 / 2^{64} = 3 \cdot 2^{-12} \approx 7.3 \times 10^{-4}`$) sustains up to $`R_{\max} \approx 5.54 \times 10^5`$ counted operations/s with a single $`K_{\mathrm{prev}}`$ slot. Deployments requiring higher unthrottled verification rates must either suppress query-driven rotation while $`t \le t_{\mathrm{rot}} + W`$ (subject to an emergency hard cap $`q_{\mathrm{hard}} \ll 2^{32}`$), maintain a bounded ring buffer of retiring `(K_i, [t_{rot,i-1}, t_{rot,i}])` epochs, or adopt the birthday-free $`\Pi_{\mathrm{TMAC}}`$ construction (Section 8.4).

#### 7.2 Algorithms

1. **$`\mathsf{Rotate}(\mathsf{st}_{\mathrm{rot}}, \tau)`$** *(triggered whenever $`q_{\mathrm{epoch}} \ge q_{\max}`$ or elapsed time in the current epoch reaches $`T_{\mathrm{rot}}`$)*
   - If $`K_{\mathrm{prev}} \ne \bot`$, zeroize $`K_{\mathrm{prev}}`$ in memory.
   - $`K_{\mathrm{prev}} \leftarrow K_{\mathrm{cur}}`$.
   - Sample fresh $`K_{\mathrm{cur}} = (k_{\mathrm{enc}}', k_{\mathrm{fp}}') \xleftarrow{R} \mathcal{K}_E \times \mathcal{K}_F`$.
   - $`t_{\mathrm{rot}} \leftarrow \lfloor \tau / q \rfloor`$.
   - $`q_{\mathrm{epoch}} \leftarrow 0`$.

2. **$`\mathsf{Issue}_{\mathrm{rot}}(\mathsf{st}_{\mathrm{rot}}, a, \tau)`$**
   - If rotation condition holds, call $`\mathsf{Rotate}(\mathsf{st}_{\mathrm{rot}}, \tau)`$.
   - Increment $`q_{\mathrm{epoch}} \leftarrow q_{\mathrm{epoch}} + 1`$.
   - Return $`\widetilde{E}_{K_{\mathrm{cur}}}\!\big(a, \mathsf{be}_{64}(\lfloor \tau / q \rfloor)\big)`$.

3. **$`\mathsf{Verify}_{\mathrm{rot}}(\mathsf{st}_{\mathrm{rot}}, a, c, \tau)`$**
   - $`t \leftarrow \lfloor \tau / q \rfloor`$.
   - **Current key check:** $`t_0 \leftarrow \mathsf{be}_{64}^{-1}\!\big(\widetilde{D}_{K_{\mathrm{cur}}}(a, c)\big)`$. If $`t_{\mathrm{rot}} \le t_0 \le t \land (t - t_0) \le W`$, return $`1`$.
   - **Grace-period expiration:** If $`K_{\mathrm{prev}} \ne \bot \land t > t_{\mathrm{rot}} + W`$, zeroize $`K_{\mathrm{prev}}`$ in memory and set $`K_{\mathrm{prev}} \leftarrow \bot`$.
   - **Previous key check:** If $`K_{\mathrm{prev}} \ne \bot`$, compute $`t_0' \leftarrow \mathsf{be}_{64}^{-1}\!\big(\widetilde{D}_{K_{\mathrm{prev}}}(a, c)\big)`$. If $`t_0' \le t_{\mathrm{rot}} \land (t - t_0') \le W`$, return $`1`$.
   - Return $`0`$.

*(Every verification call also counts toward the total adversary query budget $`q_{\mathrm{tot}}`$ for the epoch; implementations defending against high-rate spoofed probes should increment $`q_{\mathrm{epoch}}`$ on both issue and verify operations while enforcing the pre-cryptographic rate cap $`R_{\max}`$ of Section 7.1.)*

#### 7.3 Grace-Period Security and Lifetime Preservation

**Proposition 2 (Tick-Partitioned Rotation).** Under $`\mathsf{Verify}_{\mathrm{rot}}`$:

1. **Zero lifetime regression:** Provided the next rotation satisfies the spacing precondition $`t_{\mathrm{rot}, \mathrm{next}} \ge t_{\mathrm{rot}} + W + 1`$ (Section 7.1), every cookie issued under $`K_{\mathrm{prev}}`$ at tick $`t_0' \le t_{\mathrm{rot}}`$ remains accepted for all $`t \in [t_0',\, t_0' + W]`$, preserving minimum lifetime $`W q \ge L`$. Every cookie issued under $`K_{\mathrm{cur}}`$ at tick $`t_0 \ge t_{\mathrm{rot}}`$ similarly retains minimum lifetime $`W q \ge L`$.
2. **Negligible window expansion:** During the grace period $`t \in [t_{\mathrm{rot}},\, t_{\mathrm{rot}} + W]`$, the total number of accepted `(key, tick)` pairs is:

   $`\displaystyle \big|\{t_{\mathrm{rot}}, \dots, t\}\big| + \big|\{t - W, \dots, t_{\mathrm{rot}}\}\big| = (t - t_{\mathrm{rot}} + 1) + (t_{\mathrm{rot}} - t + W + 1) = W + 2 = N + 1,`$

   adding exactly **1** overlapping tick (at the single boundary tick $`t_{\mathrm{rot}}`$ where both keys may issue) instead of doubling $`N`$ to $`2N`$.
3. **Grace-period duration:** $`K_{\mathrm{prev}}`$ is retained for at most $`(W + 1) q`$ after rotation (until $`t = t_{\mathrm{rot}} + W + 1`$) and is then zeroized.

*(If an explicit rotation also changes $`q \mapsto q'`$, evaluate $`K_{\mathrm{prev}}`$ using its stored $`q_{\mathrm{prev}}`$ and retain it until $`\tau > \tau_{\mathrm{rot}} + (W_{\mathrm{prev}} + 1) q_{\mathrm{prev}}`$, partitioning at $`\tau_{\mathrm{rot}}`$ rather than a shared tick index.)*

**Remark (Multi-Epoch Security Composition).** Across $`M`$ independently keyed epochs processing $`q_1, \dots, q_M \le q_{\max}`$ total queries ($`Q := \sum_{m=1}^M q_m`$), a standard hybrid and union bound scales the cumulative LRW birthday advantage linearly in $`Q`$ rather than quadratically:

```math
\sum_{m=1}^{M} \frac{3 q_m^2}{2^{64}} \le \frac{3 Q q_{\max}}{2^{64}}.
```

Moreover, any internal collision observed within epoch $`m`$ cannot carry across epoch boundaries because both $`k_{\mathrm{enc}}`$ and $`k_{\mathrm{fp}}`$ are freshly resampled, and during any grace period a single non-trivial verify probe succeeds in the ideal game with probability at most $`\dfrac{W + 2}{2^{64} - q_{\max}}`$.

### 8. Primitive Constraints, Side-Channels, and MAC Alternatives

#### 8.1 Blowfish-Specific Constraints

- **64-bit block birthday bound:** Fundamental to all 64-bit block ciphers; mitigated by bounded-epoch key rotation (Section 7).
- **Key-setup cost:** Blowfish's intentionally expensive key schedule is executed only once per rotation epoch (not per packet), so runtime overhead is amortized over up to $`q_{\max}`$ tokens.
- **Weak-key class:** Blowfish possesses a known weak-key class (Vaudenay 1996) affecting approximately $`2^{-14}`$ of keys via S-box entry collisions. While this yields no practical break against full 16-round Blowfish, claiming Blowfish has "no weak keys" is inaccurate.
- **Cache-timing side-channel:** Software Blowfish implementations perform key-dependent lookups into 4 KiB S-boxes and are not constant-time. High-assurance deployments that treat local cache-timing attackers as in-scope should migrate to a constant-time MAC construction (Section 8.4).

#### 8.2 PRF Selection and Post-Quantum Key Lengths

- **No unkeyed or non-cryptographic hashes:** Rust's `DefaultHasher` has no secret key and must not instantiate $`F`$. Even `RandomState` (keyed SipHash-1-3) is not designed as a full-strength cryptographic PRF; use a standard keyed cryptographic PRF instead.
- **Classical vs. post-quantum key sizes:** SipHash-2-4 supports only a 128-bit key ($`\kappa_F = 128`$, offering $`\approx 64`$-bit security against Grover's quantum search). If 128-bit post-quantum key-search resistance is required, instantiate $`\kappa_E = 256`$ and choose a 256-bit keyed PRF such as keyed BLAKE3 or HMAC-SHA-256 truncated to 64 bits. (Note that quantum speedup does not change the 64-bit online token width limit.)

#### 8.3 Clock Scope

Monotonic `Instant` timestamps assume a single process generates and verifies its own cookies. In multi-instance deployments sharing keys across hosts, replace `Instant` with synchronized UTC ticks $`t(\tau_{\mathrm{utc}}) = \lfloor \tau_{\mathrm{utc}} / q \rfloor`$ and introduce a forward skew tolerance $`S \in \mathbb{Z}_{\ge 0}`$ ticks, accepting iff $`t(\tau) - W \le t_0 \le t(\tau) + S`$. This increases the accepted tick count to $`N = W + S + 1`$ and updates Corollary 1 accordingly.

#### 8.4 Direct $`(L, q)`$ Mapping to MAC-Only Constructions

To retire legacy 64-bit block ciphers entirely (eliminating Blowfish S-box timing side-channels and the $`2^{32}`$ birthday rotation bound) while preserving the exact $`(L, q)`$ parameterization, substitute a constant-time, 256-bit-keyed MAC $`\mathrm{MAC}_k : \{0,1\}^* \to \{0,1\}^{256}`$ (e.g., keyed BLAKE3 or HMAC-SHA-256) with canonical prefix truncation $`\mathrm{Trunc}_m`$:

1. **Bucketed MAC ($`\Pi_{\mathrm{BMAC}}`$):**

   $`\displaystyle c = \mathrm{Trunc}_{64}\!\Big(\mathrm{MAC}_k\!\big(\mathsf{Enc}_{\mathrm{addr}}(a) \parallel \mathsf{be}_{64}(t)\big)\Big).`$

   Verification tests whether $`c`$ equals the tag for any $`t_0 \in \mathcal{T}(\tau)`$ using constant-time equality. Security is identically $`N / 2^{64}`$ (matching LRW bit-for-bit) with arbitrary live $`L`$ updates and no birthday bound, at cost $`O(N)`$ MAC evaluations per verification — optimal for coarse quanta (e.g., $`q \in \{60\text{ s}, 10\text{ s}\}`$).

2. **Explicit-Tick Truncated MAC ($`\Pi_{\mathrm{TMAC}}`$):**
   Set $`b := \lceil \log_2 N \rceil`$ so that $`N = W + 1 \le 2^b`$, and define:

   $`\displaystyle c = \mathsf{be}_b(t \bmod 2^b) \parallel \mathrm{Trunc}_{64 - b}\!\Big(\mathrm{MAC}_k\!\big(\mathsf{Enc}_{\mathrm{addr}}(a) \parallel \mathsf{be}_{64}(t)\big)\Big).`$

   Verification parses $`t_{\mathrm{low}} \in \mathbb{Z}_{2^b}`$, computes $`d := (t(\tau) - t_{\mathrm{low}}) \bmod 2^b`$, rejects if $`d > W`$ or $`d > t(\tau)`$, sets $`t_0 := t(\tau) - d`$ (the unique tick in $`\mathcal{T}(\tau)`$ congruent to $`t_{\mathrm{low}} \pmod{2^b}`$), and verifies the $`(64 - b)`$-bit tag at $`t_0`$ in constant time. Cost is $`O(1)`$ per verification with forgery probability $`2^{-(64 - b)}`$ per online probe.

   *(Implementation note: because $`W \ge 1`$ implies $`N \ge 2`$, every practical window with $`W \le 2^{63} - 1`$ satisfies $`1 \le b \le 63`$. Letting `tag64` be the big-endian `u64` prefix of the MAC output, issue packs `((t & ((1u64 << b) - 1)) << (64 - b)) | (tag64 >> b)` in big-endian byte order. Verify decodes `c_u64` from big-endian bytes, extracts `t_low = c_u64 >> (64 - b)`, and computes `d = t.wrapping_sub(t_low) & ((1u64 << b) - 1)` — exact modulo $`2^b`$ because $`2^b \mid 2^{64}`$. Rejecting when `d > W || d > t` prevents unsigned underflow in `t_0 = t - d` when $`t(\tau) < W`$ immediately after startup, before comparing `c_u64 & ((1u64 << (64 - b)) - 1)` against `tag64 >> b` in constant time.)*

#### 8.5 Architectural Comparison ($`L = 120\text{ s}`$)

| Construction | Verify cost | $`\lambda_{\mathrm{online}}`$ at $`q = 1\text{ s}`$ | $`\lambda_{\mathrm{online}}`$ at $`q = 60\text{ s}`$ | Birthday rotation? | Constant-time & 256-bit PQ key? | Live $`L`$ resizing |
| :--- | :--- | ---: | ---: | :--- | :--- | :--- |
| **LRW-Blowfish ($`\Pi`$)** | $`O(1)`$ (1 PRF + 1 Blowfish) | **57.1 bits** | **62.4 bits** | Yes ($`q_{\max} \ll 2^{32}`$) | No (Blowfish S-boxes) | Any $`L \ge q`$ |
| **Bucketed MAC ($`\Pi_{\mathrm{BMAC}}`$)** | $`O(N)`$ MACs | **57.1 bits** *(121 checks)* | **62.4 bits** *(3 checks)* | No | Yes (BLAKE3 / HMAC) | Any $`L \ge q`$ |
| **Explicit-Tick MAC ($`\Pi_{\mathrm{TMAC}}`$)** | $`O(1)`$ (1 MAC) | **57.0 bits** *($`b = 7`$)* | **62.0 bits** *($`b = 2`$)* | No | Yes (BLAKE3 / HMAC) | Up to $`W \le 2^b - 1`$ |

## Date

2026-12-31

## References

- [BEP 15: UDP Tracker Protocol](https://www.bittorrent.org/beps/bep_0015.html)
- [EPIC #3286](https://github.com/torrust/torrust-tracker/issues/3286), the cryptography audit, its
  [specification](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md) and its
  [finding 09](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md)
- [Inject the UDP Connection-Cookie Cipher Instead of Using Global Statics](20261007085634_inject_the_udp_connection_cookie_cipher.md)
- [Shared Services Across Tracker Instances](20260727180000_shared_services_across_tracker_instances.md)
- [Separate Configuration Value Invariants from Consistency Validation](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md)
- [Tell Clients What They Can Act On and Keep Failure Detail on the Server](20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
- [Use BLAKE3 for Project-Defined Cryptographic Hashing](20270102085430_use_blake3_for_project_defined_cryptographic_hashing.md)
- Liskov, Rivest and Wagner, "Tweakable Block Ciphers", CRYPTO 2002: the LRW construction and the
  theorem that Theorem 2 of the specification uses
- Vaudenay, "On the Weak Keys of Blowfish", FSE 1996: the weak-key class of Section 8.1
