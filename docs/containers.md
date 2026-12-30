---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/index.md
    - Containerfile
    - share/container/entry_script_sh
---

# Containers (Docker or Podman)

## Demo environment

It is simple to setup the tracker with the default
configuration and run it using the pre-built public docker image:

With Docker:

```sh
docker run -it torrust/tracker:latest
```

or with Podman:

```sh
podman run -it docker.io/torrust/tracker:latest
```

## Requirements

- Tested with recent versions of Docker or Podman.

## Volumes

The [Containerfile](../Containerfile) (i.e. the Dockerfile) Defines Three Volumes:

```Dockerfile
VOLUME ["/var/lib/torrust/tracker","/var/log/torrust/tracker","/etc/torrust/tracker"]
```

When instancing the container image with the `docker run` or `podman run` command, we map these volumes to the local storage:

```s
./storage/tracker/lib -> /var/lib/torrust/tracker
./storage/tracker/log -> /var/log/torrust/tracker
./storage/tracker/etc -> /etc/torrust/tracker
```

> NOTE: You can adjust this mapping for your preference, however this mapping is the default in our guides and scripts.

### Pre-Create Host-Mapped Folders

Please run this command where you wish to run the container:

```sh
mkdir -p ./storage/tracker/lib/ ./storage/tracker/log/ ./storage/tracker/etc/
```

### Matching Ownership ID's of Host Storage and Container Volumes

It is important that the `torrust` user has the same uid `$(id -u)` as the host mapped folders. In our [entry script](../share/container/entry_script_sh), installed to `/usr/local/bin/entry.sh` inside the container, switches to the `torrust` user created based upon the `USER_UID` environmental variable.

When running the container, you may use the `--env USER_ID="$(id -u)"` argument that gets the current user-id and passes to the container.

### Mapped Tree Structure

Using the standard mapping defined above produces this following mapped tree:

```s
storage/tracker/
├── lib
│   ├── database           => created only when SQLite persistence is selected
│   │   └── sqlite3.db     => /var/lib/torrust/tracker/database/sqlite3.db
│   └── tls
│       ├── localhost.crt  => /var/lib/torrust/tracker/tls/localhost.crt [user supplied]
│       └── localhost.key  => /var/lib/torrust/tracker/tls/localhost.key [user supplied]
├── log                    => /var/log/torrust/tracker (future use)
└── etc
    └── tracker.toml        => /etc/torrust/tracker/tracker.toml [auto populated]
```

> NOTE: you only need the `tls` directory and certificates in case you have enabled SSL.

## Building the Container

### Clone and Change into Repository

```sh
# Inside your dev folder
git clone https://github.com/torrust/torrust-tracker.git; cd torrust-tracker
```

### (Docker) Setup Context

Before starting, if you are using docker, it is helpful to reset the context to the default:

```sh
docker context use default
```

### (Docker) Build

```sh
# Release Mode
docker build --target release --tag torrust-tracker:release --file Containerfile .

# Debug Mode
docker build --target debug --tag torrust-tracker:debug --file Containerfile .
```

### (Podman) Build

```sh
# Release Mode
podman build --target release --tag torrust-tracker:release --file Containerfile .

# Debug Mode
podman build --target debug --tag torrust-tracker:debug --file Containerfile .
```

### Memory and CPU Use

Cargo starts one `rustc` per CPU core by default, and BuildKit runs independent build stages at the same time. On a machine with many
cores an unlimited image build can use tens of GB of RAM (31 `rustc` processes holding 33-38 GB on a 32-thread machine made the kernel OOM
killer fire). The `Containerfile` therefore caps the Cargo jobs of every Rust build step with the build argument `CARGO_BUILD_JOBS`,
which defaults to `4`.

Measured on a 32-thread machine for the release image (uncached build):

| `CARGO_BUILD_JOBS` | Build time | Peak memory of the compilers |
| ------------------ | ---------- | ---------------------------- |
| 4 (default)        | 836 s      | 10.4 GiB                     |
| 8                  | 499 s      | 19.8 GiB                     |
| 16                 | 346 s      | 35.5 GiB                     |

Rule of thumb: peak RAM is about 2.5 GiB times the value, plus the system and whatever else is running. Raise it on a big machine to build
faster; lower it (for example `2`) on a machine with 8 GB or less. See the
[experiment report](../contrib/dev-tools/experiments/container-build-jobs/report.md) for the method and the raw data.

```sh
# Docker
docker build --target release --build-arg CARGO_BUILD_JOBS=8 --tag torrust-tracker:release --file Containerfile .

# Podman
podman build --target release --build-arg CARGO_BUILD_JOBS=8 --tag torrust-tracker:release --file Containerfile .

# The build script passes the environment variable on
CARGO_BUILD_JOBS=8 ./contrib/dev-tools/containers/docker-build.sh
```

Both the `ARG` and the `ENV` enter the cache key of every layer from the `chef` and `tester` stages' first `RUN` onward, so a
value other than the one the next layer was built with misses that layer's cache and re-runs it: apt installs, tool installs
and every third-party and workspace cook. This selects a different cache key, though; it does not delete what was cached for
other values, so switching back to a value you built with before can still hit that value's own retained cache, if Docker or
Podman has not pruned it since. Pick one value for a given machine to avoid paying the cold-build cost on every switch.

`CARGO_BUILD_JOBS` is a standard Cargo setting: outside containers, `CARGO_BUILD_JOBS=4 cargo build` and `CARGO_BUILD_JOBS=4 cargo test` apply the same limit
to your host builds.

### Pinned Build Tools

The build installs its build tools at fixed versions. `cargo-nextest` and `torrust-cargo-chef` are
pinned by version in their `cargo binstall` commands. `cargo-binstall` itself is downloaded as a
release archive of one version, and the build checks the SHA-256 of the archive before unpacking
it. An archive with other content makes the build fail at `sha256sum -c`.

The version and one checksum per architecture (`x86_64`, `aarch64`) are the `CARGO_BINSTALL_*` build
arguments at the top of the `Containerfile`. Another architecture fails the build with a message that
names it; supporting it takes one more checksum argument and one more `case` line in both stages.

To update the `cargo-binstall` pin:

1. Read the latest release and its notes at <https://github.com/cargo-bins/cargo-binstall/releases>.
2. Download `cargo-binstall-x86_64-unknown-linux-musl.tgz` and
   `cargo-binstall-aarch64-unknown-linux-musl.tgz` of that release and run `sha256sum` on them.
   Compare each value with the digest GitHub shows for the asset. Optionally verify the `.sig` files
   with `minisign` and the release's `minisign.pub`.
3. Change the three `CARGO_BINSTALL_*` values in the `Containerfile` in one commit.
4. Build the image, and let the container workflow run on the pull request:

   ```sh
   docker build --target release --tag torrust-tracker:release --file Containerfile .
   ```

### How the Image Is Built

The `Containerfile` builds the tracker twice, and the two builds have different jobs:

- **Test build.** The stages "Cook", "Build Archive" and "Extract and Test" compile every test with
  `cargo nextest archive --tests --all-features` and run them. This build enables the dev-dependency features
  and every feature, which test support code needs.
- **Shipped build.** The stages "Cook Shipped" and "Build Shipped" compile `torrust-tracker` and
  `http_health_check` (the debug image ships only `torrust-tracker`) with `cargo build --package torrust-tracker`,
  without `--tests`, `--all-targets`, `--examples`, `--benches` or `--all-features`. The image's `/app/bin` takes its
  binaries from these stages, never from the test archive, so no `testing` feature of a workspace package reaches
  them (rule A.5 of [ADR 20261021190318](adrs/20261021190318_share_workspace_test_support_through_testing_features.md)).
  A shipped build that needs a feature names it explicitly in its `cargo build` command.

The `test` stages still gate the image. They run the native-tracker tests against the shipped binary: the test
helper `tracker_binary()` starts the executable named by the `TORRUST_TRACKER_BINARY` environment variable when it is
set (the `test` stages set it), and otherwise the one Cargo or nextest built. Build a binary of your own and point the
variable at it to run those tests against it:

```sh
cargo build --release --package torrust-tracker
TORRUST_TRACKER_BINARY=./target/release/torrust-tracker cargo test -p torrust-tracker --test lifecycle-signals
```

The `Shipped Features` job of `.github/workflows/testing.yaml` runs the `shipped-features-check` tool
(`contrib/dev-tools/checks/shipped-features-check`), which reads `cargo tree -p torrust-tracker -e normal,build`
and fails if a workspace package has its `testing` feature enabled in that tree. Keep the package and features it
names in step with the "Build Shipped" stages. Run the check locally with:

```sh
cargo run --quiet --package shipped-features-check -- --package torrust-tracker
```

The shipped build costs about 17 seconds on a cold release image build, 18 seconds on a cold debug image build and 8
seconds on a rebuild after a one-line source change, measured against the build before it existed (see the evidence of
issue #2670).

## Running the Container

### Basic Run

No arguments are needed for simply checking the container image works:

#### (Docker) Run Basic

```sh
# Release Mode
docker run -it torrust-tracker:release

# Debug Mode
docker run -it torrust-tracker:debug
```

#### (Podman) Run Basic

```sh
# Release Mode
podman run -it docker.io/torrust-tracker:release

# Debug Mode
podman run -it docker.io/torrust-tracker:debug
```

### Arguments

Docker or Podman runtime arguments are placed before the image tag. Because
tracker arguments after the image tag replace the image `CMD`, include the
tracker binary before its command-line arguments.

`run [runtime arguments] torrust-tracker:release /usr/bin/torrust-tracker [tracker arguments]`

#### Tracker Command Options

The main tracker binary accepts `-c` / `--config-toml-path <PATH>`. The selected
path is evaluated inside the container, so use an in-container mounted path:

```sh
docker run -it torrust/tracker:latest \
  /usr/bin/torrust-tracker \
  --config-toml-path /etc/torrust/tracker/tracker.toml
```

This option overrides the image's `TORRUST_TRACKER_CONFIG_TOML_PATH` and any
supplied `TORRUST_TRACKER_CONFIG_TOML` base source. Per-value
`TORRUST_TRACKER_CONFIG_OVERRIDE_*` variables still override matching values in
the CLI-selected file.

#### Environmental Variables

Environmental variables are loaded through the `--env`, in the format `--env VAR="value"`.

The following environmental variables can be set:

- `TORRUST_TRACKER_CONFIG_TOML_PATH` - The in-container path to the tracker configuration file, (default: `"/etc/torrust/tracker/tracker.toml"`).
- `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN` - Override of the admin token. If set, this value overrides any value set in the config.
- `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER` - Optional selection of a packaged persistence configuration for a fresh `/etc/torrust/tracker/tracker.toml` (options: `sqlite3`, `mysql`, `postgresql`). When omitted, the container installs the packaged v3 public tracker configuration, which omits `[core.database]`. This does not override an existing mounted configuration file.
- `TORRUST_TRACKER_CONFIG_TOML` - Load config from this environmental variable instead from a file, (i.e: `TORRUST_TRACKER_CONFIG_TOML=$(cat tracker-tracker.toml)`).
- `USER_ID` - The user id for the runtime crated `torrust` user. Please Note: This user id should match the ownership of the host-mapped volumes, (default `1000`).
- `UDP_PORT` - The port for the UDP tracker. This should match the port used in the configuration, (default `6969`).
- `HTTP_PORT` - The port for the HTTP tracker. This should match the port used in the configuration, (default `7070`).
- `API_PORT` - The port for the tracker API. This should match the port used in the configuration, (default `1212`).
- `HEALTH_CHECK_API_PORT` - The port for the Health Check API. This should match the port used in the configuration, (default `1313`).

#### Debugging the Entry Script

The [entry script](../share/container/entry_script_sh) does not trace its commands, so the
container's standard error holds only the tracker's JSON log records on a normal start. To see each
command the script runs (user creation, permissions, the configuration it installs), run it under
`sh -x`:

```sh
docker run -it --entrypoint /bin/sh torrust/tracker:latest \
  -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker
```

Add the same `--env` and `--volume` arguments as the run you are debugging. The trace lines, which
start with a plus sign, appear before the tracker's records.

#### Persistence-Free Default

With no mounted `tracker.toml` and no database-driver override, the image
installs `tracker.container.no-persistence.toml`. It starts public UDP and HTTP
trackers plus the health API without `[core.database]`. The entrypoint does not
create `/var/lib/torrust/tracker/database` or install a SQLite database in this
mode. Supply a mounted v3 configuration for other listener and capability
combinations.

#### MySQL and PostgreSQL need a TLS mode

The packaged MySQL and PostgreSQL configurations set no database TLS mode, so the container exits at
startup until you choose one. Set
`TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE`, or mount a configuration with the
`[core.database.tls]` table. The five modes are described in
[TLS for database connections](database-tls.md).

#### PostgreSQL backend notes

To run the tracker with PostgreSQL in containers:

- Set `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=postgresql`.
- Set `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE`. The official PostgreSQL image
  starts with TLS off, so only `disabled` or `preferred` connect to it as it is.
- Use the default PostgreSQL container configuration file:
  `share/default/config/tracker.container.postgresql.toml`.
- Ensure the target database exists before tracker startup.
  The default PostgreSQL DSN in the container config expects `torrust_tracker`.

When using a PostgreSQL container, set `POSTGRES_DB=torrust_tracker` (or create the
same database explicitly) so the tracker can connect at startup.

### Sockets

Socket ports used internally within the container can be mapped to with the `--publish` argument.

The format is: `--publish [optional_host_ip]:[host_port]:[container_port]/[optional_protocol]`, for example: `--publish 127.0.0.1:8080:80/tcp`.

The default ports can be mapped with the following:

```s
--publish 0.0.0.0:7070:7070/tcp \
--publish 0.0.0.0:6969:6969/udp \
--publish 0.0.0.0:1212:1212/tcp \
```

> NOTE: Inside the container it is necessary to expose a socket with the wildcard address `0.0.0.0` so that it may be accessible from the host. Verify that the configuration that the sockets are wildcard.

### HTTP/3 at the edge with a reverse proxy

The tracker does not need native HTTP/3 support to offer HTTP/3 to clients. You can terminate
HTTP/3 at an edge reverse proxy and forward traffic to the tracker over HTTP/1.1 or HTTP/2.

Protocol boundary:

- Client to proxy: HTTP/1.1, HTTP/2, or HTTP/3 (optional).
- Proxy to tracker backend: HTTP/1.1 or HTTP/2.

This keeps deployment flexible while native HTTP/3 support in the Rust HTTP ecosystem continues
to mature.

#### Caddy example

Expose both TCP and UDP on port `443` for QUIC/HTTP/3, and forward tracker endpoints to the
existing tracker HTTP ports.

```text
{
    servers :443 {
        protocols h1 h2 h3
    }
}

tracker.example.com {
    reverse_proxy tracker:7070 {
        # Forward the original client IP when tracker runs behind a proxy.
        header_up X-Forwarded-For {remote_host}
    }
}

api.example.com {
    reverse_proxy tracker:1212
}
```

> **Tracker configuration required:** set `on_reverse_proxy = true` in the
> `[http_trackers.network]` table of that HTTP tracker in the tracker configuration, so it reads
> the peer IP from the `X-Forwarded-For` header rather than the proxy's TCP connection address.
> Without this setting, the tracker ignores the forwarded header and
> records the proxy's IP as every peer's address.
>
> **Before you enable it,** make the HTTP tracker port reachable only from the proxy. With this
> setting the tracker trusts the `X-Forwarded-For` header of every request and does not check
> that the request came from the proxy, so a client that reaches the port directly can announce
> any address as a peer. Do not publish the port on `0.0.0.0`, as the `docker run` examples of
> this document do for a tracker without a proxy: publish it on a private interface, or do not
> publish it at all when Caddy reaches `tracker:7070` over the container network.

If Caddy runs in a container, publish both protocols on `443`:

```sh
--publish 0.0.0.0:443:443/tcp \
--publish 0.0.0.0:443:443/udp
```

Reference: [Caddy options page (including `servers` / `protocols`)](https://caddyserver.com/docs/caddyfile/options)

Latest reference from Torrust Tracker Demo:
[torrust-tracker-demo Caddy config](https://raw.githubusercontent.com/torrust/torrust-tracker-demo/refs/heads/main/server/opt/torrust/storage/caddy/etc/Caddyfile)

#### Operational guidance

- HTTP/3 at the edge is optional. Keep the tracker backend unchanged and enable/disable HTTP/3 in
  the proxy configuration when needed.
- Roll out gradually. Start with a single environment and compare behaviour before broad rollout.
- Monitor CPU and memory on the proxy, plus request error rates, as QUIC load can shift resource
  usage from backend services to the edge.
- Keep an easy rollback path: remove `h3` support in the proxy and keep serving HTTP/1.1 and
  HTTP/2 without tracker code changes.

#### Manual verification

Use these commands to verify HTTP/3 against the Torrust demo tracker. Replace
`http1.torrust-tracker-demo.com` with your own hostname to verify your own deployment:

```bash
# 1) Confirm alt-svc advertisement for h3
curl -sI https://http1.torrust-tracker-demo.com/announce | grep -i alt-svc

# 2) Force HTTP/3 only (requires curl built with HTTP/3 support)
/snap/bin/curl --http3-only -sI https://http1.torrust-tracker-demo.com/announce

# 3) Optional: inspect QUIC and protocol negotiation
/snap/bin/curl --http3-only -v https://http1.torrust-tracker-demo.com/announce 2>&1 \
    | grep -E 'QUIC|HTTP/3|h3|Connected|protocol'
```

Expected for step 2: the response status line starts with `HTTP/3 200`.

### Stopping the Tracker

The tracker stops when it receives `SIGTERM` or `SIGINT`. The image runs it as the container's first
process (the entry script replaces itself with the tracker), so `docker stop`, `podman stop`, a
Kubernetes pod deletion, and `systemctl stop` all reach it.

The tracker finishes in two stages, each with its own time budget, inside one process deadline. All
four values are in the `[application.shutdown]` table of the configuration file. The shipped
templates state the defaults:

| Key                            | Default | What it limits                                                                                    |
| ------------------------------ | ------- | ------------------------------------------------------------------------------------------------- |
| `deadline_in_secs`             | 25 s    | The whole stop. A component that has not finished by then is aborted.                             |
| `http_drain_in_secs`           | 15 s    | How long the HTTP tracker, the REST API, and the health check API wait for open connections.       |
| `udp_request_drain_in_secs`    | 5 s     | How long the UDP tracker waits for the requests it has already accepted.                          |
| `event_listener_drain_in_secs` | 5 s     | How long each statistics, banning, and cleanup listener keeps processing events after its producers stopped. |

Every value is a whole number from 1 to 3600. The servers stop first and the listeners second, so the
tracker refuses to start unless `max(http_drain_in_secs, udp_request_drain_in_secs) +
event_listener_drain_in_secs` is below `deadline_in_secs`. With the defaults that is 15 + 5 = 20, below
25. Set a value for one run with an environment variable, for example
`--env TORRUST_TRACKER_CONFIG_OVERRIDE_APPLICATION__SHUTDOWN__HTTP_DRAIN_IN_SECS=10`.

The exit code tells whether the stop was complete:

| Exit code | Meaning                                                                                                          |
| --------- | ---------------------------------------------------------------------------------------------------------------- |
| `0`       | Every component finished, or was cancelled, within the deadline.                                                  |
| `1`       | A component failed, panicked, or was aborted at the deadline, or the tracker could not start. The log names it.   |
| `137`     | The container runtime sent `SIGKILL` before the tracker finished. The tracker did not exit by itself.            |

Only an HTTP-family drain that reaches its budget (the HTTP tracker, the REST API, or the health check API, all governed by `http_drain_in_secs`) is a failed component. The UDP request drain and the event listener drain log a warning when their budget expires, which names how many requests were aborted or how many events were left unread, and the stop still exits `0`. An exit code `0` therefore does not prove that no UDP request or queued event was discarded; check the shutdown log for those warnings.

#### Give the tracker enough time to stop

The container runtime must wait longer than the tracker's deadline before it sends `SIGKILL`: at least
`deadline_in_secs` plus 5 s. For the defaults that is **30 s at least, and 35 s is recommended**. Docker
and Podman wait only 10 s by default, which is shorter than the default deadline, so a tracker that is
still draining is killed and the container exits with `137`. Set the time explicitly:

| Runtime         | Setting                                              | Minimum | Recommended |
| --------------- | ---------------------------------------------------- | ------- | ----------- |
| Docker, Podman  | `run --stop-timeout`, or `stop --time`               | 30 s    | 35 s        |
| Docker Compose  | `stop_grace_period`                                  | 30s     | 35s         |
| Kubernetes      | `terminationGracePeriodSeconds`                      | 30      | 35          |
| systemd         | `TimeoutStopSec`                                     | 30      | 35          |

```sh
docker run --stop-timeout 35 --publish 0.0.0.0:7070:7070/tcp torrust/tracker:latest
```

```yaml
services:
  tracker:
    image: torrust/tracker:latest
    stop_grace_period: 35s
```

```yaml
spec:
  terminationGracePeriodSeconds: 35
```

```ini
[Service]
TimeoutStopSec=35
```

If you raise `deadline_in_secs`, raise the runtime value by the same amount. If you lower it, the
runtime value can stay as it is.

A requested stop that ends with exit code `1` leaves a systemd unit in the `failed` state. That is
intended: the stop was not clean. Do not add `1` to `SuccessExitStatus` to hide it; read the log for
the component named as incomplete instead.

### Host-mapped Volumes

By default the container will use install volumes for `/var/lib/torrust/tracker`, `/var/log/torrust/tracker`, and `/etc/torrust/tracker`, however for better administration it good to make these volumes host-mapped.

The argument to host-map volumes is `--volume`, with the format: `--volume=[host-src:]container-dest[:<options>]`.

The default mapping can be supplied with the following arguments:

```s
--volume ./storage/tracker/lib:/var/lib/torrust/tracker:Z \
--volume ./storage/tracker/log:/var/log/torrust/tracker:Z \
--volume ./storage/tracker/etc:/etc/torrust/tracker:Z \
```

Please not the `:Z` at the end of the podman `--volume` mapping arguments, this is to give read-write permission on SELinux enabled systemd, if this doesn't work on your system, you can use `:rw` instead.

## Complete Example

### With Docker

```sh
## Setup Docker Default Context
docker context use default

## Build Container Image
docker build --target release --tag torrust-tracker:release --file Containerfile .

## Setup Mapped Volumes
mkdir -p ./storage/tracker/lib/ ./storage/tracker/log/ ./storage/tracker/etc/

## Run Torrust Tracker Container Image
docker run -it \
    --env TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN="MySecretToken" \
    --env USER_ID="$(id -u)" \
    --publish 0.0.0.0:7070:7070/tcp \
    --publish 0.0.0.0:6969:6969/udp \
    --publish 0.0.0.0:1212:1212/tcp \
    --volume ./storage/tracker/lib:/var/lib/torrust/tracker:Z \
    --volume ./storage/tracker/log:/var/log/torrust/tracker:Z \
    --volume ./storage/tracker/etc:/etc/torrust/tracker:Z \
    torrust-tracker:release
```

### With Podman

```sh
## Build Container Image
podman build --target release --tag torrust-tracker:release --file Containerfile .

## Setup Mapped Volumes
mkdir -p ./storage/tracker/lib/ ./storage/tracker/log/ ./storage/tracker/etc/

## Run Torrust Tracker Container Image
podman run -it \
    --env TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN="MySecretToken" \
    --env USER_ID="$(id -u)" \
    --publish 0.0.0.0:7070:7070/tcp \
    --publish 0.0.0.0:6969:6969/udp \
    --publish 0.0.0.0:1212:1212/tcp \
    --volume ./storage/tracker/lib:/var/lib/torrust/tracker:Z \
    --volume ./storage/tracker/log:/var/log/torrust/tracker:Z \
    --volume ./storage/tracker/etc:/etc/torrust/tracker:Z \
    docker.io/torrust-tracker:release
```

## Docker Compose

The docker-compose configuration includes the MySQL service configuration. If you want to use MySQL instead of SQLite you should verify the `/etc/torrust/tracker/tracker.toml` (i.e `./storage/tracker/etc/tracker.toml`) configuration:

```toml
[core.database]
driver = "mysql"
host = "mysql"
port = 3306
user = "db_user"
password = "db_user_secret_password"
database = "torrust_tracker"

[core.database.tls]
mode = "required" # the official MySQL image enables TLS with certificates of its own
```

The `mode` is mandatory; see [TLS for database connections](database-tls.md).

The password is a plain string: it needs no URL encoding. Write it as a quoted TOML string (a bare number is read as an integer and rejected). A configuration error names the option and never prints the password.

### Build and Run:

```sh
docker build --target release --tag torrust-tracker:release --file Containerfile .

mkdir -p ./storage/tracker/lib/ ./storage/tracker/log/ ./storage/tracker/etc/

USER_ID=$(id -u) \
    TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN="MySecretToken" \
    docker compose up --build
```

After running the `compose up` command you will have two running containers:

```s
$ docker ps
CONTAINER ID   IMAGE             COMMAND                  CREATED          STATUS                   PORTS                                                                                                                             NAMES
06feacb91a9e   torrust-tracker   "cargo run"              18 minutes ago   Up 4 seconds             0.0.0.0:1212->1212/tcp, :::1212->1212/tcp, 0.0.0.0:7070->7070/tcp, :::7070->7070/tcp, 0.0.0.0:6969->6969/udp, :::6969->6969/udp   torrust-tracker-1
34d29e792ee2   mysql:8.0         "docker-entrypoint.s…"   18 minutes ago   Up 5 seconds (healthy)   0.0.0.0:3306->3306/tcp, :::3306->3306/tcp, 33060/tcp                                                                              torrust-mysql-1
```

And you should be able to use the application, for example making a request to the API:

```sh
curl -H "Authorization: Bearer MySecretToken" https://127.0.0.1:1212/api/v1/stats
```

Send the token in the `Authorization` header. The server does not accept it in the URL (`?token=`): a URL ends up in proxy, browser and server logs. A proxy or server that is set to log request headers still records the header, and the header does not protect the token in transit: use `https://` for any request that crosses a network.

A Prometheus scrape configuration sends the header with an `authorization` block, not with `params`:

```yaml
scrape_configs:
  - job_name: torrust_tracker
    scheme: https
    metrics_path: /api/v1/metrics
    params:
      format: [prometheus]
    authorization:
      type: Bearer
      credentials_file: /etc/prometheus/torrust_tracker_api_token
    static_configs:
      - targets: ["tracker.example.com:1212"]
```

You can stop the containers with:

```s
docker compose down
```

Additionally, you can delete all resources (containers, volumes, networks) with:

```s
docker compose down -v
```

### Access Mysql with docker

These are some useful commands for MySQL.

Open a shell in the MySQL container using docker or docker-compose.

```s
docker exec -it torrust-mysql-1 /bin/bash
docker compose exec mysql /bin/bash
```

Connect to MySQL from inside the MySQL container or from the host:

```s
mysql -h127.0.0.1 -uroot -proot_secret_password
```

The when MySQL container is started the first time, it creates the database, user, and permissions needed.
If you see the error "Host is not allowed to connect to this MySQL server" you can check that users have the right permissions in the database. Make sure the user `root` and `db_user` can connect from any host (`%`).

```s
mysql> SELECT host, user FROM mysql.user;
+-----------+------------------+
| host      | user             |
+-----------+------------------+
| %         | db_user          |
| %         | root             |
| localhost | mysql.infoschema |
| localhost | mysql.session    |
| localhost | mysql.sys        |
| localhost | root             |
+-----------+------------------+
6 rows in set (0.00 sec)
```

If the database, user or permissions are not created the reason could be the MySQL container volume can be corrupted. Delete it and start again the containers.

### SSL Certificates

> For the whole picture (what the tracker protects, what it does not, and the other settings to review), see the
> [Security Guide for Operators](security/operator-guide.md).

You can use a certificate for localhost. You can create your [localhost certificate](https://letsencrypt.org/docs/certificates-for-localhost/#making-and-trusting-your-own-certificates) and use it in the `storage` folder and the configuration file (`tracker.toml`). For example:

The storage folder must contain your certificates. The host-mapped `./storage/tracker/lib` folder is mounted
in the container as `/var/lib/torrust/tracker`, so both the HTTP tracker and the API can read their certificates from it:

```s
storage/tracker/lib/tls
                    ├── localhost.crt
                    └── localhost.key
```

The `ssl_cert_path` and `ssl_key_path` values are paths **inside the container**. To enable TLS, add the
`tls_config` tables to the listeners that already exist in your `tracker.toml` file instead of appending new
listeners (a second `[[http_trackers]]` entry with the same `bind_address` would fail to bind). For example:

```toml
[[http_trackers]]
bind_address = "0.0.0.0:7070"

[http_trackers.tls_config]
ssl_cert_path = "/var/lib/torrust/tracker/tls/localhost.crt"
ssl_key_path = "/var/lib/torrust/tracker/tls/localhost.key"

[http_api]
bind_address = "0.0.0.0:1212"

[http_api.tls_config]
ssl_cert_path = "/var/lib/torrust/tracker/tls/localhost.crt"
ssl_key_path = "/var/lib/torrust/tracker/tls/localhost.key"
```

> NOTE: you can enable it independently for each HTTP tracker or the API.

A listener with a `tls_config` accepts **TLS 1.3 only** by default: a client that offers only TLS 1.2 is refused
during the handshake. To accept TLS 1.2 clients as well, add `min_tls_version = "1.2"` to the `tls_config` of
that listener:

```toml
[http_trackers.tls_config]
ssl_cert_path = "/var/lib/torrust/tracker/tls/localhost.crt"
ssl_key_path = "/var/lib/torrust/tracker/tls/localhost.key"
min_tls_version = "1.2" # optional; the default is "1.3"
```

The tracker then logs a warning at startup for that listener, because a TLS 1.2 connection cannot use
post-quantum key exchange. Known clients that need it are the official Windows builds of aria2, clients that use
the Windows system TLS on Windows 10 or Windows Server 2016 and 2019, clients linked against OpenSSL older than
1.1.1 (the system OpenSSL of Ubuntu 16.04, Debian 8 and 9, and CentOS 7) and libtorrent 1.2 built with Boost
older than 1.64.

If a reverse proxy in front of the tracker terminates TLS and talks plain HTTP to the container, this option
changes nothing: the proxy decides which TLS versions clients may use. If the proxy talks TLS to the tracker,
make the proxy offer TLS 1.3 to its upstream before you allow TLS 1.2 (nginx older than 1.23.4 needs
`proxy_ssl_protocols TLSv1.2 TLSv1.3;`).

In a container the API option can also be set with an environment variable. The value keeps its double quotes,
because a bare `1.2` is read as a number and refused:

```sh
--env TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION='"1.2"'
```

An HTTP tracker has no such variable, because an override cannot address an item of the `http_trackers` list:
set the option in `tracker.toml` or in `TORRUST_TRACKER_CONFIG_TOML`.

If you enable the SSL certificate for the API, for example, you can load the API with this URL:

```sh
curl -H "Authorization: Bearer MyAccessToken" https://localhost:1212/api/v1/stats
```

## Prod environment

In this section, you will learn how to deploy the tracker to a single docker container in Azure Container Instances.

> NOTE: Azure Container Instances is a solution when you want to run an isolated container. If you need full container orchestration, including service discovery across multiple containers, automatic scaling, and coordinated application upgrades, we recommend [Kubernetes](https://kubernetes.io/).

Deploy to Azure Container Instance following [docker documentation](https://docs.docker.com/cloud/aci-integration/).

You have to create the ACI context and the storage:

```s
docker context create aci myacicontext
docker context use myacicontext
docker volume create test-volume --storage-account torrustracker
```

You need to create all the files needed by the application in the storage dir `storage/lib/database`.

And finally, you can run the container:

```s
docker run \
    --env USER_ID="$(id -u)" \
    --publish 6969:6969/udp \
    --publish 7070:7070/tcp \
    --publish 1212:1212/tcp \
    --volume torrustracker/lib:/var/lib/torrust/tracker:rw \
    --volume torrustracker/log:/var/log/torrust/tracker:rw \
    --volume torrustracker/etc:/etc/torrust/tracker:rw \
    registry.hub.docker.com/torrust/tracker:latest
```

Detach from container logs when the container starts. By default, the command line stays attached and follows container logs.

```s
docker run \
    --detach
    --env USER_ID="$(id -u)" \
    --publish 6969:6969/udp \
    --publish 7070:7070/tcp \
    --publish 1212:1212/tcp \latest
    --volume torrustracker/lib:/var/lib/torrust/tracker:rw \
    --volume torrustracker/log:/var/log/torrust/tracker:rw \
    --volume torrustracker/etc:/etc/torrust/tracker:rw \
    registry.hub.docker.com/torrust/tracker:latest
```

You should see something like this:

```s
[+] Running 2/2
 ⠿ Group intelligent-hawking  Created                                                                                                                                                                    5.0s
 ⠿ intelligent-hawking        Created                                                                                                                                                                   41.7s
{"timestamp":"2026-12-01T19:48:11.847524Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::bootstrap::logging","message":"Logging initialized"}
{"timestamp":"2026-12-01T19:48:11.868790Z","level":"INFO","kind":"log","target":"UDP TRACKER","message":"Started on: udp://0.0.0.0:6969"}
{"timestamp":"2026-12-01T19:48:11.869131Z","level":"INFO","kind":"log","target":"API","message":"Started on: http://0.0.0.0:1212"}
```

The tracker writes its logs on standard error, one JSON object per line. `docker logs <container>` and
`podman logs <container>` show them (both capture standard output and standard error); see
[logging.md](./logging.md) for the format.

You can see the container with:

```s
$ docker ps
CONTAINER ID          IMAGE                                                      COMMAND             STATUS              PORTS
intelligent-hawking   registry.hub.docker.com/torrust/tracker:latest                       Running             4.236.213.57:6969->6969/udp, 4.236.213.57:1212->1212/tcp
```

After a while, you can use the tracker API (`curl -H "Authorization: Bearer MyAccessToken" http://4.236.213.57:1212/api/v1/stats`; this example container serves plain HTTP, so anyone on the path can read the token: enable TLS, as described above, before sending a real token over an untrusted network) and the UDP tracker with your BitTorrent client using this tracker announce URL `udp://4.236.213.57:6969`.

> NOTES:
>
> - [An Azure Files mount obscures files or directories already present at its mount path](https://learn.microsoft.com/en-us/azure/container-instances/container-instances-volume-azure-files).
> - [ACI does not support Docker-style port mapping (see "Container group IP address may not be accessible due to mismatched ports")](https://learn.microsoft.com/en-us/azure/container-instances/container-instances-troubleshooting).
> - [Azure file share volume mount requires the Linux container run as root](https://learn.microsoft.com/en-us/azure/container-instances/container-instances-volume-azure-files#limitations).
> - It can take some minutes until the public IP for the ACI container is available.
> - You can use the Azure web UI to download files from the storage. For example, the SQLite database.
> - [It seems you can only expose web interfaces on port 80 on Azure Container Instances](https://stackoverflow.com/a/56768087/3012842). Not official documentation!

## Links

- [Deploying Docker containers on Azure](https://docs.docker.com/cloud/aci-integration/).
- [Docker run options for ACI containers](https://docs.docker.com/cloud/aci-container-features/).
- [Quickstart: Deploy a container instance in Azure using the Docker CLI](https://learn.microsoft.com/en-us/azure/container-instances/quickstart-docker-cli).
