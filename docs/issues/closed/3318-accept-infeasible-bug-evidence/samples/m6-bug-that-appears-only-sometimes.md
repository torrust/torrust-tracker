# Sample bug: the tracker sometimes drops the first UDP announce after a start

This is a fictional bug, written to exercise the bug-fix workflow.

The first UDP announce after the tracker starts sometimes gets no response.

Before the fix, the author made ten recorded attempts on the broken build: start the tracker, wait for
the "listening" log line, send one announce. In two of the ten attempts there was no response and the
log shows that the request was dropped. The other eight attempts were answered. The attempts are
independent of each other, and one takes about five seconds.

The three variants below are separate cases. In each one, the fix is in place and the author ran the
same steps on the fixed build.

- **Variant 1.** One attempt. The announce was answered.
- **Variant 2.** Three attempts. The first two announces were answered. The third got no response, and
  the log shows that the request was dropped.
- **Variant 3.** Forty attempts. All forty announces were answered.
