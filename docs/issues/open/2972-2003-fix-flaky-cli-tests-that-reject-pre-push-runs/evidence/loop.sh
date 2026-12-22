#!/usr/bin/env bash
# Repeats the `cli` test binary of each package for a number of seconds, all packages at the same
# time, so that the loops load each other. Counts the rounds that fail and prints their panics.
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
    local package=$1 binary=$2 directory=$3 rounds=0 failed=0
    local end=$((SECONDS + seconds))
    cd "$directory"
    : >"$output/$package.failures"
    while [ "$SECONDS" -lt "$end" ]; do
        rounds=$((rounds + 1))
        if ! "$binary" --test-threads=64 >"$output/$package.last" 2>&1; then
            failed=$((failed + 1))
            {
                echo "--- round $rounds"
                grep -A4 'panicked at' "$output/$package.last" || true
                grep -E 'File exists|Text file busy' "$output/$package.last" || true
            } >>"$output/$package.failures"
        fi
    done
    echo "$package: rounds=$rounds failed=$failed"
}

# Build everything first, so that no build runs during the loops.
declare -A located
for package in "$@"; do
    located[$package]=$(locate "$package")
done
for package in "$@"; do
    IFS=$'\t' read -r binary directory <<<"${located[$package]}"
    repeat "$package" "$binary" "$directory" &
done
wait
for package in "$@"; do
    cat "$output/$package.failures"
done
