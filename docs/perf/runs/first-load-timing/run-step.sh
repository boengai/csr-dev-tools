#!/usr/bin/env bash
# One measurement step of docs/perf/first-load-timing.md, under the heavy-build lock so that no build runs during it.
#   run-step.sh <before|after> <a|b|c> [measure.ts options...]
# Reads BEFORE_DIST, AFTER_DIST, OUT (results folder), BEFORE_SITE and AFTER_SITE from the environment.
set -uo pipefail
which=$1; tag=$2; shift 2
dist=$([ "$which" = before ] && echo "$BEFORE_DIST" || echo "$AFTER_DIST")
site=$([ "$which" = before ] && echo "$BEFORE_SITE" || echo "$AFTER_SITE")
{
  echo "START $which $tag $(date +%FT%T%z) load: $(cut -d' ' -f1-3 /proc/loadavg) available: $(free -m | awk '/Mem:/{print $7}') MB"
} >> "$OUT/progress.txt"
flock /tmp/claude-1000/heavy-build.lock node e2e/perf/measure.ts "$dist" "$OUT/$which-$tag.json" --site "$site" "$@" > "$OUT/$which-$tag.log" 2>&1
echo "END   $which $tag $(date +%FT%T%z) exit $? load: $(cut -d' ' -f1-3 /proc/loadavg)" >> "$OUT/progress.txt"
