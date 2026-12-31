# UDP connection IDs

`torrust-tracker-udp-connection-id` is a standalone domain library for BitTorrent UDP trackers. It binds an opaque 64-bit
connection ID to the client's IP address and port for a guaranteed minimum
lifetime. It needs no per-client storage.

## Where it fits

The library owns time quantization and ID policy. The caller owns UDP framing
and chooses a lifetime per listener. See the [design decision](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md).

## Main API

Use `Config::new` with the clock quantum and the longest listener lifetime.
Create one `ConnectionIds` with that configuration, then call `listener` for
each socket. Use `issue` on connect and `verify` on announce and scrape. A
failed check returns `Ok(false)`. Drop a rate-limited packet before reporting
any client error. All listeners share the operation budget, clock and keys.

## Lifetime and load

The clock counts elapsed time since service startup. A listener with minimum
lifetime L and quantum q accepts ages from zero through W = ceil(L / q).
A tick starts on its lower boundary and expires at the start of tick W + 1
after issue. A tracker policy of 120 seconds and one-second ticks
gives more than 120 and at most 121 seconds of validity. The library accepts
other positive quanta up to the shortest lifetime. Making the tracker quantum
configurable remains open.

At fixed q a new listener handle can narrow or widen verification immediately.
An increase can readmit previously expired IDs. Reserve the largest lifetime
at startup to keep the retiring key long enough. Changing q requires a fresh
service and invalidates outstanding IDs.

Let G be the longest listener's (W + 1) q in seconds. A shared token bucket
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

## Key handling

The LRW construction uses independent random 32-byte keys for big-endian
Blowfish and HMAC-SHA-256. The first eight bytes of the endpoint MAC form
the tweak. Both the tick and the block use network byte order. The cipher's
variable-length constructor accepts the recommended 256 bits directly.
The OS supplies the key bytes through `getrandom` so startup can report
entropy failure. Startup prepares a standby key. A dedicated thread refills
that slot outside the packet lock and maintains deadlines during idle periods.
If a required key is unavailable, the service refuses the operation.

Raw buffers use `Zeroizing`. The cipher and hash enable zeroization on drop.
Retirement removes the key from admission at the first expired tick. The
last outstanding operation releases its schedule. Wiping is best effort
because compiler and OS copies can outlive an object.

Section 8.1 describes a weak-key class. The library samples uniformly because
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
