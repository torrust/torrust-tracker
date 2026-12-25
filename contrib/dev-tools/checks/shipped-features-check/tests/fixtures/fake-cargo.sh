#!/bin/sh
# A `cargo` whose `tree` prints a line without the path, a format that the check does not know. Used by a test
# in `../cli.rs`.
echo 'b v0.1.0|testing'
