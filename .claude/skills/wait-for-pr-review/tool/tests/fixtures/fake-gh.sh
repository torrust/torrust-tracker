#!/bin/sh
# The fake `gh` of the tests in `../cli.rs`. Each test has a directory with a link to this file, named `gh`. The
# data of that test (flag files, answers and the log of the calls) is next to the link, so `$0` finds it.
# The tests start it with a `PATH` that has no system directory, so that no real `gh` can be found.
PATH=/usr/bin:/bin
dir="$(dirname "$0")"
echo "$*" >> "$dir/calls"
case "$*" in
  "api user")
    if [ -f "$dir/user-hangs" ]; then exec sleep 30; fi
    if [ -f "$dir/user.json" ]; then cat "$dir/user.json"; else echo "no user" >&2; exit 1; fi ;;
  "auth status")
    if [ -f "$dir/auth-fails" ]; then echo "You are not logged in" >&2; exit 1; fi
    if [ -f "$dir/auth-hangs" ]; then exec sleep 30; fi
    if [ -f "$dir/auth-leaves-pipe-open" ]; then (trap '' HUP; sleep 20 &); fi
    exit 0 ;;
  "api repos/torrust/torrust-tracker/pulls/7")
    if [ -f "$dir/api-fails" ]; then echo "HTTP 502" >&2; exit 1; fi
    n=$(cat "$dir/pull-calls" 2>/dev/null || echo 0)
    echo $((n + 1)) > "$dir/pull-calls"
    if [ -f "$dir/pull-hangs-later" ] && [ "$n" -ge 1 ]; then exec sleep 30; fi
    cat "$dir/pull.json" ;;
  "api --paginate --slurp repos/torrust/torrust-tracker/pulls/7/reviews?per_page=100")
    n=$(cat "$dir/review-calls" 2>/dev/null || echo 0)
    echo $((n + 1)) > "$dir/review-calls"
    if [ "$n" -eq 0 ]; then echo '[[]]'; else cat "$dir/reviews-later.json"; fi ;;
  "api repos/torrust/torrust-tracker/commits/1111111")
    echo '{"sha": "1111111000000000000000000000000000000000", "commit": {"committer": {"date": "2026-10-28T06:00:00Z"}}}' ;;
  "api --paginate --slurp repos/torrust/torrust-tracker/issues/7/comments?per_page=100") echo '[[]]' ;;
  "api --paginate --slurp repos/torrust/torrust-tracker/pulls/7/comments?per_page=100") echo '[[]]' ;;
  *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
