#!/usr/bin/env bash
# usage: session.sh <name> <rounds> <label:dist> ... ; one-round runs alternate across builds, round by round
cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-ff3fa64a-30eed6d629416529
S=/tmp/claude-1000/-home-boengai--t3-worktrees-csr-dev-tools-t3-ff3fa64a-30eed6d629416529/034a1870-6492-46de-925e-0be2f668ffad/scratchpad
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:/tmp/claude-1000/debs/root/lib/x86_64-linux-gnu
name=$1; rounds=$2; shift 2
out=$S/$name; mkdir -p $out
( while true; do date +%T; uptime; ps -eo pcpu,comm --sort=-pcpu | head -4; sleep 30; done ) > $out/load.txt 2>&1 &
sampler=$!
date +%T > $out/start.txt
for r in $(seq 1 $rounds); do
  for spec in "$@"; do
    label=${spec%%=*}; dist=${spec#*=}
    node e2e/perf/measure.ts $dist $out/$label-$r.json --site "$label" --runs 1 --pages home > $out/$label-$r.log 2>&1
    echo "round $r $label exit=$? load=$(cut -d' ' -f1-3 /proc/loadavg)" >> $out/progress.txt
  done
done
date +%T > $out/end.txt
kill $sampler
echo done >> $out/progress.txt
