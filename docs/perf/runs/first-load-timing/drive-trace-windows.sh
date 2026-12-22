#!/usr/bin/env bash
cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-d5b7adf3-c2ef4090ac150c6f
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
T=$HOME/.cache/csr-bundle/timing; O=$T/breakdown
BEFORE=$HOME/.cache/csr-bundle/base-dist-f7051514; AFTER=$T/after-dist
S=docs/perf/runs/first-load-timing
JF='[data-slot="tool-surface"] .cm-content'
say() { echo "$(date +%T) $1 load $(cut -d' ' -f1-3 /proc/loadavg)" >> $O/progress.txt; }
# wait for drive2
until grep -q ALLDONE $O/progress.txt; do sleep 20; done
for build in before after; do
  d=$BEFORE; [ $build = after ] && d=$AFTER
  say "start trace2-$build-home"
  flock /tmp/claude-1000/heavy-build.lock node $S/trace-load.mjs $d $O/trace2-$build-home.json --page / --mode trace --runs 6 > $O/trace2-$build-home.log 2>&1
  say "end trace2-$build-home exit $?"
  say "start trace2-$build-json"
  flock /tmp/claude-1000/heavy-build.lock node $S/trace-load.mjs $d $O/trace2-$build-json.json --page /tools/json-formatter/ --ready "$JF" --mode trace --runs 6 > $O/trace2-$build-json.log 2>&1
  say "end trace2-$build-json exit $?"
done
echo DONE3 >> $O/progress.txt
