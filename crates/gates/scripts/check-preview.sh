#!/usr/bin/env bash
# What the deployed `develop` preview sends, read from a response and judged
# against the build that was deployed (docs/quality/gates.md → "Preview deploy",
# #971). The local servers model Cloudflare Pages; only the host can say what
# Pages does, so this is the one check that sees it:
#   1. the home page sends the CSP and the three headers beside it exactly as
#      `<dist>/_headers` holds them;
#   2. a hashed file under /assets/ answers `immutable`;
#   3. a missing .js and a missing .wasm under /assets/ answer 404 and are not
#      cacheable (no `immutable`, no `max-age` above zero, no `s-maxage`), since
#      a browser keeps a cacheable answer and would not ask again when the file
#      comes back;
#   4. a mistyped page URL, at the top and under /tools/, still answers 200 with
#      the home page, the app shell.
# A request that fails or is cut short counts as status 000, so it fails the
# check it belongs to. The deployment is new, so a check that fails is tried
# again, for CHECK_PREVIEW_SECONDS (300) in all, ten seconds apart. What the
# host sent for each case in the last try, the answers that set the verdict, is
# printed either way, as the record.
# Usage: crates/gates/scripts/check-preview.sh <dist-dioxus> <base-url>
set -uo pipefail

dist="${1:-}"
base="${2:-}"
if [[ -z "$dist" || -z "$base" || ! -f "$dist/_headers" ]]; then
  echo "usage: check-preview.sh <dist-dioxus> <base-url>  (the build must hold _headers)" >&2
  exit 2
fi
base="${base%/}"
if [[ ! "$base" =~ ^https://[a-z0-9.-]+$ ]]; then
  echo "::error::not a deployment URL: '$base'" >&2
  exit 2
fi
budget="${CHECK_PREVIEW_SECONDS:-300}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# The headers the build sends on every path: its `/*` rule's, which the stamper writes indented.
NAMES=(Content-Security-Policy X-Content-Type-Options Referrer-Policy Permissions-Policy)
IMMUTABLE='public, max-age=31536000, immutable'
SHOWN='^(HTTP/|content-security-policy|x-content-type-options|referrer-policy|permissions-policy|cache-control|content-type|x-robots-tag):'

# fetch <name> <path>: the status, with the headers and body kept as <name>.h and <name>.b.
# A request that fails, or whose body is cut short, is 000.
fetch() {
  local status
  rm -f "$tmp/$1.h" "$tmp/$1.b"
  status=$(curl -sS --max-time 20 -D "$tmp/$1.h" -o "$tmp/$1.b" -w '%{http_code}' "$base$2" 2>/dev/null) || status=000
  echo "$status"
}
# header <name> <header>: every value the response sent for it, one per line.
header() { tr -d '\r' <"$tmp/$1.h" | sed -n "s/^$2:[[:space:]]*//Ip"; }
# record <name> <path> <status>: the answer, as it will be printed.
record() {
  {
    echo "--- GET $2 -> $3"
    tr -d '\r' <"$tmp/$1.h" 2>/dev/null | grep -Ei "$SHOWN"
  } >>"$tmp/record"
}

problems=()
fail() { problems+=("$1"); }

# an_asset: one hashed file of the build, as its URL path.
an_asset() {
  local file
  file=$(cd "$dist" && find assets -maxdepth 1 -type f -name 'app-dxh*.js' | sort | head -n 1)
  [[ -n "$file" ]] && echo "/$file"
}

attempt() {
  problems=()
  : >"$tmp/record"
  local suffix="$$-$RANDOM" status path name expected actual asset

  status=$(fetch home /)
  record home / "$status"
  [[ "$status" == 200 ]] || fail "/ answered $status, not 200"
  for name in "${NAMES[@]}"; do
    expected=$(sed -n "s/^[[:space:]][[:space:]]*$name:[[:space:]]*//Ip" "$dist/_headers")
    actual=$(header home "$name")
    if [[ -z "$expected" || $(wc -l <<<"$expected") -ne 1 ]]; then
      fail "$dist/_headers does not hold exactly one $name"
    elif [[ "$actual" != "$expected" ]]; then
      fail "/ sends $name: '${actual:-<none>}', the build's _headers holds '$expected'"
    fi
  done

  asset=$(an_asset)
  if [[ -z "$asset" ]]; then
    fail "the build holds no assets/app-dxh*.js to ask for"
  else
    status=$(fetch asset "$asset")
    record asset "$asset" "$status"
    [[ "$status" == 200 ]] || fail "$asset answered $status, not 200"
    [[ "$(header asset Cache-Control)" == "$IMMUTABLE" ]] ||
      fail "$asset sends Cache-Control '$(header asset Cache-Control)', not '$IMMUTABLE'"
  fi

  for path in "/assets/missing-$suffix.js" "/assets/missing-$suffix.wasm"; do
    status=$(fetch missing "$path")
    record missing "$path" "$status"
    [[ "$status" == 404 ]] || fail "$path answered $status, not 404"
    if header missing Cache-Control | grep -Eqi 'immutable|max-age=[1-9]|s-maxage'; then
      fail "$path sends Cache-Control '$(header missing Cache-Control)': a 404 must not be cacheable"
    fi
  done

  for path in "/no-such-page-$suffix" "/tools/no-such-tool-$suffix/"; do
    status=$(fetch mistyped "$path")
    record mistyped "$path" "$status"
    [[ "$status" == 200 ]] || fail "$path answered $status, not 200 with the home page"
    cmp -s "$tmp/mistyped.b" "$tmp/home.b" || fail "$path did not answer with the home page's bytes"
  done
}

while :; do
  attempt
  if [[ ${#problems[@]} -eq 0 ]]; then
    cat "$tmp/record"
    echo "$base sends the build's CSP and headers, serves a hashed file as immutable, answers a missing asset with a 404 that is not cacheable, and a mistyped page with the home page"
    exit 0
  fi
  ((SECONDS < budget)) || break
  sleep 10
done
cat "$tmp/record"
for problem in "${problems[@]}"; do echo "::error::$problem"; done
exit 1
