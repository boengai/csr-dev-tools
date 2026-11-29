#!/usr/bin/env bash
# The npm licence check over one package directory of a pnpm workspace
# (docs/quality/gates.md → "Dependencies"): pnpm lists the directory's
# production packages, and the gates crate judges them against deny.toml
# (tests/npm_licences.rs). The listing is filtered with `--filter ./<dir>`:
# `pnpm -C <dir> licenses list` ignores the directory and lists the whole
# workspace, React's tree included. A filter that matches nothing exits 0 and
# prints nothing, so --fail-if-no-match makes it fail. pnpm resolves ./<dir>
# against the working directory, not against -C, so it runs in the workspace.
# Usage: crates/gates/scripts/npm-licences.sh <workspace-root> <dir>
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
workspace="$(cd "$1" && pwd)"
dir="$2"
listing=$(mktemp)
trap 'rm -f "$listing"' EXIT
if ! (cd "$workspace" && pnpm --fail-if-no-match --filter "./$dir" licenses list --json --prod) >"$listing"; then
  cat "$listing"
  echo "::error file=$dir/package.json::pnpm cannot list the licences of $dir: is it an installed workspace package?"
  exit 1
fi
cd "$root" &&
  GATES_NPM_LICENCES="$listing" GATES_NPM_PACKAGE="$workspace/$dir/package.json" \
    cargo test -q -p gates --test npm_licences -- --ignored --exact npm_licence_check
