#!/usr/bin/env bash
# Lighthouse over a Dioxus build (docs/quality/gates.md → "Lighthouse"): serves <dist> under the
# production CSP with serve-dioxus.mjs, as the CSP run does, collects the reports of
# crates/gates/lighthouse/lighthouserc.cjs for the desktop and the mobile pages, and asserts them.
# A report is at <out>/<desktop|mobile>/.lighthouseci/lhr-*.{html,json}.
#
# Two failures, told apart in the log and by the exit status:
#   1  an assertion failed: a page scored below its threshold (`lhci assert`), or no report was left to judge
#   2  Lighthouse did not run: the server, Chrome or Lighthouse itself broke (`lhci collect`, which
#      already tries each page three times), or the setup before it
# Both fail the job. A crash stops no other run: every collect and every assert still runs, so
# one failure does not hide another, and the exit status is the highest one.
# Chrome is Playwright's, which the CSP run has installed (LIGHTHOUSE_CHROME names another).
# Usage: crates/gates/scripts/lighthouse.sh <dist-dioxus> <out-dir>
set -uo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: lighthouse.sh <dist-dioxus> <out-dir>" >&2
  exit 2
fi
root="$(git rev-parse --show-toplevel)"
dist="$(cd "$1" && pwd)"
mkdir -p "$2"
out="$(cd "$2" && pwd)"
project="$root/crates/gates/lighthouse"
scratch=$(mktemp -d)
server=""
trap '[[ -n "$server" ]] && kill "$server" 2>/dev/null; rm -rf "$scratch"' EXIT

crash() {
  echo "::error::Lighthouse did not run: $1 (a crash, not a failed assertion)" >&2
  exit 2
}

# Lighthouse CI, from the lockfile of its own directory (it is no member of the pnpm workspace).
(cd "$project" && pnpm install --frozen-lockfile --ignore-workspace) || crash "its packages did not install"
lhci="$project/node_modules/.bin/lhci"
[[ -x "$lhci" ]] || crash "$lhci is missing"

chrome="${LIGHTHOUSE_CHROME:-}"
if [[ -z "$chrome" ]]; then
  chrome=$(cd "$root" && pnpm exec node --input-type=module -e \
    "import { chromium } from '@playwright/test'; process.stdout.write(chromium.executablePath())") ||
    crash "Playwright did not name its Chromium"
fi
[[ -x "$chrome" ]] || crash "no Chrome at $chrome: run 'pnpm exec playwright install chromium'"

node "$root/crates/gates/scripts/serve-dioxus.mjs" "$dist" 0 "$root/docs/quality/post-migration-csp.txt" \
  >"$scratch/server.log" 2>&1 &
server=$!
port=""
for _ in $(seq 100); do
  port=$(sed -n 's/^serving .* on \([0-9][0-9]*\) under .*/\1/p' "$scratch/server.log")
  [[ -n "$port" ]] && break
  kill -0 "$server" 2>/dev/null || break
  sleep 0.1
done
if [[ -z "$port" ]]; then
  cat "$scratch/server.log" >&2
  server=""
  crash "serve-dioxus.mjs did not start"
fi
echo "Serving $dist on port $port under the production CSP"

status=0
note() { [[ $1 -le $status ]] || status=$1; }
export CHROME_PATH="$chrome" LIGHTHOUSE_ORIGIN="http://127.0.0.1:$port"
config="$project/lighthouserc.cjs"
collected=()
for form_factor in desktop mobile; do
  mkdir -p "$out/$form_factor"
  echo "::group::Lighthouse $form_factor: collect"
  if (cd "$out/$form_factor" && LIGHTHOUSE_FORM_FACTOR="$form_factor" "$lhci" collect --config="$config"); then
    collected+=("$form_factor")
  else
    echo "::error::Lighthouse did not run on the $form_factor pages: lhci collect failed (a crash, not a failed assertion)" >&2
    note 2
  fi
  echo "::endgroup::"
done

for form_factor in "${collected[@]}"; do
  echo "::group::Lighthouse $form_factor: assert"
  if ! compgen -G "$out/$form_factor/.lighthouseci/lhr-*.json" >/dev/null; then
    echo "::error::Lighthouse left no report for the $form_factor pages to judge" >&2
    note 1
  elif ! (cd "$out/$form_factor" && LIGHTHOUSE_FORM_FACTOR="$form_factor" "$lhci" assert --config="$config"); then
    echo "::error::Lighthouse assertions failed on the $form_factor pages: a score is below its threshold (see the audits above)" >&2
    note 1
  fi
  echo "::endgroup::"
done

summary=$(node "$project/summary.mjs" "$out") || summary="(no summary: summary.mjs failed)"
echo "$summary"
if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
  printf '### Lighthouse\n\n%s\n' "$summary" >>"$GITHUB_STEP_SUMMARY"
fi
exit "$status"
