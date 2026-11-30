#!/usr/bin/env bash
# Proves which `_headers` serve-dioxus.mjs serves a build with (gates.md →
# "CSP"). Over a stand-in build that the real stamper stamped, it must send
# exactly the CSP that build's `_headers` holds. It must refuse to start on a
# `_headers` whose CSP is anything but the post-migration CSP plus the hash of
# the committed early-fetch script: that is how a build cannot loosen the policy
# the CSP run judges, or ship the static host another one.
# Usage: crates/gates/scripts/serve-dioxus-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
server=""
trap '[[ -n "$server" ]] && kill "$server" 2>/dev/null; rm -rf "$scratch"' EXIT
dist="$scratch/dist"
mkdir -p "$dist/assets"
touch "$dist/assets/app_bg-dxh0.wasm"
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
  fi
  stop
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
mkdir -p "$checkout/crates/gates/scripts" "$checkout/scripts/dioxus"
cp "$serve" "$checkout/crates/gates/scripts/"
awk '{ printf "%s\r\n", $0 }' "$root/scripts/dioxus/wasm-early-fetch.js" >"$checkout/scripts/dioxus/wasm-early-fetch.js"
serve="$checkout/crates/gates/scripts/serve-dioxus.mjs"
serves "a checkout with CRLF line endings" "$good"

[[ $missing -eq 0 ]] && echo "serve-dioxus fixture: only the post-migration CSP plus the committed script's hash is served."
exit $missing
