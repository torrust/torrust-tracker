#!/usr/bin/env bash
# Repeats the `cli` test binary of each package for a number of seconds, all packages at the same
# time, so that the loops load each other. Counts the rounds that fail and prints their panics. The
# full output of each failed round is kept in the output directory as `<package>.round-<number>.log`.
#
# With `lookup-error.patch` applied, the poller also writes each lookup error that it drops. The errors
# of a failed round are kept as `<package>.round-<number>.lookup-errors`, so they belong to one round.
# The tests of the poller cause lookup errors on purpose, so a round of `wait-for-pr-review` without any means
# that the patch is not in the binary, also when a later build replaced the binary during the loop. That loop
# then stops and the script exits 1.
#
# A round fails only when the test harness reports failed tests (exit status 101 and its result line). Any other result,
# for example a binary that does not start or runs no test, ends that loop without a count, and the
# script exits 1. An interrupt ends all loops; a round that is running then ends by itself.
#
# Usage, from the repository root: bash loop.sh <seconds> <empty output directory> <package>...
set -euo pipefail

seconds=$1
output=$(realpath "$2")
shift 2

# Prints the test binary and the package directory, building the binary if needed.
locate() {
    cargo test --quiet -p "$1" --test cli --no-run --message-format=json |
        jq -r 'select(.reason == "compiler-artifact" and .target.name == "cli" and .executable != null)
            | "\(.executable)\t\(.manifest_path | rtrimstr("/Cargo.toml"))"'
}

repeat() {
    local package=$1 binary=$2 directory=$3 rounds=0 failed=0 status
    local end=$((SECONDS + seconds))
    cd "$directory"
    : >"$output/$package.failures"
    export LOOKUP_ERROR_LOG="$output/$package.lookup-errors"
    while [ "$SECONDS" -lt "$end" ]; do
        rounds=$((rounds + 1))
        status=0
        : >"$LOOKUP_ERROR_LOG"
        "$binary" --test-threads=64 >"$output/$package.last" 2>&1 || status=$?
        if [ "$status" -eq 0 ]; then
            if ! grep -qE '^test result: ok\. [1-9]' "$output/$package.last"; then
                echo "$package: round $rounds ran no test, loop stopped" >&2
                return 1
            fi
        elif [ "$status" -ne 101 ] || ! grep -q '^test result: FAILED' "$output/$package.last"; then
            echo "$package: round $rounds ended with exit status $status and no failed test, loop stopped" >&2
            return 1
        else
            failed=$((failed + 1))
            cp "$output/$package.last" "$output/$package.round-$rounds.log"
            if [ -s "$LOOKUP_ERROR_LOG" ]; then
                cp "$LOOKUP_ERROR_LOG" "$output/$package.round-$rounds.lookup-errors"
            fi
            {
                echo "--- round $rounds"
                grep -A4 'panicked at' "$output/$package.last" || true
                grep -E 'File exists|Text file busy' "$output/$package.last" || true
            } >>"$output/$package.failures"
        fi
        if [ "$package" = wait-for-pr-review ] && [ ! -s "$LOOKUP_ERROR_LOG" ]; then
            echo "$package: no lookup error in round $rounds, lookup-error.patch is not in the binary, loop stopped" >&2
            return 1
        fi
    done
    echo "$package: rounds=$rounds failed=$failed"
}

# Build everything first, so that no build runs during the loops.
declare -A located
for package in "$@"; do
    located[$package]=$(locate "$package")
done
loops=()
trap 'kill "${loops[@]}" 2>/dev/null; echo "interrupted" >&2; exit 130' INT TERM
for package in "$@"; do
    IFS=$'\t' read -r binary directory <<<"${located[$package]}"
    repeat "$package" "$binary" "$directory" &
    loops+=("$!")
done
result=0
for loop in "${loops[@]}"; do
    wait "$loop" || result=1
done
for package in "$@"; do
    cat "$output/$package.failures"
done
exit "$result"
