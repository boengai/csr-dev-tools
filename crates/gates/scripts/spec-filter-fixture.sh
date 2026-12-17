#!/usr/bin/env bash
# Proves the spec filter gate fires, through the real reader: check-spec-filter.sh
# must pass the clean fixture, and must fail each other one under
# crates/gates/fixtures/spec-filter with exactly the findings listed here. Then
# Playwright lists what the combined filter selects from a fixture suite.
# Usage: crates/gates/scripts/spec-filter-fixture.sh
set -uo pipefail

root="$(git rev-parse --show-toplevel)"
fixtures=crates/gates/fixtures/spec-filter
missing=0

check() {
  output=$("$root/crates/gates/scripts/check-spec-filter.sh" "$fixtures/$1" "$fixtures/ported.rs" 2>&1)
  status=$?
  echo "$output"
}

# expect_failure <fixture> <findings> <line it must print>...
# <findings> is how many the check must report, so a fixture fails for its own reasons alone.
expect_failure() {
  local fixture="$1" count="$2" reported expected
  shift 2
  check "$fixture"
  if [[ $status -eq 0 ]]; then
    echo "::error::the spec filter check passed $fixture; it should fail it" >&2
    missing=1
  fi
  reported=$(grep -c '^\[spec-filter\] ' <<<"$output")
  if [[ $reported -ne $count ]]; then
    echo "::error::the spec filter check reported $reported findings for $fixture, not $count" >&2
    missing=1
  fi
  for expected in "$@"; do
    if ! grep -qF -- "$expected" <<<"$output"; then
      echo "::error::the spec filter check did not report, for $fixture: $expected" >&2
      missing=1
    fi
  done
}

check clean.ts
if [[ $status -ne 0 ]]; then
  echo "::error::the spec filter check failed clean.ts; it should pass it" >&2
  missing=1
fi

at=e2e/parity/dioxus-filter.ts
expect_failure unsorted.ts 1 \
  "$at:3: text-case-converter comes after word-counter: keep the lines sorted by Tool"
expect_failure duplicate.ts 1 \
  "$at:6: word-counter has two lines; the first is lost"
expect_failure unported.ts 2 \
  'word-counter: is ported but has no line in the Dioxus spec filter' \
  'url-parser: has a line in the Dioxus spec filter but is not in the ported-Tool list'
expect_failure multi-line.ts 1 \
  "$at:2: text-case-converter's entry must be one line, holding nothing else"
expect_failure shared-line.ts 2 \
  "$at:2: text-case-converter's entry must be one line" \
  "$at:2: word-counter's entry must be one line"
# word-counter is deleted after the object; url-parser and json-formatter come in beside the lines.
expect_failure outside-the-lines.ts 11 \
  "$at:2: only \`import type\` lines" "$at:3: only \`import type\` lines" "$at:11: only \`import type\` lines" \
  "$at:6: only a \`'<tool>': { grep, testMatch }\` entry may be in JOURNEYS" \
  "$at:7: only a \`'<tool>': { grep, testMatch }\` entry may be in JOURNEYS" \
  'url-parser: JOURNEYS holds it, but no line of the object does' \
  'json-formatter: JOURNEYS holds it, but no line of the object does' \
  'word-counter: has a line, but JOURNEYS does not hold it' \
  'word-counter: is ported but has no line' \
  'url-parser: has a line in the Dioxus spec filter but is not in the ported-Tool list' \
  'json-formatter: has a line in the Dioxus spec filter but is not in the ported-Tool list'
# Each of these replaces, or could replace, what a line says after the object: a second
# declarator, a new row, a write through another name, and one only some runs reach.
other='only `import type` lines and the `export const JOURNEYS` object may be in the filter'
expect_failure rewritten.ts 6 \
  "$at:3: $other" "$at:8: $other" "$at:9: $other" \
  "$at:10: $other" "$at:11: $other" "$at:12: $other"
# Five rows that work their value out, and three of their Tools are not ported.
computed='row must be written out'
expect_failure computed.ts 8 \
  "$at:5: text-case-converter's $computed" "$at:6: word-counter's $computed" \
  "$at:7: x-spread's $computed" "$at:8: y-called's $computed" "$at:9: z-twice's $computed" \
  'x-spread: has a line in the Dioxus spec filter' 'y-called: has a line in the Dioxus spec filter' \
  'z-twice: has a line in the Dioxus spec filter'
expect_failure bad-rows.ts 5 \
  'text-case-converter: persistence.spec.ts is not a spec file in e2e/' \
  'text-case-converter: tex-tools.spec.ts is not a spec file in e2e/' \
  'text-case-converter: grep has the flags `i`' \
  'word-counter: names no spec file in testMatch' \
  'word-counter: needs a RegExp as its grep'
expect_failure backreference.ts 1 \
  'word-counter: grep has a backreference'

check not-an-object.ts
if [[ $status -eq 0 ]] || ! grep -qF 'JOURNEYS must be exported as an object literal' <<<"$output"; then
  echo "::error::the reader did not refuse not-an-object.ts" >&2
  missing=1
fi

# The combined filter, as Playwright applies it: each line's grep picks only in
# that line's files. So no Beta in shared.journey.ts and no Alpha in
# other.journey.ts, which the other line's grep would pick, and nothing in the nested
# file of the same name, which testMatch alone takes in. Listing runs no test.
expected="[journeys] › other.journey.ts › Beta › converts
[journeys] › other.journey.ts › Beta › fits a mobile viewport
[journeys] › shared.journey.ts › Alpha › converts
[journeys] › shared.journey.ts › Alpha › fits a mobile viewport
[journeys] › shared.journey.ts › Gamma › converts
[journeys] › shared.journey.ts › Gamma › fits a mobile viewport
[phone-journeys] › other.journey.ts › Beta › fits a mobile viewport
[phone-journeys] › shared.journey.ts › Alpha › fits a mobile viewport
[phone-journeys] › shared.journey.ts › Gamma › fits a mobile viewport"
output=$(cd "$root" && pnpm exec playwright test -c "$fixtures/combined/playwright.config.ts" \
  --list --project=journeys --project=phone-journeys 2>&1)
status=$?
echo "$output"
listed=$(grep -E '^ +\[' <<<"$output" | sed -E 's/^ +//; s/:[0-9]+:[0-9]+ / /' | LC_ALL=C sort)
if [[ $status -ne 0 ]] || ! diff <(LC_ALL=C sort <<<"$expected") <(echo "$listed"); then
  echo "::error::the combined spec filter does not select what each line should" >&2
  missing=1
fi

# On Windows the title's file has backslashes, which a listing here cannot show.
if ! (cd "$root" && node --input-type=module) <<'EOF'; then
import { combineJourneys } from './e2e/parity/dioxus-journeys.ts'

const { grep } = combineJourneys([{ grep: /Home Page/, testMatch: ['platform/home.spec.ts'] }])
for (const file of ['platform/home.spec.ts', 'platform\\home.spec.ts']) {
  if (!grep.test(`journeys ${file} Home Page loads`)) throw new Error(`the combined grep drops ${file}`)
}
// Playwright joins the titles with spaces, and a title may hold a line break: the line's pattern
// must still be found after it, or its test is silently dropped.
if (!grep.test('journeys platform/home.spec.ts Setup\nthe Home Page loads')) {
  throw new Error('the combined grep drops a test whose title has a line break')
}
if (grep.test('journeys platform/other.spec.ts Setup\nthe Home Page loads')) {
  throw new Error('the combined grep picks a test of a file the line does not name')
}
EOF
  echo "::error::the combined spec filter drops a nested spec file's tests with one of the path separators, or a title with a line break" >&2
  missing=1
fi

[[ $missing -eq 0 ]] && echo "Spec filter fixtures: the clean one passed, and each rule fired, and the combined filter held each line to its files."
exit $missing
