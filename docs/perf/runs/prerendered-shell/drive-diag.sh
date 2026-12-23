#!/usr/bin/env bash
# Diagnostics after drive-extra.sh: the main module's last byte with no CPU slowdown, and the markup other pages get.
#   drive-diag.sh <worktree> <results-dir>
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
for t in a b; do
  for build in base shell; do
    step "cpu1-$build-$t" node $S/trace-load-cpu1.mjs "$B/$build-dist" "$O/cpu1-$build-$t.json" --page /tools/json-formatter/ --ready "$JF" --runs 5
  done
done
for p in /tools/hash-generator/ /tools/image-converter/ /; do
  n=$(echo "$p" | tr '/' '_')
  step "capture$n" node $S/capture-shell.mjs "$B/base-dist" "$O/captured$n.html" --page "$p"
done
echo DIAGDONE >> "$O/progress.txt"
