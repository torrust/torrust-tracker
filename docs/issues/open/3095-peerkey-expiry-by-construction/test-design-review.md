# Test Design Review

## T3 - `KeyExpiry` Constructor and Serde

### Arrange

Each test names the one expiry it builds: the epoch, an ordinary time, the maximum, one second after it,
`Duration::MAX`, or a value with a fraction of a second. The JSON payloads are literals, so the wire format is
visible in the test and not derived from the code under test.

### Act

`KeyExpiry::new`, `serde_json::to_string` or `serde_json::from_str`: one production call per test.

### Assert

The boundary is pinned on both sides (the maximum accepted, one second after it rejected). The message test names
the maximum and the rejected value. The serialization test pins `{"secs":100,"nanos":0}`, the shape an expiry always
had. The fraction tests pin the whole-second rule of Q4: a fraction is dropped, and a fraction after the last whole
second of the maximum does not make it too late.

### Review

Mutate-then-restore, both run on 2026-12-09:

- Removing the range check (`if false && ...`) fails 4 tests: both rejection cases, the message and the
  deserialization test.
- Keeping the fraction (`Duration::new(seconds, nanos)`) fails 2 tests: the two fraction tests.

No test restates the implementation. The rejection cases use `rstest` cases of one behavior; the unit tests of the
whole-second rule and of the display stay separate because each fails for a different reason.
