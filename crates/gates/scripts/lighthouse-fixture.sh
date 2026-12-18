#!/usr/bin/env bash
# Proves lighthouse.sh judges a build and tells its two failures apart (gates.md → "Lighthouse"),
# over a stand-in build that the real stamper wrote `_headers` for, with the one page `/`:
#   - a page that is accessible and has a title, a description and a language passes (exit 0);
#   - a page with none of that fails its assertions (exit 1, naming the accessibility and SEO
#     categories and "Assertion failed");
#   - a Chrome that is not there is a crash (exit 2, "Lighthouse did not run"), not a failed assertion.
# Usage: crates/gates/scripts/lighthouse-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
dist="$scratch/dist"
mkdir -p "$dist/assets"
touch "$dist/assets/app_bg-dxh0.wasm"
echo 'export const app = 1' >"$dist/assets/app-dxh0.js"
cat >"$dist/index.html" <<'PAGE'
<!DOCTYPE html>
<html><head><title>CSR Dev Tools</title><meta charset="UTF-8"></head><body><div id="root"></div></body></html>
PAGE
node "$root/scripts/dioxus/stamp.ts" "$dist" >/dev/null || exit 1

good_page() {
  cat >"$dist/index.html" <<'PAGE'
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Fixture</title>
<meta name="description" content="A page that passes the Lighthouse gate.">
</head>
<body><main><h1>Fixture</h1><p>Text on a plain background.</p></main></body>
</html>
PAGE
}
bad_page() {
  cat >"$dist/index.html" <<'PAGE'
<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"></head>
<body style="background:#fff">
<div style="color:#ccc">Text with too little contrast</div>
<img src="data:image/gif;base64,R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw==">
<button></button>
<a href="https://example.com/"></a>
<h3>A heading out of order</h3>
</body>
</html>
PAGE
}

missing=0
fail() {
  echo "::error::lighthouse.sh $1" >&2
  missing=1
}

# runs <what> <expected status> <output must hold>... : lighthouse.sh over the page now in $dist.
runs() {
  local what="$1" want="$2" output status expected
  shift 2
  # lhci colours its output; the escapes would split the names it must print.
  output=$(LIGHTHOUSE_PATHS=/ "$root/crates/gates/scripts/lighthouse.sh" "$dist" "$scratch/out" 2>&1)
  status=$?
  output=$(sed 's/\x1b\[[0-9;]*m//g' <<<"$output")
  # The failing runs print `::error::` lines, which the job would show as its own errors.
  echo "${output//::error::/error: }"
  [[ $status -eq $want ]] || fail "exited $status on $what, not $want"
  for expected in "$@"; do
    grep -qF -- "$expected" <<<"$output" || fail "did not print on $what: $expected"
  done
}

good_page
runs "an accessible page with a title and a description" 0 "All results processed!"
bad_page
runs "a page with none of that" 1 \
  "categories.accessibility failure" "categories.seo failure" "Assertion failed" "Lighthouse assertions failed on the desktop pages"
good_page
LIGHTHOUSE_CHROME="$scratch/no-chrome" runs "a Chrome that is not there" 2 "Lighthouse did not run"
exit $missing
