#!/usr/bin/env bash
# What the main runs of drive-measure.sh left to explain, same locking and memory rules. Run after it.
#   drive-extra.sh <worktree> <results-dir>
#   1. trace-*: Chromium's tracer on, 6 loads of each build (main-thread busy time while the main module downloads);
#   2. image-*: the shell with the loading emoji left in the static markup as captured (inject-shell.mjs --keep-image);
#   3. film-*: five screencast loads of each build, for the hand-over times and the layout-shift entries.
set -uo pipefail
WT=$1; O=$2
cd "$WT" || exit 1
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
S=docs/perf/runs/prerendered-shell
B=$HOME/.cache/csr-bundle/shell
JF='[data-slot="tool-surface"] .cm-content'
say() { echo "$(date +%T) $1 | load $(cut -d' ' -f1-3 /proc/loadavg) | available $(free -m | awk '/Mem:/{print $7}') MB" >> "$O/progress.txt"; }
wait_mem() { while [ "$(free -m | awk '/Mem:/{print $7}')" -lt 6000 ]; do sleep 20; done; }
step() { local label=$1; shift; wait_mem; say "start $label"; flock /tmp/claude-1000/heavy-build.lock "$@" > "$O/$label.log" 2>&1; say "end $label exit $?"; }
for build in base shell; do
  step "tracemode-$build" node $S/../first-load-timing/trace-load.mjs "$B/$build-dist" "$O/tracemode-$build.json" --page /tools/json-formatter/ --ready "$JF" --mode trace --runs 6
done
for t in a b; do
  step "image-$t-base" node $S/../first-load-timing/trace-load.mjs "$B/base-dist" "$O/image-base-$t.json" --page /tools/json-formatter/ --ready "$JF" --runs 3
  step "image-$t-shell-img" node $S/../first-load-timing/trace-load.mjs "$B/shell-img-dist" "$O/image-shell-img-$t.json" --page /tools/json-formatter/ --ready "$JF" --runs 3
done
for i in 1 2 3 4 5; do
  for build in base shell; do
    step "film-$build-$i" node $S/filmstrip.mjs "$B/$build-dist" "$O/film/$build-$i"
  done
done
echo EXTRADONE >> "$O/progress.txt"
