#!/usr/bin/env bash
# Installs the pinned binaryen (wasm-opt) for the worker build (ADR-0040 §1):
# the release tarball is downloaded and checked against the sha256 held here
# before it is unpacked (ADR-0031, condition 3), since taiki-e/install-action
# has no manifest for binaryen. Prints the directory that holds `wasm-opt`;
# CI appends it to $GITHUB_PATH. `ci.yml` pins the same release for React.
# Usage: crates/gates/scripts/install-binaryen.sh <install-dir>
# BINARYEN_URL replaces the download URL, for the fixture; the pinned sha256
# still has to match, so no other file can be installed.
set -euo pipefail

VERSION=version_129
SHA256=50b9fa62b9abea752da92ec57e0c555fee578760cd237c40107957715d2976ba
dir="${1:?usage: install-binaryen.sh <install-dir>}"
url="${BINARYEN_URL:-https://github.com/WebAssembly/binaryen/releases/download/$VERSION/binaryen-$VERSION-x86_64-linux.tar.gz}"

if [[ "$(uname -s)-$(uname -m)" != Linux-x86_64 ]]; then
  echo "install-binaryen.sh: the pinned binaryen is linux-x64 only, not $(uname -s)-$(uname -m)" >&2
  exit 1
fi

mkdir -p "$dir"
archive="$dir/binaryen-$VERSION.tar.gz.$$"
trap 'rm -f "$archive"' EXIT
curl -fsSL -o "$archive" "$url"
actual=$(sha256sum "$archive" | cut -d' ' -f1)
if [[ "$actual" != "$SHA256" ]]; then
  echo "install-binaryen.sh: the download has sha256 $actual, not the pinned $SHA256" >&2
  exit 1
fi
tar xzf "$archive" -C "$dir"
echo "$dir/binaryen-$VERSION/bin"
