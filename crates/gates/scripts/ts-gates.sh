#!/usr/bin/env bash
# The TypeScript gates (docs/quality/gates.md → "Required checks", step 7):
# oxlint and oxfmt over each directory that exists, and the npm licence rule.
# A directory with no package.json takes no npm package, which oxlint checks
# with crates/gates/oxlint-no-npm.json. That config also rejects an import()
# whose specifier is not a literal, since the ban cannot read one. A directory
# with a package.json is a package of the pnpm workspace with packages of its
# own: their licences are judged (npm-licences.sh), and it is typechecked with
# its own tsconfig.json, since `pnpm typecheck` does not reach it.
# An argument that ends in `.json` is a tsconfig to typecheck and nothing else: the gates' own
# JavaScript (crates/gates/scripts/*.mjs, crates/gates/lighthouse/*.{cjs,mjs}) is held by
# crates/gates/tsconfig.json, which is no package and has fixtures beside it that must not be linted.
# Usage: crates/gates/scripts/ts-gates.sh [dir|tsconfig.json…]
#        (default: crates/bridges/js scripts/dioxus crates/gates/tsconfig.json)
set -uo pipefail

cd "$(git rev-parse --show-toplevel)"
[[ $# -gt 0 ]] || set -- crates/bridges/js scripts/dioxus crates/gates/tsconfig.json

status=0
for dir in "$@"; do
  [[ -e "$dir" ]] || continue
  if [[ "$dir" == *.json ]]; then
    pnpm exec tsc -p "$dir" --noEmit || status=1
    continue
  fi
  config=crates/gates/oxlint-no-npm.json
  if [[ -e "$dir/package.json" ]]; then
    config=.oxlintrc.json
    crates/gates/scripts/npm-licences.sh . "$dir" || status=1
    if [[ -e "$dir/tsconfig.json" ]]; then
      pnpm exec tsc -p "$dir/tsconfig.json" --noEmit || status=1
    else
      echo "::error file=$dir/package.json::$dir has no tsconfig.json, so nothing typechecks it"
      status=1
    fi
  fi
  pnpm exec oxlint -c "$config" --deny-warnings "$dir" || status=1
  pnpm exec oxfmt --check "$dir" || status=1
done
exit $status
