#!/usr/bin/env bash
# Proves measure-bytes.mjs counts the modules a stamped Tool page fetches early
# (gates.md → "Byte ceilings"). No tag it otherwise reads names them: only
# `<meta name="wasm-early-fetch">` does. The page is written by the stamper's
# own function, so the two cannot drift apart.
# Usage: crates/gates/scripts/measure-bytes-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
dist="$scratch/dist"
mkdir -p "$dist/assets" "$dist/tools/early"
for file in app_bg-dxh0a.wasm module_0_EarlyEntry-dxh0b.wasm described-dxh0c.wasm commented-dxh0d.wasm; do
  echo "$file" >"$dist/assets/$file"
done

cat >"$scratch/stamp.mjs" <<'STAMP'
import { writeFileSync } from 'node:fs'
const { withEarlyFetch } = await import(`${process.argv[2]}/scripts/dioxus/early-fetch.ts`)
const page = '<head><meta charset="UTF-8">' +
  '<meta name="description" content="/assets/described-dxh0c.wasm">' +
  '<!-- <meta name="wasm-early-fetch" content="/assets/commented-dxh0d.wasm"> --></head>'
// The last module is one the build does not hold: it must be reported, not dropped.
const modules = ['/assets/app_bg-dxh0a.wasm', '/assets/module_0_EarlyEntry-dxh0b.wasm', '/assets/module_1_GoneEntry-dxh0e.wasm']
writeFileSync(process.argv[3], withEarlyFetch(page, modules))
STAMP
node "$scratch/stamp.mjs" "$root" "$dist/tools/early/index.html" || exit 1
echo '<head></head>' >"$dist/index.html"

node "$root/crates/gates/scripts/measure-bytes.mjs" "$dist" >"$scratch/bytes.json" || exit 1
got=$(jq -r '.pages["/tools/early"] | sort | .[]' "$scratch/bytes.json")
want=$(printf '%s\n' assets/app_bg-dxh0a.wasm assets/module_0_EarlyEntry-dxh0b.wasm \
  assets/module_1_GoneEntry-dxh0e.wasm tools/early/index.html)
if [[ "$got" != "$want" ]]; then
  echo "::error::measure-bytes.mjs counted for a stamped page: ${got//$'\n'/ }" >&2
  exit 1
fi
echo "measure-bytes fixture: a stamped page counts the modules it fetches early."
