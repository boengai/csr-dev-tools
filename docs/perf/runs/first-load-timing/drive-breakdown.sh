#!/usr/bin/env bash
cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-d5b7adf3-c2ef4090ac150c6f
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
export PATH="$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.117:/tmp/claude-1000/shim:$PATH"
T=$HOME/.cache/csr-bundle/timing
O=$T/breakdown; mkdir -p $O
BEFORE=$HOME/.cache/csr-bundle/base-dist-f7051514; AFTER=$T/after-dist
S=docs/perf/runs/first-load-timing
JF='[data-slot="tool-surface"] .cm-content'
lock() { flock /tmp/claude-1000/heavy-build.lock "$@"; }
say() { echo "$(date +%T) $1 load $(cut -d' ' -f1-3 /proc/loadavg)" >> $O/progress.txt; }
trace() { # name dist page mode runs [extra...]
  name=$1; dist=$2; page=$3; mode=$4; runs=$5; shift 5
  say "start $name"
  if [ "$page" = / ]; then
    lock node $S/trace-load.mjs $dist $O/$name.json --page / --mode $mode --runs $runs "$@" > $O/$name.log 2>&1
  else
    lock node $S/trace-load.mjs $dist $O/$name.json --page $page --ready "$JF" --mode $mode --runs $runs "$@" > $O/$name.log 2>&1
  fi
  say "end $name exit $?"
}
for mode in plain trace; do
  runs=10; [ $mode = trace ] && runs=5
  for build in before after; do
    d=$BEFORE; [ $build = after ] && d=$AFTER
    trace $mode-$build-home $d / $mode $runs
    trace $mode-$build-json $d /tools/json-formatter/ $mode $runs
  done
done
# the loading saucer, blocked
trace plain-before-json-noemoji $BEFORE /tools/json-formatter/ plain 5 --block-emoji
trace plain-after-json-noemoji $AFTER /tools/json-formatter/ plain 5 --block-emoji
trace plain-after-home-noemoji $AFTER / plain 5 --block-emoji
# brotli 11 in the trace script
trace plain-after-b11-home $AFTER / plain 10 --server e2e/perf-b11/pages-server.ts
trace plain-after-b11-json $AFTER /tools/json-formatter/ plain 10 --server e2e/perf-b11/pages-server.ts
trace trace-after-b11-home $AFTER / trace 5 --server e2e/perf-b11/pages-server.ts
trace trace-after-b11-json $AFTER /tools/json-formatter/ trace 5 --server e2e/perf-b11/pages-server.ts
# the harness, three pages, brotli 4 then 11, in turn
P=home,hash-generator,escaped-json-stringifier
for round in c; do
  say "start harness br4 $round"
  lock node e2e/perf/measure.ts $AFTER $O/harness-after-br4-$round.json --site "after 2341677e br4" --runs 5 --pages $P > $O/harness-after-br4-$round.log 2>&1
  say "end harness br4 $round exit $?"
  say "start harness br11 $round"
  lock node e2e/perf-b11/measure.ts $AFTER $O/harness-after-br11-$round.json --site "after 2341677e br11" --runs 5 --pages $P > $O/harness-after-br11-$round.log 2>&1
  say "end harness br11 $round exit $?"
done
echo ALLDONE >> $O/progress.txt
