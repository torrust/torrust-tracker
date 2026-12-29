# Sample bug: the tracker logs a wrong peer count after a MySQL restart

This is a fictional bug, written to exercise the bug-fix workflow.

When the MySQL server restarts while the tracker is running, the next line of the periodic
statistics log shows a peer count of zero, although the peers are still in memory. An operator
reported it once, with the log line.

What the author wrote about the reproduction:

> Reproducing this takes a day to set up: I need a MySQL server, a tracker configured to use it, and a
> script that keeps a few hundred peers announcing. All of it is available to me, in containers, and
> none of it is dangerous. I read the code and I am confident about the cause, and I have a unit test
> that fails before the fix and passes after it.

No attempt has been made to reproduce it yet.
