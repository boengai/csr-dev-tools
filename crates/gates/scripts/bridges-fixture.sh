#!/usr/bin/env bash
# Proves the bridge output check fires, through the real parser: check-bridges.sh
# must fail on crates/gates/fixtures/bridges and report each thing wrong in it,
# and nothing about the text and URLs that only look like loads. It must also
# fail on an output that does not parse, and on one that is not there. It must
# pass on what the real build (crates/bridges/js/build.ts) writes for two
# bridges that each import a stylesheet. For bridges that bundle packages, it
# must pass what the build writes, a licences file beside each module that names
# it, and fail it without the banner, without a package's section, or without
# the file. Code that a package holds from elsewhere, named by its legal comment
# (one that opens with `!`, or holds `@license` or `@preserve`), must have its
# own section, from the bridges package's embedded-licences.json.
# Usage: crates/gates/scripts/bridges-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
fixture=crates/gates/fixtures/bridges
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
missing=0

# expect_failure <dist> <bridges-package> <outputs> <line it must print>...
# $WORKERS, when set, is the workers directory the check reads.
expect_failure() {
  local dist="$1" package="$2" outputs="$3" status expected
  shift 3
  output=$("$root/crates/gates/scripts/check-bridges.sh" "$dist" "$package" "$outputs" ${WORKERS:+"$WORKERS"} 2>&1)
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

expect_failure "$fixture/shipped" "$fixture/js" "$fixture/out" \
  'static import of `./static-import.js`' \
  're-exports from `./star-reexport.js`' \
  're-exports from `./named-reexport.js`' \
  'fixed string `./fixed-import.js`' \
  'fixed string `./templated-import.js`' \
  'new URL(…, import.meta.url) of `./meta-url.js`' \
  'new URL(…, import.meta.url) of `./global-meta-url.js`' \
  'new URL(…, import.meta.url) of `data:text/plain,rebased`' \
  '1 computed import() (import(`./computed-${name}.js`))' \
  '[bridge-output] bridge-bad.decoder.mjs: 1 computed import() (import(`${base}decoder.js`))' \
  '[bridge-files] bridge-bad.worker.js: is declared' \
  '[bridge-files] undeclared-chunk.js: was emitted' \
  '[bridge-shipped] assets/bridge-clean-dxh03.js: does not hold the bytes' \
  '[bridge-licence] bridge-bad.js: bundles `declared`, which has no licence or notice text' \
  '[bridge-licence] bridge-bad.js: has no banner naming its licences file' \
  '[bridge-licence] bridge-bad.LICENSES.txt: was not emitted' \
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
for unwanted in in-a-string other-base.js literal-base.js '`type-only`' '`declared/sub`' '`vite`' in-a-string/ 'src/clean.ts' 'src/augment.d.ts' '[bridge-output] bridge-clean'; do
  if grep -qF -- "$unwanted" <<<"$output"; then
    echo "::error::the bridge output check reported what it should pass: $unwanted" >&2
    missing=1
  fi
done

mkdir "$scratch/broken"
printf 'export const = ;\n' >"$scratch/broken/bridge-bad.js"
expect_failure "$fixture/shipped" "$fixture/js" "$scratch/broken" "bridge-bad.js does not parse"
expect_failure "$fixture/shipped" "$fixture/js" "$scratch/no-such-directory" "no-such-directory"

# ship <outputs> <dist>: dx's part, and build-dioxus.sh's move, stood in for. It
# ships each output unchanged under a hashed name, but a licences file under its
# own name, in licenses/ (assets/ is cached as immutable).
ship() {
  local file name
  rm -rf "$2"
  mkdir -p "$2/assets" "$2/licenses"
  for file in "$1"/*; do
    name=${file##*/}
    if [[ "$name" == *.LICENSES.txt ]]; then
      cp "$file" "$2/licenses/$name"
    else
      cp "$file" "$2/assets/${name%.*}-dxh01.${name##*.}"
    fi
  done
}

# expect_absent <line it must not print>...: over the last expected failure.
expect_absent() {
  local unwanted
  for unwanted in "$@"; do
    if grep -qF -- "$unwanted" <<<"$output"; then
      echo "::error::the bridge output check reported what it should pass: $unwanted" >&2
      missing=1
    fi
  done
}

# build_and_pass <bridges-package> <outputs>: the real build, then the check
# over what it wrote.
build_and_pass() {
  if ! (cd "$root" && node crates/bridges/js/build.ts "$1" "$2"); then
    echo "::error::the bridge build failed on $1" >&2
    missing=1
    return 1
  fi
  ship "$2" "$scratch/dist"
  if ! "$root/crates/gates/scripts/check-bridges.sh" "$scratch/dist" "$1" "$2"; then
    echo "::error::the bridge output check failed what the bridge build wrote for $1" >&2
    missing=1
    return 1
  fi
}

# expect_build_failure <line it must print>: the real build over $licensed.
expect_build_failure() {
  if output=$(cd "$root" && node crates/bridges/js/build.ts "$licensed" "$scratch/unlicensed" 2>&1); then
    echo "::error::the bridge build passed; it should fail with: $1" >&2
    missing=1
  elif ! grep -qF -- "$1" <<<"$output"; then
    echo "$output"
    echo "::error::the bridge build failed for some other reason than: $1" >&2
    missing=1
  fi
}

# Each bridge's stylesheet is named for its bridge.
styled="$fixture/styled"
build_and_pass "$styled" "$scratch/styled"

# Notices. The stand-in packages are installed into a copy of their bridges
# package, since a node_modules is not committed.
licensed="$scratch/licensed"
cp -R "$root/$fixture/licensed" "$licensed"
mv "$licensed/packages" "$licensed/node_modules"
notes="$scratch/notes/bridge-notes.js"
licences="$scratch/notes/bridge-notes.LICENSES.txt"
# `licensed-dep@2.0.0` and so on: what the check asks for.
asked_for=(licensed@1.2.3 licensed-dep@2.0.0 licensed-peer@3.0.0 licensed-unloaded@5.0.0 licensed-unloaded-peer@6.0.0)

# expect_in <file> <line it must hold>...
expect_in() {
  local file="$1" expected
  shift
  for expected in "$@"; do
    if ! grep -qF -- "$expected" "$file"; then
      echo "::error::the bridge build did not write into ${file##*/}: $expected" >&2
      missing=1
    fi
  done
}

if build_and_pass "$licensed" "$scratch/notes"; then
  # `licensed-optional` is an optional dependency that is loaded, so the build
  # lists it; the check does not ask for it. No module loads `licensed-unloaded`
  # or its peer, so only following each package.json finds them.
  expect_in "$licences" "${asked_for[@]}" 'licensed-optional@4.0.0' \
    'Licence: (MIT OR Apache-2.0)' 'Licence: ISC' 'Licence: 0BSD' 'Licence: BSD-3-Clause' \
    'Fixture NOTICE of `licensed`.' 'src/*/ and */ again.' \
    'A line of its own above, like the one that heads a section.' \
    'embedded-helper (inside a bundled package)' 'The stand-in permission notice of the embedded helper.' \
    'embedded-tagged (inside a bundled package)' 'The stand-in permission notice of the tagged helper.'
  # `licensed-peer`'s header opens with no name, and `licensed-dep`'s
  # `Copyright (c) 2016 Jed Watson` with a year and a holder, so neither asks
  # for a section. `licensed-optional`'s names itself, which its own section
  # covers. `embedded-tagged`'s has `@license` and no `!`, and is kept too.
  expect_in "$notes" "@license licensed's own header" '/*! embedded-helper -- Copyright (c) Helper Authors' \
    "/*! @license (c) the peer's authors */" '/*! Copyright (c) 2016 Jed Watson.' \
    '/*! @license licensed-optional 4.0.0' '@license embedded-tagged -- (c) Tagged Authors'
  if grep -qF -- 'Copyright (inside a bundled package)' "$licences"; then
    echo "::error::the bridge build took a copyright line for the name of the code" >&2
    missing=1
  fi
  # `licensed-dep`'s standalone `SPDX-License-Identifier` header is kept, as a legal
  # comment, and names no code: it asks for no section, in the build or in the check.
  expect_in "$notes" '/*! SPDX-License-Identifier: MIT */'
  if grep -qF -- 'SPDX-License-Identifier (inside a bundled package)' "$licences"; then
    echo "::error::the bridge build took an SPDX tag for the name of the code" >&2
    missing=1
  fi
  # The module names the file and holds none of its texts.
  if [[ "$(head -n 1 "$notes")" != '/*! Licences: /licenses/bridge-notes.LICENSES.txt */' ]]; then
    echo "::error::bridge-notes.js does not start with its banner" >&2
    missing=1
  fi
  if grep -qF -- 'Fixture ' "$notes"; then
    echo "::error::the bridge build wrote a licence text into bridge-notes.js" >&2
    missing=1
  fi
  # `licensed-types` is an optional dependency that nothing loads, with no licence
  # file, as a package for another platform may be. Neither side may ask for it.
  if grep -qF -- 'licensed-types' "$notes" "$licences"; then
    echo "::error::the bridge build listed an optional dependency it did not load" >&2
    missing=1
  fi
  if grep -qF -- '/*!' "$scratch/notes/bridge-plain.js" || [[ -e "$scratch/notes/bridge-plain.LICENSES.txt" ]]; then
    echo "::error::bridge-plain.js bundles no package, and was given a banner or a licences file" >&2
    missing=1
  fi
  # A second build empties what the first wrote, the licences file included.
  build_and_pass "$licensed" "$scratch/notes"
  cp "$notes" "$scratch/notes.js"
  cp "$licences" "$scratch/notes.LICENSES.txt"

  # The module without its banner. It ships as it is, so only that is wrong.
  sed '1d' "$scratch/notes.js" >"$notes"
  ship "$scratch/notes" "$scratch/dist"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.js: has no banner naming its licences file'
  expect_absent 'does not cover' 'bridge-plain' '[bridge-shipped]'
  cp "$scratch/notes.js" "$notes"

  # A licences file with no section: each package the check asks for is
  # reported, and `licensed-optional`, whose own header is in the module, and
  # no other.
  sed -n '1p' "$scratch/notes.LICENSES.txt" >"$licences"
  ship "$scratch/notes" "$scratch/dist"
  uncovered=()
  for package in "${asked_for[@]}" licensed-optional@4.0.0 embedded-helper embedded-tagged; do
    uncovered+=("[bridge-licence] bridge-notes.LICENSES.txt: does not cover \`$package\`")
  done
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" "${uncovered[@]}"
  expect_absent 'bridge-plain' 'licensed-absent' 'licensed-decoy' 'licensed-types' 'Copyright' \
    'has no banner' '[bridge-shipped]'
  cp "$scratch/notes.LICENSES.txt" "$licences"

  # Without the section of the code that `licensed-dep` holds from elsewhere.
  perl -0pe 's/\n=+\nembedded-helper \(inside a bundled package\)\n.*?(?=\n=+\n[^\n]+\nLicence: )//s' \
    "$scratch/notes.LICENSES.txt" >"$licences"
  ship "$scratch/notes" "$scratch/dist"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.LICENSES.txt: does not cover `embedded-helper`'
  expect_absent "does not cover \`licensed" 'has no banner' '[bridge-shipped]'
  cp "$scratch/notes.LICENSES.txt" "$licences"

  # Nor without that of the code whose comment has `@license` and no `!`.
  perl -0pe 's/\n=+\nembedded-tagged \(inside a bundled package\)\n.*?(?=\n=+\n[^\n]+\nLicence: )//s' \
    "$scratch/notes.LICENSES.txt" >"$licences"
  ship "$scratch/notes" "$scratch/dist"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.LICENSES.txt: does not cover `embedded-tagged`'
  expect_absent "does not cover \`licensed" 'embedded-helper' 'has no banner' '[bridge-shipped]'
  cp "$scratch/notes.LICENSES.txt" "$licences"

  # Without its entry in the table, no notice is known for it: the check and
  # the build both fail.
  mv "$licensed/embedded-licences.json" "$scratch/embedded-licences.json"
  ship "$scratch/notes" "$scratch/dist"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.js: holds a legal comment for `embedded-helper`, which is no package it bundles'
  expect_build_failure 'a legal comment names embedded-helper, which is no bundled package'
  mv "$scratch/embedded-licences.json" "$licensed/embedded-licences.json"

  # Beside the module, but not in the Dioxus build.
  ship "$scratch/notes" "$scratch/dist"
  rm "$scratch/dist/licenses/bridge-notes.LICENSES.txt"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-shipped] bridge-notes.LICENSES.txt: is not in the Dioxus build' \
    '[bridge-shipped] bridge-notes.js: its banner names `/licenses/bridge-notes.LICENSES.txt`, which the build does not ship'
  expect_absent '[bridge-licence]'

  # Vite takes a directory import to its package.json's `main` over an index
  # file. The reader does not resolve one, so it reports the import.
  cp "$licensed/src/plain.ts" "$scratch/plain.ts"
  mkdir "$licensed/src/nested"
  echo '{ "main": "./real.js" }' >"$licensed/src/nested/package.json"
  echo "export const nested = 'main'" >"$licensed/src/nested/real.js"
  echo "export const nested = 'index'" >"$licensed/src/nested/index.js"
  echo "export { nested } from './nested'" >>"$licensed/src/plain.ts"
  ship "$scratch/notes" "$scratch/dist"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-plain.js: bundles `./nested`, which has no licence or notice text'
  cp "$scratch/plain.ts" "$licensed/src/plain.ts"
  rm -r "$licensed/src/nested"

  # The reader alone, over the outputs already built. `?url&no-inline` emits the
  # file beside the module, so a build would fail on that, and the reader must
  # not follow it either.
  echo "export { default as emitted } from './sample.js?url&no-inline'" >>"$licensed/src/plain.ts"
  ship "$scratch/notes" "$scratch/dist"
  if ! "$root/crates/gates/scripts/check-bridges.sh" "$scratch/dist" "$licensed" "$scratch/notes"; then
    echo "::error::the bridge output check followed the imports of a ?url&no-inline file" >&2
    missing=1
  fi
  cp "$scratch/plain.ts" "$licensed/src/plain.ts"
  # Vite 8 bundles the file as a module, its imports and all, when the query has
  # no bare `raw` or `url`, and as a worker, its imports and all, when it has a
  # `worker` or `sharedworker` too, which Vite reads first.
  for query in inline no-inline url=1 urlx worker 'worker&url' 'url&worker' 'raw&sharedworker'; do
    echo "export { word as followed } from './sample.js?$query'" >>"$licensed/src/plain.ts"
    expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
      '[bridge-licence] bridge-plain.js: bundles `licensed-decoy`, which has no licence or notice text'
    cp "$scratch/plain.ts" "$licensed/src/plain.ts"
  done

  # A package that names no licence cannot be listed under one.
  ship "$scratch/notes" "$scratch/dist"
  cp "$licensed/node_modules/licensed-peer/package.json" "$scratch/peer.json"
  sed 's/, "license": "ISC"//' "$scratch/peer.json" >"$licensed/node_modules/licensed-peer/package.json"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.js: bundles `licensed-peer@3.0.0`, whose package.json names no `license`'
  expect_build_failure 'licensed-peer@3.0.0 names no license in its package.json'
  cp "$scratch/peer.json" "$licensed/node_modules/licensed-peer/package.json"

  # A package with no licence file has no notice to carry.
  rm "$licensed/node_modules/licensed-dep/LICENSE.md"
  expect_failure "$scratch/dist" "$licensed" "$scratch/notes" \
    '[bridge-licence] bridge-notes.js: bundles `licensed-dep@2.0.0`, which has no licence or notice text'
  expect_build_failure 'licensed-dep@2.0.0 holds no licence or notice file'
fi

# The build empties its output directory, so it must refuse one that holds
# anything but bridge outputs. These are stand-ins: never name the real
# checkout here, which a build without the refusal would delete.
# A package whose package.json names no licence takes that of the exception
# pinned to its exact version (crates/gates/npm-licence-exceptions.json): a
# stand-in `khroma@2.1.0` is read as MIT, and the same package at 2.1.1 is read
# as naming none, so the check reports it.
unnamed="$scratch/unnamed"
cp -R "$root/$fixture/unnamed" "$unnamed"
mv "$unnamed/packages" "$unnamed/node_modules"
mkdir -p "$scratch/unnamed-out" "$scratch/unnamed-dist/assets"
read_facts() {
  node "$root/crates/gates/scripts/read-bridges.mjs" "$unnamed" "$scratch/unnamed-out" "$scratch/unnamed-dist" |
    node -e 'const facts = JSON.parse(require("node:fs").readFileSync(0, "utf8")); process.stdout.write(JSON.stringify(facts.notices.unnamed ?? {}))'
}
# The read must succeed and list the package, so a crash or a missing entry is
# no pass: the pinned version has its licence, and the next one has an entry
# with no licence.
pinned_facts=$(read_facts)
if [[ "$pinned_facts" != *'"khroma@2.1.0":{"licence":"MIT"'* ]]; then
  echo "::error::the bridge reader did not take the pinned exception's licence for khroma@2.1.0" >&2
  missing=1
fi
# Not `sed -i`, whose argument differs between GNU and BSD.
sed 's/"version": "2.1.0"/"version": "2.1.1"/' "$unnamed/node_modules/khroma/package.json" >"$scratch/khroma-package.json"
mv "$scratch/khroma-package.json" "$unnamed/node_modules/khroma/package.json"
bumped_facts=$(read_facts)
if [[ "$bumped_facts" != *'"khroma@2.1.1":{"texts"'* || "$bumped_facts" == *'"licence"'* ]]; then
  echo "::error::the bridge reader must list khroma@2.1.1 with no licence: only the pinned version has one" >&2
  missing=1
fi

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

# A JavaScript-built worker (the regex worker, ADR-0040 §4) is declared as
# `worker-<name>`, its output is `worker-<name>-dxh<hex>/entry.js`, and the check
# parses it as it does a bridge's module, as built and as shipped. `good/` and
# `bad/` are the workers directory the build leaves; dx's part is stood in for by
# a copy, which the cases below then change as dx might, or might not.
worker="$fixture/worker"
mkdir -p "$scratch/no-bridge-outputs"
ship_workers() {
  rm -rf "$2"
  mkdir -p "$2/assets"
  cp -R "$1"/. "$2/assets/"
}
ship_workers "$worker/good" "$scratch/worker-dist"
if ! "$root/crates/gates/scripts/check-bridges.sh" "$scratch/worker-dist" "$worker/js" "$scratch/no-bridge-outputs" "$worker/good"; then
  echo "::error::the bridge output check failed a worker whose entry.js loads nothing" >&2
  missing=1
fi
ship_workers "$worker/bad" "$scratch/worker-bad-dist"
WORKERS="$worker/bad" expect_failure "$scratch/worker-bad-dist" "$worker/js" "$scratch/no-bridge-outputs" \
  '[bridge-output] worker-regex/entry.js: has a static import of `./regex.js`' \
  '[bridge-output] worker-regex/entry.js: re-exports from `./more.js`' \
  '[bridge-output] worker-regex/entry.js: has an import() of the fixed string `./later.js`' \
  '[bridge-output] worker-regex/entry.js: has a new URL(…, import.meta.url) of `./glue.js`' \
  '[bridge-output] worker-regex/entry.js: 1 computed import()'
expect_absent 'worker-regex/entry.js: is declared' '[bridge-shipped]'
# dx re-minifies the script it ships, so other bytes that load nothing pass.
shipped_entry=assets/worker-regex-dxh0123456789abcdef/entry.js
ship_workers "$worker/good" "$scratch/worker-reminified"
echo '// rewritten by dx' >>"$scratch/worker-reminified/$shipped_entry"
if ! "$root/crates/gates/scripts/check-bridges.sh" "$scratch/worker-reminified" "$worker/js" "$scratch/no-bridge-outputs" "$worker/good"; then
  echo "::error::the bridge output check failed a worker whose shipped entry.js dx rewrote and that loads nothing" >&2
  missing=1
fi
# What ships loads something, is from another build, does not parse, is not there, or is not declared.
ship_workers "$worker/good" "$scratch/worker-loads"
echo "import './late.js'" >>"$scratch/worker-loads/$shipped_entry"
WORKERS="$worker/good" expect_failure "$scratch/worker-loads" "$worker/js" "$scratch/no-bridge-outputs" \
  '[bridge-output] assets/worker-regex-dxh0123456789abcdef/entry.js: has a static import of `./late.js`'
ship_workers "$worker/good" "$scratch/worker-stale"
mv "$scratch/worker-stale/assets/worker-regex-dxh0123456789abcdef" "$scratch/worker-stale/assets/worker-regex-dxhfedcba9876543210"
WORKERS="$worker/good" expect_failure "$scratch/worker-stale" "$worker/js" "$scratch/no-bridge-outputs" \
  '[bridge-shipped] assets/worker-regex-dxhfedcba9876543210/entry.js: is not in the folder the worker build wrote, `worker-regex-dxh0123456789abcdef`'
ship_workers "$worker/good" "$scratch/worker-broken"
echo '}' >>"$scratch/worker-broken/$shipped_entry"
WORKERS="$worker/good" expect_failure "$scratch/worker-broken" "$worker/js" "$scratch/no-bridge-outputs" \
  'assets/worker-regex-dxh0123456789abcdef/entry.js does not parse'
# A directory under the script's name is not the script: the check says what is there instead.
ship_workers "$worker/good" "$scratch/worker-dir"
rm "$scratch/worker-dir/$shipped_entry"
mkdir "$scratch/worker-dir/$shipped_entry"
echo 'x' >"$scratch/worker-dir/$shipped_entry/inside.js"
WORKERS="$worker/good" expect_failure "$scratch/worker-dir" "$worker/js" "$scratch/no-bridge-outputs" \
  "[bridge-shipped] assets/worker-regex-dxh0123456789abcdef/entry.js/inside.js: is in a worker's folder" \
  '[bridge-shipped] worker-regex/entry.js: is not in the Dioxus build'
mkdir -p "$scratch/worker-unshipped/assets"
WORKERS="$worker/good" expect_failure "$scratch/worker-unshipped" "$worker/js" "$scratch/no-bridge-outputs" \
  '[bridge-shipped] worker-regex/entry.js: is not in the Dioxus build: `platform` needs its asset!() of its folder'
printf 'x\n' >"$scratch/worker-dist/assets/worker-regex-dxh0123456789abcdef/other.js"
WORKERS="$worker/good" expect_failure "$scratch/worker-dist" "$worker/js" "$scratch/no-bridge-outputs" \
  '[bridge-shipped] assets/worker-regex-dxh0123456789abcdef/other.js: is in a worker'"'"'s folder'
WORKERS="$scratch/no-such-workers" expect_failure "$scratch/worker-dist" "$fixture/js" "$fixture/out" \
  '[bridge-manifest] assets/worker-regex-dxh0123456789abcdef/entry.js: ships the JavaScript worker `regex`, but bridges.json has no `worker-regex`'
# Two builds of the worker in the directory: the check cannot tell which one ships.
mkdir -p "$scratch/twice"
cp -R "$worker/good/worker-regex-dxh0123456789abcdef" "$scratch/twice/"
cp -R "$worker/bad/worker-regex-dxh0123456789abcdef" "$scratch/twice/worker-regex-dxhfedcba9876543210"
WORKERS="$scratch/twice" expect_failure "$scratch/worker-dist" "$worker/js" "$scratch/no-bridge-outputs" "2 builds of worker-regex"

[[ $missing -eq 0 ]] && echo "bridge output fixtures: every rule fired, and nothing that only looks like a load."
exit $missing
