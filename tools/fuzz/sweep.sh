#!/bin/sh
# Runs the random-program tests of README.md over several seeds.
#
#   sh tools/fuzz/sweep.sh 1 2 3       # the seeds; 101 and 102 if none
#   DOM=1 sh tools/fuzz/sweep.sh 1     # also the page tests, which need Chrome
#
# One line per test. The work folder is printed and left in place.
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
FUZZ=$ROOT/tools/fuzz
TSRS=$ROOT/target/debug/tsrs
WORK=$(mktemp -d)
FAILED=0
(cd "$ROOT" && cargo build -q -p tsrs) || exit 1
[ $# -gt 0 ] || set -- 101 102
echo "work folder: $WORK"

# report <label> <command...>: prints the last line; remembers a failure.
report() {
  label=$1
  shift
  if output=$("$@" 2>&1); then
    echo "$label: $(echo "$output" | tail -1)"
  else
    echo "$label: FAILED"
    echo "$output" | tail -15
    FAILED=1
  fi
}

# built <generator> <checker> <seed>: generates one program, compiles and checks it.
built() {
  dir=$WORK/$1$3
  mkdir -p "$dir"
  python3 -I "$FUZZ/gen_$1.py" "$3" "$dir" >/dev/null || return 1
  (cd "$dir" && "$TSRS" build fuzz.ts >log 2>&1) || { grep -A5 '^error' "$dir/log"; return 1; }
  node --no-warnings "$FUZZ/$2.mjs" "$dir"
}

# narrowed <kind> <seed> [undefined]: accepted programs must run the same.
narrowed() {
  dir=$WORK/narrow_$1$2$3
  mkdir -p "$dir"
  python3 -I "$FUZZ/narrow_$1.py" "$2" "$dir" "$TSRS" $3 >"$dir/gen.log" 2>&1 || { tail -5 "$dir/gen.log"; return 1; }
  node --no-warnings "$FUZZ/check_narrow.mjs" "$dir"
}

for seed in "$@"; do
  for gen in basic arrays objects; do
    report "$gen $seed" built "$gen" check_oracle "$seed"
  done
  for gen in closures math features; do
    report "$gen $seed" built "$gen" check_same "$seed"
  done
  for kind in null closures unions tagged; do
    report "narrow $kind $seed" narrowed "$kind" "$seed"
  done
  for kind in null closures; do
    report "narrow $kind, undefined, $seed" narrowed "$kind" "$seed" undefined
  done
  if [ -n "$DOM" ]; then
    report "dom $seed" built dom check_dom "$seed"
  fi
done
exit $FAILED
