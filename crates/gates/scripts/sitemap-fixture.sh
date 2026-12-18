#!/usr/bin/env bash
# Proves the sitemap check fires (docs/quality/gates.md → "Head-stamped pages" →
# "The sitemap"): scripts/dioxus/check-sitemap.ts must pass a stand-in build that
# the real stamper wrote, and fail it, naming the problem, with a Tool dropped from
# the sitemap, a URL that is no page's canonical, a URL listed twice, a robots.txt
# that does not point at the sitemap, and no sitemap at all.
# Usage: crates/gates/scripts/sitemap-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
missing=0

# The build: dx's page stand-in, stamped over every Tool of the checkout, as `stamp.ts` does.
cat >"$scratch/build.mjs" <<'JS'
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [root, dist] = process.argv.slice(2)
const load = (name) => import(pathToFileURL(join(root, 'scripts/dioxus', name)).href)
const { DX_MAKE_LOAD } = await load('dx-make-load.fixture.ts')
const { portedKeys, stampBuild } = await load('stamp-build.ts')
mkdirSync(join(dist, 'assets'), { recursive: true })
writeFileSync(
  join(dist, 'index.html'),
  '<!DOCTYPE html><html><head><title>x</title><meta charset="UTF-8"><link rel="preload" as="script" href="/./assets/app-dxh2.js" crossorigin></head><body><div id="root"></div><script type="module" async src="/./assets/app-dxh2.js"></script></body></html>',
)
writeFileSync(join(dist, 'assets/app_bg-dxhaaaa.wasm'), 'xxxxxxxx')
writeFileSync(join(dist, 'assets/chunk_0_split-dxhbbbb.wasm'), 'xxxxxxxx')
writeFileSync(join(dist, 'assets/app-dxh2.js'), DX_MAKE_LOAD)
writeFileSync(join(dist, 'robots.txt'), 'User-agent: *\nAllow: /\n\nSitemap: https://csr-dev-tools.pages.dev/sitemap.xml\n')
stampBuild(dist, portedKeys(root))
JS

# fresh: a new copy of the build, in $dist.
fresh() {
  dist="$scratch/dist"
  rm -rf "$dist"
  node "$scratch/build.mjs" "$root" "$dist" || { echo "::error::the stand-in build failed" >&2; exit 1; }
}

# expect <status> <line it must print>: the check over $dist.
expect() {
  local want="$1" line="$2" output status
  output=$(node "$root/scripts/dioxus/check-sitemap.ts" "$dist" 2>&1)
  status=$?
  echo "$output"
  if [[ $want == pass && $status -ne 0 ]] || [[ $want == fail && $status -eq 0 ]]; then
    echo "::error::the sitemap check did not $want: $line" >&2
    missing=1
  elif ! grep -qF -- "$line" <<<"$output"; then
    echo "::error::the sitemap check did not print: $line" >&2
    missing=1
  fi
}

# The line numbers of the <loc> lines: an entry is the line before it, it and the line after.
loc_line() { grep -n '<loc>' "$dist/sitemap.xml" | sed -n "$1p" | cut -d: -f1; }
tool_url() { sed -n "$(loc_line 2)p" "$dist/sitemap.xml" | sed 's/.*<loc>//; s/<\/loc>.*//'; }

fresh
expect pass "lists each page's canonical and each registry route"

fresh
url=$(tool_url)
n=$(loc_line 2)
sed -i "$((n - 1)),$((n + 1))d" "$dist/sitemap.xml"
expect fail "$url is a page canonical, but not in sitemap.xml"
expect fail "$url is a registry route, but not in sitemap.xml"

fresh
stray="https://csr-dev-tools.pages.dev/tools/no-such-tool/"
sed -i "s#</urlset>#  <url>\n    <loc>$stray</loc>\n  </url>\n</urlset>#" "$dist/sitemap.xml"
expect fail "$stray is in sitemap.xml, but not the canonical of a page"

fresh
n=$(loc_line 1)
home=$(sed -n "$((n - 1)),$((n + 1))p" "$dist/sitemap.xml")
sed -i "$((n + 1))r /dev/stdin" "$dist/sitemap.xml" <<<"$home"
expect fail "is listed twice"

fresh
grep -v '^Sitemap:' "$dist/robots.txt" >"$scratch/robots.txt"
mv "$scratch/robots.txt" "$dist/robots.txt"
expect fail 'robots.txt has no "Sitemap: https://csr-dev-tools.pages.dev/sitemap.xml" line'

fresh
rm "$dist/sitemap.xml"
expect fail 'sitemap.xml does not exist'

exit "$missing"
