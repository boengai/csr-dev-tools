#!/usr/bin/env bash
# Prints the gated packages (ADR-0036 §1), one per line: every member under
# crates/ except the gates crate's fixtures, and each wasm/crates wrapper that
# depends on a logic crate. Mirrors `Workspace::gated` in src/workspace.rs.
#
# With `--specs`, each line is `name@version` instead. A split wrapper keeps
# its package name (ADR-0035 §5), and `uuid` and `csv` share theirs with
# crates.io packages in the tree, so a bare name is ambiguous to `cargo
# clippy` and `cargo test`. `cargo fmt` takes only bare names (#287).
set -euo pipefail

specs=false
if [[ "${1:-}" == "--specs" ]]; then
  specs=true
fi

ROOT="$(git rev-parse --show-toplevel)"
cargo metadata --no-deps --offline --format-version 1 --manifest-path "$ROOT/Cargo.toml" |
  jq -r --arg root "$ROOT/" --argjson specs "$specs" '
    .workspace_members as $members
    | .packages[]
    | select(.id as $id | $members | index($id))
    | (.manifest_path | ltrimstr($root)) as $manifest
    | select(
        ($manifest | startswith("crates/") and (startswith("crates/gates/fixtures/") | not))
        or ($manifest | startswith("wasm/crates/")) and any(.dependencies[]; .name | startswith("logic-"))
      )
    | if $specs then "\(.name)@\(.version)" else .name end' | sort
