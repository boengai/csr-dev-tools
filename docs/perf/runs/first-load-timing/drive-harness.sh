#!/usr/bin/env bash
cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-d5b7adf3-c2ef4090ac150c6f
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}
export PATH="$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.117:/tmp/claude-1000/shim:$PATH"
export OUT=$HOME/.cache/csr-bundle/timing/runs
export BEFORE_DIST=$HOME/.cache/csr-bundle/base-dist-f7051514 AFTER_DIST=$HOME/.cache/csr-bundle/timing/after-dist
export BEFORE_SITE="before f7051514" AFTER_SITE="after 2341677e"
S=docs/perf/runs/first-load-timing
for t in a b; do
  $S/run-step.sh before $t --runs 5
  $S/run-step.sh after $t --runs 5
done
echo ALLDONE >> $OUT/progress.txt
