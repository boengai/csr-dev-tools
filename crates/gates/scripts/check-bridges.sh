#!/usr/bin/env bash
# The bridge output check (docs/quality/gates.md → "Engine bridges"):
# read-bridges.mjs reads the bridges package, what the bridge build wrote and
# what the Dioxus build ships, and the gates crate judges it
# (tests/bridge_outputs.rs).
# A JavaScript-built worker's folder is read from <workers>, `workers` beside
# <outputs> unless given (ADR-0040 §4).
# Usage: crates/gates/scripts/check-bridges.sh <dist> [<bridges-package> <outputs> [<workers>]]
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
facts=$(mktemp)
trap 'rm -f "$facts"' EXIT
node crates/gates/scripts/read-bridges.mjs \
  "${2:-crates/bridges/js}" "${3:-crates/platform/assets/bridges}" "$1" ${4:+"$4"} >"$facts" || exit 1
GATES_BRIDGES="$facts" cargo test -q -p gates --test bridge_outputs -- --ignored --exact bridge_check
