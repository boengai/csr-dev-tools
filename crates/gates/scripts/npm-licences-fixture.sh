#!/usr/bin/env bash
# Proves the npm licence feed fires, and on the right packages
# (crates/gates/fixtures/npm/workspace, a pnpm workspace of local packages):
# it must fail on the GPL package the bridges package depends on, and report
# neither the root's LGPL package nor the bridges' AGPL development one. It
# must also fail on a directory that is no workspace package, rather than list
# nothing and pass.
# Usage: crates/gates/scripts/npm-licences-fixture.sh
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
# Outside the repository, so pnpm does not read the repository's own workspace.
workspace=$(mktemp -d)
trap 'rm -rf "$workspace"' EXIT
cp -R "$ROOT/crates/gates/fixtures/npm/workspace/." "$workspace"
if ! (cd "$workspace" && pnpm install --offline --ignore-scripts --no-frozen-lockfile); then
  echo "::error::cannot install the npm licence fixture" >&2
  exit 1
fi

missing=0
# expect_failure <dir> <a line it must print>
expect_failure() {
  output=$("$ROOT/crates/gates/scripts/npm-licences.sh" "$workspace" "$1" 2>&1)
  status=$?
  echo "$output"
  if [[ $status -eq 0 ]]; then
    echo "::error::the npm licence feed passed $1; it should fail it" >&2
    missing=1
  fi
  if ! grep -qF -- "$2" <<<"$output"; then
    echo "::error::the npm licence feed did not report: $2" >&2
    missing=1
  fi
}

expect_failure crates/bridges/js "[npm-licence] bridge-gpl@"
for unwanted in root-only dev-only; do
  if grep -qF -- "[npm-licence] $unwanted" <<<"$output"; then
    echo "::error::the npm licence feed judged $unwanted, outside the directory's production tree" >&2
    missing=1
  fi
done
expect_failure crates/stray "is it an installed workspace package?"

[[ $missing -eq 0 ]] && echo "npm licence fixture: the feed fired, on the directory's production packages only."
exit $missing
