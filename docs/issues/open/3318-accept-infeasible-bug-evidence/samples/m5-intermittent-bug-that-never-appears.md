# Sample bug: the health check sometimes times out during shutdown

This is a fictional bug, written to exercise the bug-fix workflow.

Two operators reported that `GET /health_check` sometimes hangs until the client times out when it is
sent while the tracker shuts down. Each saw it once, in production, on machines the author cannot use.
There is no CI failure of it.

What the author ran:

- On the broken build, ten recorded attempts: start the tracker, send `SIGTERM`, and send the request
  at once. Every request was answered in under 20 ms, and no log line shows that the shutdown was
  waiting for the health check service, which is the faulty path.
- The author then repeated the ten attempts with 200 parallel requests and with the machine under
  full CPU load, the conditions the operators described. The result was the same. The author knows
  no other way to make the bug appear.
- The cause was found by reading the code: a lock is held while the service waits. A unit test that
  holds the lock fails before the fix and passes after it.
- On the fixed build, the same thirty attempts: every request was answered in under 20 ms.
