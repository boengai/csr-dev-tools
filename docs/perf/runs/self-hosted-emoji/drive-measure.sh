#!/usr/bin/env bash
# The timing session of docs/perf/first-load-timing.md, before (origin/main) and after (this change), interleaved.
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
export PATH="$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.117:/tmp/claude-1000/shim:$PATH"
B=$HOME/.cache/csr-bundle/1204; O=$B/runs; mkdir -p $O
WT=/home/boengai/.t3/worktrees/csr-dev-tools/t3-5ba69b4b-4308277dabe1eb0e
cd $WT
BEFORE=$B/before-dist AFTER=$B/after-dist
lock() { flock /tmp/claude-1000/heavy-build.lock "$@"; }
say() { echo "$(date +%T) $1 load $(cut -d' ' -f1-3 /proc/loadavg) avail $(free -m | awk '/Mem:/{print $7}')" >> $O/progress.txt; }
JF='[data-slot="tool-surface"] .cm-content'
P=home,hash-generator,escaped-json-stringifier
for t in a b; do
  for which in before after; do
    d=$BEFORE; [ $which = after ] && d=$AFTER
    say "start harness $which $t"
    lock node e2e/perf/measure.ts $d $O/harness-$which-$t.json --site "$which 1204" --runs 5 --pages $P > $O/harness-$which-$t.log 2>&1
    say "end harness $which $t exit $?"
  done
  for page in / /tools/json-formatter/; do
    for which in before after; do
      d=$BEFORE; [ $which = after ] && d=$AFTER
      name=trace-$which-$t-$(echo $page | tr '/' '_')
      say "start $name"
      if [ "$page" = / ]; then
        lock node docs/perf/runs/first-load-timing/trace-load.mjs $d $O/$name.json --page / --mode plain --runs 5 > $O/$name.log 2>&1
      else
        lock node docs/perf/runs/first-load-timing/trace-load.mjs $d $O/$name.json --page $page --ready "$JF" --mode plain --runs 5 > $O/$name.log 2>&1
      fi
      say "end $name exit $?"
    done
  done
done
echo ALLDONE >> $O/progress.txt
