#!/usr/bin/env bash
# Proves logic-pdf-decrypt's log level assert fires (#857, #851): the crate listens
# for lopdf's `warn!` to learn that a decryption failed, so a build that compiles
# `warn!` out must be refused, with the assert's message. Cargo must refuse each of
# `log`'s four `max_level_*` features that do (`max_level_off`, `max_level_error`
# and their `release_` forms; features unify across the whole build). The `release_`
# ones bite only in a release build, which a debug test run never sees, so those
# are built with `--release`. Two builds that must pass keep the fixture honest: the
# plain one, and a `release_` feature in a debug build (the case #346 found that no
# test caught). Deleting the assert makes this fail. A check compiles the crate's
# `const` assert as a build does.
# Usage: crates/gates/scripts/pdf-decrypt-log-fixture.sh
set -uo pipefail

cd "$(git rev-parse --show-toplevel)"
missing=0
# A fragment of the assert's message (crates/logic/pdf-decrypt/src/failures.rs).
MESSAGE='compiles `warn!` out (a `max_level_*` feature), so logic-pdf-decrypt cannot hear lopdf fail to decrypt'

# check <cargo flags>...: the crate, checked with them. Sets $output and $status.
check() {
  output=$(cargo check -p logic-pdf-decrypt "$@" 2>&1)
  status=$?
}

# expect_refused <log feature> [cargo flags]...
expect_refused() {
  local feature="$1"
  shift
  check --features "log/$feature" "$@"
  if [[ $status -eq 0 ]]; then
    echo "::error::logic-pdf-decrypt built with log/$feature $*; it must be refused" >&2
    missing=1
  elif ! grep -qF -- "$MESSAGE" <<<"$output"; then
    echo "$output"
    echo "::error::logic-pdf-decrypt failed with log/$feature $*, but not with the assert's message" >&2
    missing=1
  fi
}

# expect_built <log feature or ''> [cargo flags]...
expect_built() {
  local feature="$1"
  shift
  check ${feature:+--features "log/$feature"} "$@"
  if [[ $status -ne 0 ]]; then
    echo "$output"
    echo "::error::logic-pdf-decrypt did not build with ${feature:-no log feature} $*; it must" >&2
    missing=1
  fi
}

expect_built ''
expect_built release_max_level_off
for feature in max_level_off max_level_error; do
  expect_refused "$feature"
  expect_refused "$feature" --release
done
for feature in release_max_level_off release_max_level_error; do
  expect_refused "$feature" --release
done

[[ $missing -eq 0 ]] && echo "logic-pdf-decrypt log level fixture: each max_level feature that compiles out warn! was refused, with the assert's message."
exit $missing
