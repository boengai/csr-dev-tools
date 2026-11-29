#!/usr/bin/env bash
# Proves the bridge output check fires, through the real parser: check-bridges.sh
# must fail on crates/gates/fixtures/bridges and report each thing wrong in it,
# and nothing about the text and URLs that only look like loads. It must also
# fail on an output that does not parse, and on one that is not there.
# Usage: crates/gates/scripts/bridges-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
fixture=crates/gates/fixtures/bridges
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
missing=0

# expect_failure <outputs> <line it must print>...
expect_failure() {
  local outputs="$1" status expected
  shift
  output=$("$root/crates/gates/scripts/check-bridges.sh" "$fixture/shipped" "$fixture/js" "$outputs" 2>&1)
  status=$?
  echo "$output"
  if [[ $status -eq 0 ]]; then
    echo "::error::the bridge output check passed $outputs; it should fail it" >&2
    missing=1
  fi
  for expected in "$@"; do
    if ! grep -qF -- "$expected" <<<"$output"; then
      echo "::error::the bridge output check did not report: $expected" >&2
      missing=1
    fi
  done
}

expect_failure "$fixture/out" \
  'static import of `./static-import.js`' \
  're-exports from `./star-reexport.js`' \
  're-exports from `./named-reexport.js`' \
  'fixed string `./fixed-import.js`' \
  'fixed string `./templated-import.js`' \
  'new URL(…, import.meta.url) of `./meta-url.js`' \
  'new URL(…, import.meta.url) of `./global-meta-url.js`' \
  '1 computed import() (import(`./computed-${name}.js`))' \
  '[bridge-files] bridge-bad.worker.js: is declared' \
  '[bridge-files] undeclared-chunk.js: was emitted' \
  '[bridge-shipped] assets/bridge-clean-dxh03.js: does not hold the bytes' \
  '[bridge-shipped] assets/bridge-by-hand-dxh04.js: is named as a bridge' \
  '[bridge-source] src/bad.ts: imports `undeclared`' \
  '[bridge-source] src/bad.ts: imports `dev-only`' \
  '[bridge-source] src/bad.ts: imports `../../outside`' \
  '[bridge-source] src/bad.ts: imports `lazy-undeclared`'
for unwanted in in-a-string other-base.js '`type-only`' '`declared/sub`' '`vite`' '[bridge-output] bridge-clean'; do
  if grep -qF -- "$unwanted" <<<"$output"; then
    echo "::error::the bridge output check reported what it should pass: $unwanted" >&2
    missing=1
  fi
done

mkdir "$scratch/broken"
printf 'export const = ;\n' >"$scratch/broken/bridge-bad.js"
expect_failure "$scratch/broken" "bridge-bad.js does not parse"
expect_failure "$scratch/no-such-directory" "no-such-directory"

[[ $missing -eq 0 ]] && echo "bridge output fixtures: every rule fired, and nothing that only looks like a load."
exit $missing
