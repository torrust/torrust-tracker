# Sample: the UDP error-response event forgets the request kind (issue #2345)

When the UDP tracker answers a request it **could parse** with an error response, the internal
event it publishes about that response forgets what kind of request it was.

1. A client sends a UDP request, for example a scrape with an invalid connection ID.
2. `handlers::handle_packet` parses it, so it knows it is a **scrape**. The scrape handler rejects
   the connection ID, and `handle_packet` returns the error response together with
   `Some(UdpRequestKind::Scrape)`.
3. `Processor::send_response` sends the error response to the client and publishes
   `Event::UdpResponseSent`. For every error response it hard-codes the request kind to `None`,
   discarding the kind it was just given:

   ```rust
   Response::Error(_e) => event::UdpResponseKind::Error { opt_req_kind: None },
   ```

The event contract in `packages/udp-server/src/event.rs` says the opposite:

```rust
/// There was an error handling the request. The error contains the request
/// kind if the request was parsed successfully.
Error {
    opt_req_kind: Option<UdpRequestKind>,
},
```

`None` should mean only "the payload could not be parsed". Today it also covers parsed requests, so
the event drops a fact it is documented to carry, contrary to the "events are objective facts"
ADR. The other events for the same request (`UdpRequestAccepted`, `UdpError`) do carry the kind.

This looks like an incomplete change, not a design decision. Commit `27e2db4b`
(`refactor: [#1382] include req kin in UDP error response if it's known`) threaded the value
through `handle_packet` into `send_response` for this purpose, but left this match arm hard-coded.

The fix is one line: pass the received value through, `Error { opt_req_kind }`.

What the author ran:

- Before the fix, on the real tracker: an existing loopback contract sent eleven announces with an
  invalid connection ID. Each one got an error response through the affected path. Clients, metrics
  and logs do not expose published events, so the defective field was not visible.
- Before the fix, a temporary test on the processor's event bus sent a parsed scrape with an invalid
  connection ID. It observed `UdpResponseSent { kind: Error { opt_req_kind: None }, .. }`.
- After the fix, on the real tracker: the same loopback contract gave the same error responses as before.
- After the fix, the same observation on the event bus showed
  `UdpResponseSent { kind: Error { opt_req_kind: Some(Scrape) }, .. }`.
