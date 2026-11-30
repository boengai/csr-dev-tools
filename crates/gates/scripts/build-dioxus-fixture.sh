#!/usr/bin/env bash
# Proves what build-dioxus.sh runs, over a stand-in checkout, with a pnpm and a
# dx that only note how they were called. The files asset!() names: on its
# own it installs the packages and builds them, so a local run, and the base
# branch's worktree, need nothing first. With DIOXUS_ASSETS_BUILT=1, which CI
# sets for the checkout it has already built them in, it runs no pnpm. A
# checkout with no `dioxus:assets` script has none to build. The stamper: a
# checkout that has one runs it over the copied output, after dx; one that has
# none, such as an older base branch, runs nothing; one that fails, fails the
# build.
# Usage: crates/gates/scripts/build-dioxus-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/bin" "$scratch/checkout/crates/app"
cat >"$scratch/bin/pnpm" <<'STUB'
#!/usr/bin/env bash
echo "pnpm $*" >>"$CALLS"
STUB
cat >"$scratch/bin/dx" <<'STUB'
#!/usr/bin/env bash
echo "dx $1" >>"$CALLS"
mkdir -p "$CARGO_TARGET_DIR/dx/app/release/web/public"
touch "$CARGO_TARGET_DIR/dx/app/release/web/public/index.html"
STUB
chmod +x "$scratch/bin/pnpm" "$scratch/bin/dx"

missing=0
# expect_calls <what> <DIOXUS_ASSETS_BUILT> <package.json> <call>...
expect_calls() {
  local what="$1" built="$2" calls
  printf '%s\n' "$3" >"$scratch/checkout/package.json"
  shift 3
  : >"$scratch/calls"
  if ! env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" \
    DIOXUS_ASSETS_BUILT="$built" "$root/crates/gates/scripts/build-dioxus.sh" "$scratch/checkout" "$scratch/out"; then
    echo "::error::build-dioxus.sh failed $what" >&2
    missing=1
  fi
  calls=$(cat "$scratch/calls")
  if [[ "$calls" != "$(printf '%s\n' "$@")" ]]; then
    echo "::error::build-dioxus.sh $what ran: ${calls//$'\n'/; }" >&2
    missing=1
  fi
}

with='{"type":"module","scripts":{"dioxus:assets":"true"}}'
expect_calls "on its own" "" "$with" "pnpm install --frozen-lockfile" "pnpm run dioxus:assets" "dx build"
expect_calls "with the assets already built" 1 "$with" "dx build"
expect_calls "on a checkout with no dioxus:assets" "" '{"type":"module","scripts":{}}' "dx build"

# A checkout with a stamper: it gets the output, once dx's page is in it.
mkdir -p "$scratch/checkout/scripts/dioxus"
cat >"$scratch/checkout/scripts/dioxus/stamp.ts" <<'STUB'
import { appendFileSync, existsSync } from 'node:fs'
const [out] = process.argv.slice(2)
appendFileSync(process.env.CALLS, `stamp ${out} ${existsSync(`${out}/index.html`) ? 'built' : 'empty'}\n`)
STUB
expect_calls "on a checkout with a stamper" 1 '{"type":"module","scripts":{}}' "dx build" "stamp $scratch/out built"

echo 'process.exit(1)' >"$scratch/checkout/scripts/dioxus/stamp.ts"
if env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" \
  "$root/crates/gates/scripts/build-dioxus.sh" "$scratch/checkout" "$scratch/out" >/dev/null 2>&1; then
  echo "::error::build-dioxus.sh passed although its stamper failed" >&2
  missing=1
fi

[[ $missing -eq 0 ]] && echo "build-dioxus fixture: the asset files are built once, and the stamper runs where there is one."
exit $missing
