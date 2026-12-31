---
doc-type: guide
last-updated-utc: 2026-10-27
---

# Migrating from Configuration v2.0.0 to v3.0.0

Torrust Tracker now activates configuration schema `3.0.0` at runtime. A running
tracker accepts v3 configuration only: a file declaring `schema_version = "2.0.0"`
is rejected. V3 also rejects unknown fields, so remove obsolete v2 keys rather
than leaving them in place.

All shipped configuration templates now declare schema v3. Use the template
matching the intended deployment and migrate any separately maintained v2
configuration before loading it with the active runtime.

## Quick reference

| v2 field / section           | v3 equivalent                                                    | Subissue | Status |
| ---------------------------- | ---------------------------------------------------------------- | -------- | ------ |
| `[core.net]` (global)        | Per-tracker `[http_trackers.network]` / `[udp_trackers.network]` | #1640    | Active |
| `tsl_config`                 | `tls_config`                                                     | #1981    | DONE   |
| No public URL field          | `public_url` on HTTP trackers, UDP trackers, and HTTP API        | #1417    | DONE   |
| `on_reverse_proxy` (global)  | Per-HTTP-tracker `network.on_reverse_proxy`                      | #1640    | DONE   |
| No logging style option      | `[logging] trace_style`                                          | #889     | DONE   |
| `threshold`                  | `trace_filter`                                                   | #889     | DONE   |
| No connection ID policy      | `[udp_tracker_server] connection_id_validation`                  | #1136    | DONE   |
| `cookie_lifetime` | `[[udp_trackers]] cookie_lifetime` | Step 6 | DONE |
| No shared clock resolution | `[udp_tracker_server] connection_id_quantum_in_ms` (default 1000) | Step 6 | DONE |
| No minimum tag width | `[udp_tracker_server] connection_id_minimum_tag_bits` (default 48) | Step 6 | DONE |
| Hardcoded IP bans interval   | `[udp_tracker_server] ip_bans_reset_interval_in_secs`            | #1453    | Active |
| Per-listener UDP error limit | `[udp_tracker_server] max_connection_id_errors_per_ip`           | #2083    | Active |
| Flat `[core.database]`       | Database enum with per-driver config                             | #1490    | DONE   |
| No announce `ip` opt-in      | Per-HTTP-tracker `use_ip_from_query_string`                      | #1987    | Active |
| Unbounded announce interval  | `[core.announce_policy] interval` / `interval_min` ≤ `2147483647` | #2466    | Active |
| Fixed shutdown timings       | Optional `[application.shutdown]` budgets                        | #2668    | Active |
| TLS 1.2 and 1.3 accepted     | TLS 1.3 only; optional `min_tls_version = "1.2"` per `tls_config`  | #3357    | Active |

## Practical migration sequence

1. Copy the deployed v2 file and change `metadata.schema_version` to `"3.0.0"`.
2. Rename `logging.threshold` to `logging.trace_filter` and rename every
   `tsl_config` table to `tls_config`.
3. Remove `[core.net]`; add per-listener `network` tables where the old global
   settings or listener `ipv6_v6only` values apply.
4. Move UDP listener error limits into one `[udp_tracker_server]` table.
5. Convert `[core.database]` for its selected driver. Do not copy a network
   database URL into v3.
6. Review each HTTP listener's `use_ip_from_query_string`; leave it disabled
   unless trusting a client-provided peer address is intentional.
7. Add optional public URLs for externally reachable services and validate the
   converted configuration. Omit `[core.database]` for a public deployment
   that does not enable a persistence-backed capability; otherwise configure
   its selected database explicitly.
8. Decide for each listener with a `tls_config` whether it must still accept
   TLS 1.2 clients; they are refused by default (step 13).

## Step 1: Update the schema version

Change the `schema_version` in your config file:

```toml
# v2
[metadata]
schema_version = "2.0.0"

# v3
[metadata]
schema_version = "3.0.0"
```

The tracker runs the v3 schema at runtime and rejects configs with a schema
version other than `3.0.0`. V2 is not a fallback schema. V3 also rejects
unknown fields, so remove renamed and moved v2 keys instead of retaining them.

## Step 2: Fix the TLS config typo

**Subissue**: #1981 — `tsl_config` → `tls_config`

The v2 schema contained a typo: `tsl_config`. This is corrected to `tls_config`
in v3. If your config has a `[http_trackers.tsl_config]` or
`[http_trackers.tls_config]` section, use the corrected name:

```toml
# v2 (typo)
[http_trackers.tsl_config]
ssl_cert_path = "..."
ssl_key_path = "..."

# v3 (corrected)
[http_trackers.tls_config]
ssl_cert_path = "..."
ssl_key_path = "..."
```

V3 rejects the misspelled `tsl_config` key. The corrected table remains nested
under the HTTP tracker or API that it configures; it is not a top-level table.
For example, use `[http_api.tls_config]` for API TLS.

## Step 3: Replace the global network block

**Subissue**: #1640 — Per-HTTP-tracker `on_reverse_proxy` setting

The global `[core.net]` section (including `on_reverse_proxy` and
`external_ip`) is **removed** in v3. These settings, and listener
`ipv6_v6only`, move to per-tracker `network` blocks.

```toml
# v2
[core.net]
on_reverse_proxy = true
external_ip = "1.2.3.4"

# v3 — each tracker gets its own network block
[[http_trackers]]
bind_address = "0.0.0.0:7070"

[http_trackers.network]
on_reverse_proxy = true
external_ip = "1.2.3.4"
ipv6_v6only = false

[[udp_trackers]]
bind_address = "0.0.0.0:6969"

[udp_trackers.network]
external_ip = "1.2.3.4"
ipv6_v6only = false
```

`on_reverse_proxy` is an HTTP address-resolution policy: enable it only for an
HTTP listener behind a trusted proxy, because the listener then trusts the
proxy-provided `X-Forwarded-For` address. `external_ip` is per listener and is
used when a loopback peer needs the tracker's reachable address; wildcard
addresses (`0.0.0.0` and `::`) are invalid. `ipv6_v6only = true` requires a
separate IPv4 listener if IPv4 traffic must be accepted. If the v2 defaults
were suitable, you can omit the `network` block entirely.

## Step 4: Add public URL fields (optional)

**Subissue**: #1417 — Include public service URL in configuration

You can declare each service's externally reachable URL. This is optional and
does not change its bind address, TLS configuration, reverse-proxy policy, or
routing. Use the public scheme, host, port, and path rather than an internal
bind address.

```toml
[[http_trackers]]
bind_address = "0.0.0.0:7070"
public_url = "https://tracker.example.com:443/announce"

[[udp_trackers]]
bind_address = "0.0.0.0:6969"
public_url = "udp://tracker.example.com:6969/announce"

[http_api]
bind_address = "127.0.0.1:1212"
public_url = "https://api.example.com:443"
```

The `public_url` field is typed — scheme validation is enforced at
deserialization. HTTP trackers and the HTTP API require `http` or `https`;
UDP trackers require `udp`. Configuring a public URL does not expose a new
listener. Runtime observability of configured public URLs is delivered
separately.

## Step 5: Update the logging configuration

**Subissue**: #889 — New config option for logging style

Two changes in the `[logging]` section:

1. **Rename** `threshold` → `trace_filter`
2. **Add** `trace_style` (optional, defaults to `"json"`)

```toml
# v2
[logging]
threshold = "info"

# v3
[logging]
trace_filter = "info"
trace_style = "json"
```

Supported `trace_style` values:

| Value       | Description                                  |
| ----------- | -------------------------------------------- |
| `"json"`    | One flat JSON object per line (default)      |
| `"full"`    | Standard human-readable text                 |
| `"pretty"`  | Pretty-printed text, several lines per event |
| `"compact"` | Compact single-line text                     |

The logs go to standard error, without colour codes. See [docs/logging.md](../../../docs/logging.md).

> **Breaking**: The old `threshold` key is rejected by v3. If you omit
> `trace_filter`, its value defaults to `info` in the schema, but the v3 loader
> requires an explicit value in a deployed configuration.

## The configuration crate no longer installs a subscriber

The crate describes the `[logging]` section (`trace_filter` and `trace_style`) and nothing more: the
`logging::setup` function that installed the global `tracing` subscriber was removed, and the crate
has no `tracing-subscriber` dependency. A project that called it must install its own subscriber
and map the two values itself. A minimal setup that writes JSON lines on standard error needs the `json` feature of `tracing-subscriber` (`tracing-subscriber = { version = "0.3", features = ["json"] }`):

```rust
tracing_subscriber::fmt()
    .json()
    .with_writer(std::io::stderr)
    .init();
```

The tracker does this in `torrust_tracker_lib::bootstrap::logging` (the flat record, the text
styles and the `trace_filter` handling); see [docs/logging.md](../../../docs/logging.md).

## Step 6: Configure UDP connection ID validation

**Subissue**: #1136 — Add configurable UDP connection ID validation policy

The v3 schema adds an optional `connection_id_validation` field to
`[udp_tracker_server]`. If omitted, the default is `"strict"` (same as
v2 behaviour).

```toml
# v2 — no equivalent; always strict

# v3 — explicit policy (optional)
[udp_tracker_server]
connection_id_validation = "strict"
connection_id_minimum_tag_bits = 48
connection_id_quantum_in_ms = 1000
```

Supported values: `"strict"`, `"disabled"`. Use `"disabled"` only for
isolated compatibility listeners that accept non-compliant clients.

### UDP connection ID lifetime and tag length

Set `cookie_lifetime` in each `[[udp_trackers]]` entry, for example
`cookie_lifetime = { secs = 120, nanos = 0 }`. Set `connection_id_quantum_in_ms`
once in `[udp_tracker_server]`. All UDP sockets share the same clock and key.
The default is 1000 milliseconds. Use a positive whole number of milliseconds.
Millisecond precision supports expiry control below one second without spending
extra tick bits on finer timing. TOML accepts integers up to 9,223,372,036,854,775,807. The shortest listener
usually sets a much smaller upper bound.

**Before upgrading**, check every lifetime L against the shared quantum q.
An existing lifetime below one second fails with the default. Lower the quantum
to cover the shortest listener or increase that lifetime. For a 500 ms listener
and another at 120 seconds, set `connection_id_quantum_in_ms = 500` and
check the longest listener again. Restart after changing the quantum.
Outstanding IDs expire when the process replaces the key.

Round each lifetime up to ticks, W = ceil(L / q). Each L must cover at least q.
An ID is valid from its issue tick through
age W inclusive. Its validity lasts more than W × q and at most (W + 1) × q.
Choose a smaller quantum to reduce the variation in expiry time.

At startup the largest W across all sockets determines b, the number of bits
needed to represent W. The tracker sends b low tick bits in the high field of
the ID. These bits are visible. The remaining 64 − b bits authenticate the
full tick, IP address and UDP port with HMAC-SHA-256. Every socket uses the
same layout, including sockets with shorter windows.

Set `connection_id_minimum_tag_bits` in `[udp_tracker_server]` to an integer
from 1 through 63. If omitted, the minimum is 48 bits. At least one
tick bit is needed even when L equals q. For a requested minimum m, the
largest permitted W is 2^(64 − m) − 1. The default reserves at least 48 bits
to authenticate each ID across all listeners. Startup fails if the shared
layout leaves fewer. The following table uses that default.

| Longest lifetime | Quantum | Ticks | Tick bits | Tag bits |
| --- | ---: | ---: | ---: | ---: |
| 120 s | 1 ms | 120,000 | 17 | 47 (below default) |
| 120 s | 2 ms | 60,000 | 16 | 48 |
| 120 s | 10 ms | 12,000 | 14 | 50 |
| 120 s | 250 ms | 480 | 9 | 55 |
| 120 s | 500 ms | 240 | 8 | 56 |
| 120 s (default) | 1 s | 120 | 7 | 57 |
| 120 s | 2 s | 60 | 6 | 58 |
| 600 s | 1 s | 600 | 10 | 54 |
| 65,535 s | 1 s | 65,535 | 16 | 48 |
| 131,070 s | 2 s | 65,535 | 16 | 48 |

The cut moves with the minimum. At 47 bits, 120 seconds with a 1 ms quantum
fits in 17 tick bits. At 58 bits, the default 120 seconds with 1 s ticks
fails because only 57 bits remain. Shorten the longest lifetime, increase the
quantum within the shortest listener or lower the minimum. Lowering the
minimum allows shorter tags. Each bit lost doubles the ideal chance per guess.

The tracker reads lifetimes at startup. Restart after changing any lifetime.
Startup sizes the shared layout again and replaces the key. Clients must
reconnect because outstanding IDs become invalid. Check `connection_id_minimum_tag_bits`,
`connection_id_quantum_in_ms`, `tick_bits` and `tag_bits`
in the startup log. Verification costs one MAC regardless of lifetime.

Assuming HMAC behaves as a pseudorandom function, each new guess has at most
one chance in 2 to the power of the tag length in the ideal model. Keeping
at least 48 bits limits a billion guesses to less than one chance in 280,000.
Keep upstream traffic limits in place to bound the number of guesses.

## Step 7: Configure IP bans reset interval

**Subissue**: #1453 — IP bans reset interval configurable

The v3 schema adds `ip_bans_reset_interval_in_secs` to
`[udp_tracker_server]`. The default is `86400` (24 hours), matching the
previous hardcoded value.

```toml
# v2 — no equivalent; hardcoded to 24 hours

# v3 — explicit (optional)
[udp_tracker_server]
ip_bans_reset_interval_in_secs = 86400
```

The setting is active at runtime. It must be at least `3600` seconds.

## Step 8: Move the UDP connection-ID error limit to the shared server section

**Subissue**: #2083 — Move UDP connection-ID error limit to shared server configuration

In v2, `max_connection_id_errors_per_ip` appears in every `[[udp_trackers]]`
entry. In v3, it must be declared once in `[udp_tracker_server]`. The tracker
uses one shared ban service for all UDP listeners, so a per-listener value would
misrepresent the effective policy and could make it depend on listener order.

```toml
# v2 — remove this field from every listener
[[udp_trackers]]
bind_address = "0.0.0.0:6969"
max_connection_id_errors_per_ip = 10

[[udp_trackers]]
bind_address = "0.0.0.0:6970"
max_connection_id_errors_per_ip = 10

# v3 — declare the shared policy once
[udp_tracker_server]
max_connection_id_errors_per_ip = 10
```

The default remains `10`. V3 rejects the old listener-scoped field rather than
accepting repeated values. All UDP listeners share this limit and one ban
service, so listener declaration order cannot change the effective policy.

## Step 9: Update the database configuration

**Subissue**: #1490 — Decompose v3 database configuration

The v3 `path` field is replaced by driver-specific fields. This makes the
database connection explicit and removes the requirement to percent-encode
password characters in a URL.

```toml
# v2 — a filesystem path or credential-bearing URL shared one field name
[core.database]
driver = "mysql"
path = "mysql://db_user:db_user_secret_password@mysql:3306/torrust_tracker"

# v3 — fields match the selected database driver
[core.database]
driver = "mysql"
host = "mysql"
port = 3306 # optional; defaults to 3306 for MySQL and 5432 for PostgreSQL
user = "db_user"
password = "db_user_password" # mandatory and non-empty
database = "torrust_tracker"

[core.database.tls]
mode = "verify_full" # mandatory, see below
```

PostgreSQL uses the same component fields and defaults an omitted `port` to
`5432`:

```toml
# v2
[core.database]
driver = "postgresql"
path = "postgresql://postgres:postgres_password@postgres:5432/torrust_tracker"

# v3
[core.database]
driver = "postgresql"
host = "postgres"
user = "postgres"
password = "postgres_password"
database = "torrust_tracker"

[core.database.tls]
mode = "verify_full"
```

SQLite retains its filesystem `path`:

```toml
[core.database]
driver = "sqlite3"
path = "/var/lib/torrust/tracker/database/sqlite3.db"
```

### The TLS mode of MySQL and PostgreSQL connections

**This is a breaking change for MySQL and PostgreSQL installations: the tracker does not start until
you add a `mode`.** Earlier releases had no setting for this. If your v2 database URL carried TLS
options of the driver, choose a mode at least as strict as what they asked for.

`[core.database.tls]` has a mandatory `mode`, one of `disabled`, `preferred`, `required`,
`verify_ca` and `verify_full`, and an optional `ca_cert_path`. `verify_full` is recommended.
SQLite does not accept the table. See
[TLS for database connections](../../../docs/database-tls.md).

### Optional database representation and runtime behavior

V3 permits an omitted `[core.database]` table. The active runtime honors that
optional value: a public deployment can run without a database driver,
database file, network database connection, migration, or persistence-backed
service when all persistence-backed capabilities are disabled.

An omitted database is invalid when a required capability is enabled. Configure
`[core.database]` when `core.listed`, `core.private`, or
`core.tracker_policy.persistent_torrent_completed_stat` is `true`. Startup
rejects these combinations before application composition, naming the unmet
requirement.

The supported container entrypoint defaults to its public no-persistence v3
template when no database-driver override is supplied. A mounted
`tracker.toml` remains authoritative; the entrypoint neither replaces it nor
creates SQLite storage solely because an override is present.

This is a breaking configuration change: MySQL and PostgreSQL URLs are not
accepted in v3. Move their URL components into the fields above. Do not use an
empty password: loading rejects missing and empty network database passwords.

## Step 10: Configure HTTP announce IP trust policy

**Subissue**: #1987 — Use peer IP from the HTTP announce `ip` parameter

V3 adds `use_ip_from_query_string` to each `[[http_trackers]]` entry. It
defaults to `false`. With the default, an absent `ip` parameter uses the
normal address-resolution path and any `ip` value is rejected, a valid IPv4 or
IPv6 literal included. When enabled, an `ip` value must be an IPv4 or IPv6
literal and becomes the peer address. Under either setting an empty `ip=`, a
DNS name and any other value that is not an IP literal are rejected with a
failure reason. Today, when a request repeats `ip`, only its first value is read
and validated; later values are not decoded or validated, but every parameter
must still be a name and a value separated by exactly one `=`. Issue [#3234](https://github.com/torrust/torrust-tracker/issues/3234) decided to reject a repeated scalar announce
parameter, `ip` included.

**Change against the released `v3.0.0`**: the released `v3.0.0` reads no `ip`
parameter, so a client that sends one is accepted there. This version rejects
a non-empty `ip` with the default setting, and rejects an empty first `ip=`
under either setting.
A client that sends `ip` to a tracker that has `use_ip_from_query_string`
disabled must stop sending it.

```toml
[[http_trackers]]
bind_address = "127.0.0.1:7070"
use_ip_from_query_string = true
```

Enabling this setting trusts a client-supplied address and allows a remote
client to register an arbitrary IP in the peer list. Leave it disabled for
public or untrusted deployments; use it only in a controlled deployment that
requires this BEP 3 compatibility behaviour.

For an announce that is accepted, the peer address is:

1. The query `ip` literal, when the setting is enabled and the parameter is
   present.
2. Otherwise the resolved client address: the rightmost `X-Forwarded-For`
   address when `network.on_reverse_proxy = true`, else the direct connection
   address.
3. When that resolved address is a loopback address and the listener sets
   `network.external_ip`, `network.external_ip` replaces it.

An absent `ip` uses steps 2 and 3.

## Step 11: Keep announce intervals within `2147483647` seconds

**Subissue**: #2466 — Bound announce intervals to what every delivery protocol can encode

`[core.announce_policy] interval` and `interval_min` must not exceed
`2147483647` seconds (`i32::MAX`, about 68 years). BEP 15 encodes the UDP
announce interval as a signed 32-bit integer, the tightest limit among the
supported delivery protocols, so the tracker applies one bound to every
protocol. Older versions accepted larger values and sent a clamped or
protocol-dependent interval; v3 rejects them when the configuration loads.

```toml
# v2 — any u32 value was accepted
# v3 — rejected above 2147483647
[core.announce_policy]
interval = 120
interval_min = 120
```

The error names the rejected value, the limit, and the configuration key.

## Step 12: Review the shutdown budgets (new, optional)

**Issue**: #2668 — Configure shutdown policy and deployment contract

V3 adds an optional `[application.shutdown]` table. A v2 file has no equivalent
and needs no change: every key is optional and the defaults below apply. They
differ from the values the tracker used before, so review them if your
deployment stops the tracker with a short grace period or serves slow clients.

```toml
[application.shutdown]
deadline_in_secs = 25
http_drain_in_secs = 15
udp_request_drain_in_secs = 5
event_listener_drain_in_secs = 5
```

| Behavior          | Before                                                                | With the defaults                                              |
| ----------------- | --------------------------------------------------------------------- | -------------------------------------------------------------- |
| Process deadline  | 10 seconds, fixed                                                     | 25 seconds                                                     |
| HTTP and REST API | Connections drained for up to 90 seconds                              | 15 seconds                                                     |
| Health check API  | Connections drained for up to 5 seconds                               | 15 seconds, shared with the HTTP drain                         |
| Exit code         | `0` after any shutdown, also when a component failed or was aborted    | `0` only after a complete stop, otherwise `1`                  |

Every value is a whole number of seconds from 1 to 3600. The tracker refuses to
start unless `max(http_drain_in_secs, udp_request_drain_in_secs) +
event_listener_drain_in_secs` is below `deadline_in_secs`. The container
runtime must wait at least `deadline_in_secs` plus 5 seconds before it sends
`SIGKILL`; see [Stopping the Tracker](../../../docs/containers.md#stopping-the-tracker).

## Step 13: Decide whether a TLS listener must accept TLS 1.2 (behavior change)

**Issue**: #3357 — TLS 1.3 is the default minimum version of the TLS listeners

This step needs no change to the file, but the behavior changes. With a v2
configuration an HTTP tracker or REST API listener with a TLS table accepted TLS
1.2 and TLS 1.3. In v3 it accepts **TLS 1.3 only** by default: a client that
offers only TLS 1.2 is refused during the handshake with the `protocol_version`
alert.

To accept TLS 1.2 clients as well, add the optional `min_tls_version` to the
`tls_config` of each listener that needs it:

```toml
[http_trackers.tls_config]
ssl_cert_path = "/etc/torrust/tracker/tls/tracker.crt"
ssl_key_path = "/etc/torrust/tracker/tls/tracker.key"
min_tls_version = "1.2" # optional; the default is "1.3"
```

| Value             | The listener accepts | Startup log                         |
| ----------------- | -------------------- | ----------------------------------- |
| omitted or `"1.3"` | TLS 1.3              | nothing                             |
| `"1.2"`           | TLS 1.2 and TLS 1.3  | one `WARN` line for that listener   |

Any other value, the number `1.2` included, is a configuration error. A TLS 1.2
connection cannot use post-quantum key exchange, which is why it is no longer
accepted without a decision of the operator.

Known clients that need `"1.2"`:

- the official Windows builds of aria2;
- clients that use the Windows system TLS on Windows 10 or Windows Server 2016
  and 2019;
- clients linked against OpenSSL older than 1.1.1, the system OpenSSL of Ubuntu
  16.04, Debian 8 and 9, and CentOS 7;
- libtorrent 1.2 built with Boost older than 1.64.

Several clients are unknown, and nobody measured how much tracker traffic still
uses TLS 1.2.

**Behind a reverse proxy.** If the proxy terminates TLS and talks plain HTTP to
the tracker, nothing changes: the proxy decides which versions clients may use.
If the proxy talks TLS to the tracker, the proxy is the TLS client. Make it
offer TLS 1.3 first: nginx older than 1.23.4 does not offer it to an upstream by
default and needs `proxy_ssl_protocols TLSv1.2 TLSv1.3;`. Allow TLS 1.2 on the
tracker listener only if the proxy cannot.

**Environment override.** For the REST API the option can be set with
`TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION`; the
value keeps its double quotes (`'"1.2"'` in a shell), because a bare `1.2` is
read as a number and refused. An HTTP tracker cannot be reached by an override:
set the option in the file or in `TORRUST_TRACKER_CONFIG_TOML`.

## Complete representative v3 configuration

This configuration shows a direct TLS HTTP tracker, one UDP listener, an HTTP
API, per-listener topology, shared UDP policies, and explicit SQLite
persistence. Replace paths, names, tokens, and addresses before production use.

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"
trace_style = "json"

[core]
inactive_peer_cleanup_interval = 600
listed = false
private = false
tracker_usage_statistics = true

[core.announce_policy]
interval = 120
interval_min = 120
max_peers_per_announce = 74

[core.tracker_policy]
max_peer_timeout = 900
persistent_torrent_completed_stat = false
remove_peerless_torrents = true

# Keep this explicit while the fixed-SQLite compatibility bridge is active.
[core.database]
driver = "sqlite3"
path = "/var/lib/torrust/tracker/database/sqlite3.db"

[udp_tracker_server]
connection_id_validation = "strict"
connection_id_minimum_tag_bits = 48
connection_id_quantum_in_ms = 1000
ip_bans_reset_interval_in_secs = 86400
max_connection_id_errors_per_ip = 10

[[udp_trackers]]
bind_address = "0.0.0.0:6969"
tracker_usage_statistics = true
public_url = "udp://tracker.example.com:6969"

[udp_trackers.network]
external_ip = "203.0.113.10"
ipv6_v6only = false

[[http_trackers]]
bind_address = "0.0.0.0:7070"
tracker_usage_statistics = true
use_ip_from_query_string = false
public_url = "https://tracker.example.com/announce"

[http_trackers.network]
external_ip = "203.0.113.10"
on_reverse_proxy = false
ipv6_v6only = false

[http_trackers.tls_config]
ssl_cert_path = "/etc/torrust/tracker/tls/tracker.crt"
ssl_key_path = "/etc/torrust/tracker/tls/tracker.key"

[http_api]
bind_address = "127.0.0.1:1212"
public_url = "https://api.tracker.example.com"

[http_api.access_tokens]
admin = "replace-with-a-secret"

[health_check_api]
bind_address = "127.0.0.1:1313"
```

## Migration checklist

Use this checklist to verify your configuration is ready for v3:

- [ ] `schema_version` set to `"3.0.0"`
- [ ] `tsl_config` renamed to `tls_config` (if applicable)
- [ ] Global `[core.net]` replaced with per-tracker `network` blocks
- [ ] `on_reverse_proxy` moved to per-HTTP-tracker `network` block (if `true`)
- [ ] `external_ip` moved to per-tracker `network` blocks (if set)
- [ ] Listener `ipv6_v6only` moved to `network.ipv6_v6only` (if set)
- [ ] `max_connection_id_errors_per_ip` moved from every `[[udp_trackers]]` entry to `[udp_tracker_server]` (if set)
- [ ] `threshold` renamed to `trace_filter` in `[logging]`
- [ ] `trace_style` added to `[logging]` (optional, defaults to `"json"`)
- [ ] `public_url` added to trackers and API (optional, recommended for reverse proxies)
- [ ] `connection_id_validation` reviewed in `[udp_tracker_server]` (optional, defaults to `"strict"`)
- [ ] Every UDP lifetime covers the quantum and the shared tag meets `connection_id_minimum_tag_bits` (default 48). See Step 6.
- [ ] `ip_bans_reset_interval_in_secs` reviewed in `[udp_tracker_server]` (optional, defaults to `86400`)
- [ ] `use_ip_from_query_string` left disabled unless client-supplied peer IPs are trusted
- [ ] `interval` and `interval_min` in `[core.announce_policy]` are at most `2147483647`
- [ ] `[application.shutdown]` budgets reviewed (optional; the container runtime waits at least `deadline_in_secs` plus 5 seconds)
- [ ] TLS listeners reviewed: TLS 1.2 clients are refused unless the listener sets `min_tls_version = "1.2"`
- [ ] Network database URLs replaced with component fields; database passwords are non-empty
- [ ] Explicit SQLite configuration retained during the fixed-SQLite bridge period

## References

- [EPIC #1978 — Configuration Overhaul](../../../docs/issues/closed/1978-configuration-overhaul-epic/EPIC.md)
- [Issue #1980 — Runtime activation and final cleanup](../../../docs/issues/closed/1980-1978-configuration-overhaul-final-cleanup/ISSUE.md)
- [Issue #1987 — HTTP announce query-IP policy](../../../docs/issues/closed/1987-add-config-option-to-use-ip-from-announce-query-string/ISSUE.md)
- [ADRs](../../../docs/adrs/README.md)
