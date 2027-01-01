# UDP connection IDs

`torrust-tracker-udp-connection-id` is a standalone domain library for BitTorrent UDP trackers. It binds an opaque 64-bit
connection ID to the client's IP address and port for a guaranteed minimum
lifetime. It needs no per-client storage.

## Where it fits

The tracker selects `Construction::Tmac` explicitly at startup. Its clock and
256-bit key span every UDP listener. At the defaults of one second per tick
and a 120-second lifetime, the tracker sends seven public tick bits and 57
authentication bits. The longest configured window determines the split. See the [design decision](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md).

## Main API

Use `Config::new` with the clock quantum and the longest listener lifetime.
Create one `ConnectionIds` with that configuration, then call `listener` for
each socket. Use `issue` on connect and `verify` on announce and scrape. A
failed check returns `Ok(false)`. A local service failure is separate from a client error. All listeners share the clock and keys. LRW listeners also share admission.

## Choosing a construction

`ConnectionIds::new` selects LRW. Use `ConnectionIds::with_construction` to
choose `Construction::Bmac` or `Construction::Tmac` with the same configuration.
Each MAC service draws a fresh random 256-bit key, shares it across listeners and
drops it with the last handle. Changing construction requires a fresh service.
Both use HMAC-SHA-256 as a pseudorandom function over the canonical endpoint
followed by the full big-endian tick.

- BMAC transmits the first 64 bits. Verification scans every candidate from
  max(0, now − W) through now, accumulating constant-time comparisons with
  `subtle`. At one-second ticks and 120 seconds this costs up to 121 MACs.
  Choose a coarse quantum and enforce admission before verification to bound
  the CPU cost of unauthenticated packets.
- TMAC places the low b tick bits above the first 64 − b tag bits.
  The service reserves b = ceil(log2(maximum W + 1)) at startup. A ceiling of
  120 ticks reserves seven bits and leaves 57 tag bits, including for shorter
  listeners. Choose the smallest ceiling that covers planned lifetime changes.
  The public tick bits identify at most one candidate. Startup and age checks
  exclude impossible ticks. Verification computes one MAC, using tick zero
  as a dummy when no candidate exists, and compares the packed ID in constant
  time. Assuming HMAC is a pseudorandom function, the probability of a fresh
  forgery in N guesses is bounded by `N / 2^(64 - b)` plus the advantage in
  distinguishing HMAC from a random function. The tick reveals time modulo
  2^b.

Both check the exact candidate interval. Truncation permits tag collisions
between different ticks. The BMAC scan length depends on the public window and the current tick. The MAC services have no block schedule, rotation worker
or LRW operation budget.

## Lifetime and load

The clock counts elapsed time since service startup. A listener with minimum
lifetime L and quantum q accepts ages from zero through W = ceil(L / q).
A tick starts on its lower boundary and expires at the start of tick W + 1
after issue. The tracker defaults to 120 seconds and one-second ticks,
giving more than 120 and at most 121 seconds of validity. Set
`udp_tracker_server.connection_id_quantum_in_ms` in whole milliseconds
(default 1000, minimum 1). Each listener must cover at least one tick.
Restart the tracker to change q.

The tracker uses `Config::new` for both consistency checks and service startup.
`Config::DEFAULT_MINIMUM_TAG_BITS` sets the build minimum to 48 bits. To change
it, edit the constant in `src/config.rs` and rebuild. When changing it, update
the 48-bit examples in the operator guide and the edge tests in the UDP ID,
configuration and UDP core packages. The longest window fixes
the actual tick width b. TMAC starts only if 64 − b meets the minimum. With
this build, up to 16 tick bits fit, covering 65,535 ticks.

`Config::validate` checks the layout before key generation. Other package
callers can use `Config::with_minimum_tag_bits` to choose a per-service policy.
BMAC always supplies 64 bits. LRW has no separate tag and ignores the minimum.

| Longest lifetime | Quantum | Tick bits | Tag bits |
| --- | ---: | ---: | ---: |
| 120 s | 2 s | 6 | 58 |
| 120 s | 1 s | 7 | 57 |
| 120 s | 250 ms | 9 | 55 |
| 120 s | 2 ms | 16 | 48 |
| 65,535 s | 1 s | 16 | 48 |

At 1 ms, 120 seconds needs 17 tick bits and leaves 47 tag bits. This build
rejects that layout. Shorten the longest lifetime or increase the quantum
within the shortest listener lifetime.

At fixed q a new listener handle can narrow or widen verification immediately.
An increase can readmit previously expired IDs. TMAC lets a listener grow
through 2^b − 1 ticks, including spare values in its startup field. A larger
window needs a new service. LRW and BMAC enforce the configured ceiling.
Changing the quantum requires a new key and invalidates outstanding IDs.
In the tracker, b is fixed once from the longest configured window at startup.
A live update cannot consume any tag bits, even when the actual width
exceeds the minimum. A larger tick field needs a restart. The explicit tick
occupies 1 through 63 bits. Both MAC services operate independently of the
LRW retirement budget.

### LRW admission and rotation

For LRW, let G be the longest listener's (W + 1) q in seconds. A shared token bucket
allows a burst of 1,024 and refills at floor((2^25 − 1,025) / G) operations
per second. For G = 121 this gives 277,300 operations per second. A larger
window lowers the rate. Configuration fails if the rate would fall below one.

Rotation occurs after 2^25 admissions or the greater of one hour and G.
A verification reserves one operation on each live key, even on failure.
The budget during retirement stays below 2^25 because even a full bucket
plus G seconds of refill falls short of that many operations. Thus each key
stays within 2^26 uses. The same bound prevents rotation before the previous
grace interval ends. Both keys accept the boundary tick. The retiring key
accepts only earlier ticks and that boundary, through age W. Each listener
applies its own age check.

The rate, retiring slot, operation limits and worker belong to LRW.
Its startup checks the retirement budget before creating keys or a thread.

## Key handling

TMAC and BMAC hold one random HMAC key until the last listener or service
handle drops. Restarting creates a new key. The schedule, replacement thread
and retry behavior below apply only to LRW.

The LRW construction uses independent random 32-byte keys for big-endian
Blowfish and HMAC-SHA-256. The first eight bytes of the endpoint MAC form
the tweak. Both the tick and the block use network byte order. The cipher's
variable-length constructor accepts the recommended 256 bits directly.
The OS supplies the key bytes through `getrandom` so startup can report
entropy failure. Startup prepares a standby key. A dedicated thread refills
that slot outside the packet lock and maintains deadlines during idle periods.
The worker belongs to the standalone library and joins on last drop, independently
of the host runtime. A failed refill retries after one second with exponential
backoff up to one minute. Current keys remain usable within their budgets.
At a rotation deadline the service drops requests until a fresh key is ready.

Raw buffers use `Zeroizing`. The cipher and hash enable zeroization on drop.
Retirement removes the key from admission at the first expired tick. The
last outstanding operation releases its schedule. Wiping is best effort
because library, compiler and OS copies can outlive an object.

Section 8.1 of the linked UDP connection ID ADR describes a weak-key class. The library samples uniformly because
the full-round cipher has no practical break from this class and the public
API keeps its tables private. Software Blowfish uses key-dependent table
lookups. Deployments with local cache-timing attackers in scope should use
a constant-time MAC construction.

## Stability

The public API may change in a minor release while the version is 0.x.

## Documentation

- [API documentation](https://docs.rs/torrust-tracker-udp-connection-id)
- [Package catalog](https://github.com/torrust/torrust-tracker/blob/develop/docs/packages.md#package-catalog)

## License

[AGPL-3.0-only](LICENSE).
