#!/usr/bin/env bash
# Builds the files `platform`'s asset!() calls name that are not committed, by
# the checkout's own `pnpm` scripts (ADR-0040 §8). They run before dx and before
# every step that compiles `platform`, which does not compile without them:
#   dioxus:assets   the Engine bridges, and the regex worker the same Vite
#                   build writes (ADR-0033 §3, ADR-0040 §4);
#   dioxus:workers  the Rust workers: cargo build, wasm-bindgen, wasm-opt
#                   (ADR-0040 §1).
# A checkout without a script has nothing of that kind to build yet, as an old
# base branch has none of either. The scripts are the checkout's: a base branch
# builds with its own, so the packages must already be installed in it.
# The Rust workers need the wasm-bindgen CLI their checkout's Cargo.lock names.
# CI has installed each such CLI under $WASM_BINDGEN_CLIS/<version>/
# (wasm-bindgen-cli.sh); a local run, with the variable unset, uses the one on
# PATH, which build-workers.ts checks against the lockfile too.
# Usage: crates/gates/scripts/build-assets.sh <checkout>
# Its fixture is build-dioxus-fixture.sh.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
checkout="$(cd "$1" && pwd)"
# Read before any `if`: bash ignores errexit inside a function an `if` calls, so a
# jq that fails (missing, or a package.json it cannot read) would read as "no
# script" and skip the builds with a zero status. Here it fails the build.
assets=$(jq -r '.scripts["dioxus:assets"] // empty' "$checkout/package.json")
workers=$(jq -r '.scripts["dioxus:workers"] // empty' "$checkout/package.json")

if [[ -n "$assets" ]]; then
  (cd "$checkout" && pnpm run dioxus:assets)
fi
if [[ -n "$workers" ]]; then
  if [[ -n "${WASM_BINDGEN_CLIS:-}" ]]; then
    PATH="$("$here/wasm-bindgen-cli.sh" dir "$WASM_BINDGEN_CLIS" "$checkout/Cargo.lock"):$PATH"
  fi
  (cd "$checkout" && pnpm run dioxus:workers)
fi
