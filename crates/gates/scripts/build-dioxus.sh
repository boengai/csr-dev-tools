#!/usr/bin/env bash
# Builds a checkout's Dioxus app into <out>: dx's release web build, with
# wasm-split, so each Tool's loader emits its own module (ADR-0035 §7).
# Usage: crates/gates/scripts/build-dioxus.sh <checkout> <out>
# dx keeps old files in its output, so the output is emptied first.
# The files asset!() names that are not committed (the Engine bridges) are built
# first, by the checkout's own `dioxus:assets` script. A checkout without one,
# such as an older base branch, has none to build. DIOXUS_ASSETS_BUILT=1 says
# this checkout's are already built, as CI's are by the time it builds the
# pull request's, so they are not built again; never set it for another
# checkout.
# After dx, the checkout's own stamper (scripts/dioxus/stamp.ts) head-stamps
# <out>: the Tool pages, the home page's head and _headers. A checkout without
# one, such as an older base branch, is left as dx wrote it. It runs with Node
# and the checkout's own files only. Its fixture is build-dioxus-fixture.sh.
set -euo pipefail

checkout="$(cd "$1" && pwd)"
out="$2"
public="${CARGO_TARGET_DIR:-$checkout/target}/dx/app/release/web/public"

assets=$(jq -r '.scripts["dioxus:assets"] // empty' "$checkout/package.json")
if [[ -n "$assets" && "${DIOXUS_ASSETS_BUILT:-}" != 1 ]]; then
  # The base branch's worktree starts with no node_modules.
  (cd "$checkout" && pnpm install --frozen-lockfile && pnpm run dioxus:assets)
fi

rm -rf "$public" "$out"
(cd "$checkout/crates/app" && dx build --release --platform web --package app --wasm-split)
cp -R "$public" "$out"
if [[ -f "$checkout/scripts/dioxus/stamp.ts" ]]; then
  node "$checkout/scripts/dioxus/stamp.ts" "$out"
fi
