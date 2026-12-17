#!/bin/sh
# Disposable verification script of issue #3137 (manual scenario M2).
#
# It takes the wait loop out of the `watch-pull-request-checks` skill, so it runs the text an agent
# copies and not a second copy of it, and drives the loop through the branches of its approval
# test. A shell function named `gh` answers in place of the three `gh` calls of the loop. The
# function lives in this script's own shell: nothing is put on `PATH`, and GitHub is not called.
#
# Usage: sh verify-approval-wait.sh [path/to/SKILL.md]
# Exit code: 0 when every case gives the expected result, 1 otherwise.

set -u

root=$(git rev-parse --show-toplevel) || exit 1
skill=${1:-$root/.claude/skills/watch-pull-request-checks/SKILL.md}
work=$(mktemp -d) || exit 1
trap 'rm -rf "$work"' EXIT

# The loop is the only `sh` block of the skill that holds `while :; do`.
awk '
  /^```sh$/ { inside = 1; block = ""; next }
  /^```$/ && inside { inside = 0; if (block ~ /while :; do/) printf "%s", block; next }
  inside { block = block $0 "\n" }
' "$skill" > "$work/loop-from-skill.sh"
[ -s "$work/loop-from-skill.sh" ] || { echo "no wait loop found in $skill" >&2; exit 1; }

# One line of a scenario is one pass of the loop: <head> <checks> <waiting> [<state>].
#   <checks>  none = `gh pr checks` reports no check; true or false = its "ready" answer
#   <waiting> the answer of `gh run list`: do the runs of the head say `action_required`?
#   <state>   the state of the pull request; OPEN when the line leaves it out
# The last line repeats when the loop makes more passes than the scenario has lines.
# shellcheck disable=SC2329 # called by `gh` below
field() {
  pass=$(cat "$work/pass")
  lines=$(wc -l < "$work/scenario")
  [ "$pass" -le "$lines" ] || pass=$lines
  awk -v line="$pass" -v column="$1" -v default_value="${2:-}" \
    'NR == line { print (NF >= column ? $column : default_value) }' "$work/scenario"
}

# shellcheck disable=SC2329 # called by the loop, which is sourced in `run_case`
gh() {
  case "$1 $2" in
    "pr view")
      pass=$(($(cat "$work/pass") + 1))
      echo "$pass" > "$work/pass"
      # A loop that should have ended is stopped here, as a failed `gh` call.
      [ "$pass" -le 20 ] || { echo "the scenario ran past 20 passes" >&2; return 1; }
      echo "$(field 1) $(field 4 OPEN)"
      ;;
    "pr checks")
      checks=$(field 2)
      [ "$checks" != none ] || { echo "no checks reported on the 'branch' branch" >&2; return 1; }
      echo "$checks"
      ;;
    "run list")
      field 3
      ;;
    *)
      echo "unexpected gh call: $*" >&2
      return 1
      ;;
  esac
}

failed=0

# run_case <name> <noted> <expected passes> <expected last line>; the scenario comes on stdin.
run_case() {
  name=$1 noted_value=$2 expected_passes=$3 expected_line=$4
  cat > "$work/scenario"
  echo 0 > "$work/pass"
  # The grace time is two passes, and the loop does not sleep between them.
  sed -e 's/<PR>/1/g' \
    -e 's/^grace=<N>/grace=2/' \
    -e "s/^noted=\"\"/noted=\"$noted_value\"/" \
    -e 's/sleep 60/:/' \
    "$work/loop-from-skill.sh" > "$work/loop.sh"
  # shellcheck source=/dev/null # the loop is made from the skill when the script runs
  (cd "$work" && . ./loop.sh)
  passes=$(cat "$work/pass")
  line=$(tail -n 1 "$work/.tmp/pr-checks-wait.txt")
  if [ "$passes" = "$expected_passes" ] && [ "$line" = "$expected_line" ]; then
    echo "PASS  $name: $passes passes, \"$line\""
  else
    echo "FAIL  $name: $passes passes, \"$line\""
    echo "      expected: $expected_passes passes, \"$expected_line\""
    failed=1
  fi
}

run_case "the runs are approved before the grace time ends" "" 3 "workflow checks finished" << 'EOF'
aaa none true
aaa none true
aaa true false
EOF

run_case "the runs still wait after the grace time" "" 3 \
  "workflow runs of aaa wait for a maintainer's approval" << 'EOF'
aaa none true
EOF

run_case "the waiting head commit is already noted" "aaa" 6 "workflow checks finished" << 'EOF'
aaa none true
aaa none true
aaa none true
aaa none true
aaa none true
aaa true false
EOF

run_case "a new head commit restarts the count" "" 5 "workflow checks finished" << 'EOF'
aaa none true
aaa none true
bbb none true
bbb none true
bbb true false
EOF

run_case "a new head commit after a noted one waits past the grace time" "aaa" 7 \
  "workflow runs of bbb wait for a maintainer's approval" << 'EOF'
aaa none true
aaa none true
aaa none true
aaa none true
bbb none true
EOF

run_case "the checks are pending and no run waits" "" 5 "workflow checks finished" << 'EOF'
aaa false false
aaa false false
aaa false false
aaa false false
aaa true false
EOF

run_case "the pull request is closed while its runs wait" "aaa" 3 "the pull request is CLOSED" << 'EOF'
aaa none true
aaa none true
aaa none true CLOSED
EOF

run_case "the pull request is merged while its checks are pending" "" 2 "the pull request is MERGED" << 'EOF'
aaa false false
aaa false false MERGED
EOF

exit "$failed"
