#!/usr/bin/env bash
# Builds the Dioxus stylesheet with our own pinned Tailwind (ADR-0034 §5,
# ADR-0035 §11): crates/ui/input.css, which imports src/index.css and scans
# crates/**/*.rs, into crates/ui/assets/stylesheet.css. The output is
# committed, because `asset!()` fails to compile without it; CI rebuilds it
# and fails on any diff. dx would discard Tailwind's errors, so this script
# runs Tailwind itself, and fails on them.
#
# `--optimize` without `--minify`, so the committed file stays readable in a
# diff, and `ui` tells dx not to minify it: dx's minifier rewrites every
# `oklch()` colour as `lab()` with a hex fallback, which React's build does not.
#
# The standalone binary is downloaded from the release and checked against
# its sha256 before every run (ADR-0031, condition 3): taiki-e/install-action
# has no manifest for it.
# Usage: crates/gates/scripts/stylesheet.sh [<input> <output>]
set -euo pipefail

VERSION=4.3.3
ROOT="$(git rev-parse --show-toplevel)"
input="${1:-crates/ui/input.css}"
output="${2:-crates/ui/assets/stylesheet.css}"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    asset=tailwindcss-linux-x64
    sha256=dc61b3ac6b8c9ca874c0cc4c57b2409791a64c5540404ca5f5367360babc313a
    ;;
  Darwin-arm64)
    asset=tailwindcss-macos-arm64
    sha256=cdf646702987a743464dff4d9c60fd4480d1c1e73dd819a9a67f1078815dce9d
    ;;
  *)
    echo "stylesheet.sh: no pinned Tailwind binary for $(uname -s)-$(uname -m)" >&2
    exit 1
    ;;
esac

# A relative CARGO_TARGET_DIR is cargo's, read from the caller's directory.
target="${CARGO_TARGET_DIR:-$ROOT/target}"
[[ "$target" = /* ]] || target="$PWD/$target"
bin="$target/tailwindcss-$VERSION/$asset"
# Fails, and removes the file, unless it has the pinned sha256.
verify() {
  local actual
  if command -v sha256sum >/dev/null; then
    actual=$(sha256sum "$1" | cut -d' ' -f1)
  else
    actual=$(shasum -a 256 "$1" | cut -d' ' -f1)
  fi
  if [[ "$actual" != "$sha256" ]]; then
    echo "stylesheet.sh: $1 has sha256 $actual, not the pinned $sha256" >&2
    rm -f "$1"
    exit 1
  fi
}

if [[ -x "$bin" ]]; then
  verify "$bin"
else
  # Downloaded beside it, checked, then renamed into place: a run sharing the
  # cache never reads a half-written or unchecked binary.
  mkdir -p "$(dirname "$bin")"
  partial="$bin.$$"
  curl -fsSL -o "$partial" "https://github.com/tailwindlabs/tailwindcss/releases/download/v$VERSION/$asset"
  verify "$partial"
  chmod +x "$partial"
  mv -f "$partial" "$bin"
fi

cd "$ROOT"
"$bin" --input "$input" --output "$output" --optimize
