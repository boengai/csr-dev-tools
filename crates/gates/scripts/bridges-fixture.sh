#!/usr/bin/env bash
# Proves the bridge output check fires, through the real parser: check-bridges.sh
# must fail on crates/gates/fixtures/bridges and report each thing wrong in it,
# and nothing about the text and URLs that only look like loads. It must also
# fail on an output that does not parse, and on one that is not there. Last, it
# must pass on what the real build (crates/bridges/js/build.ts) writes for two
# bridges that each import a stylesheet.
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
  'new URL(…, import.meta.url) of `data:text/plain,rebased`' \
  '1 computed import() (import(`./computed-${name}.js`))' \
  '[bridge-files] bridge-bad.worker.js: is declared' \
  '[bridge-files] undeclared-chunk.js: was emitted' \
  '[bridge-shipped] assets/bridge-clean-dxh03.js: does not hold the bytes' \
  '[bridge-shipped] assets/bridge-by-hand-dxh04.js: is named as a bridge' \
  '[bridge-shipped] assets/bridge-linked-dxh05.js: is named as a bridge' \
  '[bridge-source] src/linked: is a symlink' \
  '[bridge-source] src/linked-file.ts: is a symlink' \
  '[bridge-source] src/bad.ts: imports `undeclared`' \
  '[bridge-source] src/bad.ts: imports `dev-only`' \
  '[bridge-source] src/bad.ts: imports `../../outside`' \
  '[bridge-source] src/bad.ts: imports `lazy-undeclared`' \
  '[bridge-source] src/bad.ts: bundles files by `import.meta.glob`' \
  '[bridge-source] src/bad.ts: bundles files by `(import . meta).glob`' \
  '[bridge-source] src/bad.ts: bundles files by `import.meta.globEager`' \
  "[bridge-source] src/bad.ts: bundles files by \`import.meta['glob']\`" \
  '[bridge-source] src/bad.ts: imports `../../outside-url.wasm`' \
  '[bridge-source] src/bad.ts: bundles files by `new URL(`../../url-template/${n}.js`, import.meta.url)`' \
  '[bridge-source] src/bad.ts: bundles files by `import(`../../import-template/${n}.js`)`' \
  "[bridge-source] src/bad.ts: bundles files by \`import(u ? '../../either.js' : v)\`" \
  "[bridge-source] src/bad.ts: bundles files by \`import('../../joined/' + 'x.js')\`" \
  "[bridge-source] src/bad.ts: bundles files by \`require('../../required.js')\`"
for unwanted in in-a-string other-base.js literal-base.js '`type-only`' '`declared/sub`' '`vite`' in-a-string/ 'src/clean.ts' '[bridge-output] bridge-clean'; do
  if grep -qF -- "$unwanted" <<<"$output"; then
    echo "::error::the bridge output check reported what it should pass: $unwanted" >&2
    missing=1
  fi
done

mkdir "$scratch/broken"
printf 'export const = ;\n' >"$scratch/broken/bridge-bad.js"
expect_failure "$scratch/broken" "bridge-bad.js does not parse"
expect_failure "$scratch/no-such-directory" "no-such-directory"

# Each bridge's stylesheet is named for its bridge. dx's part is stood in for:
# it ships each output unchanged under a hashed name.
styled="$fixture/styled"
mkdir -p "$scratch/dist/assets"
if ! (cd "$root" && node crates/bridges/js/build.ts "$styled" "$scratch/styled"); then
  echo "::error::the bridge build failed on $styled" >&2
  missing=1
else
  for file in "$scratch"/styled/*; do
    name=${file##*/}
    cp "$file" "$scratch/dist/assets/${name%.*}-dxh01.${name##*.}"
  done
  if ! "$root/crates/gates/scripts/check-bridges.sh" "$scratch/dist" "$styled" "$scratch/styled"; then
    echo "::error::the bridge output check failed what the bridge build wrote for $styled" >&2
    missing=1
  fi
fi

# The build empties its output directory, so it must refuse one that holds
# anything but bridge outputs. These are stand-ins: never name the real
# checkout here, which a build without the refusal would delete.
guard="$scratch/guard"
mkdir -p "$guard/checkout"
cp -R "$root/$styled" "$guard/checkout/js"
echo kept >"$guard/checkout/kept.txt"
ln -s "$guard/checkout/js" "$guard/linked"
# A directory in this checkout that does not exist, so that a build there
# could delete nothing.
inside="$root/crates/gates/no-bridge-outputs-here"

# expect_refusal <outputs> <what it is>
expect_refusal() {
  if output=$(cd "$root" && node crates/bridges/js/build.ts "$guard/checkout/js" "$1" 2>&1); then
    echo "::error::the bridge build wrote into $2; it should refuse it" >&2
    missing=1
  elif ! grep -qF -- 'will not empty' <<<"$output"; then
    echo "$output"
    echo "::error::the bridge build failed on $2 for some other reason" >&2
    missing=1
  fi
  if [[ ! -f "$guard/checkout/kept.txt" || ! -f "$guard/checkout/js/bridges.json" ]]; then
    echo "::error::the bridge build deleted files when given $2" >&2
    exit 1
  fi
}

expect_refusal "$guard/checkout/js" "the bridges package"
expect_refusal "$guard/linked" "a link to the bridges package"
expect_refusal "$guard/checkout" "a directory that holds the bridges package"
expect_refusal "$guard/checkout/js/out" "a directory inside the bridges package"
mkdir "$guard/other"
echo kept >"$guard/other/kept.txt"
expect_refusal "$guard/other" "a directory holding other files"
if [[ ! -f "$guard/other/kept.txt" ]]; then
  echo "::error::the bridge build deleted a directory holding other files" >&2
  missing=1
fi
expect_refusal "$inside" "a directory of the checkout"
if [[ -e "$inside" ]]; then
  echo "::error::the bridge build wrote $inside" >&2
  rm -rf "$inside"
  missing=1
fi
# Its own earlier outputs are what it may empty.
if ! (cd "$root" && node crates/bridges/js/build.ts "$styled" "$scratch/styled"); then
  echo "::error::the bridge build refused to rebuild over its own outputs" >&2
  missing=1
fi

[[ $missing -eq 0 ]] && echo "bridge output fixtures: every rule fired, and nothing that only looks like a load."
exit $missing
