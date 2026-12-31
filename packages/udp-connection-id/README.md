# UDP connection IDs

A standalone library for BitTorrent UDP trackers. It binds an opaque 64-bit
connection ID to the client's IP address and port for a guaranteed minimum
lifetime. It needs no per-client storage.

## Where it fits

The library owns time quantization and ID policy. The caller owns UDP framing
and chooses a lifetime per listener. See the [design decision](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md).

## License

[AGPL-3.0-only](LICENSE).
