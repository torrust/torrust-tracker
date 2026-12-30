---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3356-3286-database-tls-mode/ISSUE.md
last-updated-utc: "2026-12-28 14:15"
---

# Manual Verification Evidence

## Purpose

Record of the manual scenarios M1 to M6 of the specification, run against the implementation.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28, 14:04 to 14:14.
- Artifact under test: V1 and V3 to V6 used a debug build of the branch at the commit "fix(tracker-core):
  [#3356] count every certificate block of the CA file". V2 used a release container image built
  from the branch before that commit, which changes the CA file check and the tests, not the
  configuration loading that V2 exercises.
- Operating system: Linux 7.0.0-56-generic x86_64. `rustc 1.100.1`. Docker 28.3.3.
- Images: `mysql:8.4`, `postgres:17`.
- Certificates: a throwaway authority and a `localhost` server certificate created with the commands of
  [the worked examples](../../../database-tls.md#worked-examples), plus a second authority for the
  "other CA" case. No key is recorded here.
- The tracker ran with the configuration below, with `ca_cert_path` set to the throwaway `ca.pem`. It
  is the configuration of the worked example plus `persistent_torrent_completed_stat`, so that an
  announce writes to the database.

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"

[core]
listed = false
private = false

[core.database]
driver = "mysql"
host = "localhost"
port = 3306
user = "root"
password = "example"
database = "torrust_tracker"

[core.database.tls]
mode = "verify_full"
ca_cert_path = "/path/to/db-tls/ca.pem"

[[http_trackers]]
bind_address = "127.0.0.1:7070"

[core.tracker_policy]
persistent_torrent_completed_stat = true
```

- Each run started the binary with `TORRUST_TRACKER_CONFIG_TOML_PATH` set to the file, waited for the
  HTTP tracker or for the process to exit, and, where it was running, sent `event=started` and
  `event=completed` announces and stopped it with SIGINT. The log lines below are the `error` and
  `message` fields of the JSON log, unedited.

## Verification Processes

### V1 - M1: upgrade without a mode

- Initial state: a MySQL configuration valid before this change (the file above without the `tls` table
  and the tracker policy).
- Status: `DONE`

#### Observed Result

```text
EXITED with 2
Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not load the tracker configuration. Fix the configured TOML source and try again: Failed processing the configuration: network database configuration requires `mode` in `[core.database.tls]`: one of `disabled`, `preferred`, `required`, `verify_ca`, `verify_full` (`verify_full` is recommended). See docs/database-tls.md in the tracker repository for key \"default.core.database\" in base.toml TOML file
```

#### Conclusion

As expected: the tracker exits and the message says what to add.

### V2 - M2: the container without a mode

- Status: `DONE`

#### Steps Performed

1. `docker run --rm --network tracker-m2 -e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=mysql torrust-tracker:3356`
2. Started `mysql:8.4` on the same network with the alias `mysql` and the user and database of the packaged
   configuration.
3. The same command as step 1, detached, adding
   `-e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE=required`.

#### Observed Result

```text
step 1: exit 2
... network database configuration requires `mode` in `[core.database.tls]`: one of `disabled`, `preferred`, `required`, `verify_ca`, `verify_full` (`verify_full` is recommended). See docs/database-tls.md in the tracker repository for key \"CORE.DATABASE\" in `TORRUST_TRACKER_CONFIG_OVERRIDE_` environment variable(s)
step 3: Up 8 seconds (healthy)
database TLS mode `required`: the connection is encrypted but the server is not verified
No services enabled in configuration
SHOW TABLES: _sqlx_migrations, keys, torrent_aggregate_metrics, torrents, whitelist
```

#### Conclusion

As expected: without the variable the container exits; with it, it connects and migrates.

### V3 - M3: MySQL with `verify_full`

- Status: `DONE`

#### Steps Performed

1. Started MySQL as in the worked example (TLS only).
2. Ran the tracker with the configuration above, announced, and read the `torrents` table.
3. Ran it again with `ca_cert_path` naming the other authority.

#### Observed Result

```text
step 2: RUNNING
id    info_hash    completed
1    112233445566778899aabbccddeeff0011223344    1
stopped with exit 0
step 3: EXITED with 1
... Failed to connect to MySQL database: error occurred while attempting to establish a TLS connection: error:0A000086:SSL routines:tls_post_process_server_certificate:certificate verify failed:../ssl/statem/statem_clnt.c:2124: (self-signed certificate in certificate chain)
```

#### Conclusion

As expected.

### V4 - M4: PostgreSQL with `verify_full`

- Status: `DONE`

#### Steps Performed

1. Started PostgreSQL as in the worked example.
2. Ran the tracker with `driver = "postgresql"`, `port = 5432`, `user = "postgres"`, announced, and read
   the `torrents` table.
3. Ran it again with `host = "127.0.0.1"`, which the certificate does not name.

#### Observed Result

```text
step 2: RUNNING
 id |                info_hash                 | completed
----+------------------------------------------+-----------
  1 | 112233445566778899aabbccddeeff0011223344 |         1
stopped with exit 0
step 3: EXITED with 1
... error occurred while attempting to establish a TLS connection: error:0A000086:SSL routines:tls_post_process_server_certificate:certificate verify failed:../ssl/statem/statem_clnt.c:2124: (IP address mismatch)
```

#### Conclusion

As expected. No warning or error was logged in step 2.

### V5 - M5: the traffic is encrypted

- Status: `DONE`
- Deviation from the specification: `tcpdump` needs root, which the session did not have. The traffic was
  captured with a TCP relay on `127.0.0.1:13306` that wrote every byte in both directions to a file and
  forwarded it to the database port. The tracker connected through the relay.

#### Steps Performed

1. Started `mysql:8.4` without requiring TLS, and emptied the database before each run so the
   migrations ran.
2. Ran the tracker with `mode = "required"` through the relay, then with `mode = "disabled"`.
3. Searched each capture with `grep -ac`.

#### Observed Result

```text
required: bytes=20306 lines-with-CREATE-TABLE=0 lines-with-_sqlx_migrations=0
disabled: bytes=8846 lines-with-CREATE-TABLE=5 lines-with-_sqlx_migrations=8
```

#### Conclusion

As expected: no readable SQL with `required`, readable SQL with `disabled`.

### V6 - M6: the warning and the PostgreSQL environment

- Status: `DONE`

#### Steps Performed

1. PostgreSQL of V4, configuration with `mode = "required"` and no `ca_cert_path`.
2. The same with `PGSSLROOTCERT=/nonexistent/ca.pem`.
3. The same with `PGSSLMODE=disable`.

#### Observed Result

```text
step 1: RUNNING, one warning:
database TLS mode `required`: the connection is encrypted but the server is not verified
step 2: EXITED with 1
... `PGSSLROOTCERT` is set: database TLS settings come only from `[core.database.tls]`. Unset the variable (see docs/database-tls.md)
step 3: RUNNING
PGSSLMODE is set and has no effect: the mode is `core.database.tls.mode`
database TLS mode `required`: the connection is encrypted but the server is not verified
```

#### Conclusion

As expected.

## Failures and Follow-up

None.
