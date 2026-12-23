#!/usr/bin/env bash
# The interleaved timing runs of docs/perf/prerendered-shell-prototype.md, in the order base, shell, base, shell, each step
# under the heavy-build lock so that no build runs during it. The paths are those of the machine that ran it.
#   drive-measure.sh <worktree> <results-dir>
# Needs e2e/perf/pages.ts with the scratch json-formatter entry (harness-json-formatter-page.patch) for the harness part.
set -uo pipefail
WT=$1; O=$2
cd "$WT" || exit 1
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
export PATH="$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.117:/tmp/claude-1000/shim:$PATH"
S=docs/perf/runs/prerendered-shell
B=$HOME/.cache/csr-bundle/shell
JF='[data-slot="tool-surface"] .cm-content'
mkdir -p "$O"
say() { echo "$(date +%T) $1 | load $(cut -d' ' -f1-3 /proc/loadavg) | available $(free -m | awk '/Mem:/{print $7}') MB" >> "$O/progress.txt"; }
# Never start a step while less than 6000 MB is available (the user's ComfyUI can hold 10 GB).
wait_mem() { while [ "$(free -m | awk '/Mem:/{print $7}')" -lt 6000 ]; do sleep 20; done; }
step() { # step <label> <command...>
  local label=$1; shift
  wait_mem
  say "start $label"
  flock /tmp/claude-1000/heavy-build.lock "$@" > "$O/$label.log" 2>&1
  say "end $label exit $?"
}
python3 docs/perf/runs/check-clock.py > "$O/clock-start.txt" 2>&1
for t in a b; do
  for build in base shell; do
    step "trace-$build-$t" node $S/../first-load-timing/trace-load.mjs "$B/$build-dist" "$O/trace-$build-$t.json" --page /tools/json-formatter/ --ready "$JF" --runs 5
  done
done
for t in a b; do
  for build in base shell; do
    step "harness-$build-$t" node e2e/perf/measure.ts "$B/$build-dist" "$O/harness-$build-$t.json" --site "$build a294326b" --pages json-formatter --runs 5
  done
done
python3 docs/perf/runs/check-clock.py > "$O/clock-end.txt" 2>&1
echo ALLDONE >> "$O/progress.txt"
