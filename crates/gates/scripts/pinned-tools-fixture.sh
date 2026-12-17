#!/usr/bin/env bash
# Proves the two worker-build tools are pinned and checked (gates.md → "Pinned
# tools", ADR-0040 §1): the wasm-bindgen CLI is the one the lockfile names, and
# the binaryen download is refused unless it has the pinned sha256.
# Usage: crates/gates/scripts/pinned-tools-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cli="$root/crates/gates/scripts/wasm-bindgen-cli.sh"
missing=0
fail() {
  echo "::error::$1" >&2
  missing=1
}

lock() { printf '[[package]]\nname = "%s"\nversion = "%s"\n' "$@"; }
[[ $(lock wasm-bindgen 0.2.117 >"$scratch/one" && "$cli" version "$scratch/one") == 0.2.117 ]] ||
  fail "wasm-bindgen-cli.sh did not read the version of the lockfile"
[[ $(lock wasm-bindgen 0.2.117 | "$cli" version -) == 0.2.117 ]] ||
  fail "wasm-bindgen-cli.sh did not read a lockfile from stdin"
lock wasm-bindgen-futures 0.2.117 >"$scratch/other"
"$cli" version "$scratch/other" >/dev/null 2>&1 && fail "wasm-bindgen-cli.sh took another crate for wasm-bindgen"
{ lock wasm-bindgen 0.2.117; lock wasm-bindgen 0.2.118; } >"$scratch/two"
"$cli" version "$scratch/two" >/dev/null 2>&1 && fail "wasm-bindgen-cli.sh took one of two wasm-bindgen versions"

# A CLI that is not the version it is kept as, or the lockfile's, is refused.
mkdir -p "$scratch/bin" "$scratch/clis"
printf '#!/usr/bin/env bash\necho "wasm-bindgen 0.2.116"\n' >"$scratch/bin/wasm-bindgen"
chmod +x "$scratch/bin/wasm-bindgen"
PATH="$scratch/bin:$PATH" "$cli" keep "$scratch/clis" 0.2.117 >/dev/null 2>&1 &&
  fail "wasm-bindgen-cli.sh kept a 0.2.116 CLI as 0.2.117"
PATH="$scratch/bin:$PATH" "$cli" keep "$scratch/clis" 0.2.116 || fail "wasm-bindgen-cli.sh did not keep the CLI that was installed"
[[ $("$scratch/clis/0.2.116/wasm-bindgen" --version) == "wasm-bindgen 0.2.116" ]] || fail "the kept CLI is not the installed one"
"$cli" dir "$scratch/clis" "$scratch/one" >/dev/null 2>&1 && fail "wasm-bindgen-cli.sh found a CLI nobody installed"
lock wasm-bindgen 0.2.116 >"$scratch/older"
[[ $("$cli" dir "$scratch/clis" "$scratch/older") == "$scratch/clis/0.2.116" ]] ||
  fail "wasm-bindgen-cli.sh did not find the CLI its lockfile names"

# binaryen: a download without the pinned sha256 is refused, and not unpacked.
if [[ "$(uname -s)-$(uname -m)" == Linux-x86_64 ]]; then
  mkdir -p "$scratch/tar/binaryen-version_129/bin"
  echo 'not wasm-opt' >"$scratch/tar/binaryen-version_129/bin/wasm-opt"
  tar czf "$scratch/fake.tar.gz" -C "$scratch/tar" binaryen-version_129
  output=$(BINARYEN_URL="file://$scratch/fake.tar.gz" "$root/crates/gates/scripts/install-binaryen.sh" "$scratch/install" 2>&1)
  status=$?
  if [[ $status -eq 0 ]] || ! grep -q 'not the pinned' <<<"$output" || [[ -e "$scratch/install/binaryen-version_129" ]]; then
    fail "install-binaryen.sh installed a download with another sha256: $output"
  fi
fi
# ci.yml pins React's binaryen inline: both must name one release.
version=$(sed -n 's/^VERSION=//p' "$root/crates/gates/scripts/install-binaryen.sh")
grep -q "binaryen-$version-x86_64-linux" "$root/.github/workflows/ci.yml" ||
  fail "ci.yml does not install binaryen $version, the release install-binaryen.sh pins"

[[ $missing -eq 0 ]] && echo "pinned-tools fixture: the wasm-bindgen CLI follows the lockfile, and binaryen needs its pinned sha256."
exit $missing
