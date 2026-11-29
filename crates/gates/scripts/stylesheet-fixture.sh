#!/usr/bin/env bash
# Proves the stylesheet step fails on Tailwind's errors, which dx would
# discard: stylesheet.sh must fail on the fixture and print Tailwind's error.
# Usage: crates/gates/scripts/stylesheet-fixture.sh
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
out="$(mktemp)"
output=$("$ROOT/crates/gates/scripts/stylesheet.sh" crates/gates/fixtures/stylesheet/input.css "$out" 2>&1)
status=$?
rm -f "$out"
echo "$output"

if [[ $status -eq 0 ]]; then
  echo "::error::the stylesheet step passed its fixture; it should fail it" >&2
  exit 1
fi
if ! grep -qF 'Cannot apply unknown utility class `not-a-tailwind-class`' <<<"$output"; then
  echo "::error::the stylesheet step failed, but not with Tailwind's error" >&2
  exit 1
fi
echo "Stylesheet fixture: Tailwind's error failed the step."
