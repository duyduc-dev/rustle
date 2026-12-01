#!/bin/sh
# Runs the random-program tests of README.md over several seeds.
#
#   sh tools/fuzz/sweep.sh 1 2 3       # the seeds; 101 and 102 if none
#   DOM=1 sh tools/fuzz/sweep.sh 1     # also the page tests, which need Chrome
#   JOBS=2 sh tools/fuzz/sweep.sh 1    # fewer at once, to use less memory
#
# One line per test, as each finishes: several run at once, 4 unless JOBS says
# otherwise. The work folder is printed and left in place.
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
FUZZ=$ROOT/tools/fuzz
TSRS=$ROOT/target/debug/tsrs
WORK=$(mktemp -d)
JOBS=${JOBS:-4}
case $JOBS in
  '' | *[!0-9]* | 0) echo "JOBS must be a number, 1 or more" >&2; exit 2 ;;
esac
(cd "$ROOT" && cargo build -q -p tsrs) || exit 1
[ $# -gt 0 ] || set -- 101 102
echo "work folder: $WORK"

# A pipe holding one line for each test that may run now: a test takes a line
# before it starts and puts one back when it is done.
mkfifo "$WORK/turns"
exec 3<>"$WORK/turns"
turn=0
while [ "$turn" -lt "$JOBS" ]; do
  echo >&3
  turn=$((turn + 1))
done

# report <label> <command...>: runs the command when its turn comes, without
# waiting for it to end. Prints its last line and time; remembers a failure.
report() {
  read -r _ <&3
  (
    label=$1
    shift
    start=$(date +%s)
    if output=$("$@" 2>&1); then
      echo "$label: $(echo "$output" | tail -1) [$(($(date +%s) - start)) s]"
    else
      # In one piece, so that other tests' lines do not come between.
      printf '%s: FAILED\n%s\n' "$label" "$(echo "$output" | tail -15)"
      touch "$WORK/failed"
    fi
    echo >&3
  ) &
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

# The slowest kinds come first, so that no long one is left to run alone.
for seed in "$@"; do
  for kind in tagged unions null closures; do
    report "narrow $kind $seed" narrowed "$kind" "$seed"
  done
  for gen in closures features math; do
    report "$gen $seed" built "$gen" check_same "$seed"
  done
  for kind in null closures; do
    report "narrow $kind, undefined, $seed" narrowed "$kind" "$seed" undefined
  done
  for gen in basic arrays objects; do
    report "$gen $seed" built "$gen" check_oracle "$seed"
  done
  if [ -n "$DOM" ]; then
    report "dom $seed" built dom check_dom "$seed"
  fi
done
wait
[ ! -e "$WORK/failed" ]
