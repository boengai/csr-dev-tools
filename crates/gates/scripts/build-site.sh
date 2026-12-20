#!/usr/bin/env bash
# Builds a checkout's Dioxus app into <out>: dx's release web build, with
# wasm-split, so each Tool's loader emits its own module (ADR-0035 §7).
# Usage: crates/gates/scripts/build-site.sh <checkout> <out>
# dx keeps old files in its output, so the output is emptied first.
# The files asset!() names that are not committed (the Engine bridges and the
# workers) are built first, by build-assets.sh: the checkout's own `build:assets`
# and `build:workers` scripts. A checkout without one, such as an older base
# branch, has none to build. The npm packages are installed in the checkout
# first, whatever it builds: the base branch's worktree starts with none, and
# without them its scripts and stamper could not run, so its build would not
# reach the byte comparison. DIOXUS_ASSETS_BUILT=1 says this checkout's are
# already installed and built, as CI's are by the time it builds the pull
# request's, so neither is done again; never set it for another checkout.
# A licence notice has a fixed URL (the module's banner names it): dx ships it
# unhashed, under assets/, which the host serves as immutable. So it is moved to
# licenses/ first, where no cache rule reaches it. Any other unhashed file left
# under assets/ fails the byte check (gates.md → "Cache rule for /assets/*").
# After dx, the checkout's own stamper (scripts/site/stamp.ts) head-stamps
# <out>: the Tool pages, the home page's head and _headers. A checkout without
# one, such as an older base branch, is left as dx wrote it. It runs with Node
# and the checkout's own files only. Its fixture is build-site-fixture.sh.
set -euo pipefail

checkout="$(cd "$1" && pwd)"
out="$2"
public="${CARGO_TARGET_DIR:-$checkout/target}/dx/app/release/web/public"

if [[ "${DIOXUS_ASSETS_BUILT:-}" != 1 ]]; then
  (cd "$checkout" && pnpm install --frozen-lockfile)
  "$(dirname "${BASH_SOURCE[0]}")/build-assets.sh" "$checkout"
fi

rm -rf "$public" "$out"
# dx keeps the name section under --wasm-split, which splits from it.
# --debug-symbols false then drops it from every module, so no visitor downloads
# it. A browser's stack traces lose function names.
# codegen-units is 1 for the app alone, which shrinks the main module by 2.5%
# and every Tool module (#1185). The profile keeps 16 for the workers, which
# build-workers.ts builds: the committed folder names hash their bytes.
(cd "$checkout/crates/app" && CARGO_PROFILE_WASM_RELEASE_CODEGEN_UNITS=1 dx build --release --platform web --package app --wasm-split --debug-symbols false)
cp -R "$public" "$out"
if [[ -d "$out/assets" ]]; then
  mkdir -p "$out/licenses"
  for notice in "$out"/assets/*.LICENSES.txt "$out"/assets/*.LICENSE.txt; do
    [[ -e "$notice" ]] || continue
    if [[ -e "$out/licenses/${notice##*/}" ]]; then
      echo "build-site.sh: licenses/${notice##*/} is already in the build, so the notice of that name cannot move there" >&2
      exit 1
    fi
    mv -- "$notice" "$out/licenses/"
  done
fi
if [[ -f "$checkout/scripts/site/stamp.ts" ]]; then
  node "$checkout/scripts/site/stamp.ts" "$out"
fi
