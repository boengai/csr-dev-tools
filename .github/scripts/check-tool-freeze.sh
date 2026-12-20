#!/usr/bin/env bash
# Fails when the set of tool keys differs from <base-ref>. Adding or removing a
# Tool needs the maintainer's decision first (#972).
# Usage: check-tool-freeze.sh <base-ref>
set -euo pipefail

BASE_REF="${1:?usage: check-tool-freeze.sh <base-ref>}"
ROUTES="scripts/site/tool-routes.ts"
# A base from before #1176 holds the table under scripts/dioxus/, and one from
# before ADR-0041 under src/. The base's table is read from wherever it is.
BASE_ROUTES="$ROUTES"
for candidate in "$ROUTES" "scripts/dioxus/tool-routes.ts" "src/constants/tool-routes.ts"; do
  if git cat-file -e "$BASE_REF:$candidate" 2>/dev/null; then
    BASE_ROUTES="$candidate"
    break
  fi
done
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

keys() {
  # Node strips the types; tool-routes.ts has no runtime imports.
  node --input-type=module -e '
    const { TOOL_ROUTES } = await import(process.argv[1])
    if (!TOOL_ROUTES.length) throw new Error("no tools found")
    console.log(TOOL_ROUTES.map((route) => route.key).sort().join("\n"))
  ' "$1"
}

git show "$BASE_REF:$BASE_ROUTES" > "$TMP/base.ts"
cp "$ROUTES" "$TMP/head.ts"
keys "$TMP/base.ts" > "$TMP/base.txt"
keys "$TMP/head.ts" > "$TMP/head.txt"

if ! diff -u --label "$BASE_REF" --label head "$TMP/base.txt" "$TMP/head.txt"; then
  echo "error: tool keys are frozen: the set cannot change in a pull request into main" >&2
  exit 1
fi
echo "Tool keys unchanged ($(wc -l < "$TMP/head.txt" | tr -d ' '))."
