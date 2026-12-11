#!/usr/bin/env bash
# Proves which `_headers` serve-dioxus.mjs serves a build with (gates.md →
# "CSP"). Over a stand-in build that the real stamper stamped, it must send
# exactly the CSP that build's `_headers` holds. It must refuse to start on a
# `_headers` whose CSP is anything but the post-migration CSP plus the hash of
# the committed early-fetch script: that is how a build cannot loosen the policy
# the CSP run judges, or ship the static host another one. It sends that CSP on
# `/assets/*` too, worker folders included, since a worker takes its CSP from
# its own response (ADR-0040 §7), and puts the violation listener in front of
# each script a worker asks for, and of no other file. A missing file under
# `/assets/` gets the stamper's `assets/404.html` as a 404, and a missing path
# anywhere else still gets the app shell, as Cloudflare Pages does.
# Usage: crates/gates/scripts/serve-dioxus-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
server=""
trap '[[ -n "$server" ]] && kill "$server" 2>/dev/null; rm -rf "$scratch"' EXIT
dist="$scratch/dist"
mkdir -p "$dist/assets/worker-x-dxh0"
touch "$dist/assets/app_bg-dxh0.wasm"
echo 'export const entry = 1' >"$dist/assets/worker-x-dxh0/entry.js"
echo 'export const app = 1' >"$dist/assets/app-dxh0.js"
cat >"$dist/index.html" <<'PAGE'
<!DOCTYPE html>
<html><head><title>CSR Dev Tools</title><meta charset="UTF-8"></head><body><div id="root"></div></body></html>
PAGE
node "$root/scripts/dioxus/stamp.ts" "$dist" >/dev/null || exit 1
good=$(cat "$dist/_headers")

missing=0
fail() {
  echo "::error::serve-dioxus.mjs $1" >&2
  missing=1
}

serve="$root/crates/gates/scripts/serve-dioxus.mjs"
# Starts the server on any free port, and waits until it serves or exits. It
# leaves its output in $scratch/log; `port` is empty when it did not serve.
start() {
  node "$serve" "$dist" 0 "$root/docs/quality/post-migration-csp.txt" \
    >"$scratch/log" 2>&1 &
  server=$!
  port=""
  for _ in $(seq 100); do
    port=$(sed -n 's/^serving .* on \([0-9][0-9]*\) under .*/\1/p' "$scratch/log")
    [[ -n "$port" ]] && return
    kill -0 "$server" 2>/dev/null || return
    sleep 0.1
  done
}
stop() {
  kill "$server" 2>/dev/null
  wait "$server" 2>/dev/null
  server=""
}

# serves <what> <_headers>: it starts, and sends the CSP the stamper wrote.
serves() {
  printf '%s\n' "$2" >"$dist/_headers"
  start
  if [[ -z "$port" ]]; then
    fail "did not start $1: $(cat "$scratch/log")"
  else
    sent=$(curl -sI "http://127.0.0.1:$port/" | tr -d '\r' | sed -n 's/^Content-Security-Policy: //p')
    wrote=$(sed -n 's/^  Content-Security-Policy: //p' <<<"$good")
    [[ -n "$sent" && "$sent" == "$wrote" ]] || fail "$1 sent another CSP than the build wrote: $sent"
    grep -q "script-src [^;]*'sha256-" <<<"$sent" || fail "$1 sent no script hash: $sent"
    check_assets
  fi
  stop
}

# Over a running server: the CSP on /assets/*, and the worker listener where it belongs.
check_assets() {
  local url="http://127.0.0.1:$port" want path got
  want=$(sed -n 's/^  Content-Security-Policy: //p' <<<"$good")
  for path in /assets/app_bg-dxh0.wasm /assets/app-dxh0.js /assets/worker-x-dxh0/entry.js /__csp-fixture/violating-worker.js; do
    got=$(curl -sI "$url$path" | tr -d '\r' | sed -n 's/^Content-Security-Policy: //p')
    [[ "$got" == "$want" ]] || fail "sent another CSP on $path than the build wrote: $got"
  done
  listens() { curl -s "$@" | grep -q "new BroadcastChannel('__cspViolation')"; }
  listens -H 'Sec-Fetch-Dest: worker' "$url/assets/worker-x-dxh0/entry.js" || fail "gave a worker's script no violation listener"
  curl -s -H 'Sec-Fetch-Dest: worker' "$url/assets/worker-x-dxh0/entry.js" | grep -q 'export const entry = 1' ||
    fail "lost a worker script's own code behind the listener"
  listens "$url/assets/worker-x-dxh0/entry.js" && fail "gave a script no worker asked for a violation listener"
  listens -H 'Sec-Fetch-Dest: script' "$url/assets/app-dxh0.js" && fail "gave a page's script a violation listener"
  listens -H 'Sec-Fetch-Dest: worker' "$url/assets/app_bg-dxh0.wasm" && fail "gave a wasm file a violation listener"
  listens -H 'Sec-Fetch-Dest: worker' "$url/__csp-fixture/violating-worker.js" || fail "gave the violating worker no violation listener"
  curl -s "$url/__csp-fixture/violating-worker.js" | grep -q 'eval' || fail "did not serve the violating worker"
  check_missing "$url"
}

# Over a running server: a missing file under /assets/ is a 404 with the stamper's page, and still a
# 404 with the CSP; a missing path elsewhere is the app shell, 200.
check_missing() {
  local url="$1" want status path
  want=$(sed -n 's/^  Content-Security-Policy: //p' <<<"$good")
  for path in /assets/missing-abc123.js /assets/missing-abc123.wasm /assets/worker-x-dxh0/missing.js /assets/; do
    status=$(curl -s -o "$scratch/missing.body" -w '%{http_code}' "$url$path")
    [[ "$status" == 404 ]] || fail "answered a missing $path with $status, not 404"
    cmp -s "$scratch/missing.body" "$dist/assets/404.html" || fail "did not answer a missing $path with assets/404.html"
    [[ "$(curl -sI "$url$path" | tr -d '\r' | sed -n 's/^Content-Security-Policy: //p')" == "$want" ]] ||
      fail "sent no CSP with the 404 for $path"
  done
  for path in /no-such-page /tools/no-such-tool/ /assetsx/missing.js; do
    status=$(curl -s -o "$scratch/missing.body" -w '%{http_code}' "$url$path")
    [[ "$status" == 200 ]] || fail "answered a missing $path with $status, not the app shell"
    cmp -s "$scratch/missing.body" "$dist/index.html" || fail "did not answer a missing $path with the app shell"
  done
}

# refuses <what> [_headers]: without a second argument the build has no _headers.
refuses() {
  rm -f "$dist/_headers"
  [[ $# -gt 1 ]] && printf '%s\n' "$2" >"$dist/_headers"
  start
  if [[ -n "$port" ]]; then
    fail "served $1"
    stop
  else
    wait "$server" && fail "exited 0 on $1"
    server=""
    grep -q '_headers' "$scratch/log" || fail "refused $1 without naming _headers: $(cat "$scratch/log")"
  fi
}

hash="'sha256-"
other="'sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA='"
[[ "$good" == *"$hash"* ]] || fail "was given no hash by the stamper"

serves "the stamper's own _headers" "$good"
serves "_headers with a header besides the CSP" "$good"$'\n/assets/*\n  Cache-Control: public, max-age=31536000'

refuses "a build with no _headers"
refuses "a hash that is not the committed script's" "$(sed "s|'sha256-[^']*'|$other|" <<<"$good")"
refuses "a second hash" "${good/"$hash"/"$other $hash"}"
refuses "no hash" "$(sed "s| 'sha256-[^']*'||" <<<"$good")"
refuses "'unsafe-inline' in script-src" "${good/"script-src 'self'"/"script-src 'self' 'unsafe-inline'"}"
refuses "a second CSP for another path" "$good"$'\n/tools/*\n  Content-Security-Policy: default-src *'
refuses "the CSP detached from a path" "$good"$'\n/tools/*\n  ! content-security-policy'
refuses "the CSP under one path only" "$(sed 's|^/\*$|/tools/*|' <<<"$good")"
# The static host reads a line that is not indented as a path, so it would send no CSP.
refuses "the CSP line not indented" "$(sed 's/^  Content-Security-Policy:/Content-Security-Policy:/' <<<"$good")"

# A checkout whose script has CRLF line endings, stood in by a copy of the
# server and the script. A browser reads them as LF before it hashes the inline
# script, so the server must still want the hash of the LF text.
checkout="$scratch/crlf"
mkdir -p "$checkout/crates/gates/scripts" "$checkout/crates/gates/fixtures" "$checkout/scripts/dioxus"
cp "$serve" "$checkout/crates/gates/scripts/"
cp -R "$root/crates/gates/fixtures/csp" "$checkout/crates/gates/fixtures/"
awk '{ printf "%s\r\n", $0 }' "$root/scripts/dioxus/wasm-early-fetch.js" >"$checkout/scripts/dioxus/wasm-early-fetch.js"
serve="$checkout/crates/gates/scripts/serve-dioxus.mjs"
serves "a checkout with CRLF line endings" "$good"

[[ $missing -eq 0 ]] && echo "serve-dioxus fixture: only the post-migration CSP plus the committed script's hash is served."
exit $missing
