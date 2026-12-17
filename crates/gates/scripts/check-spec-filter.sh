#!/usr/bin/env bash
# The spec filter gate (docs/quality/gates.md → "The Dioxus spec filter"): Node
# reads the filter (spec-filter.mjs), and the `gates` crate judges it against
# the ported-Tool list (tests/spec_filter.rs). The paths are relative to the
# repository root; spec-filter-fixture.sh gives it its fixtures.
# Usage: crates/gates/scripts/check-spec-filter.sh [filter.ts ported_tools.rs]
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
filter="${1:-e2e/parity/dioxus-filter.ts}"
ported="${2:-crates/app/src/ported_tools.rs}"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

node crates/gates/scripts/spec-filter.mjs "$filter" >"$scratch/spec-filter.json"
# cargo runs the test from the crate's directory, so the paths are absolute.
GATES_SPEC_FILTER="$scratch/spec-filter.json" GATES_PORTED_LIST="$PWD/$ported" \
  cargo test -p gates --test spec_filter -- --ignored --exact spec_filter
