---
semantic-links:
  related-artifacts:
    - packages/configuration/src/v3_0_0/database/tls.rs
    - packages/tracker-core/src/databases/tls.rs
    - packages/tracker-core/tests/database_tls.rs
    - share/default/config/tracker.container.mysql.toml
    - share/default/config/tracker.container.postgresql.toml
---

# TLS for database connections

A tracker that uses MySQL or PostgreSQL must say how it protects the connection to the database.
The `mode` of the `[core.database.tls]` table is mandatory and has no default: the tracker does not
start without it. SQLite opens a local file, so it does not accept the table.

```toml
[core.database]
driver = "postgresql"
host = "db.example.com"
port = 5432
user = "tracker"
password = "..."
database = "torrust_tracker"

[core.database.tls]
mode = "verify_full"
ca_cert_path = "/etc/torrust/tracker/db-ca.pem" # optional
```

The same settings can come from the environment:
`TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE` and
`TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__CA_CERT_PATH`.

## Modes

| Mode          | Encrypts                | Verifies the certificate chain | Verifies the host name |
| ------------- | ----------------------- | ------------------------------ | ---------------------- |
| `disabled`    | No                      | No                             | No                     |
| `preferred`   | If the server offers it | No                             | No                     |
| `required`    | Yes, or it fails        | No                             | No                     |
| `verify_ca`   | Yes, or it fails        | Yes                            | No                     |
| `verify_full` | Yes, or it fails        | Yes                            | Yes                    |

**Use `verify_full`.** It is the only mode that stops someone on the network from posing as your
database. The host name it checks is the `host` of the configuration, so the server certificate
must name it.

A lower mode is acceptable only when the network between the tracker and the database cannot be
reached by anyone else, for example a database on the same host, reached over loopback. `required`
encrypts but does not verify the server: an attacker who can intercept the connection can still
read and change it. `preferred` also falls back to plain text without telling anyone. The tracker
logs a warning at startup for `disabled`, `preferred` and `required`.

## Trusted certificate authorities

`verify_ca` and `verify_full` accept a server certificate that chains to a root in the system trust
store of the machine or container that runs the tracker.

`ca_cert_path` is a path to a PEM file with the certificate of one more authority, for example your
own. It is accepted only with `verify_ca` and `verify_full`.

- The file is **added** to the system roots. It does not replace them, so a server certificate
  signed by a public authority is still accepted. This will change: after a planned upgrade of the
  database library, an explicit CA file will replace the system roots.
- The file must hold **exactly one certificate**, for now. The library would read only the first one
  and ignore the rest without a message, so the tracker refuses a file with another number.
  Managed database providers often publish a bundle with several certificates. In that case either:
  - keep in the file only the authority that signed your server's certificate; or
  - leave `ca_cert_path` unset and add the authorities to the system trust store.

## PostgreSQL environment variables

The configuration is the only source of the database TLS settings. With the `postgresql` driver:

- The tracker does not start when `PGSSLROOTCERT`, `PGSSLCERT` or `PGSSLKEY` is set, because the
  driver would add a trusted authority, or present a client certificate, that the configuration
  does not show. Unset the variable.
- `PGSSLMODE` has no effect. The tracker logs a warning when it is set.

The tracker does not support client certificates.

## Errors at startup

| The error says                                               | What to do                                                                 |
| ------------------------------------------------------------ | -------------------------------------------------------------------------- |
| requires `mode` in `[core.database.tls]`                     | Add the table with one of the five modes                                   |
| `ca_cert_path` is used only by `verify_ca` and `verify_full` | Remove the path, or use a mode that verifies the server                    |
| `ca_cert_path` must be a path to a PEM file                  | Give a path, not the certificate text                                      |
| Cannot read `core.database.tls.ca_cert_path` file            | Check that the file exists and that the tracker user can read it           |
| must hold exactly one certificate                            | See [Trusted certificate authorities](#trusted-certificate-authorities)    |
| `PGSSLROOTCERT`, `PGSSLCERT` or `PGSSLKEY` is set            | Unset the variable                                                         |
| server does not support TLS                                  | Enable TLS on the database server                                          |
| certificate verify failed                                    | Check the CA; `IP address mismatch` or `Hostname mismatch` means `host` is not named by the certificate |

## Worked examples

Each example starts a disposable database with TLS on your machine and connects the tracker to it
with `verify_full`. Do not reuse these certificates or passwords anywhere else.

First create a certificate authority and a server certificate for `localhost`:

```sh
mkdir db-tls && cd db-tls
openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj "/CN=Example database CA" -keyout ca.key -out ca.pem
openssl req -newkey rsa:2048 -nodes -subj "/CN=localhost" -keyout server.key -out server.csr
printf 'subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\n' > server.ext
openssl x509 -req -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 30 -extfile server.ext -out server.pem
chmod 644 server.key # so the database user in the container can read this throwaway key
cd ..
```

Then write `tracker.toml`, with `ca_cert_path` set to the full path of `db-tls/ca.pem`:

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
```

### MySQL

```sh
docker run --rm -d --name tracker-mysql -p 127.0.0.1:3306:3306 \
    -e MYSQL_ROOT_PASSWORD=example -e MYSQL_DATABASE=torrust_tracker -v "$PWD/db-tls:/tls:ro" \
    mysql:8.4 --ssl-ca=/tls/ca.pem --ssl-cert=/tls/server.pem --ssl-key=/tls/server.key \
    --require-secure-transport=ON
```

Wait until `docker logs tracker-mysql` shows that the server is ready on port 3306, then start the
tracker:

```sh
TORRUST_TRACKER_CONFIG_TOML_PATH=./tracker.toml cargo run
```

### PostgreSQL

PostgreSQL requires a private key that only its own user can read, so the container copies the
certificate and key before it starts:

```sh
docker run --rm -d --name tracker-postgres -p 127.0.0.1:5432:5432 \
    -e POSTGRES_PASSWORD=example -e POSTGRES_DB=torrust_tracker -v "$PWD/db-tls:/tls:ro" postgres:17 \
    bash -c 'install -o postgres -g postgres -m 600 /tls/server.pem /tls/server.key /var/lib/postgresql/ &&
        exec docker-entrypoint.sh postgres -c ssl=on \
            -c ssl_cert_file=/var/lib/postgresql/server.pem -c ssl_key_file=/var/lib/postgresql/server.key'
```

In `tracker.toml` set `driver = "postgresql"`, `port = 5432` and `user = "postgres"`, then start the
tracker with the same command.
