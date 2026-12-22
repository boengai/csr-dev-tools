#!/usr/bin/env bash
# Every 30 s: the load average, the memory available and the busiest processes. Stop it with a signal.
while true; do
  echo "$(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg) available $(free -m | awk '/Mem:/{print $7}') MB; top: $(ps -eo pcpu,comm --sort=-pcpu | sed -n 2,4p | tr '\n' ';')"
  sleep 30
done
