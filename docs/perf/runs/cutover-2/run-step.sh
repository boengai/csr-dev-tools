#!/usr/bin/env bash
# One resumable step of the second seven-page run (#970), as it ran. usage: run-step.sh a|b|c|shipped
# Set PERF_WORKTREE (the checkout of develop that holds e2e/perf), PERF_SESSION (the folder with the dist-* copies and
# results/), CHROMIUM_LIBS (LD_LIBRARY_PATH for Chromium's system libraries) and BUILD_LOCK (the machine's heavy-build lock).
# Each step is a React run then a Dioxus run. A finished run is kept; three failed measurements stop the step.
set -u
W=${PERF_WORKTREE:?}
S=${PERF_SESSION:?}; OUT=$S/results; REACT=71b08346; DIOXUS=cbc539c6; step=$1
export LD_LIBRARY_PATH=${CHROMIUM_LIBS:?}
cd "$W" || exit 1
mkdir -p "$OUT"
(
  [ -e "$OUT/load.txt" ] || echo '# time, load average (1, 5, 15 min), then the three processes using most CPU, in percent of one core. Names are kept for the harness (chrome, node, pnpm, MainThread); every other program is "other".'
  while true; do
    top=$(ps -eo pcpu=,comm= --sort=-pcpu | head -3 | awk '{n=$2; if (n!="chrome" && n!="node" && n!="pnpm" && n!="MainThread") n="other"; printf "%s%s %s", (NR>1?"; ":""), $1, n}')
    echo "$(date +%T) $(cut -d' ' -f1-3 /proc/loadavg) $top"
    echo "$(date +%T) chrome=$(pgrep -c '^chrome$') avail_mb=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo) shm_kb=$(df --output=used /dev/shm | tail -1)" >> "$OUT/health.txt"
    sleep 30
  done
) >> "$OUT/load.txt" 2>/dev/null &
sampler=$!
python3 "$(dirname "$0")/clock-log.py" "$OUT/clock.txt" & clock=$!
trap 'kill "$sampler" "$clock" 2>/dev/null' EXIT
echo "$(date '+%F %T') step $step start, load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$OUT/progress.txt"
measure() { # <dist> <out.json> <site> <rounds>
  local log=${2%.json}.log code pid
  [ -e "$2.ok" ] && return 0
  node e2e/perf/measure.ts "$1" "$2" --site "$3" --runs "$4" > "$log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$(grep -c '^  failed' "$log")" -ge 3 ]; then kill "$pid"; echo "$(date +%T) $(basename "$2") stopped: 3 failed measurements" >> "$OUT/progress.txt"; fi
    sleep 15
  done
  wait "$pid"; code=$?
  echo "$(date +%T) $(basename "$2") exit=$code failed=$(grep -c '^  failed' "$log") load=$(cut -d' ' -f1-3 /proc/loadavg)" >> "$OUT/progress.txt"
  [ "$code" -eq 0 ] && touch "$2.ok"
  return "$code"
}
exec 9> "${BUILD_LOCK:?}"; flock 9
case $step in
  a|b|c) measure "$S/dist-react-noemoji" "$OUT/react-$REACT-$step.json" "React $REACT, no emoji" 5 \
      && measure "$S/dist-dioxus-noemoji" "$OUT/dioxus-$DIOXUS-$step.json" "Dioxus $DIOXUS, no emoji" 5 ;;
  shipped) measure "$S/dist-react-shipped" "$OUT/react-$REACT-shipped.json" "React $REACT, as shipped" 3 \
      && measure "$S/dist-dioxus" "$OUT/dioxus-$DIOXUS-shipped.json" "Dioxus $DIOXUS, as shipped" 3 ;;
esac
code=$?
echo "$(date '+%F %T') step $step end code=$code" >> "$OUT/progress.txt"
tail -4 "$OUT/progress.txt"
exit $code
