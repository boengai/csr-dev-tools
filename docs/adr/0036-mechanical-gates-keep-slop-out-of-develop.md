# ADR 0036 — Mechanical gates keep slop out of `develop`

- **Status:** Accepted
- **Date:** 2026-11-27

## Context

The map ([issue 5](https://github.com/boengai/csr-dev-tools/issues/5))
puts "prevent slop code" first among its four priorities. Slop is code
that passes the compiler but nobody chose deliberately: duplicated Tool
logic, `unwrap()` in UI paths, copied components instead of a shared shell,
dead code, and comments that restate the code. The map says it is kept out
by mechanical gates in CI, not by review alone, and that each port lands as
a small PR. Most ports will be written by agents.
[What are the anti-slop gates?](https://github.com/boengai/csr-dev-tools/issues/25)
owns that priority. It was decided in conversation on 2026-11-27.

- **What earlier decisions handed to it:**
  - ADR-0031: `expect` in UI paths, and the spike's single 360-line
    file-processor component.
  - ADR-0033: the lint that keeps Tool code off `wasm_bindgen`, `js_sys`
    and `web_sys`; the CSP-violation check (Decision 6); and a byte ceiling
    for each bridge and worker file.
  - ADR-0034: four rules. No `class`, `style` or `extends =
    GlobalAttributes` on a common component. No style written from a timer
    or an animation-frame loop. No `style: "…"` string and no `<style>` in
    our own code. No `dioxus-primitives` or `dioxus-motion`.
  - ADR-0035: lint levels, per-module byte ceilings, the wording of the
    layout guard that the sealed `ToolView` makes possible, rustfmt
    settings, and cargo-deny as a second layer under the allowlist test.
  - `docs/ux/parity.md`: what a port PR contains, its template, and the
    merge gates.
- **How the repository is set up:**
  - The `develop` ruleset requires one check, `ci`, and 0 approvals. There
    is no CODEOWNERS file.
  - Agents open PRs from the maintainer's own account, so a required
    approval cannot be met: an author cannot approve their own PR.
  - `ci.yml` exists on both `main` and `develop`, and syncs from `main`
    arrive by merge commit.
  - GitHub reads PR templates only from the default branch, which is
    `main`.
- **What was measured** on 2026-11-27, with rustc and Clippy 1.100.0,
  rustfmt 1.11.0, dx 0.7.10 and scratch crates on Dioxus `=0.7.10`:
  - `unwrap_used`, `expect_used` and `disallowed-methods` fire inside
    `rsx!`: in attributes, in brace expressions and in event-handler
    closures, on both wasm32 and the host target.
  - A `disallowed-methods` entry for `dioxus_document::eval` catches it
    through `dioxus::document` and through the prelude. It misses the
    trait method `dioxus_document::Document::eval`, which needs its own
    entry.
  - `too_many_lines` never checks a `#[component]` function.
  - `unsafe_code`, `allow_attributes` and
    `allow_attributes_without_reason` ignore what macros emit. The
    expansion of `#[component]`, `rsx!` and `#[wasm_bindgen]` holds 89
    `#[allow]`s and 46 unsafe items, and none of them fired.
  - A member without `[lints] workspace = true` gets none of the workspace
    lints. Cargo warns about a missing `[lints]` table, but `cargo metadata`
    does not say whether a member inherits. The warning is raised for every
    member, even one a command does not select, so `build.warnings =
    "deny"` fails while any `wasm/` crate lacks the table.
  - Stable rustfmt cannot group imports (`group_imports` and
    `imports_granularity` are nightly only), and it does not format inside
    `rsx!`. `dx fmt --check` rewrites the files while it fails, and a
    per-file error does not fail it.
  - `dead_code` never reports a `pub` item of a library crate, and no
    mature tool finds `pub` items that no other crate uses.
  - jscpd 5.4.3 detects copied Rust. It finds a renamed copy only with
    `--ignore-identifiers`.
  - cargo-deny 0.22.1 on today's `wasm/` tree finds 24 duplicate versions,
    all under `pdf`, and 8 crates under BSD, Zlib, 0BSD or CC0 licences.
  - cargo-shear 1.14.1 finds `pdf`'s unused `typst-library`, which cargo's
    own `unused_dependencies` lint misses.
  - cargo-mutants 27.1.0 runs on stable, and `--in-diff` mutates only the
    lines a diff touches.
  - `Instant::now`, `SystemTime::now`, `thread::spawn` and `thread::sleep`
    trap when called in a `wasm32-unknown-unknown` module.
  - The existing `wasm/crates` hold 29 non-test `unwrap` and `expect`
    calls, and 1,862 pedantic warnings, 1,336 of them
    `unreadable_literal`. A text search would count 28 more in `parsers`,
    which has its own `expect` method.

## Decision

### 1. Scope

- **Everything under `crates/`** is held to the gates from its first
  line. Its members, and the thin wrappers of split crates, are the gated
  packages. Each cargo-based gate (Clippy, rustfmt, cargo-shear, the
  manifest checks) runs over them by name, never over the whole
  workspace.
- **The TypeScript under `crates/bridges/js` and `scripts/dioxus`** gets
  the repository's oxlint and oxfmt checks.
- **`wasm/crates/*`** is not held to them while it stays as it is on
  `main`, so merges from `main` stay clean. When a crate is split
  (ADR-0035 §5), the logic that moves into `logic-<name>` and the thin
  wrapper left behind must pass every gate in that PR. The wrapper is a
  gated package from then on.

### 2. Where the gates run

- **A new workflow, `.github/workflows/dioxus.yml`,** exists on `develop`
  only. Its job is named `dioxus`, and it is a required check on
  `develop`. A second workflow, `pr-body.yml`, checks the PR title and
  body (section 9). Its check, `pr-body`, is required too.
- **`ci.yml` is not extended.** It exists on both branches, so every sync
  from `main` would risk a conflict in it.
- **Neither workflow has path filters.** A required check that is skipped
  leaves the PR stuck. `pull_request` runs read the workflow from the
  merge commit, so the `main` → `develop` sync PRs run it too.

### 3. Gate files and exemptions

- **A gate file is a file that decides what CI accepts.** They are:
  - the root `Cargo.toml` (it holds `[workspace.lints]` and
    `[workspace.dependencies]`), `clippy.toml`, `rustfmt.toml`,
    `deny.toml` and the jscpd config;
  - the `gates` crate (section 6);
  - the byte-ceiling file, the a11y baseline and the post-migration CSP;
  - the workflows, and the PR templates the body check reads.
- **A `port` or `shell` PR may change a gate file only by adding rows for
  its own Tool,** such as its byte ceilings. Any other change to a gate file is a
  PR of its own, of kind `gates`. A CI check fails a PR that mixes gate
  files with other code.
- **An exemption is an `#[expect(lint, reason = "…")]`** on the smallest
  item. `#[allow]` is denied, and so is a crate-level `#![expect]` in a
  Tool crate.

### 4. PR kinds, bounded by paths

- **Every PR has a kind, told by its title prefix,** and a CI check
  matches the files it changes against that kind. The kinds are `port`,
  `split`, `shell`, `foundation`, `gates`, `docs` and `sync`.
  `docs/quality/gates.md` lists each kind's prefixes and paths.
- **A `port(<key>)` PR ports exactly one Tool.** It touches ADR-0035's
  set of files, the logic it adds for that Tool, and new rows for that
  Tool only. Any change to `ui`, `platform`, `bridges` or `persist`, or to
  logic another ported Tool already uses, lands first, in its own PR.
- **A `split(<crate>)` PR moves a `wasm/` crate's logic into
  `logic-<name>`** and leaves the thin wrapper. It holds no Dioxus Tool,
  and React's tests prove it. This changes ADR-0035's consequence that
  "the PR also moves that crate's logic" in the port: the move is now its
  own PR, merged before the port.
- **A `shell(<layout>)` PR adds one shell and its first Tool,** as proof.
  A shell with no user is untested design.
- **There is no hard cap on lines.** The path rule is the bound, and a
  large diff only raises a warning.
- **The workspace skeleton PR,** which adds the gates themselves, is
  one PR the path check and the mixing rule cannot judge. It is reviewed
  by hand. So is each PR that brings in a deferred gate together with
  the code it judges (amended below).

### 5. Lints

- **Lint levels live in the root `[workspace.lints]`,** and every gated
  member sets `lints.workspace = true`. Cargo's metadata does not show
  inheritance, so the `gates` crate reads each member's manifest.
- **CI denies every warning** in the gated packages, with Clippy's
  `-D warnings`. `build.warnings = "deny"` is not used: the untouched
  `wasm/` crates have no `[lints]` table, and cargo's warning about that
  would fail every run. The `gates` crate's inheritance check covers a
  gated member without the table.
- **Clippy:** `all` and `pedantic` are denied, with a short list of named
  pedantic exemptions. `nursery` and `cargo` stay off. Restriction lints
  are picked one by one, aimed at the slop the map names:
  - panics (`unwrap_used`, `expect_used`, `panic`, `todo`,
    `unimplemented`, `string_slice`), because `wasm-release` aborts on a
    panic and one panic kills the page;
  - leftovers and swallowed results (`dbg_macro`, `print_stdout`,
    `print_stderr`, `let_underscore_must_use`);
  - exemptions (`allow_attributes`, `allow_attributes_without_reason`).
- **rustc:** `unsafe_code` is forbidden everywhere, and `unreachable_pub`
  is denied. `forbid` cannot be lifted by an `#[expect]`, so if `platform`
  ever needs unsafe code, a `gates` PR changes the level. No tool reliably finds unused `pub` items, so the public
  surface is kept minimal instead.
- **`clippy.toml` bans methods.** It bans the browser escapes ADR-0035
  names: both `eval` paths, `as_web_event`, `try_as_web_event`,
  `get_web_file` and the event-data `downcast` methods. ADR-0033's rule
  that Tool code never imports `wasm_bindgen`, `js_sys` or `web_sys` needs
  no lint of its own: ADR-0035's allowlist keeps those crates out of a
  Tool's dependencies. It also bans the
  `std` calls that panic on `wasm32-unknown-unknown`. `platform`'s own
  conversions use an `#[expect]` at each call site. `platform` has no
  `clippy.toml` of its own, because a nested one replaces the root one
  and the two would drift.

The full lists are in `docs/quality/gates.md`.

### 6. A `gates` crate holds the custom checks

- **`crates/gates` (package `gates`, `publish = false`) is a test-only
  crate** outside ADR-0035's nine layers. Nothing depends on it. It reads
  code with `syn` and `dioxus-rsx =0.7.10`, and manifests with
  `cargo_metadata` and `toml`.
- **It holds ADR-0035's layer allowlist** and four-set check, the lint
  inheritance check, and the source rules Clippy cannot reach:
  - ADR-0034's rules on props, `style` strings and `<style>` elements;
  - one Tool entry per Tool crate, and no `#[component(lazy)]`;
  - no path from a Tool into `ui`'s app-only items, which is the React
    guard's "builds no dialog of its own";
  - size: a `#[component]` body is at most 80 lines, standing in for
    `too_many_lines`, and a source file is at most 300 lines, not
    counting its tests;
  - comments: no commented-out code, and every `TODO` names an issue.
- **The allowlist denies `dioxus-primitives` and `dioxus-motion` by name**
  for every member, in every kind of dependency. cargo-deny does not repeat
  the ban, so the rule has one home.

### 7. The layout guard is a type

- **`ToolView<L>` carries a layout marker.** Each shell returns its own
  marker, and `ToolFrame` returns `Custom`.
- **The `ui` entry macro asserts, at compile time,** that the marker
  matches the Tool's layout in the registry. For example:
  "`hash-generator` is a `transformer` Tool in tool-routes.ts, so its
  entry must return `TransformerShell`'s view".
- **The registry generator copies `layoutOptOutAdr`,** and the `gates`
  crate checks that the named ADR file exists.
- **The guard's wording:** *A Tool entry returns the view of the shell its
  registry layout names. Only a `custom` Tool returns `ToolFrame`'s view,
  and its registry entry names the ADR that says why.*

### 8. Each gate proves that it fires

- **Each custom check has a committed fixture that must fail,** and CI
  checks that it does fail. The custom checks are the path check, the
  allowlist, the source rules and the ceiling check.
- **The denied Clippy lints share one fixture crate,** with one violation
  per lint. CI checks that each lint's name appears in the output.

A gate that silently matches nothing looks the same as one that passes.

### 9. Tests, mutation testing and the PR body

- **Every case in a Tool's React spec gets a Rust test** with the same
  input and expected output. The PR body maps each case to its test.
- **Mutation testing replaces a coverage percentage.** cargo-mutants runs
  `--in-diff` on every changed logic crate and on `persist`. No mutant may
  survive on a changed line. A `split` PR moves files with `git mv` and
  feeds a rename-aware diff, so only lines that really changed are judged.
  The whole-crate run is a report, and its gaps become follow-up issues.
- **`pr-body` checks the title and body** against the templates in
  `docs/quality/pr/`. The templates live on `develop`, because GitHub
  would read them only from `main`. Agents pass them with `gh pr create
  --body-file`. The check requires:
  - the kind prefix;
  - the kind's headings;
  - for a `port` or `shell` PR, the case-mapping table;
  - for every kind but `sync`, the automated-review section;
  - the hand-check boxes, which the maintainer ticks.

### 10. Review and merge

- **The automated reviewer runs first.** The agent that wrote the PR runs
  the `code-review` skill against `develop` before opening it. The
  findings and their outcomes go in the PR body. It looks for what no gate
  can see, for example (the full checklist is in `docs/quality/gates.md`):
  - comments that restate the code;
  - names that say nothing;
  - options and parameters added "in case";
  - empty `#[expect]` reasons;
  - style written from a timer.
- **Only the maintainer merges into `develop`.** Agents never merge. The
  merge is the human check: the parity hand check from `parity.md`, every
  new `#[expect]`, every gate-file change and new dependency, and one
  read of the diff.

### 11. Other gates

- **Formatting:** stable rustfmt only. CI runs `dx fmt` in each crate that
  has `rsx!`, then `cargo fmt` over the gated packages, then
  `git diff --exit-code`. An
  `error` line from `dx fmt` fails the job too.
- **Dependencies:** adding a crate, or running `cargo update`, is a
  `gates` PR. cargo-deny checks `app`'s tree for duplicate versions, and
  every tree for sources, licences and advisories. It does not check the
  layers: ADR-0035's allowlist is the only layer gate. cargo-shear and
  cargo's `unused_dependencies` lint find unused dependencies.
- **Copied code:** jscpd runs over `crates/` and starts at zero clones,
  with no baseline. A clone is fixed by moving the code down into
  `ui/kits` or a logic crate.
- **CSP:** the Dioxus Playwright project serves the build under the
  post-migration CSP, and a shared fixture fails any test that sees a
  `securitypolicyviolation` event. This is ADR-0033 Decision 6.
- **Bytes:** every wasm module, bridge file and worker file gets a row in
  the ceiling file described in `docs/perf/budgets.md`, under its rules.
  Because the ceiling file is a gate file, raising a ceiling is now a
  `gates` PR, not an edit inside the PR that needs it.

### 12. When the gates are built

- **One build issue, "Build the anti-slop gates",** builds them. It is a
  sub-issue of the map and blocks the first `port` and `shell` PRs.
- **It lands with the workspace skeleton,** the first Dioxus code on
  `develop`, so every later line is held to the gates from the start. It
  may take several `gates` PRs.

## Considered options

- **Extending `ci.yml`.** It is shared with `main`, so the Dioxus steps
  would conflict on every sync.
- **A separate workflow that is not required.** It would not block a
  merge.
- **Holding `wasm/crates` to the gates now.** Every fix would diverge from
  `main` and conflict on sync. The code is held to the gates when it moves
  instead.
- **`build.warnings = "deny"`.** It fails on the `wasm/` crates' missing
  `[lints]` table even when they are not selected, so it would force
  edits to crates that must stay as on `main`.
- **`#[allow]` with a reason.** An `#[allow]` that no longer applies stays
  silent. An `#[expect]` fails once its lint stops firing.
- **Nightly rustfmt for import grouping.** It would add a second pinned
  toolchain for cosmetics.
- **A text-search source checker.** It miscounts `parsers`' own `expect`,
  and it cannot tell `rsx!` attributes from strings.
- **A coverage percentage.** Agents meet a number with tests that assert
  little. Mutation testing checks that the tests catch changes.
- **A template on `main`.** `main` takes bug fixes only, and the template
  would be unenforced text.
- **An AI reviewer in CI.** It would need secrets and cost on every push.
  This is revisited after the first ten ports.
- **A jscpd baseline.** There is no Dioxus code yet, so a baseline would
  only record clones that one of our own PRs added.
- **One PR for both the logic move and the port** (ADR-0035 as written).
  React's tests can prove the move alone. Put together, the move hides
  inside a large diff.

## Consequences

- **Every PR into `develop` waits on three required checks:** `ci`,
  `dioxus` and `pr-body`.
- **A port PR's reach is mechanical:** one Tool crate, the logic it uses,
  and its own rows. A missing `ui` part means a `foundation` or `shell` PR
  first.
- **Gate changes are visible.** They never arrive inside a port. This
  changes one rule in `docs/perf/budgets.md`: a ceiling is no longer
  raised in the same PR.
- **Agents cannot merge,** so the maintainer's hand check is on the path
  of every Tool.
- **Some slop is caught only by review:** comments that restate the code,
  style from a timer, `pub` items no other crate uses, and empty
  `#[expect]` reasons.
- **The first split of each crate** fixes its non-test `unwrap`s, runs
  `clippy --fix` for `unreadable_literal`, and files one mutation-gap
  issue.
- **Tool glue that looks alike may trip jscpd.** That is read as a missing
  shell API, not as noise.
- **Handed on:**
  - the build → the "Build the anti-slop gates" issue;
  - agent and contributor docs that teach the gates → the map's docs item;
  - an AI reviewer in CI → after the first ten ports.

## Not verified

- cargo-mutants' run time on a real logic crate was not measured.
- jscpd's false-positive rate on real Tool glue is unknown.

## Amended when the gates were built

[Build the anti-slop gates](https://github.com/boengai/csr-dev-tools/issues/57)
checked three of the items above on 2026-11-27, with rustc 1.100.0:

- **`dioxus-rsx =0.7.10` works as a library.** Its `CallBody` parses an
  `rsx!` body taken from `syn`, and it tells a literal `style: "…"`
  attribute and a `style {}` element apart from an expression. The
  source rules use it as decided.
- **The event-data `downcast` paths are filled into `clippy.toml`:** one
  `dioxus_html::<Type>Data::downcast` for each of the 21 event-data types,
  plus `PlatformEventData::downcast`, `PlatformEventData::downcast_mut` and
  `TouchPoint::downcast`. The browser escapes are
  `dioxus_web::WebEventExt::as_web_event`,
  `dioxus_web::WebEventExt::try_as_web_event` and
  `dioxus_web::WebFileExt::get_web_file`. Each entry fires through
  `dioxus`'s re-exports, proven by the Clippy fixture
  (`crates/gates/fixtures/clippy`).
- **`taiki-e/install-action` has no manifest for jscpd or dx** (v2.90.11).
  Both come through the action's pinned `cargo-binstall` fallback, at
  `jscpd@5.4.3` and `dioxus-cli@0.7.10`. That pins their version but not
  a checksum, so ADR-0031's condition 3 holds only partly for these two.
  cargo-deny, cargo-shear and cargo-mutants have prebuilt, checksummed
  manifests.

Two findings changed the build:

- **Cargo rejects a member glob that matches nothing.** `crates/logic/*`,
  `crates/tools/*` and `crates/workers/*` each match a `README.md` until
  the first crate lands, and cargo skips it because it is not a
  directory. The READMEs are gate files: deleting one breaks the
  workspace.
- **`allow-unwrap-in-tests` covers only `#[test]` functions,** not the
  helpers of an integration test. Helpers return a `Result`, and the
  test unwraps it.

**A `main` → `develop` sync runs both checks.** The first sync after
the gates landed,
[#67](https://github.com/boengai/csr-dev-tools/pull/67) on 2026-11-28,
ran `dioxus` and `pr-body` from `develop`'s workflows, and both passed.
It came from a branch rather than from `main`, because it had conflicts
to resolve. `pr-body` accepts such a branch only when it merges `main`
into `develop` ([#66](https://github.com/boengai/csr-dev-tools/pull/66)):
the branch must bring `main` commits `develop` lacks, and hold `develop`
commits `main` lacks.

Some gates judge code that does not exist yet, so the first slice
(#63) could not build them. A gate with nothing to judge would pass over
nothing, so each one is a `dioxus.yml` step that fails once its code
appears:

| Deferred gate | Fails once this exists |
|---|---|
| The Dioxus build, the byte ceilings and their row check, and the CSP run with its Playwright fixture | `crates/app` |
| oxlint, oxfmt and the npm licence check | `crates/bridges/js` or `scripts/dioxus` |

**A deferred gate lands in the PR that brings in its code.** Neither half
can land alone: the code fails the deferred step, and the gate has
nothing to run against. That PR mixes gate files with code, so, like the
skeleton PR, it is titled `gates: …`, the path check fails on its code
files, and the maintainer reviews it by hand. Its body names the
deferred gate it builds and shows the gate's must-fail fixture failing.
It holds only the smallest code the gate needs, such as an `app` crate
that renders an empty shell. Everything after it lands under the normal
kinds. The `const` layout assertion waits in the same way, for `ui`'s
entry macro, but it is a compile-time check inside `ui` rather than a
CI step, so its `ui(…)` PR stays an ordinary `foundation` PR.

## Amended when the app gates were built

[Build the deferred anti-slop gates](https://github.com/boengai/csr-dev-tools/issues/70)
built the first row of the deferred table above on 2026-11-28, with the
first `crates/app`: an app that renders an empty shell, and an empty
ported-Tool list. That row now runs in `dioxus`: the Dioxus build, the
byte check with its row check, the CSP run with its fixture, and the
ported-Tool list reader. The second row, the TypeScript and npm licence
gates, still waits for `crates/bridges/js` or `scripts/dioxus`. The
`const` layout assertion still waits for `ui`'s entry macro, so the first
item of "Not verified" stands.

What building it found:

- **The specs import `test` from `@playwright/test`,** and a port never
  edits them, so no import can bring a fixture to them. The Dioxus
  Playwright config has its own tsconfig, which maps `@playwright/test` to
  the fixture (`e2e/parity/csp.ts`). The fixture imports the real module
  by its path. With its must-fail check unmarked, a run showed the fixture
  failing that check on its inline script.
- **The fixture listens on pages only.** A `securitypolicyviolation`
  inside a worker fires on the worker, and the fixture does not see it.
- **Page bytes are measured from the build, not by the perf harness.** A
  page's row is its HTML, the files the HTML loads and the main module
  (`docs/perf/budgets.md` → "CI on `develop`").
- **A module's file names the function it loads, not the loader's module
  name.** In dx 0.7.10 and `wasm-split-macro` 0.7.10, a `lazy_loader!`
  module is written as `module_<n>_<function>`, so a Tool's module is
  `module_<n>_HashGeneratorEntry`. Its row is keyed by that entry
  (`wasm:HashGeneratorEntry`, ADR-0035 §7's name), not by
  `hash_generator`. The spike's names carried a 32-hex suffix only because
  it split routes. This was read from the source; the first port sees it
  in a build.
- **Every shared chunk is named `chunk_<n>_split`,** and `<n>` can move
  between builds, so all chunks share one row, `wasm:chunks`. An empty app
  built with `--wasm-split` already emits one.
- **dx keeps old files in its output,** so the build empties it first.
- **The ported-Tool list is a `ported_tools![…]` invocation of string
  keys.** Its macro emits nothing yet. The routes and the Tool entry match
  come with the first `shell` PR, which brings in `ui` and the registry.
- **The first ceilings are a local macOS build's sizes, rounded up to the
  next KiB.** `dioxus` is a required check, so if the Linux build in CI
  does not fit them, this PR corrects them from the rows the CI log prints.
- **A planned jump of more than 2% takes a label.** The 2% rule covers
  `wasm:main` and `page:/` from an empty shell, so the PR that first adds
  the router or `ui` to main grows both far past it. No PR kind can lift
  that rule, and raising a ceiling cannot pre-approve the jump, because
  ceilings keep headroom that the 2% rule bounds per PR. The maintainer
  adds the `bytes-jump-accepted` label instead, and the jump then warns
  rather than fails. The ceilings still hold. The byte check reads labels
  live, so adding the label and re-running `dioxus` is enough. It covers
  only the commits the maintainer saw: it counts when it was last added
  after the PR's head was committed. Agents never add it, as they never
  tick the hand check.

## Amended when the registry generator was built

[Generate the registry from tool-routes.ts](https://github.com/boengai/csr-dev-tools/issues/82)
built the second row of the deferred table on 2026-11-28. It came with the
first code under `scripts/dioxus`: the generator that writes
`crates/registry/src/generated.rs` (ADR-0035 §6), and a `registry` crate
with an empty storage-key table. `dioxus` now runs oxlint and oxfmt over
`crates/bridges/js` and `scripts/dioxus`, the npm licence rule, their
must-fail fixture, and a check that regenerating the registry leaves no
diff.

What building it found:

- **`scripts/dioxus` has no npm package to judge.** The generator imports
  `tool-routes.ts` and Node's built-ins, and Node 24 runs the TypeScript
  itself. So the licence rule has two halves. A directory with no
  `package.json` may import no npm package, which a gate-owned oxlint
  config checks (`crates/gates/oxlint-no-npm.json`). A directory with one
  has its packages judged against `deny.toml`'s allow list by
  `npm_licences.rs`, which is proven on a fixture now. Feeding a directory's
  packages to it lands with the first `package.json`, and until then the
  gate fails on one rather than passing over it.
- **The root `package.json` is not judged.** It is React's, and its
  production tree holds LGPL-3.0, EPL-2.0, Unlicense and `Unknown`
  packages today.
- **A spec file may import its test runner.** `*.spec.ts` files are
  exempt from the import ban, because the licence check covers production
  packages only (`--prod`).
- **The generated file is exempt from the 300-line source rule.** It holds
  one row per Tool. Clippy's `too_many_lines` is met by data in constants
  rather than functions, so a key's row is found by its `ToolKey`
  discriminant, not by an 84-arm `match`.
- **Only `tool-routes.ts` is generated so far.** `CATEGORY_ORDER`,
  `RENAMED_KEYS`, `SITE_ORIGIN` and the home page's head tags live in
  files Node cannot import without editing `src/` (`tool-registry.ts`
  loads React, the others are not exported). The `registry(…)` PR that first needs them
  cannot edit `src/`, so the move that makes them importable lands on
  `main` first and reaches `develop` through a `sync`, or the generator
  reads them as text, as the `gates` crate reads `tool-routes.ts`.
- **The category and layout enums come from typed records in the
  generator,** so a new category or layout in `tool-routes.ts` fails the
  typecheck until it has a Rust variant.

## Amended when the hand check was dropped

On 2026-11-29 the hand-check boxes left the PR templates, and `pr-body`
stopped requiring them ticked (§9). This overrides §9's last bullet and the
`bytes-jump-accepted` paragraph's "as they never tick the hand check".

- **Why.** `pr-body` is a required check on `develop`, and it failed on
  every PR until the maintainer ticked the boxes, as the last step before
  merging. So every open PR showed red, and agents and reviewers reported
  "green except hand-check". A real `pr-body` failure looked the same as
  one waiting for ticks. The ticks themselves proved nothing an agent
  could not also write, which `docs/quality/gates.md` already said: "a
  reminder, not a guarantee".
- **What stays.** Only the maintainer merges into `develop` (§10), and the
  merge is the hand check. What the maintainer checks before merging is
  listed once, in `docs/quality/gates.md` → "The maintainer", and the
  parity steps stay in `docs/ux/parity.md` → "The reviewer's hand check".
  `pr-body` still checks the kind, the headings, the case-mapping table
  and the automated review, which the agent fills in.
- **What is lost.** Nothing in a PR records that the hand check was done.
  The merge is that record.
- **Open PRs** whose body still has a `## Hand check` section pass: the
  check asks only for the template's headings, and ignores extra ones.

## Amended when the bridge gates were built

[Issue 275](https://github.com/boengai/csr-dev-tools/issues/275) built them
on 2026-11-29, with the first package under `crates/bridges/js`: a probe
bridge and its URL in `platform`. It also took over what
[#70](https://github.com/boengai/csr-dev-tools/issues/70) had left of the
npm licence check, the feed from a package to the judge. The bridge gates
had no row in the table of deferred gates: nothing failed when bridge code
appeared, except the byte check's stray-file rule and the TypeScript gates'
refusal of a `package.json`.

What building it found, besides
[ADR-0033's amendment](0033-engine-split-and-interop-boundary.md#amendment-2026-11-29-how-a-bridge-is-built-and-shipped):

- **A licence listing can pass over nothing, or over the wrong tree.** With
  pnpm 10.11.0, `pnpm -C <dir> licenses list` lists the whole workspace,
  React's LGPL and `Unknown` packages included. A `--filter` that matches
  nothing exits 0 with no output, and `./<dir>` in a filter is resolved
  against the working directory, not against `-C`. So the feed filters from
  the workspace root with `--fail-if-no-match`, and every `dependencies`
  entry must be in the listing.
- **The licence rule had a hole for a bundler.** Vite resolves an import by
  walking up to the root `node_modules`, so a bridge could bundle one of
  React's packages that its own tree does not list. The output check reads
  the package's sources for that.
- **An import is not the only way into a bundle.** Review of the gates' PR
  found that an eager `import.meta.glob` inlines files and leaves no import.
  With Vite 8.3.4 so do `require`, and some `import()` and
  `new URL(…, import.meta.url)` calls built from strings. So a source may
  give those two only a fixed string or a name.
- **A path that reads as local may not be.** A later review found that an
  import through a symlink stays inside the package as spelled, while Vite
  bundles what the link reaches. So the bridges package may hold no
  symlink. It also found that pnpm lists an npm alias under the real name,
  so the licence feed failed an alias whatever its licence.
- **A shared lockfile reaches past the bridge.** Letting a bridge PR change
  `pnpm-lock.yaml` let it change what React resolves to, and pnpm does that
  by itself: asking for an older `style-mod` moved React's. `pr-body` now
  reads what changed in the file.
- **The bridge gates read through Node,** so their must-fail fixtures are CI
  steps as well as `cargo test`s, as the stylesheet's is.
- **Node now comes before the cargo gates in `dioxus`,** since `platform`
  does not compile without the built bridges.

## Amended when the stamper was built

[Issue 297](https://github.com/boengai/csr-dev-tools/issues/297) asked for
gate changes before the stamper
([#84](https://github.com/boengai/csr-dev-tools/issues/84)) could land: no
PR kind could hold both it and the build step and CSP server it needs. The
maintainer chose one hand-reviewed `gates` PR that carries the stamper and
those gates, built on 2026-11-30. The deferred table above did not list
them, so this was the maintainer's call and not the table's rule.
`app(stamp)` gets no new paths.

- **The early-fetch script is a gate file,** though it sits in
  `scripts/dioxus`. Its hash is the one inline script the CSP allows, so
  a PR that could change its bytes could change the policy. Being on the
  list was not enough: a `registry` PR's directory holds it, so the path
  check also leaves it out of that directory.
- **The script is not quite the measured one.** The one in
  `docs/perf/wasm-early-fetch.md` handed the loader any early response,
  an HTTP error too. The committed script hands over only an `ok` one, so
  a passing error on the early request does not reach the loader. The
  download test holds this. Both the stamper and `serve-dioxus.mjs` read
  the script with LF line endings, as a browser hashes it.
- **The CSP run holds the whole CSP line, not only the hash.** The issue
  proposed taking one `'sha256-…'` source from the build's `_headers`
  into the policy file. That would judge the policy file while the static
  host sent `_headers`. So `serve-dioxus.mjs` computes the hash from the
  committed script, and starts only when `_headers` names the CSP once, for
  every path, as the policy plus that hash. It reads the file as the repo's
  model of the static host does (`e2e/perf/pages-server.ts`), with its own
  copy of that parser: a CSP line that is not indented is a path there, so
  it fails.
- **The download test landed here, not with the first port.** A `port` PR
  adds no spec and cannot change the Dioxus config, so a test that waited
  for a Tool would have needed another hand-reviewed PR just when the
  first condition of ADR-0031 had to hold. It does not need a Tool for the
  main module: a fixture page of an unported Tool makes dx's real loader
  ask for it. It walks the ported-Tool list for the rest. The fixture page
  is answered by intercepting its URL, so the build, the byte check and
  the ceilings never see it. Counting requests is not enough: a module
  fetched early and never used is requested once, too. So the test also
  requires the loader to have claimed every early response, shown by the
  script putting the browser's own `fetch` back.
- **The byte scanner reads the early-fetch `<meta>`.** No tag it read
  named those modules, so a Tool's module would have been missing from its
  page's row.
- **The build hook skips a checkout with no stamper,** because
  `dioxus.yml` runs the PR's build script over the base branch. On this PR
  the base is not stamped, so the 2% rule compared a stamped `page:/` with
  an unstamped one: in a local macOS build the home page's HTML grew from
  229 to 437 brotli bytes, about 0.1% of the row.

Not decided here: the other headers in `_headers`, and what a later change
to the stamper alone is titled. The path check already lets any
`registry(…)` PR change `scripts/dioxus`, all but the script above, and
`docs/quality/gates.md` now says that covers the stamper.

## Amended when bridges carried their notices

[Issue 338](https://github.com/boengai/csr-dev-tools/issues/338), on
2026-11-30, added the `bridge-licence` rule to the bridge output check
([ADR-0033's amendment](0033-engine-split-and-interop-boundary.md#amendment-2026-11-30-a-bridge-carries-its-packages-notices)).
It is a hand-reviewed `gates` PR of the third kind in
`docs/quality/gates.md`: `build.ts`, which is not a gate file, and the
rule that judges what it writes cannot either of them land first.

- **The licence check did not cover this.** It judges whether a package's
  licence is allowed, not whether what we ship meets that licence's terms.
- **The judge must not take the build's word.** `build.ts` is open to a
  bridge PR, so the reader works out each bridge's packages itself. The two
  walks follow the same rule over `package.json`, and each is run by the
  must-fail fixtures.
- **The rule reads the licences file, and no ceiling moved.** It wants the
  module's banner to name the file, a section for every package the reader
  finds, and the file in the Dioxus build under that name. An earlier
  version of this PR wrote the texts into each module, which raised two
  ceilings and needed the maintainer's `bytes-jump-accepted` label. The
  maintainer chose the file beside the module instead. The byte check does
  not count it.

## Amended when the layout assertion was built

[Build the deferred anti-slop gates](https://github.com/boengai/csr-dev-tools/issues/70)
built its last row on 2026-11-30: §7's `const` layout assertion, in `ui`'s
entry macro. It removes the first item of "Not verified", and settles the
two sentences above that said it still waited: "The `const` layout
assertion waits in the same way" and "so the first item of 'Not verified'
stands".

- **It took two PRs.** `lazy_loader!` is reachable only through
  `wasm-splitter =0.7.10`, since `dioxus/wasm-split` is banned (ADR-0035
  §7). A new crate is a `gates` PR, so
  [#369](https://github.com/boengai/csr-dev-tools/pull/369) added it to
  `[workspace.dependencies]` alone. Then
  [#370](https://github.com/boengai/csr-dev-tools/pull/370), `ui(entry)`,
  added the macro as an ordinary `foundation` PR, as the table's paragraph
  above says.
- **What was built,** in `crates/ui/src/entry.rs`:
  - a sealed `ToolView<L>`, which only a shell or `ToolView::frame` builds;
  - a sealed `LayoutMarker` trait whose `const LAYOUT` is a registry
    `Layout`, and `Custom`, `ToolFrame`'s marker, the only one so far. Each
    shell adds its own with the shell;
  - `tool_entry!(Key, extern "module" fn KeyEntry() -> ToolView<L>)`, which
    builds the Tool's `ToolEntry<L>` and asserts, in a `const`, that
    `L::LAYOUT` is the key's row in the registry. ADR-0035's amendment of
    the same date says what `ToolEntry<L>` is, and the name checks the
    macro also makes.
- **The error names the `ToolKey` variant, not the key.** This overrides
  §7's example. The build fails with:

  > error[E0080]: evaluation panicked: `HashGenerator` is a `transformer`
  > Tool in tool-routes.ts, so its entry must return `TransformerShell`'s
  > view

  A `const` panic takes one literal, and `registry`'s hyphenated key
  strings cannot be reached from a `const`, so the macro spells the variant
  it was given. Each of the six registry layouts has its own literal, one
  arm each; a new shell adds a marker, not an arm.
- **How it is proven in CI.** `cargo test` runs a pair of doctests on
  `tool_entry!`, built as their own crate, as a Tool would be:
  `AspectRatioCalculator`, a `custom` Tool returning `ToolView<Custom>`,
  compiles, and the same entry for `HashGenerator`, a `transformer` Tool,
  is `compile_fail`. Stable rustdoc ignores the `E0080` in the fence, and
  a `compile_fail` doctest passes on any error. So the twin pins the
  cause, not the code: a unit test
  (`the_failing_doctest_is_its_twin_with_another_key`) holds the failing
  doctest to the passing one with only the key changed, in its three
  spellings. Its fixture lives in `ui`, not under `crates/gates/fixtures/`.
- **What was checked by hand only,** when #370 was built:
  - the error text above, with the `compile_fail` mark taken off;
  - with the assertion neutered (`let ok = true || …`), the failing
    doctest compiles, and rustdoc fails it as marked `compile_fail`;
  - the same failure inside `ui`, on the host and in the wasm32 Clippy.

  No stable tool asserts a compile error's text, so a change to the
  wording is the reviewer's to catch.
- **Not proven:** the entry under a real `dx --wasm-split` build, since no
  Tool invokes the macro yet. That stays ADR-0035 §7's first-port check.

## Amended when a sync skipped mutation testing

On 2026-12-02 a `sync` PR stopped running `cargo-mutants --in-diff` (§9).
This overrides §9's "cargo-mutants runs `--in-diff` on every changed logic
crate and on `persist`" for that one kind.

- **Why.** [#510](https://github.com/boengai/csr-dev-tools/pull/510) syncs
  ten `main` fixes into `develop`. `main` never ran the mutation gate, and
  porting the fixes into `develop`'s split `crates/logic/*` crates rewrote
  whole files, so `--in-diff` judged all of that code as new. `logic-formatter`
  alone had 100 missed mutants and 31 timeouts out of 362, and the script
  stops at the first failing crate, so the markdown, parsers, pdf,
  pdf-decrypt and qrcode crates were never reached. The maintainer decided
  that a sync's code, already reviewed on `main`, is not judged again.
- **What the exemption is.** The `dioxus` job runs the step unless the PR's
  title kind is `sync` **and** its head merges `main` into the base, the
  ancestry rule `pr-body` uses for a sync from a branch
  (`pr_source::merges_main`). Neither alone is enough: a topic branch can
  borrow the title, and a merge of `main` under another kind is no sync.
  A git error runs the mutants. Every other kind keeps the gate unchanged.
- **Where the debt goes.** The sync's author files one issue per logic crate
  (or for `persist`) with surviving or untested mutants, `mutants debt: logic-<crate> from
  sync #<PR>`, and links it from the port issues of the Tools that use the
  crate. Each port PR clears it before merging, by killing each mutant or
  marking it `#[mutants::skip]` with a reason. The exemption moves the
  mutants to the ports; it does not drop them.
- **What is lost.** Between the sync and those ports, the synced lines have
  no mutation proof, and nothing but the issues tracks them. The exemption
  covers the whole PR, including a topic commit added to the sync branch
  and a title edited after the run (an edit does not rerun `dioxus`), since
  a sync's own commits are the ports and conflict resolutions the gate
  would judge. The maintainer merges every `sync` and reads it.
- **Proof.** `tests/pr_source.rs` holds the decision's cases (a sync that
  merges main skips; the title alone, and a merge under another kind, do
  not), and `tests/sync_ancestry.rs` already holds the ancestry's.

## Amended when the early fetch was staged

On 2026-12-10 the early fetch on a Tool page stopped starting every module at
once ([#996](https://github.com/boengai/csr-dev-tools/issues/996),
[#995](https://github.com/boengai/csr-dev-tools/issues/995)). This changes the
script (`scripts/dioxus/wasm-early-fetch.js`), the download test and the byte
check's fixture, all of them gate files. It adds to the stamper's contract
("The early fetch" in `docs/quality/gates.md`) and leaves §9's rows alone.

- **Why.** The cutover run (`docs/perf/cutover-run.md`) found two misses the
  early fetch caused or left. Number Base Converter's FCP was +12.7% over
  React: its small Tool module was fetched beside the 737 kB main module, and
  on a slow link the two share the bandwidth, so the main module (which draws
  the first paint) came later. Escaped JSON Stringifier's and JSON Diff's Ready
  were +12.3% and +10.0%: the 125 kB CodeMirror bridge was asked for only
  after the Tool module ran, a round trip after everything else.
- **The rule.** The page's `<meta name="wasm-early-fetch">` keeps `content`
  (what is fetched at once: the main module, and today nothing else) and gains
  `data-size` (the main module's size) and `data-later` (the Tool's module when
  over 128 KiB, and the CodeMirror bridge it names). The script starts the main
  module at once, reads a clone of its body, and starts `data-later` when
  `(size - received) × (time per byte so far) ≤ the time to the main module's
  headers`: about one round trip before the main module finishes. A `.wasm`
  starts as a `fetch` that the loader's own `fetch` takes over; a `.js` bridge
  as an injected `<link rel="modulepreload">`, which the app's `import()`
  reuses. A page without `data-size` starts them as soon as the main module has
  answered. No `<link rel="preload">` is written for a `.wasm`: WebKit downloads
  such a file a second time ("The early fetch").
- **What it was measured against.** Slow 4G, 4× CPU, the cutover harness,
  medians of 5 interleaved rounds (React, the merge base, this change), the
  load average 1.0 to 4.7:

  | Page | Metric | React | Before | After |
  | --- | --- | --- | --- | --- |
  | Number Base Converter | FCP | 3,038 | 3,411 (+12.3%) | 3,130 (+3.0%) |
  | | Ready | 4,910 | 3,365 | 3,362 |
  | | First result | 6,504 | 3,752 | 3,730 |
  | Escaped JSON Stringifier | Ready | 5,059 | 5,691 (+12.5%) | 4,475 (-11.5%) |
  | | FCP | 3,035 | 3,132 (+3.2%) | 3,131 (+3.2%) |
  | JSON Diff Checker | Ready | 4,996 | 5,553 (+11.2%) | 4,404 (-11.9%) |
  | | FCP | 3,026 | 3,117 (+3.0%) | 3,131 (+3.5%) |

  Starting the rest after the main module's body, with no round-trip lead, was
  tried first and left an idle link for one round trip: Number Base Converter's
  Ready rose +19.7%.
- **What the download test now judges.** It counts `.wasm` and CodeMirror
  bridge requests, each once per page, in Chromium and WebKit. The main module
  is requested before the loader; what follows it is requested once the main
  module has answered, and not before; a page with no early fetch, and one that
  starts the Tool's module first, are probes that must fail the same checks.
- **What is lost.**
  - `data-later` is not in a page's byte row. The byte check counts `content`
    alone, as before, so the modules a Tool page starts later are bytes the page
    row does not hold. Counting them would raise page rows (and need
    `bytes-jump-accepted`); the Tool's own module is already counted in its
    module row.
  - The 128 KiB line decides only what the stamper writes to `content` (the
    Tool's small module stays there; a larger one goes to `data-later`). Number
    Base Converter is alone under it; Http Status Codes and Chmod Calculator are
    a few kB over.
  - WebKit's reuse of a modulepreloaded bridge is proven by CI's download test,
    not by a run here: WebKit does not start on the machine this was built on.
  - A repeat load that revalidates (no `immutable` rule on `/assets/`,
    [#993](https://github.com/boengai/csr-dev-tools/issues/993)) answers the
    main module in one round trip, so what follows it starts one round trip
    later than before. Number Base Converter's repeat Ready read 1,819 ms
    against 1,330 before, and Escaped JSON Stringifier's 1,889 against 2,525.
    With an `immutable` rule the main module answers from the cache and the lead
    is not needed. This was not measured with that rule.
  - The home page has no early fetch yet; its test is skipped until the stamper
    writes one.

## Revisit when

- A gate fires falsely on most port PRs. Its rule is wrong, not the
  ports.
- The first ten ports have merged. Weigh an AI reviewer in CI then.
- rustfmt's import grouping becomes stable.
- A maintained tool finds unused `pub` items across crates.
- Dioxus 0.8 ships a stable release (ADR-0031). Recheck the `rsx!` lint
  behaviour, `dx fmt` and the disallowed paths.
