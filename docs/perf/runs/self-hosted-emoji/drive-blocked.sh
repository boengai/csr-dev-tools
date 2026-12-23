#!/usr/bin/env bash
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu
export PATH="$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.117:/tmp/claude-1000/shim:$PATH"
B=$HOME/.cache/csr-bundle/1204; O=$B/runs; cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-5ba69b4b-4308277dabe1eb0e
JF='[data-slot="tool-surface"] .cm-content'
for t in a b; do for w in before after; do
  flock /tmp/claude-1000/heavy-build.lock node docs/perf/runs/first-load-timing/trace-load.mjs $B/${w}-dist $O/blocked-$w-$t-home.json --page / --mode plain --runs 5 --block-emoji > $O/blocked-$w-$t-home.log 2>&1
  flock /tmp/claude-1000/heavy-build.lock node docs/perf/runs/first-load-timing/trace-load.mjs $B/${w}-dist $O/blocked-$w-$t-json.json --page /tools/json-formatter/ --ready "$JF" --mode plain --runs 5 --block-emoji > $O/blocked-$w-$t-json.log 2>&1
done; done
echo BLOCKEDDONE >> $O/progress.txt
