#!/usr/bin/env bash
# Proves the TypeScript gates fire. ts-gates.sh must fail on the directory with
# no package.json, through the npm import ban (by name, by path and by an
# unreadable import()) and through oxfmt; and on the one with a package.json,
# through its typecheck and its licence feed, since it is no workspace package.
# A tsconfig argument is typechecked alone: it must fail on a JavaScript file
# whose JSDoc types are wrong, which is how crates/gates/tsconfig.json holds the
# gates' own scripts.
# Usage: crates/gates/scripts/ts-gates-fixture.sh
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
missing=0
# expect_failure <dir> <line it must print>...
expect_failure() {
  local dir="$1" output status expected
  shift
  output=$("$ROOT/crates/gates/scripts/ts-gates.sh" "$dir" 2>&1)
  status=$?
  echo "$output"
  if [[ $status -eq 0 ]]; then
    echo "::error::the TypeScript gates passed $dir; they should fail it" >&2
    missing=1
  fi
  for expected in "$@"; do
    if ! grep -qF -- "$expected" <<<"$output"; then
      echo "::error::the TypeScript gates did not report: $expected" >&2
      missing=1
    fi
  done
}

expect_failure crates/gates/fixtures/ts \
  "'left-pad' import is restricted" "node_modules/right-pad/index.js' import is restricted" \
  "no-dynamic-require" "crates/gates/fixtures/ts/unformatted.ts"
expect_failure crates/gates/fixtures/ts-package \
  "TS2322" "is it an installed workspace package?"
expect_failure crates/gates/fixtures/ts-js/tsconfig.json \
  "type-error.mjs" "TS2322" "TS2345"

[[ $missing -eq 0 ]] && echo "TypeScript gates fixtures: the import ban, oxfmt, the typecheck, the JavaScript typecheck and the licence feed all fired."
exit $missing
