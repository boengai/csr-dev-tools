#!/usr/bin/env bash
# Proves what build-site.sh and build-assets.sh run, over a stand-in checkout,
# with a pnpm and a dx that only note how they were called. The files asset!()
# names: on its own it installs the packages, whatever the checkout builds, and
# then builds the bridges (`build:assets`) and the Rust workers
# (`build:workers`), each before dx, so a local run, and the base branch's
# worktree, need nothing first. With DIOXUS_ASSETS_BUILT=1, which CI sets for
# the checkout it has already built them in, it runs no pnpm. A checkout with
# neither script has none to build. The workers are built with the wasm-bindgen
# CLI the checkout's Cargo.lock names, from the ones CI installed. The stamper: a
# checkout that has one runs it over the copied output, after dx; one that has
# none, such as an older base branch, runs nothing; one that fails, fails the
# build.
# Usage: crates/gates/scripts/build-site-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/bin" "$scratch/checkout/crates/app"
# The worker build notes which wasm-bindgen it would run.
cat >"$scratch/bin/pnpm" <<'STUB'
#!/usr/bin/env bash
if [[ "$*" == "run build:workers" ]]; then
  echo "pnpm $* with $(wasm-bindgen --version 2>&1)" >>"$CALLS"
else
  echo "pnpm $*" >>"$CALLS"
fi
STUB
# Two installed CLIs, as on a PR that bumps wasm-bindgen: the base branch's and its own.
for version in 0.2.116 0.2.117; do
  mkdir -p "$scratch/clis/$version"
  printf '#!/usr/bin/env bash\necho "wasm-bindgen %s"\n' "$version" >"$scratch/clis/$version/wasm-bindgen"
  chmod +x "$scratch/clis/$version/wasm-bindgen"
done
lockfile() { printf '[[package]]\nname = "wasm-bindgen"\nversion = "%s"\n' "$1" >"$scratch/checkout/Cargo.lock"; }
lockfile 0.2.117
cat >"$scratch/bin/dx" <<'STUB'
#!/usr/bin/env bash
echo "codegen-units=${CARGO_PROFILE_WASM_RELEASE_CODEGEN_UNITS:-unset} dx $*" >>"$CALLS"
mkdir -p "$CARGO_TARGET_DIR/dx/app/release/web/public"
public="$CARGO_TARGET_DIR/dx/app/release/web/public"
touch "$public/index.html"
# Two licence notices, shipped unhashed as `with_hash_suffix(false)` does, and a hashed module.
mkdir -p "$public/assets"
touch "$public/assets/bridge-a.LICENSES.txt" "$public/assets/modnet.LICENSE.txt" "$public/assets/bridge-a-dxh0123456789abcdef.js"
STUB
chmod +x "$scratch/bin/pnpm" "$scratch/bin/dx"

missing=0
# expect_calls <what> <DIOXUS_ASSETS_BUILT> <package.json> <call>...
# WASM_BINDGEN_CLIS is set to where the CLIs are, as CI does.
expect_calls() {
  local what="$1" built="$2" calls
  printf '%s\n' "$3" >"$scratch/checkout/package.json"
  shift 3
  : >"$scratch/calls"
  if ! env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" \
    DIOXUS_ASSETS_BUILT="$built" WASM_BINDGEN_CLIS="$scratch/clis" \
    "$root/crates/gates/scripts/build-site.sh" "$scratch/checkout" "$scratch/out"; then
    echo "::error::build-site.sh failed $what" >&2
    missing=1
  fi
  calls=$(cat "$scratch/calls")
  if [[ "$calls" != "$(printf '%s\n' "$@")" ]]; then
    echo "::error::build-site.sh $what ran: ${calls//$'\n'/; }" >&2
    missing=1
  fi
}

# The whole command: one codegen unit for the app, wasm-split for a module per
# loader, and no name section.
dx="codegen-units=1 dx build --release --platform web --package app --wasm-split --debug-symbols false"
both='{"type":"module","scripts":{"build:assets":"true","build:workers":"true"}}'
assets='{"type":"module","scripts":{"build:assets":"true"}}'
install="pnpm install --frozen-lockfile"
expect_calls "on its own" "" "$both" "$install" "pnpm run build:assets" \
  "pnpm run build:workers with wasm-bindgen 0.2.117" "$dx"
expect_calls "with the assets already built" 1 "$both" "$dx"
# Neither script: the packages are still installed, so the base branch's stamper and scripts can run.
expect_calls "on a checkout with no asset or worker script" "" '{"type":"module","scripts":{}}' "$install" "$dx"
expect_calls "on a checkout with no worker build" "" "$assets" "$install" "pnpm run build:assets" "$dx"
# The base branch's own lockfile names the older CLI, and its build gets that one.
lockfile 0.2.116
expect_calls "on a base branch with an older wasm-bindgen" "" "$both" "$install" "pnpm run build:assets" \
  "pnpm run build:workers with wasm-bindgen 0.2.116" "$dx"
# One CI did not install fails the build, before dx runs.
lockfile 0.2.115
: >"$scratch/calls"
if env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" WASM_BINDGEN_CLIS="$scratch/clis" \
  "$root/crates/gates/scripts/build-site.sh" "$scratch/checkout" "$scratch/out" >/dev/null 2>&1 ||
  grep -q ' dx ' "$scratch/calls"; then
  echo "::error::build-site.sh built workers with no wasm-bindgen CLI for its lockfile" >&2
  missing=1
fi
lockfile 0.2.117
# A package.json that cannot be read is a failure, not a checkout with nothing to build.
printf 'not json\n' >"$scratch/checkout/package.json"
: >"$scratch/calls"
if env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" \
  "$root/crates/gates/scripts/build-site.sh" "$scratch/checkout" "$scratch/out" >/dev/null 2>&1 ||
  grep -q ' dx ' "$scratch/calls"; then
  echo "::error::build-site.sh went on to dx with a package.json it could not read" >&2
  missing=1
fi

# A checkout with a stamper: it gets the output, once dx's page is in it.
mkdir -p "$scratch/checkout/scripts/site"
cat >"$scratch/checkout/scripts/site/stamp.ts" <<'STUB'
import { appendFileSync, existsSync } from 'node:fs'
const [out] = process.argv.slice(2)
appendFileSync(process.env.CALLS, `stamp ${out} ${existsSync(`${out}/index.html`) ? 'built' : 'empty'}\n`)
STUB
expect_calls "on a checkout with a stamper" 1 '{"type":"module","scripts":{}}' "$dx" "stamp $scratch/out built"

echo 'process.exit(1)' >"$scratch/checkout/scripts/site/stamp.ts"
if env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" \
  "$root/crates/gates/scripts/build-site.sh" "$scratch/checkout" "$scratch/out" >/dev/null 2>&1; then
  echo "::error::build-site.sh passed although its stamper failed" >&2
  missing=1
fi

# A licence notice leaves assets/, which is cached as immutable, for licenses/; a hashed file stays.
lockfile 0.2.117
printf '{"type":"module","scripts":{}}\n' >"$scratch/checkout/package.json"
rm -rf "$scratch/out"
rm -f "$scratch/checkout/scripts/site/stamp.ts"
if ! env PATH="$scratch/bin:$PATH" CALLS="$scratch/calls" CARGO_TARGET_DIR="$scratch/target" DIOXUS_ASSETS_BUILT=1 \
  "$root/crates/gates/scripts/build-site.sh" "$scratch/checkout" "$scratch/out" >/dev/null 2>&1; then
  echo "::error::build-site.sh failed over a build with licence notices" >&2
  missing=1
fi
listed=$(cd "$scratch/out" && find assets licenses -type f | sort | tr '\n' ' ')
if [[ "$listed" != "assets/bridge-a-dxh0123456789abcdef.js licenses/bridge-a.LICENSES.txt licenses/modnet.LICENSE.txt " ]]; then
  echo "::error::build-site.sh left the build with: $listed" >&2
  missing=1
fi

[[ $missing -eq 0 ]] && echo "build-site fixture: the asset and worker files are built once with the lockfile's CLI, the stamper runs where there is one, and licence notices leave assets/."
exit $missing
