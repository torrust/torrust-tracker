# Torrust Tracker Client

A collection of console clients to make requests to BitTorrent trackers.

> **Stability**: versions are independent per package (see the [ADR](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20260629000000_adopt_independent_package_versioning.md)). While the version is `0.x`, the commands and options can change in any minor release. The tool is developed for the Torrust Tracker first.

There are currently three console clients available:

- UDP Client
- HTTP Client
- Tracker Checker

## Documentation

- [Tracker CLI I/O Contract](docs/contracts/tracker-cli-io-contract.md)
- [Tracker Client ADRs](docs/adrs/README.md)

## Output contract

`tracker_client` follows the [global CLI output contract](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20260519000000_define_global_cli_output_contract.md). It is a `stdout-result-data` command:

- It refuses to run when stdout is a terminal: exit `2` and one `{"kind":"tty_refusal",...}` record on stderr. Pipe the output (`| jq`) or redirect it to a file.
- On success, stdout holds one JSON object and nothing else. On failure, stdout is empty.
- Every stderr line is one JSON object: tracing events, monitor probe events, warnings, errors, and the `--help` and `--version` text (records with `kind` `help` and `version`), and panics (a record with `kind` `panic`).
- Exit codes are `0` (done), `1` (runtime failure) and `2` (usage error, invalid configuration or terminal refusal).
- No output carries the key of a private HTTP tracker (`/announce/<key>`, `/scrape/<key>`): wherever a tracker URL is written, its key is written as `****`, including the `url` field of the `check` results (issue #3004).

**Breaking changes** (issue #2768):

- `check` output: `tracker_client check` now writes one JSON object, `{"results": [...]}`, in both `--format` values. It wrote a top-level array before. `--format text` still means pretty-printed JSON. Read the array from `results`.
- Terminal: running `tracker_client` with stdout on a terminal is refused. `--help` and `--version` print their text as a JSON record on stderr, not as plain text on stdout.
- Unrecognized response: when a tracker answers an `http announce` or `http scrape` with a response the client cannot decode, the body is written as an `unrecognized_response` record on stderr and stdout stays empty. It was printed on stdout before. The exit code stays `1`.
- Compact announce response (issue #3207): `http announce` with a compact response prints `peers` as a list of `ip:port` strings (IPv4 first, then IPv6 in bracket form) and no `peers6` key. It printed `peers` and `peers6` as arrays of byte values before. A response whose `peers` or `peers6` ends with a partial entry now writes an `invalid_compact_peers` record on stderr, leaves stdout empty and exits `1`; it printed the bytes and exited `0` before.

> **Breaking change**: The separate `udp_tracker_client`, `http_tracker_client` and `tracker_checker` binaries were removed (issue #2765). Use the unified `tracker_client` binary with the `udp`, `http` and `check` subcommands instead.

## UDP Client

`Announce` request:

```text
cargo run --bin tracker_client -- udp announce udp://127.0.0.1:6969 9c38422213e30bff212b30c360d26f9a02136422 | jq
```

`Announce` response:

```json
{
  "AnnounceIpv4": {
    "transaction_id": -888840697,
    "announce_interval": 120,
    "leechers": 0,
    "seeders": 1,
    "peers": []
  }
}
```

`Scrape` request:

```text
cargo run --bin tracker_client -- udp scrape udp://127.0.0.1:6969 9c38422213e30bff212b30c360d26f9a02136422 | jq
```

`Scrape` response:

```json
{
  "Scrape": {
    "transaction_id": -888840697,
    "torrent_stats": [
      {
        "seeders": 1,
        "completed": 0,
        "leechers": 0
      }
    ]
  }
}
```

## HTTP Client

`Announce` request:

```text
cargo run --bin tracker_client -- http announce http://127.0.0.1:7070 9c38422213e30bff212b30c360d26f9a02136422 | jq
```

`Announce` response:

```json
{
  "complete": 1,
  "incomplete": 0,
  "interval": 120,
  "min interval": 120,
  "peers": []
}
```

A compact announce response (`--compact 1`) prints the decoded peers as `ip:port` strings, IPv4 peers first, then IPv6 peers in bracket form (there is no `peers6` key):

```json
{
  "complete": 2,
  "incomplete": 0,
  "interval": 120,
  "min interval": 120,
  "peers": ["126.0.0.1:8081", "[2001:db8::1]:8082"]
}
```

If a peer list ends with a partial entry, the command writes an `invalid_compact_peers` record on stderr, leaves stdout empty and exits with `1`.

`Scrape` request:

```text
cargo run --bin tracker_client -- http scrape http://127.0.0.1:7070 9c38422213e30bff212b30c360d26f9a02136422 | jq
```

`Scrape` response:

```json
{
  "9c38422213e30bff212b30c360d26f9a02136422": {
    "complete": 1,
    "downloaded": 1,
    "incomplete": 0
  }
}
```

## Tracker Checker

The Tracker Checker is a tool to check the health of a list of trackers.

```console
TORRUST_CHECKER_CONFIG='{
     "udp_trackers": ["127.0.0.1:6969"],
     "http_trackers": ["http://127.0.0.1:7070"],
     "health_checks": ["http://127.0.0.1:1212/api/health_check"]
 }' cargo run --bin tracker_client -- check --format text | jq .
```

Output (one JSON object; the results are in `results`):

```json
{
  "results": [
    {
      "Udp": {
        "Ok": {
          "remote_addr": "127.0.0.1:6969",
          "results": [
            [
              "Setup",
              {
                "Ok": null
              }
            ],
            [
              "Connect",
              {
                "Ok": null
              }
            ],
            [
              "Announce",
              {
                "Ok": null
              }
            ],
            [
              "Scrape",
              {
                "Ok": null
              }
            ]
          ]
        }
      }
    },
    {
      "Health": {
        "Ok": {
          "url": "http://127.0.0.1:1212/api/health_check",
          "result": {
            "Ok": "200 OK"
          }
        }
      }
    },
    {
      "Http": {
        "Ok": {
          "url": "http://127.0.0.1:7070/",
          "results": [
            [
              "Announce",
              {
                "Ok": null
              }
            ],
            [
              "Scrape",
              {
                "Ok": null
              }
            ]
          ]
        }
      }
    }
  ]
}
```

## License

This crate is licensed `LGPL-3.0-only`.

**Copyright (c) 2024 The Torrust Developers.**

This program is free software: you can redistribute it and/or modify it under the terms of the [GNU Lesser General Public License][LGPL_3_0] as published by the [Free Software Foundation][FSF], version 3.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the [GNU Lesser General Public License][LGPL_3_0] for more details.

You should have received a copy of the _GNU Lesser General Public License_ along with this program. If not, see <https://www.gnu.org/licenses/>.

Some files include explicit copyright notices and/or license notices.

### Legacy Exception

For posterity, versions of Torrust BitTorrent Tracker Client that are older than five years are automatically granted the [MIT-0][MIT_0] license in addition to the existing [LGPL-3.0-only][LGPL_3_0] license.

[LGPL_3_0]: https://www.gnu.org/licenses/lgpl-3.0.html
[MIT_0]: https://github.com/torrust/torrust-tracker/blob/develop/docs/licenses/LICENSE-MIT_0
[FSF]: https://www.fsf.org/
