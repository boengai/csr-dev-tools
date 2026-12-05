#!/usr/bin/env bash
# The wasm-bindgen CLI must match the `wasm-bindgen` crate of the Cargo.lock it
# builds exactly, and CI builds two checkouts, the pull request's and the base
# branch's, whose lockfiles can differ (ADR-0040 §1). CI installs each CLI it
# needs through taiki-e/install-action, which checks it, and keeps a copy of
# each under <root>/<version>/ for build-assets.sh to put first on PATH.
#   wasm-bindgen-cli.sh version <Cargo.lock>   the version the lockfile names
#                                              (<Cargo.lock> `-` reads stdin)
#   wasm-bindgen-cli.sh keep <root> <version>  copies the CLI on PATH, which
#                                              must be that version, to <root>/<version>/
#   wasm-bindgen-cli.sh dir <root> <Cargo.lock> the directory of the CLI the
#                                              lockfile names; fails if there is none
set -euo pipefail

lock_version() {
  local versions
  versions=$(awk '$0 == "name = \"wasm-bindgen\"" { getline; split($0, part, "\""); print part[2] }' "$1")
  if [[ $(wc -l <<<"$versions") -ne 1 || -z "$versions" ]]; then
    echo "wasm-bindgen-cli.sh: expected one wasm-bindgen in the lockfile, found: ${versions:-none}" >&2
    return 1
  fi
  # CI puts it in a directory name, a tool request and a command line.
  if ! [[ "$versions" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "wasm-bindgen-cli.sh: '$versions' is not a plain version" >&2
    return 1
  fi
  echo "$versions"
}

case "${1:-}" in
  version)
    # A pipe or a file, never a directory.
    if [[ "${2:?usage: version <Cargo.lock>}" == - ]]; then
      lock_version /dev/stdin
    else
      lock_version "$2"
    fi
    ;;
  keep)
    root="${2:?usage: keep <root> <version>}"
    version="${3:?usage: keep <root> <version>}"
    installed=$(wasm-bindgen --version)
    if [[ "$installed" != "wasm-bindgen $version" ]]; then
      echo "wasm-bindgen-cli.sh: the installed CLI is '$installed', not $version" >&2
      exit 1
    fi
    mkdir -p "$root/$version"
    cp "$(command -v wasm-bindgen)" "$root/$version/wasm-bindgen"
    ;;
  dir)
    root="${2:?usage: dir <root> <Cargo.lock>}"
    version=$(lock_version "${3:?usage: dir <root> <Cargo.lock>}")
    if [[ ! -x "$root/$version/wasm-bindgen" ]]; then
      echo "wasm-bindgen-cli.sh: no wasm-bindgen $version CLI under $root: CI did not install the one this lockfile names" >&2
      exit 1
    fi
    echo "$root/$version"
    ;;
  *)
    echo "usage: wasm-bindgen-cli.sh version|keep|dir …" >&2
    exit 2
    ;;
esac
