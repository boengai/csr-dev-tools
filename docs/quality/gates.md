# Anti-slop gates

The mechanical checks that keep slop out of `develop`, decided in [What are the anti-slop gates?](https://github.com/boengai/csr-dev-tools/issues/25). Slop is code that passes the compiler but nobody chose deliberately. [ADR-0036](../adr/0036-mechanical-gates-keep-slop-out-of-develop.md) records why the gates have this shape. This page holds the lists, which are cheap to change. A change to them is a `gates` PR.

[Build the anti-slop gates](https://github.com/boengai/csr-dev-tools/issues/57) builds this page, with the workspace skeleton, before the first `port` or `shell` PR merges. Built so far: the root workspace, the lint files, the `gates` crate with its must-fail fixtures, `deny.toml`, `.jscpd.json`, both workflows, and, with the first `crates/app` ([Build the deferred anti-slop gates](https://github.com/boengai/csr-dev-tools/issues/70)), the Dioxus build, the byte check with its row check, the CSP run and the ported-Tool list reader, and, with the registry generator in `scripts/dioxus` ([#82](https://github.com/boengai/csr-dev-tools/issues/82)), the TypeScript gates, the npm licence check and the registry drift check, and, with the `crates/ui` skeleton ([#237](https://github.com/boengai/csr-dev-tools/issues/237)), the stylesheet step, and, with the first `crates/bridges/js` package ([#275](https://github.com/boengai/csr-dev-tools/issues/275)), the bridge build, the bridge output check, the bridge byte rows and the npm licence feed, and, with the stamper ([#297](https://github.com/boengai/csr-dev-tools/issues/297)), the build step that head-stamps the pages, the early-fetch hash in the CSP run, the bytes of the modules fetched early and the two-engine download test, and, with `ui`'s entry macro ([#369](https://github.com/boengai/csr-dev-tools/pull/369), [#370](https://github.com/boengai/csr-dev-tools/pull/370)), the `const` layout assertion ("The layout guard"). The licence feed judges no npm package yet, because the bridges package declares none (see "Dependencies").

## Scope

- **`crates/**`:** every gate below, from the first line. Its members, and the thin wrappers of split crates, are the *gated packages*. Every cargo-based gate runs over them by name (`-p`), never with `--workspace` or `--all`, so the untouched `wasm/` crates are left alone.
- **`crates/bridges/js/**` and `scripts/dioxus/**`:** oxlint and oxfmt, as for `src/`, with warnings denied, and the npm licence rule ("Dependencies"). The bridges also have the output check ("Engine bridges") and a typecheck of their own.
- **`wasm/crates/*`:** no gate while the crate is as it is on `main`. Its split PR holds the moved logic and the thin wrapper to every gate, and the wrapper is a gated package from then on.

## Required checks

Pull requests into `develop` need three checks: `ci` (React, shared with `main`), `dioxus` and `pr-body`. Neither new workflow has path filters.

### `dioxus` (`.github/workflows/dioxus.yml`, on `develop` only)

Before the first step that compiles `platform`, the job installs the pinned worker-build tools ("Pinned tools") and the npm packages, and runs `crates/gates/scripts/build-assets.sh`. That script runs the checkout's own `pnpm` scripts, each when the checkout has it: `dioxus:assets`, which builds the Engine bridges and the regex worker (the same Vite build, "Engine bridges"), and `dioxus:workers`, which builds the Rust workers (`cargo build`, `wasm-bindgen`, `wasm-opt`). These are the files `platform`'s `asset!()` calls name. `dioxus:workers` runs after `dioxus:assets`, builds the Rust workers first once there is one (the first Rust worker's PR adds that, ADR-0040 §8), and then names every worker folder, the regex worker's included, with a hash of its files ("Byte ceilings" → "A worker's folder is named by the build"). A local run of Clippy, the tests or `dx` needs them too.

1. Formatting.
2. Clippy over the gated packages with `--all-targets`, for both `wasm32-unknown-unknown` and the host, with `-- -D warnings`. `build.warnings = "deny"` is not used: cargo warns about every `wasm/` crate's missing `[lints]` table, selected or not, and that setting would fail every run.
3. `cargo test` over the explicit package list, the `gates` crate included. Then the browser tests ("Browser tests").
4. The must-fail fixtures.
5. cargo-deny, cargo-shear and jscpd.
6. cargo-mutants `--in-diff`, skipped for a `sync` PR that merges `main` ("Mutation testing").
7. oxlint and oxfmt over `crates/bridges/js` and `scripts/dioxus`, and the npm licence rule (`crates/gates/scripts/ts-gates.sh`), which also typechecks a directory that has a `package.json` with that directory's `tsconfig.json` (`pnpm typecheck` does not reach it, and a missing `tsconfig.json` fails). Then the must-fail fixtures: `ts-gates-fixture.sh` (over `crates/gates/fixtures/ts` and `fixtures/ts-package`), `npm-licences-fixture.sh` ("Dependencies"), `bridges-fixture.sh` ("Engine bridges"), `build-dioxus-fixture.sh` (step 8), `pinned-tools-fixture.sh` ("Pinned tools"), `serve-dioxus-fixture.sh` ("CSP") and `measure-bytes-fixture.sh` ("Byte ceilings"). Then the registry drift check: `scripts/dioxus/generate-registry.ts` rewrites `crates/registry/src/generated.rs`, and any diff fails. After it, the worker folder names check: `crates/platform/src/workers/folders.rs`, which the build step above has just written, must be what is committed, and an uncommitted one fails too ("Byte ceilings" → "A worker's folder is named by the build"). A `sync` that brings a `tool-routes.ts` change from `main` therefore comes from a branch, not from `main` itself: it merges `main` into `develop` and adds the regenerated file. The same goes for a `src/index.css` change, which needs the stylesheet rebuilt (below).

   Then the stylesheet step. `crates/gates/scripts/stylesheet.sh` runs the pinned Tailwind over `crates/ui/input.css`, which imports `src/index.css` with its scan moved to `crates/**/*.rs` (the gates crate left out, since its fixtures hold class names on purpose, and `crates/logic`, since a logic crate renders nothing and returns no class names, so its identifiers would only ship unused utilities, [#346](https://github.com/boengai/csr-dev-tools/issues/346)). CI builds it into a scratch file and compares it with `crates/ui/assets/stylesheet.css`, so the build after it still judges the committed file; a Tailwind error, any difference or a missing file fails. dx discards Tailwind's errors, which is why the step runs Tailwind itself (ADR-0034 §5). The file is committed, because `asset!()` does not compile without it. Its must-fail fixture (`stylesheet-fixture.sh`, over `crates/gates/fixtures/stylesheet`) applies a class Tailwind does not know. Tailwind writes it `--optimize`d but not minified, so its diff stays readable, and `ui` tells dx not to minify it: dx's minifier rewrites every `oklch()` colour as `lab()` with a hex fallback, and React's build keeps `oklch()`.
8. The Dioxus build (`crates/gates/scripts/build-dioxus.sh`, dx with `--wasm-split --debug-symbols false`, into `dist-dioxus`), and the merge base's when it has an app; the bridge output check ("Engine bridges"); the spec filter check and its must-fail fixtures ("The Dioxus spec filter"), which need neither the build nor a browser; the byte check with the check that every ported Tool emits its own module; and the Playwright run under the post-migration CSP (`playwright.dioxus.config.ts`). After dx, `build-dioxus.sh` runs the checkout's own stamper over the output ("Head-stamped pages"). A checkout without one, such as an older base branch, is left as dx wrote it, and a stamper that fails fails the build. `build-dioxus.sh` first installs the checkout's npm packages, whatever it builds, and runs `build-assets.sh` on it, so the base branch's worktree builds its bridges and workers too, with its own scripts, and reaches the byte comparison; a local run needs nothing first. A checkout without a script has none of that kind to build. The Rust workers are built with the `wasm-bindgen` CLI that checkout's own `Cargo.lock` names: CI keeps each installed version under `$WASM_BINDGEN_CLIS/<version>/` ("Pinned tools"), and `build-assets.sh` puts the lockfile's first on `PATH` and fails if CI did not install it. The job has already built its own checkout's, so that one step sets `DIOXUS_ASSETS_BUILT=1` and the script skips the install and the builds. The flag is explicit: outputs that merely exist may be stale. Its fixture (`build-dioxus-fixture.sh`, run with the other fixtures in step 7) puts stand-ins for pnpm, dx and two `wasm-bindgen` CLIs on the `PATH`, and gives its stand-in checkout a stand-in stamper.

### `pr-body` (`.github/workflows/pr-body.yml`, on `develop` only)

It runs on `opened`, `edited`, `synchronize` and `reopened`, so editing the title or body never reruns `dioxus`. It holds two checks:

1. The path check: the PR's kind against the files it changes ("PR kinds"), with the row check ("Byte ceilings") and a bridge PR's lockfile check ("PR kinds"). It lives here, not in `dioxus`, because the kind comes from the title, and a retitled PR must be judged again.
2. The title and body. See "The PR body".

### Preview deploy (`.github/workflows/deploy-preview.yml`, on push to `develop`)

The `develop` preview, `https://develop.csr-dev-tools.pages.dev/`, serves the Dioxus build ([#969](https://github.com/boengai/csr-dev-tools/issues/969)), not React. It is not a required check: it runs after a merge, with the Cloudflare secrets, and has no `pull_request` trigger, so a fork can never reach them.

- **The same build.** It installs the tools as `dioxus` does (dx, the wasm-bindgen CLI at the lockfile's version, binaryen against its pinned sha256, "Pinned tools") and runs `crates/gates/scripts/build-dioxus.sh . dist-dioxus`: the bridges and workers, dx's release build with `--wasm-split`, then the stamper. `dioxus` runs on pull requests, whose merge commit is not the commit a push to `develop` makes, so its build is not reused. The deployed folder is `dist-dioxus`.
- **What is deployed** is what the byte check and the CSP run judged: the hashed worker folders under `/assets/`, the background-remover model (under Pages' 25 MiB per-file limit, "Byte ceilings"), a `tools/<key>/index.html` for every ported Tool, and the stamper's `_headers`, which holds the post-migration CSP and React's one cache rule for `/assets/*` ("CSP", "Cache rule for `/assets/*`").
- **Not indexed.** Pages marks a non-production deployment `noindex`. The last step fetches the new deployment's own URL, then the alias, and fails unless both answer 200 with `x-robots-tag: noindex` and the very CSP in `dist-dioxus/_headers`, and the alias serves the same home page as the deployment (so it has moved on from the previous one). A host that stops reading `_headers` is caught there and not in a browser.
- **Queued, not cancelled.** A deploy takes 60 to 70 minutes with no Rust cache, and `develop` takes a merge about as often. A newer push waits for the running deploy and replaces any push already waiting. Cancelling would leave every run cold, since the cache is saved after the build. It is saved there, before the upload, so a failed deploy does not throw it away. Its cache has its own key (`dioxus-preview-…`), because a pull request's cache cannot be read from `develop`.
- **The production deploy is unchanged,** and still builds React from `main`. Which headers the cutover sends is [#971](https://github.com/boengai/csr-dev-tools/issues/971); the merge is [#972](https://github.com/boengai/csr-dev-tools/issues/972).

### Pinned tools

Each tool comes from `taiki-e/install-action`, pinned to a commit SHA, so it is installed against a checksum (ADR-0031, condition 3). The action has no manifest for jscpd or dx, so those two come from crates.io through its pinned `cargo-binstall` fallback, at an exact version but without the action's checksum. A manifest for either in the action is the fix. Nor has it one for Tailwind, so `crates/gates/scripts/stylesheet.sh` downloads the release binary itself and checks it against the sha256 it holds, before every run. It pins linux-x64, for CI, and macos-arm64, for local runs. The action has a checksummed manifest for the `wasm-bindgen` CLI (linux-x64 and others, every release), so that one takes no exception, and its install sets `fallback: none`: the action's default would fall back to the unchecksummed `cargo-binstall` for a version its manifest lacks, and a lockfile bump past the pinned action must fail instead. It has none for binaryen, which is not on crates.io either, so `crates/gates/scripts/install-binaryen.sh` downloads the linux-x64 release and checks it against the sha256 it holds, as the Tailwind script does, before unpacking it. `ci.yml`'s React build installs the same release inline, and the fixture fails if the two name different ones.

The `wasm-bindgen` CLI must be the version of the `wasm-bindgen` crate in the `Cargo.lock` that is built (ADR-0040 §1): the action installs it at the lockfile's version, not a number written in the workflow. The byte check builds the base branch too, with its own lockfile, so a PR that bumps `wasm-bindgen` installs both versions, the base's first and a copy of each kept by `crates/gates/scripts/wasm-bindgen-cli.sh` under `$WASM_BINDGEN_CLIS/<version>/`. A bump moves the app and every worker together, since they share one lockfile. `pinned-tools-fixture.sh` proves the version is read from the lockfile (one `wasm-bindgen` entry, a plain version), that a CLI of another version is not kept as this one, and that a binaryen download without the pinned sha256 is refused and not unpacked.

| Tool | Version |
|---|---|
| cargo-deny | 0.22.1 |
| cargo-shear | 1.14.1 |
| cargo-mutants | 27.1.0 |
| jscpd | 5.4.3 |
| dx | 0.7.10 (ADR-0031) |
| wasm-bindgen CLI | the `wasm-bindgen` version of `Cargo.lock`, 0.2.117 today (ADR-0040 §1); checksummed by the action |
| binaryen (`wasm-opt`) | version_129, sha256 held in `install-binaryen.sh` (ADR-0040 §1) |
| Tailwind (standalone) | 4.3.3 (ADR-0034 §5) |

## Gate files

A gate file decides what CI accepts:

- the root `Cargo.toml` (`[workspace.lints]`, `[workspace.dependencies]`, members, profiles), `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `.jscpd.json`;
- the `README.md` in `crates/logic`, `crates/tools` and `crates/workers`: cargo rejects a member glob that matches nothing, so each one keeps its glob matching until the first crate lands;
- `crates/gates/**`, with its fixtures;
- the byte-ceiling file that `docs/perf/budgets.md` describes (`docs/perf/byte-ceilings.json`), the a11y baseline (`e2e/parity/a11y-baseline.json`, [#41](https://github.com/boengai/csr-dev-tools/issues/41)), the post-migration CSP (`docs/quality/post-migration-csp.txt`), the CSP fixture (`e2e/parity/csp.ts`) with its must-fail check (`e2e/parity/csp.spec.ts`), the tsconfig that hands it to every Dioxus spec (`e2e/tsconfig.dioxus.json`), the Dioxus Playwright config that holds both (`playwright.dioxus.config.ts`; a `port` PR changes only the spec filter, in its own file), what combines the spec filter's lines for it (`e2e/parity/dioxus-journeys.ts`), the early-fetch script (`scripts/dioxus/wasm-early-fetch.js`), whose hash is the one inline script the CSP allows, and the download test (`e2e/parity/wasm-downloads.spec.ts`);
- `.github/workflows/**`, and the PR templates in `docs/quality/pr/`.
- a patched third-party crate under `wasm/vendor/`, which the root `[patch.crates-io]` points at: every crate that takes it builds against that copy, not the checksummed one from crates.io. Today that is syntect (ADR-0035 → "Amendment, 2026-11-30: a patched third-party crate").

A `port` or `shell` PR may add rows for its own Tool to the ceiling file, a `bridge(<name>)` PR may add its `bridge:<name>` row, and an `app(…)` PR the rows of the app's own late-loaded modules ("Byte ceilings"). Any other change to a gate file, raising a ceiling included, is a `gates` PR. A `gates` PR changes only gate files, `docs/quality/**` and the ADR that records it (see "PR kinds").

## Exemptions

- The only form is `#[expect(<lint>, reason = "<a sentence saying why>")]`, on the smallest item it covers.
- `#[allow]` is denied (`clippy::allow_attributes`).
- A crate-level `#![expect]` in a Tool crate fails the source rules.
- An `#[expect]` whose lint stops firing fails the build, so stale exemptions do not pile up.

## Lints

### `[workspace.lints]`

```toml
[workspace.lints.rust]
unsafe_code = "forbid"          # `#[expect]` cannot lift `forbid`; a `gates` PR changes it if `platform` needs unsafe
unreachable_pub = "deny"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
# Pedantic exemptions. Add one only in a `gates` PR, with its reason.
must_use_candidate = "allow"     # noise: flags almost every pure function
missing_errors_doc = "allow"     # forces docs that restate the signature
missing_panics_doc = "allow"     # the same; panics are denied anyway
similar_names = "allow"          # noise in parsers and colour maths
# Panics: `wasm-release` aborts on a panic, and one panic kills the page.
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
unwrap_in_result = "deny"
panic_in_result_fn = "deny"
string_slice = "deny"            # slicing a `str` panics inside an emoji
# Leftovers and swallowed results
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"
let_underscore_must_use = "deny"
# Exemptions are `#[expect]` with a reason
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
# One file per module, no `mod.rs`
mod_module_files = "deny"

[workspace.lints.cargo]
unused_dependencies = "deny"
```

Every gated member's manifest has `[lints] workspace = true`, and the `gates` crate checks it. A member cannot override a workspace level in its manifest. Cargo rejects that.

### Not denied, on purpose

- `indexing_slicing` and `arithmetic_side_effects`: too noisy in parsers, and the logic tests and mutation testing cover them.
- `missing_docs`: forcing comments produces comments that restate the code.
- `unreachable!`: allowed.
- `nursery` and `cargo`: off.
- `wildcard_imports` keeps its default exemption for `prelude::*` and for `use super::*` in tests.

### `clippy.toml`

```toml
too-many-lines-threshold = 80
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
# `dbg!` stays denied in tests too (the default).

disallowed-methods = [
  { path = "dioxus_document::eval", reason = "no JavaScript outside an Engine bridge (ADR-0033)" },
  { path = "dioxus_document::Document::eval", reason = "the trait method misses the entry above" },
  # Raw browser types stay in `platform` (ADR-0035 §8):
  { path = "dioxus_web::WebEventExt::as_web_event", reason = "…" },
  { path = "dioxus_web::WebEventExt::try_as_web_event", reason = "…" },
  { path = "dioxus_web::WebFileExt::get_web_file", reason = "…" },
  { path = "dioxus_html::PlatformEventData::downcast_mut", reason = "…" },
  # and `dioxus_html::<T>::downcast` for PlatformEventData, TouchPoint and
  # each of the 21 event-data types: the full list is in clippy.toml.
  { path = "std::time::Instant::now", reason = "panics on wasm32-unknown-unknown; use platform's timers" },
  { path = "std::time::SystemTime::now", reason = "panics on wasm32-unknown-unknown; use platform's local time" },
  { path = "std::thread::spawn", reason = "panics on wasm32-unknown-unknown; use a worker (ADR-0033)" },
  { path = "std::thread::sleep", reason = "panics on wasm32-unknown-unknown; use platform's timers" },
]
```

Each entry is proven by the Clippy fixture (`crates/gates/fixtures/clippy`), through `dioxus`'s re-exports.

`platform` converts events with an `#[expect(clippy::disallowed_methods, reason = "…")]` at each call site. It has no `clippy.toml` of its own, because a nested one replaces the root one.

## Formatting

- **Stable rustfmt only.** `rustfmt.toml`:

  ```toml
  style_edition = "2024"
  use_field_init_shorthand = true
  newline_style = "Unix"
  ```

  `max_width` keeps its default. Imports are sorted within each block, which is the stable default, and are not grouped.
- **`rsx!` is formatted by `dx fmt`,** because rustfmt skips it.
- **CI runs, in order:**
  1. `dx fmt` in each crate that has `rsx!`;
  2. `cargo fmt` over the gated packages (`-p …`);
  3. `git diff --exit-code`.

  An `error` line in `dx fmt`'s output fails the job too. `dx fmt --check` is not used: it rewrites the files while it fails, and it ignores per-file errors.

## The `gates` crate

`crates/gates`, package `gates`, `publish = false`, is a test-only crate outside the nine layers. Nothing depends on it. It reads code with `syn` and `dioxus-rsx =0.7.10`, and manifests with `cargo_metadata` and `toml`.

### Manifests

- ADR-0035's layer allowlist, over normal, dev, build, target-specific, optional and renamed dependencies, and every crate's own `[features]` for anything that turns on `dioxus/web` (only `app` may). Internal edges follow ADR-0035's table, with logic → logic allowed, as `hash` shares `shared`'s digests today. Third-party crates: `persist` takes only `serde` and `serde_json`, `registry` nothing, `bridges` `wasm-bindgen` and `js-sys`, workers `wasm-bindgen`; `platform` takes `web-sys`, `js-sys`, `wasm-bindgen` and the Dioxus family, because it turns Dioxus events into its opaque types (ADR-0035 §8), and `wasm-bindgen-test` as a dev-dependency ("Browser tests"); `app`, `ui` and Tools take no browser crate directly; logic takes neither browser crates nor Dioxus. Package names follow the layer (`tool-<key>`, `logic-<name>`, `worker-<name>`).
- `dioxus-primitives` and `dioxus-motion` are denied by name for every gated member (ADR-0034). cargo-deny does not repeat the ban.
- ADR-0035's four-set check: the `crates/tools/*` directories, `app`'s Tool dependencies, the Ported Tool list, and the registry keys of those Tools. The Tools with a line in the Dioxus spec filter must be the Ported Tool list too ("The Dioxus spec filter").
- Every Tool in the generated registry (`registry::TOOLS`) is in the Ported Tool list, so cutover drops none (ADR-0038 §9). The four sets cannot show this: a Tool with no crate, no dependency and no entry leaves them equal. The registry gets a new Tool only from `main`'s `tool-routes.ts`, so the `sync` that brings one ports it on the same branch.
- Every gated member sets `lints.workspace = true` and `license.workspace = true`, and takes each third-party dependency with `workspace = true`.
- Every `layoutOptOutAdr` in the registry names an ADR file that exists.

### Source rules

| Rule | From |
|---|---|
| No `class` or `style` prop, and no `extends = GlobalAttributes`, on a component or primitive in `ui` | ADR-0034 |
| No `style: "…"` string attribute, and no `style {}` element, in our own `rsx!` | ADR-0034 |
| No `#[component(lazy)]` | ADR-0035 |
| Exactly one Tool entry per Tool crate | ADR-0035 |
| No path from a Tool crate to `ui`'s app-only items (the dialog primitive, the modal frame): a Tool builds no dialog of its own | the React layout guard |
| A custom Tool uses no off-theme red or yellow text class (`text-(red\|yellow)-NNN`) | the React layout guard |
| A `#[component]` body is at most 80 lines | stands in for `too_many_lines`, which skips components |
| A source file is at most 300 lines, not counting its `#[cfg(test)]` module. `crates/registry/src/generated.rs` is exempt: it holds a row per Tool and is never edited by hand. So is the Ported Tool list (`crates/app/src/ported_tools.rs`), which holds five lines per ported Tool and so grows with every `port` PR | ADR-0031's 360-line component |
| No commented-out code: a run of `//` lines that parses as Rust items or statements. Doc-comment examples are exempt | the map |
| `TODO`, `FIXME`, `XXX` and `HACK` name an issue, as in `TODO(#123)` | the map |
| No crate-level `#![expect]` in a Tool crate | "Exemptions" |
| No jscpd ignore comments | "Copied code" |
| `#[mutants::skip]` has a reason comment on the line above | "Tests" |

ADR-0034's "no style written from a timer or an animation-frame loop" has no mechanical check. The automated reviewer looks for it.

A Tool entry is an invocation of `wasm_split::lazy_loader!` or of `ui`'s entry macro, `tool_entry!`. The app-only items are found by name: `Dialog`, `dialog`, `ModalFrame` and `modal_frame` anywhere in a Tool crate, `rsx!` included.

### The layout guard

> A Tool entry returns the view of the shell its registry layout names. Only a `custom` Tool returns `ToolFrame`'s view, and its registry entry names the ADR that says why.

- `ToolView<L>` carries a layout marker. Each shell returns its own marker, and `ToolFrame` returns `Custom`.
- The `ui` entry macro, `tool_entry!` (`crates/ui/src/entry.rs`), emits a `const` assertion against the registry's layout for the key. The build then fails with, for example:

  > error[E0080]: evaluation panicked: `HashGenerator` is a `transformer` Tool in tool-routes.ts, so its entry must return `TransformerShell`'s view

  The message names the `ToolKey` variant the entry was declared with, not the hyphenated key: a `const` panic takes one literal, and `registry`'s key strings cannot be reached from a `const`.
- The macro also checks, in `const`s, that the module is the key in snake case, the entry is the key plus `Entry`, and the crate is `tool-<key>` (ADR-0035 → "Amendment, 2026-11-30: the Tool entry").

### Must-fail fixtures

- The layout assertion's fixture is a pair of doctests on `tool_entry!`, not a file under `crates/gates/fixtures/`: a `custom` Tool's entry that compiles, and its `compile_fail` twin for a `transformer` Tool. Stable rustdoc ignores the error code, so a unit test holds the twin to the passing doctest with only the key changed, and that is what ties the failure to the layout. The error's wording is checked by hand (ADR-0036 → "Amended when the layout assertion was built").
- Each custom check (the path check, the allowlist, each source rule, the ceiling check, the bridge output check, the bridge lockfile check, the npm licence check) has a committed fixture that must fail, under `crates/gates/fixtures/`. The `gates` crate's tests run each one and assert the failure, so `cargo test` in CI is the proof. The fixtures are kept out of the gated packages, `cargo fmt`, `dx fmt`, jscpd and the source-rule walk.
- Three checks read through Node or pnpm, so a script runs their fixture end to end, as a CI step: `bridges-fixture.sh`, `npm-licences-fixture.sh` and `spec-filter-fixture.sh`. The judges' own cases are `cargo test`s too. `build-dioxus-fixture.sh`, a CI step as well, proves when `build-dioxus.sh` builds the asset files.
- The stylesheet step's fixture (`crates/gates/fixtures/stylesheet`) is run by `crates/gates/scripts/stylesheet-fixture.sh`, a CI step, since it needs the Tailwind binary.
- The denied Clippy lints and the disallowed methods share one fixture crate (`crates/gates/fixtures/clippy`), with one violation each. `crates/gates/scripts/clippy-fixture.sh` checks that Clippy fails on it and that every line of its `expected.txt` appears in the output.

## The Dioxus spec filter

`e2e/parity/dioxus-filter.ts` says which Tools and journeys the Dioxus run holds to parity. Its `JOURNEYS` has one line per ported Tool, so a port adds one line and two ports never edit the same one (ADR-0038 §6):

```ts
export const JOURNEYS: Partial<Record<ToolRegistryKey, ToolJourneys>> = {
  // One line per ported Tool, sorted by key.
  'url-parser': { grep: /URL Parser/, testMatch: ['encoding-tools.spec.ts'] },
}
```

- **`testMatch`** names the Tool's spec files, as paths from `e2e/`. **`grep`** picks its tests in those files. Many spec files hold several Tools' journeys.
- **A gate file combines the lines** (`e2e/parity/dioxus-journeys.ts`). `PORTED`, which the harness and the download test read, is the lines' keys. A Playwright project has one `testMatch` and one `grep`, so a union of each would let one Tool's pattern pick another's tests out of a file they share. The combined `grep` therefore holds each line's pattern to that line's files, which works because Playwright matches `grep` against the project, the file's path and the titles. It reads the path only where it stands, straight after the project, so a title that names a file changes nothing, and it takes either path separator. The journeys no port adds (the home page, navigation, the command palette, the Settings switch, the dialog and toast journeys that open a dialog from the dashboard, and a Tool's module failing to download) are one more line, kept in the gate file itself.
- **The check** is `crates/gates/scripts/check-spec-filter.sh`. Node evaluates the filter, so no parser has to guess what a TypeScript expression means, and Vite's parser reads the object's entries, because evaluating it loses a key written twice and says nothing of lines (`spec-filter.mjs`). The `gates` crate judges both (`spec_filter.rs`). It fails on:
  - a ported Tool with no line, and a line for a Tool that is not ported, so no ported Tool skips its parity checks;
  - a Tool with two lines, and lines not sorted by key;
  - an entry that is not one line of its own, its comma and any comments after it aside;
  - anything else in the object, such as a spread or a computed key, and a `JOURNEYS` that is not an object literal or that holds other Tools than the object's lines;
  - a row that is not written out: `{ grep, testMatch }`, neither twice, each a literal or an array of literals. What is worked out (a ternary, a getter, a spread) could be one thing under the check and another in the run;
  - any other code in the file: only `import type` lines and the `export const JOURNEYS` object may be in it, with no second declarator. So nothing can replace or change a row after its line, not even in some runs only;
  - a line with no `testMatch` file, or with one that is not a spec file the `journeys` project runs (a misspelt name, a glob, `persistence.spec.ts`, or a file under `parity/` or `perf/`);
  - a line whose `grep` is not a `RegExp`, or has flags, which combining would drop;
  - a `grep` with a backreference (`\1` to `\9`, or `\k`), which can point at another line's group once the lines are combined.
- **Its must-fail fixtures** (`spec-filter-fixture.sh`, over `crates/gates/fixtures/spec-filter`) run the real reader. A clean filter must pass, and each other one must fail with exactly its findings. Then Playwright lists what the combined filter selects from a fixture suite (`combined/`), which must be each line's tests in its own files and no others, in `journeys` and `phone-journeys`. Last, the combined `grep` must match a nested file's title with each path separator, since a listing shows only the host's.
- **Not checked,** so the reviewer's to catch: that a line's `grep` picks any test, or only and all of its Tool's tests, in its files. A pattern that matches no title passes. So does one that matches the file's own path, which then picks every test in that file.

## Dependencies

- **Adding a crate is a `gates` PR.** It adds the allowlist row and the `[workspace.dependencies]` entry, and its body gives:
  - what the crate is for;
  - its licence and last release;
  - its brotli byte cost, from a scratch build.
- **Versions.**
  - The Dioxus family is pinned exactly (`=0.7.10`); everything else uses caret versions, with `Cargo.lock` as the pin. `lopdf` (ADR-0037) and `tract-onnx` (ADR-0033's tract amendment, which judged one release) are pinned exactly too.
  - Gated members use `workspace = true`.
  - `cargo update` is a PR of its own.
- **cargo-deny** (`deny.toml`):
  - **Duplicates:** `bans.multiple-versions = "deny"` over `app`'s tree, run with `--manifest-path crates/app/Cargo.toml`, because there they cost bytes. In each worker's tree they only warn.
  - **Which trees:** `app`'s and each worker's, never the untouched `wasm/` crates.
  - **Sources:** crates.io only. `unknown-git` and `unknown-registry` are denied.
  - **A patched crate** is a path source, which cargo-deny lets through (`allow-wildcard-paths`), with no checksum. It lives under `wasm/vendor/`, a gate directory, beside a `PATCHED.md` that says what differs from the published crate and when to remove it. The workspace excludes it, so no gate lints or tests it: the member that relies on the patch carries the tests that cover it.
  - **Licences:** allowed are MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, CC0-1.0 and Unicode-3.0. Anything else, MPL-2.0 included, needs a per-crate exception with a reason.
  - **Advisories:** a vulnerability or an unsound crate fails. An unmaintained crate warns. An ignore entry is a `gates` PR with a reason.
- **Unused dependencies:** cargo's `unused_dependencies` lint, plus `cargo shear --deny-warnings` over the gated packages, which also catches what the lint misses.
- **npm:** `crates/bridges/js` and `scripts/dioxus` are held to the same licence list, read from `deny.toml`'s `[licenses] allow`.
  - **A directory with no `package.json` takes no npm package.** oxlint checks it with `crates/gates/oxlint-no-npm.json`, which allows only `node:` built-ins and repository files. Its `*.spec.ts` files are exempt, since a test's dev packages never ship. `scripts/dioxus` is such a directory. The ban reads the directory's own static and dynamic imports. It rejects a path into `node_modules`, and an `import()` whose specifier is not a literal (oxlint's `import/no-dynamic-require` with `esmodule`), since the ban cannot read it. It does not follow a repository file the directory imports, so a package that file brings in is the reviewer's to catch, and `require` is not checked, since the package is ESM and has none.
  - **A directory with a `package.json` has packages of its own,** and is a package of the pnpm workspace (`pnpm-workspace.yaml`; today `crates/bridges/js`). The judge, `npm_licences.rs`, reads `pnpm licenses list --json --prod` for it, and `tests/npm_licences.rs` proves it on a must-fail fixture (`crates/gates/fixtures/npm/licences.json`). `OR`, `AND`, `WITH` and parentheses are evaluated. `Unknown`, and an expression that does not parse or holds a token that is not an SPDX id (so `MIT OR ???` cannot pass on its `MIT`), fail.
  - **The feed (`npm-licences.sh`) lists that package's production tree only.** It runs `pnpm --fail-if-no-match --filter ./<dir> licenses list --json --prod` from the workspace root. With pnpm 10.11.0:
    - `pnpm -C <dir> licenses list` ignores the directory and lists the whole workspace, React's tree included;
    - `./<dir>` is resolved against the working directory, not against `-C`;
    - a filter that matches nothing exits 0 and prints nothing, which `--fail-if-no-match` turns into a failure.

    Every `dependencies` entry of the `package.json` must be in the listing, so a listing of the wrong tree, or of nothing, cannot pass. pnpm lists an npm alias (`"x": "npm:real@1"`) under the real name, so `real` is what must be there. A `file:` dependency under another name than its package's is listed under the package's name too, and fails: name it for its package. Its must-fail fixture (`npm-licences-fixture.sh`, a workspace of local packages under `crates/gates/fixtures/npm/workspace`) must report the package's GPL dependency, and neither the root's LGPL one nor the package's AGPL development one. It must also fail on a directory that is no workspace package.
  - **Exceptions (`crates/gates/npm-licence-exceptions.json`).** The maintainer chose this on 2026-12-05, when the Mermaid bridge ([#134](https://github.com/boengai/csr-dev-tools/issues/134)) brought in three packages outside the list: `elkjs@0.9.3` (EPL-2.0, a hard dependency of mermaid 12.1.0 that provides `layout: elk`, shipped unmodified with its notice), `robust-predicates@3.0.3` (Unlicense, through d3-delaunay) and `khroma@2.1.0` (no `license` field in its `package.json`, so pnpm lists it as `Unknown`, but it ships an MIT `license` file). The global list is not widened, since that would let any later package under such a licence in without a review. Each package gets a named entry instead, in a file of the gates crate, with `package`, an exact `version`, `licence` (the one it is accepted under), `reason`, and `listed_as` when pnpm lists it under another expression than its licence (`Unknown` for khroma).
    - **The rule:** an entry matches its package at its exact version, listed under the expression it names, and nothing else. A version bump, a package of another name under the same licence, and the pinned package under another licence all fail, until a `gates` PR reviews and pins the new case. A package at two versions is judged for each, so the pinned one passes beside a new one that fails. A version that is not exact (`^1.0.0`, `1.x`, `*`, a range, a tag), an entry with a missing or blank field or an unknown one, and a repeat of a package and version are errors in the file itself.
    - **Who reads it:** the licence judge (`npm_licences.rs`); `read-bridges.mjs` and `build.ts`, which take the licence id for a package whose `package.json` names none from an entry listed as `Unknown` at that exact version (khroma's `MIT`), so its section of the licences file reads `Licence: MIT` and carries the `license` file at its root. `bridges-fixture.sh` reads a stand-in `khroma` at the pinned version, and at the next one.
    - **Adding one** is a `gates` PR that names the package, version, licence and reason, and is the maintainer's decision for a licence of a new kind (strong copyleft, say). Its must-fail cases are `tests/npm_licences.rs`.
  - The root `package.json` is React's and is not judged: its tree holds LGPL, EPL and `Unknown` packages today.

## Copied code

- **Settings:** jscpd 5.4.3 over `crates/**/*.rs`, not counting tests or `crates/registry/src/generated.rs`. It runs with `-f rust`, `min-tokens 70`, mild mode, `--exit-code`, and without `--ignore-identifiers`.
- **No baseline.** The count starts at zero clones and stays there.
- **The fix is to move the code down,** into `ui/kits` or a logic crate. A clone between Tools usually means a shell's API is missing something.
- **jscpd's ignore comments are banned** by the source rules.

## Tests

### A port PR includes

- **Logic tests:** every case in the Tool's React spec (`src/utils/*.spec.ts`) has a native Rust test in its logic crate, with the same input and the same expected output. The PR body maps each case to its test. For a bridge-backed Tool, see "Definition of done for a ported Tool" item 2.
- **Its journeys on Dioxus:** the Tool's one line in the Dioxus spec filter (`e2e/parity/dioxus-filter.ts`, "The Dioxus spec filter"), so its React journeys run there unchanged, and unported Tools' journeys stay out (`docs/ux/parity.md`). The contract suite and axe pick it up from the registry.
- **Saved inputs:** if the Tool saves input, its #38 golden values and its rows in `crates/registry/src/storage.rs`.
- **No new Playwright spec.** Specs come from `main` (`docs/ux/parity.md`).

### Mutation testing

- **The gate:** cargo-mutants 27.1.0 `--in-diff` against the merge base, on each changed logic crate and on `persist`. No mutant may survive on a changed line.
- **Not covered:** `ui` and the Tool crates, which need a browser.
- **`#[mutants::skip]`** needs a reason comment on the line above it.
- **A `sync` PR skips it.** Its code was reviewed and merged on `main`, where the mutation gate never ran, and a port into `develop`'s split crates rewrites whole files, so `--in-diff` would judge all of it as new (#510: 100 survivors and 31 timeouts in `logic-formatter` alone, and the script stops at the first failing crate). The `dioxus` job runs the `pr_skips_mutants` test (`crates/gates/tests/pr.rs`) before the step, and the step runs only unless that wrote `sync=true`. It writes it only when **both** hold: the title's kind is `sync`, and the PR's head merges `main` into the base, so that it brings `main` commits the base lacks and base commits `main` lacks (`pr_source::merges_main`, the same ancestry rule `pr-body` uses). A topic branch that borrows the title, or a merge of `main` under another kind, still runs the mutants. If the test cannot tell (a git error, an unreadable title), the step fails and the mutants run.
  - **Its debt is tracked per crate.** The sync's author files one issue per logic crate, or for `persist`, with surviving or untested mutants, `mutants debt: logic-<crate> from sync #<PR>`, and links it from the port issues of the Tools that use the crate. The port PR of each of those Tools clears it before merging: each mutant is killed with a test, or marked `#[mutants::skip]` with a reason comment above it, as the gate always asked. Its `--in-diff` run does not judge the old lines, so the debt is cleared by a whole-crate `cargo mutants -p <crate>` run, reported in the PR body.
  - **Not covered:**
    - The `dioxus` job reads the title when it starts, and editing a title never reruns it ("`pr-body`" above), so a PR retitled afterwards keeps the verdict it got. The maintainer merges every `sync`, and sees its title.
    - The exemption covers the whole PR, not only the commits that come from `main`. A sync's own commits (the ports of `main`'s fixes into the split crates, and the resolution of its conflicts) are the code that would be judged, so no commit-level rule can tell them from a topic commit added to the branch. `merges_main` checks ancestry, not that. The maintainer reads every `sync` before merging it, which is the check on what it holds beyond `main`'s changes.
- **A `split` PR** moves files with `git mv`, and the diff given to `--in-diff` is rename-aware (`git diff -M`). Only lines that really changed are judged. A whole-crate run is made once, as a report in the PR body. Its gaps become one follow-up issue per crate.
- **There is no coverage percentage.**

### Browser tests

`platform` is the one crate that touches the browser, and on the host every call is `Unsupported`, so its wasm32 paths are tested in a browser (#272).

- **The runner.** `crates/platform/tests/browser.rs` is an integration test of `#[wasm_bindgen_test]` functions, compiled for `wasm32-unknown-unknown` only (`#![cfg(target_arch = "wasm32")]`: on the host it is an empty test). Each test binary starts with `wasm_bindgen_test_configure!(run_in_browser)`: without it the runner runs that binary in Node, where the first `window` call fails the test. A browser test that needs `platform`'s private items sits in a `#[cfg(all(test, target_arch = "wasm32"))]` module of the library, and the same step runs it; the library's own native `#[test]`s are compiled for wasm32 there and not run. The `dioxus` job runs it, and every browser test in the library's own `#[cfg(test)]` modules, with `cargo test -p platform --target wasm32-unknown-unknown --lib --tests`, and `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner`, in headless Chrome. A new browser test goes in that file, or in another integration test of `platform` that the step then names. Until `platform` declares the harness (any mention of `wasm-bindgen-test` in its manifest) the step has nothing to run and asks the image for `chromedriver` and `google-chrome --version` only, so a missing browser fails it early; once it is declared, a run in which no browser test passed fails it (the runner passes a binary with none, and an `#[ignore]`d test is not a pass), and so does a failing test, which `pipefail` keeps `tee` from hiding. The step judges the run as a whole: deleting `tests/browser.rs` while a browser test of the library still passes is a change a reviewer sees in the diff, not one the step refuses. The first run of Chrome on the runner is the first PR with a browser test.
- **The tools.** `wasm-bindgen-test-runner` comes with the `wasm-bindgen` CLI the job installs ("Pinned tools"), so it is the lockfile's version and takes no pin of its own. Chrome and `chromedriver` are the runner image's own (`CHROMEWEBDRIVER`), as the Playwright runs use its Chrome, so they are not pinned either. A run on a machine of your own sets `CHROMEDRIVER` and, when Chrome is not where chromedriver looks, `WASM_BINDGEN_TEST_WEBDRIVER_JSON` to a `webdriver.json` that names its binary.
- **The harness crate.** `wasm-bindgen-test` is a `dev-dependency` of `platform`, for wasm32 only, and pinned in the root manifest to the release made for the lockfile's `wasm-bindgen` (`=0.3.67` for `0.2.117`): its own dependencies name that `wasm-bindgen` exactly, so a bump moves the two together and the CLI with them. The layer check lets `platform` take it as a dev-dependency and no other layer the allowlist judges in any kind (the `gates` crate and the `wasm/` wrappers are outside the allowlist, as they are for every browser crate), and fails `platform`'s normal dependency on it (`tests/layers.rs`, over `fixtures/workspaces/layers` and `layers-platform`).
- **What it covers.** Calls whose browser half a host test cannot see, such as a write to `<head>`. A test that needs a worker, a network or a page of the built app belongs to the Playwright runs instead.

## Engine bridges

How a bridge is built and shipped is ADR-0033, "Amendment, 2026-11-29: how a bridge is built and shipped".

- **The package** is `crates/bridges/js`. Its `dependencies` are what the bridges ship. The build tooling (Vite, TypeScript) comes from the root `package.json`.
- **`bridges.json` declares each bridge:** its name, its entry, and the exact files its build emits. The files are named `bridge-<name>.js`, and any further one `bridge-<name>.<part>.<ext>` (`js`, `mjs`, `css` or `wasm`). The stylesheet a bridge's imports make is `bridge-<name>.css`. A bridge that bundles a package also emits its licences file, `bridge-<name>.LICENSES.txt`, the one text file a bridge may declare.
- **The build** (`build.ts`, run by `pnpm dioxus:assets`) makes one Vite library build per bridge into `crates/platform/assets/bridges/`, which is not committed. It names each build's stylesheet for its bridge (`lib.cssFileName`): Vite would name them all for the package, so they would write one file. It empties its output directory first. It takes another one, as its fixture does, only outside the checkout and the package (neither it, inside it, nor around it) and holding nothing but `bridge-*` outputs, with links followed before the paths are compared.
- **Licence notices.** Each module is a redistributed copy of the packages it bundles, so a licences file ships with it, and the module's banner names that file by name ("Notices" below says why, and how). Since [#993](https://github.com/boengai/csr-dev-tools/issues/993) it is in `licenses/`, not beside the module in `assets/`: the banner has no directory, and the name is the only link.
- **`platform` holds each URL** in `crates/platform/src/bridges.rs`, as an `asset!()` with dx's minifier off. A licences file has one too, with dx's hash suffix off and `#[used]`, since no code reads its URL.
- **The output check** (`check-bridges.sh`, after the Dioxus build) has `read-bridges.mjs` read the syntax trees with Vite's parser, and the `gates` crate judge them (`bridge_outputs.rs`). A grep is not used: grammar data and worker source hold `from` and `import(` in strings. It fails on:
  - in an output: a static `import`, an `export … from`, an `import()` of a fixed string, or a `new URL('…', base)` whose base reads `import.meta.url`, with no exception. The base is read from the syntax tree, so ``` ``+import.meta.url ```, which Vite's library build writes, counts, and a string that only spells it does not. `import.meta` read by a computed key counts too;
  - a computed `import()`, unless the output file is on the allow-list (`COMPUTED_IMPORTS`, a gate file). Each entry names a file, and the URL it reaches, and allows one in that file. It holds the ADR-0033 names: `bridge-monaco.js`, and for pdf.js `bridge-pdfjs.js` (its fallback worker) and `bridge-pdfjs.worker.mjs` (the decoder fallback in the worker file it ships);
  - an emitted file no bridge declares, a declared file not emitted, a file not named for its bridge, or a manifest with no bridge;
  - a bridge that bundles a package whose module's banner does not name its licences file, or whose licences file is not there or does not cover that package, or code that a package holds from elsewhere ("Notices" below);
  - a `dist-dioxus` that does not ship each bridge output byte for byte (a JavaScript worker's folder has its own rule, below), or ships a `bridge-*` file the build did not write, so what was parsed is what ships. dx ships each under a hashed name, but a licences file must ship under its own name, `licenses/bridge-<name>.LICENSES.txt`, since the banner names it (not under `assets/`, which the host caches as immutable: "Cache rule for `/assets/*`");
  - in the package's sources (`build.ts` and `*.spec.ts` aside): an import, or a `new URL('…', import.meta.url)` of a fixed string, that names neither a file of the package nor one of its `dependencies`. Node would also find React's packages in the root `node_modules`, which the licence check never sees. Type-only imports are erased, and pass;
  - a symlink anywhere in the package, `node_modules` aside, to a file or to a directory, wherever it leads. The rule above judges a path as it is spelled, and Vite follows the link, so an import through one can bundle outside files with no import left to read;
  - in those sources too, what Vite may bundle without leaving an import for any rule here to read: `import.meta.glob` (and `globEager`), `require`, and an `import()` or a `new URL(…, import.meta.url)` of anything but a fixed string or a name. A name is a variable or a property of one, such as `url` or `urls.diff`, which is how a URL from Rust arrives. A template, a ternary or a joined string fails. With Vite 8.3.4 an eager glob, and some of these others, put files from outside the package into the output.
- **A JavaScript-built worker** (the regex worker, ADR-0040 §4, [#784](https://github.com/boengai/csr-dev-tools/issues/784)) is built from the bridges package too, and its one output, `entry.js`, passes the same checks as a bridge's module. `bridges.json` declares it as `worker-<name>` (so no bridge is named `worker-…`) with the one file `worker-<name>/entry.js`, and only a name in `worker_files::JS_WORKERS` may: a Rust worker's entry is the build's generated template, which imports its glue, and its folder is the byte check's alone. The reader finds the folder in the workers directory (`crates/platform/assets/workers`, `workers` beside the bridge outputs unless `check-bridges.sh` is given a fourth argument), as the worker build named it, `worker-<name>-dxh<hash>` (#790), or as `worker-<name>` before that, and keys its files `worker-<name>/<file>`, whatever the hash is. Two folders of one worker fail the read. Beyond the rules above:
  - a file of the folder that `bridges.json` does not declare, or a declared one that is not there, fails as a bridge's would (`bridge-files`);
  - what `dx` ships must be the folder the build wrote: under that very name, `assets/worker-<name>-dxh<hex>/`, which is a hash of the bytes the build wrote, so another build's folder fails; with no file the build did not write, and the folder present at all (`bridge-shipped`). Its bytes are not compared: `dx` 0.7.10 runs `esbuild --minify` over each `.js` file of a folder asset, with no option to turn it off (ADR-0040, amendment of 2026-12-07). So the shipped script is parsed too, and gets the same load rules as the built one (`bridge-output`). A `JS_WORKERS` worker that ships with no entry in `bridges.json` fails (`bridge-manifest`), since its output would otherwise go unparsed;
  - a worker that bundles an npm package fails (`bridge-licence`): its folder holds `entry.js` alone, so no licences file could ship with the notices the package asks for. The regex worker bundles none.
- **Its must-fail fixture** (`bridges-fixture.sh`, over `crates/gates/fixtures/bridges`) runs the real parser. A worker's folder (`worker/`) is checked with it: `good/` must pass, as it is and with a shipped script of other bytes that loads nothing, `bad/` (a static import, a re-export, an `import()` of a fixed string, a `new URL(…, import.meta.url)` and a computed `import()`) must fail with each, and a shipped script that imports or does not parse, a folder shipped under another build's name, one not shipped, a file the build did not write, a worker shipped but not declared and two builds of one worker must each fail with their own line. Every rule must fire, and text and URLs that only look like loads must pass. Its two committed symlinks, a directory's and a file's, lead to the `styled/` sources beside it. An output that does not parse, or a missing output directory, fails too. Then it runs the real `build.ts` over two bridges that each import a stylesheet (`styled/`), and the check must pass what that writes. It does the same over stand-in packages (`licensed/`, copied and installed as a `node_modules` by the script): a dependency of a dependency, a peer, a dependency and a peer that no module loads, an import of a `.ts` file by a `.js` name, a `pick.js` beside a `pick.ts` whose import must not be asked for, a `?raw`, a `?url`, a `?url&inline`, an `?inline&url` and a `?v=2&raw` import of a file whose own import must not be asked for, an optional dependency that is loaded (the build lists it) and whose own header names it (so the check asks for its section), one that no module loads and that has no licence file (neither side may ask for it), a `NOTICE` file, a licence text that holds a divider line, and a package's own `@license` comment, which the build must keep in the module, and a legal comment in `licensed-dep` for code it holds from elsewhere (`embedded-helper`, with its entry in the fixture's `embedded-licences.json`), whose section the build must write, a `/** @license embedded-tagged … */` comment there with no `!` (`embedded-tagged`, with an entry too), whose section the build must write as well, a `/*! Copyright (c) 2016 Jed Watson. … */` header there, which asks for none, and a header in `licensed-peer` that opens with no name after its `@license` tag, which asks for none. The module must start with its banner and hold no licence text, a bridge that bundles nothing gets no banner and no file, and a second build must go over the first's outputs. Then each of these must fail: the module with its banner removed; a licences file with no section, for the five packages the check asks for, `licensed-optional`, `embedded-helper` and `embedded-tagged`; one without `embedded-helper`'s section; one without `embedded-tagged`'s; the table without its entry, which must fail the build too; a Dioxus build without the licences file; an import of a directory that has a `package.json`; the file that the `?raw` import reads, imported instead with `?inline`, `?no-inline`, `?url=1`, `?urlx`, `?worker`, `?worker&url`, `?url&worker` or `?raw&sharedworker`, which Vite bundles as a module or a worker, imports and all (a `?url&no-inline` import, which a build would emit beside the module, must pass the check); a package whose `package.json` names no `license`; and a package with no licence file. The last two must fail the build too. Last, the build must refuse each output directory it may not empty, with stand-ins for the package and the checkout, and rebuild over its own outputs.
- **Not checked,** so the reviewer's to catch: an import that a file of the package reaches through `build.ts`, a spec file or an alias in `build.ts`; a stylesheet's `@import` and `url()`, since only JavaScript and TypeScript sources are read; and what a dependency's own code makes Vite bundle, since only the package's sources are read for that. For notices, also: third-party code that a package copied into its own files with no legal comment that opens with its name (a comment that opens with no name, such as `/*! (c) … */` or `/*! Copyright (c) 2016 … */`, asks for nothing), whether an `embedded-licences.json` text is the licence the comment names, code the build tool itself adds (a virtual module such as a helper; no bridge had one on 2026-11-30), a package that a dependency imports without naming it in its `package.json` (the build still lists it), an optional dependency or peer that only a dependency imports (likewise), whether a licence file's text is the licence its `package.json` names, whether the licences file lists anything more than the packages asked for, where in the module the banner sits (the fixture shows that the build puts it first), whether the host serves the licences file (no browser or CSP run fetches it), and that a package's own legal comments reached the module: only the fixture, which runs the real `build.ts` over a package that has one, shows that the build keeps them.
- **Notices** (issue [#338](https://github.com/boengai/csr-dev-tools/issues/338)). MIT asks for its copyright and permission notice in all copies, and Apache-2.0 (§4) for a copy of the licence, the notices in the code, and the `NOTICE` file when there is one.
  - **Not React's way.** React's build is Vite 8.3.4 with no setting of its own for either, so it drops every legal comment (`comments.legal` is off when it minifies) and writes no licences file (`build.license` is off). A trial app build that imported DOMPurify kept none of its `@license` header.
  - **Keeping legal comments is not enough.** No CodeMirror or Lezer package has one in what it ships. DOMPurify has one, and its Apache-2.0 `LICENSE` never names its authors, so only that header does. `build.ts` therefore keeps them (`comments: { legal: true }`) and also writes the licence files.
  - **What the build writes,** for each bridge that bundles a package: `bridge-<name>.LICENSES.txt`, with one section per package. A section is headed, between two lines of 80 `=`, by `<name>@<version>` and `Licence: <id>`, where the id is the `license` string of its `package.json`. It holds the text of every licence and notice file at the package's root (`LICENSE`, `LICENCE`, `COPYING`, `NOTICE`, with any `-…` or `.…` ending but a code or JSON one), with LF line endings and trimmed. A dual-licensed package keeps both texts: DOMPurify's section holds Apache-2.0 and MPL-2.0. The module starts with `/*! Licences: bridge-<name>.LICENSES.txt */`, written into the finished chunk, so no minifier setting can remove it. A package with no such file or an empty one, or no `license` string and no exception that names its licence ("Dependencies" → "Exceptions"), fails the build: how its notice is supplied is then a `gates` PR.
  - **Code a package holds from elsewhere.** DOMPurify 3.4.16's dist holds Babel's regenerator helpers under `/*! regenerator-runtime -- Copyright (c) 2014-present, Facebook, Inc. -- license (MIT): https://github.com/babel/babel/blob/main/packages/babel-helpers/LICENSE */`, and its own licence files are Apache-2.0 and MPL-2.0 only, so no package section carries that MIT notice. No `package.json` names such code, so the bridges package's `embedded-licences.json` does: each entry is keyed by the name the code's legal comment opens with, and gives its licence id, the file of its licence text (committed beside it, under `embedded-licences/`), and where that text came from. The regenerator text is Babel's `packages/babel-helpers/LICENSE` at `a0690e39`, the file the comment names; the installed `@babel/runtime` 7.29.10's `LICENSE` was not used, since it lacks the Facebook, Inc. copyright line the comment gives. The build reads each legal comment of the finished module, with Vite's parser: one that the minifier keeps, as esbuild and Rolldown decide, so one that opens with `!` (`/*!` or `//!`) or holds `@license` or `@preserve` (Rolldown 1.2.13 keeps `/** @license … */`, `// @license …` and `/* @preserve … */`, and drops `@License`). One that speaks of a licence or a copyright (`licence`, `license`, `copyright` or `(c)`, in any case) and opens, after any `!` and any `@license` or `@preserve` tag, with a name that is no bundled package's (compared without case, so `DOMPurify` is `dompurify`'s) gets a section headed `<name> (inside a bundled package)` and `Licence: <id>`, followed by the entry's text. A name with no entry, or an entry with no id or no text, fails the build. A banner (`Licences: …`) is no such comment, and the word `Copyright` is no name: what follows it is a year or a holder, never the code's name. The judge reads the comments the same way, from `read-bridges.mjs`'s parse of the module, and the table from the bridges package, and wants each such name to have an entry and its section.
  - **Which packages:** every one in the module graph, and all that those must have: their `dependencies` and non-optional `peerDependencies`, followed on from each. That is more than the bundle may hold: tree shaking can drop a package whole, and its section stays. An optional dependency or peer is not followed, and is listed only when it is in the module graph (a name in both `dependencies` and `optionalDependencies` is optional, as npm reads it). Following them would fail honest builds: `pdfjs-dist` 6.4.299 has an optional `@napi-rs/canvas`, whose per-platform packages hold no licence file, and which ones are installed depends on the machine. The reader still lists each one that is installed, and what it leads to, apart, as optional: the judge asks for its section only when the module holds a legal comment that opens with its name, which shows that the bundle holds it. Otherwise that package's own header would be taken for code of no bundled package.
  - **The check does not ask the build.** `build.ts` is not a gate file, so a bridge PR can change it. `read-bridges.mjs` works the set out itself, from the bridge's entry through the package's own sources to each import, and on through each `package.json`, and reads each licence id and licence file. It resolves a relative import as Vite does by default: the path, the TypeScript file a `.js` name may stand for, each extension in Vite's order, then an index file. An import whose query holds a bare `raw` or `url` parameter, wherever it stands among others (`?url&inline`, `?v=2&raw`), is not followed, since Vite bundles that file as text or as a URL. The reader tests each parameter as Vite 8 does, so `?url=1` and `?urlx` are followed, and so is any query with a `worker` or `sharedworker` too, since Vite's worker plugin runs first and bundles the worker, imports and all. A directory that has a `package.json` is not resolved, since Vite takes its `main`, or another field, over the index: the import is reported as one the reader cannot follow. The judge (`bridge_notices.rs`, rule `bridge-licence`) wants a legal comment of `bridge-<name>.js` that is exactly the banner, and, for each package, its heading (`<name>@<version>` and the licence id) followed directly by each of its texts, in their files' name order, with a blank line between them, so a text under another package's heading does not count. The judge matches that whole block and never cuts the file at a divider, since a licence text may hold such a line (none of the 1,327 licence and notice files installed on 2026-11-30 did). Comments come from the parser, so a banner in a string does not count. A licences file that was not emitted, a package that is not installed, has no licence text or names no licence, an import the reader cannot follow, and a bridge with no list of packages fail too.
  - **Beside the module, not in it.** ("Beside" was `assets/` until #993; it is `licenses/` now, as "Not hashed" below says.) The maintainer decided this on the PR for [#338](https://github.com/boengai/csr-dev-tools/issues/338). Written into the module, the texts took `bridge:dompurify` from 9,926 to 17,073 B (+72%, brotli, local macOS, against `34ef0ca2`), and every user of a bridge would download them. No page fetches the licences file.
    - **How it ships:** `asset!()` with `with_hash_suffix(false)`. In a trial, dx 0.7.10 copied such a file into `assets/` under its own name with its bytes unchanged, so the name in the banner is the file the build writes. `build-dioxus.sh` then moves it to `licenses/` (below), beside the font licences React's `public/` already puts there.
    - **Cost,** brotli, local macOS, against `e75b6b61`: the four `asset!()` calls add 644 B to `wasm:main` (193,073 to 193,717, under its 204,800) and 672 B to `page:/` (215,136 to 215,808, under its 218,112), which every visitor loads. Each new bridge that bundles a package adds another. `bridge:dompurify` grows from 9,926 to 10,112 B (+186, 1.9%, where the 2% rule allows 198), for the banner and the two legal comments in the package's own code, and stays under its 10,240 ceiling. `bridge:jsonpath` goes from 8,211 to 8,237 B. The two CodeMirror rows grow by the banner in raw bytes, and their brotli sizes came out 52 and 10 B smaller. The licences files are 19,744 (`codemirror`), 23,741 (`codemirror-lang`), 29,737 (`dompurify`, with the regenerator section) and 5,288 (`jsonpath`) raw bytes. The regenerator section left every module's bytes as they were (sha256 of each `bridge-*.js` unchanged, 2026-11-30).
    - **Not hashed, so not under `assets/`:** `_headers` caches `/assets/*` for a year ("Cache rule for `/assets/*`"), and a notice's URL is fixed, so a browser would keep an old one. `build-dioxus.sh` moves each unhashed `assets/*.LICENSES.txt` and `assets/*.LICENSE.txt` (a bridge's, and the background-remover model's) to `licenses/` right after dx, before the stamper. No page fetches them, and the `asset!()` statics that make dx copy them name `/assets/…`, a URL nothing reads. The bridge check reads them in `licenses/` (`bridge-shipped`); one left under `assets/` fails there and in the byte check. `build-dioxus-fixture.sh` proves the move.
- **The probe bridge** (`probe`) is the smallest code these gates run on. No Tool calls it. Removing it removes its `bridge:probe` row, so that is a `gates` PR.
- **No browser runs a bridge yet.** ADR-0033 §6 puts each bridge's CSP check on its Tool's journey, and no Tool calls a bridge yet. The browser proof is deferred to the browser test runner ([#272](https://github.com/boengai/csr-dev-tools/issues/272)).

## Font notices

Issue [#897](https://github.com/boengai/csr-dev-tools/issues/897). The Typst compiler's wasm embeds six fonts, and a font's licence asks for its text, its copyright and, for GPL 3, a pointer to its source in a form a user can read. A worker's folder holds exactly its worker's files and a wasm cannot carry a banner, so the notice is a file of the site: `public/licenses/fonts/NOTICE.txt`, beside the texts it names. `public/` is Vite's folder on `main` and `public_dir` in `crates/app/Dioxus.toml` here, so both builds serve it at `/licenses/fonts/`. The `gates` crate checks it (`font_notices.rs`, `font_features.rs`, in `cargo test`):

- **Every font file has a block.** The walk over `crates/`, `wasm/` and `public/` (leaving out `target`, `node_modules` and `crates/gates/fixtures`) takes each file with a font extension (`otf`, `ttf`, `ttc`, `woff`, `woff2`, `pfb`, `eot`) and hashes it. `NOTICE.txt` must hold a block headed by that file's name whose `SHA-256` is the file's. A font that changed, so its version, copyright and source may have too, fails until its block follows it (`font-notice`).
- **A block is complete** (`font-notice`): it has `Name`, `Version`, `Copyright`, `Licence`, `Texts`, `Source` and `SHA-256`. The hash is 64 lowercase hex digits, the source starts with `https://`, `http://` or `git://`, and each text it names is a non-empty file in `public/licenses/fonts/`. A GPL font's source is the font's editable source (its FontForge file), not its release.
- **A block no font matches is stale** (`font-notice-stale`), so notices do not outlive their fonts.
- **A dependency feature that embeds fonts fails** (`font-feature`). A font that no file holds comes in through a feature: `typst-assets`' `fonts` (Libertinus, DejaVu Sans Mono, New Computer Modern, New Computer Modern Math) and `embed-fonts` of `hayro`, `hayro-interpret` and `hayro-svg` (the Foxit fonts). The check reads the features cargo resolves for `wasm32-unknown-unknown` (`cargo metadata --offline`). It needs those fonts' blocks first, then the entry of `FONT_FEATURES` removed in the same `gates` PR.
- **The notice is in what `dx` serves**: a test reads `public_dir` from `crates/app/Dioxus.toml` and fails if it is not the folder the notice is in.
- **Its must-fail fixtures** are `crates/gates/fixtures/fonts/`, one tree per case (a font with no block, with no notice file, one that changed, an incomplete block, a text that is not beside the notice, a stale block, a malformed hash and source, and a font in a folder called `fixtures`), run by `tests/font_notices.rs`, and the feature check's own cases there.
- **Not checked,** so the reviewer's to catch: that a block's licence, copyright and source are true (the PR that adds the font checks them against the release), that a text is the licence the block names, that a font is the unmodified file of its release, and a font in a form this list of extensions does not know, or built into code. Nothing in the app links to the notice.

## Head-stamped pages

`scripts/dioxus/stamp.ts` runs over the build after dx (ADR-0035 §6; issue [#26](https://github.com/boengai/csr-dev-tools/issues/26)). Its tests (`stamp-build.spec.ts`) run in `ci`.

- **Which Tools:** those with a `crates/tools/<key>` directory. Each gets `tools/<key>/index.html`: dx's page with the Tool's head tags, written by React's own `renderRouteHtml` (`vite-plugins/prerender.ts`), and an empty root. That file imports without an extension, so `stamp.ts` gives Node a resolve hook that tries `.ts`.
- **The home page** (`index.html`, which also answers unknown URLs) gets the eight values of React's `index.html`, read as the registry generator reads them. It fetches nothing early until the stamper gives it an early fetch; the download test judges it from then on.
- **A tag dx's page lacks is added.** `crates/app/index.html` holds none of the seven meta and canonical tags today. A tag written with its attributes in another order, with other quotes or not in lowercase (`<TITLE>`) fails the build, rather than being added a second time.
- **The early fetch,** straight after `<meta charset>`: a `<meta name="wasm-early-fetch">` and the committed script, inline.
  - **`content`** names the main module, and the Tool's own module only when that file is at most 128 KiB (131,072 bytes), uncompressed, as the build measured in `docs/perf/wasm-early-fetch.md` did. The Tool's module is found by the function it loads (`module_<n>_<Key>Entry`, as the byte rows are). A Tool with no such file gets the main module alone: the byte check is what fails it. The byte scanner counts what `content` names, as the page's own bytes, and reads nothing else in the tag.
  - **`data-size`** is the main module's size, uncompressed.
  - **`data-later`** names the rest: the Tool's own module when it is over 128 KiB, and the CodeMirror bridge (`bridge-codemirror-dxh….js` or its `-lang` build) that the Tool's module names, found by reading the module, which holds the path of each asset it uses. Neither is counted in the page's row, as a Tool's large module never was.
  - **The script starts the first module of `content` at once, and every other module and the bridge when the first has about one round trip left to download.** It reads the first response's body as it arrives, off a clone, and counts the bytes left, by `data-size`, against the speed so far; the round trip is the time to the response's headers. The other requests then cross the wire while the main module finishes, and their bytes do not share its bandwidth: started with it, the Tool's module of Number Base Converter delayed first paint by 300 ms, and started when the main module was in, a round trip (562 ms on the mobile profile) went by with nothing downloading. The bridge is not fetched but preloaded as a module (`<link rel="modulepreload">`), which the app's own `import()` of the same URL takes. Without `data-size` the others start when the first body is in. "CSP" below has its test.
- **The script the stamper patches is renamed.** `_headers` serves `/assets/*` as immutable for a year ("Cache rule for `/assets/*`"), and the stamper changes `assets/app-dxh<hex>.js` after dx wrote it (the split loader's patch, `split-loader.ts`), so dx's name, which moves only when dx's input does, would leave a returning visitor on the old script after the patch alone changed. The stamper renames the patched file to `app-dxh<first 16 hex digits of the SHA-256 of its final bytes>.js` and rewrites that name in every page it writes. A script or stylesheet in `assets/` that names the old file fails the build, since only pages are rewritten. `stamp-build.spec.ts` changes only the patch and expects a new file name and no page that still names the old one. The new name is a hashed one, so the byte check's `asset-hash` rule ("Cache rule for `/assets/*`") passes it, and nothing reads the file by name but the pages.
- **A failed early request is not handed over.** The script gives the loader an early response only when it is `ok`. On an HTTP error, as on a rejected request, the loader's call makes its own request. Without the early fetch the loader asks later, so an error that has passed by then must not reach it. The script as measured did this for a rejected request only.
- **The script is inlined with LF line endings,** and hashed that way. A browser reads CRLF and CR in a page as LF before it hashes an inline script, so a CRLF checkout would otherwise allow a hash that no browser computes.
- **It fails on** a build with no main module or two, two modules for one entry, a page with an HTML comment anywhere in it (the tags are found in the text, so a commented-out one would pass for the live one), a page with no `<meta charset>` or with a stylesheet above it, a `<link>` preload of a `.wasm` file (for both `<link>` rules, `rel` may be double-quoted, single-quoted or bare), a `#root` that is not empty, and a key `tool-routes.ts` does not know.

## CSP

- **The post-migration CSP** is a gate file (ADR-0033 Decision 6 and "Handed on"). The Dioxus Playwright project serves `dist-dioxus` with it, through `crates/gates/scripts/serve-dioxus.mjs`.
- **A shared fixture**, for the Dioxus project only, fails any test that sees a `securitypolicyviolation` event (`e2e/parity/csp.ts`). The specs import `test` from `@playwright/test` and are never edited, so the Dioxus config maps that import to the fixture through its own tsconfig (`e2e/tsconfig.dioxus.json`). It listens on every page of the test's context, and of any context the test opens itself (`browser.newContext`, `browser.newPage`), as the screenshot tests do.
- **Violations inside workers** (ADR-0040 §7). One fires on the worker, not the page, so the page cannot listen for it, and `page.on('worker')` would attach a listener after the worker's first task has run. So `serve-dioxus.mjs` sends each script a worker asks for (`Sec-Fetch-Dest: worker`, which includes each module a worker imports) with a one-line listener in front of it, once per worker. It tells the pages of the test's browser context over a `BroadcastChannel`, `__cspViolation`, and the fixture reports what arrives like a page's violation, so one test's workers reach only its own pages. It only listens: the worker's code, its headers and its CSP are the build's, and no other file is changed. It covers dedicated and nested workers that load their scripts from the server, in every engine that sends `Sec-Fetch-Dest` on worker requests (proved in Chromium; a browser that does not would leave its workers unwatched, not fail); a violation raised while the script is being fetched, such as `worker-src` refusing it, fires on the page instead, where the fixture already sees it. One the worker raises while it fetches a static import the policy refuses (an import of another origin) fires on the worker before any module body, the listener included, has run, and is not seen; a refused import also stops the worker from starting, so the journey fails on its own. A classic worker's `"use strict"` would no longer lead its script, and ours are modules.
- **Its must-fail checks** are in `e2e/parity/csp.spec.ts`: tests marked `test.fail()` whose bodies assert nothing, so only the fixture can fail them. One runs an inline script, one does the same on a page of a context the test opens itself, and one starts a module worker that breaks the CSP. If the CSP ever let the script run, or the fixture stopped reporting, the test would pass and the run would fail. The worker one is needed because the page-level ones would pass even if the fixture missed worker violations. Its worker is the server's own `/__csp-fixture/violating-worker.js` (`crates/gates/fixtures/csp`, the one file `serve-dioxus.mjs` serves that is not the build's): it runs an `eval`, catches its own error and posts back that it is done after the violation's task has run. The test waits for that and throws nothing, so no error can satisfy `test.fail()`; a worker that never starts ends the wait after five seconds with no violation, and the run fails. That test would also pass if the page's own CSP had blocked the worker, so a plain test beside it, which takes the worker's one report out of the fixture's list, proves the report comes from the worker. The other two tests check that the app shell renders with the CSP header sent, and that it is styled: one stylesheet link in the static head, and `#root`, the mount element, laid out by `src/index.css`.
- **It covers every journey,** not only those of Tools with an Engine bridge.
- **Its trace takes no DOM snapshots** (`trace: { mode: 'retain-on-failure', snapshots: false }` in `playwright.dioxus.config.ts`, set after `...parity`, whose own `use` would replace it). A snapshot re-fetches the page's `blob:` images from inside the page, `connect-src` refuses that, and the fixture fails the test: the Image Converter's queue shows an object URL for each file (#788). The CSP does not allow `blob:` again for it. The trace keeps the actions, the console and a screencast; its network log is empty, since Playwright records the network with the snapshots (measured on 1.64.0).
- **The early-fetch script's hash** (`docs/perf/wasm-early-fetch.md`) is added to `script-src` by the stamper, which writes the policy file's CSP plus that one `'sha256-…'` source into the build's `_headers`. `serve-dioxus.mjs` hashes the committed script itself, with LF line endings, and does not start unless `_headers` names the CSP exactly once, for every path (`/*`), as the policy plus that hash. It reads `_headers` as the repo's model of the static host does (`readHeaderRules` in `e2e/perf/pages-server.ts`, mirrored rather than imported): a line that is not indented is a path, so the CSP must be an indented `Content-Security-Policy: …` line under `/*`. So the run serves what the static host will, and a build cannot loosen or drop the policy: not with another hash or source, another path's CSP, a header that detaches it, or a CSP line the host would read as a path. Its must-fail fixture is `serve-dioxus-fixture.sh`.
- **`/assets/*` carries the CSP.** A worker takes its CSP from its own response, not from the page (ADR-0040 §7), and every worker file is under `/assets/`. `_headers` holds the CSP for `/*`, which matches every path, `/assets/…` and a worker folder's files included, and `serve-dioxus.mjs` refuses a `_headers` that does not, and sends the CSP on every response it serves. `serve-dioxus-fixture.sh` fetches a wasm file, a script and a worker folder's file under `/assets/` and fails on any without the build's CSP, with a `/assets/*` cache rule added to `_headers` too. Every Rust worker needs `'wasm-unsafe-eval'`, which the policy has in `script-src`, and the background-removal worker fetches its self-hosted model under `connect-src 'self'`.
- **`_headers` is not yet ready for production.** The `develop` preview deploys it as it is ("Preview deploy"). It holds the CSP and the cache rule for `/assets/*` ("Cache rule for `/assets/*`"). Which other headers the Dioxus site sends (React's `public/_headers` also has `X-Content-Type-Options` and `Referrer-Policy`) is not decided, [#971](https://github.com/boengai/csr-dev-tools/issues/971). Cutover decides it, and a header added before then leaves the CSP check as it is.
- **The two-engine download test** (`e2e/parity/wasm-downloads.spec.ts`) is ADR-0031's first condition in CI: on a stamped Tool page each engine requests each wasm module and each CodeMirror bridge once, and the main module before dx's loader has arrived. It runs in Chromium and WebKit (the `downloads` and `downloads-webkit` projects), with every wasm response, every bridge and the loader held for 400 ms.
  - **A fixture page**, so it judged the script before the first port: the stamper's page for one Tool, made from a copy of the build (its home page's own early fetch taken out first, since the stamper adds one and a second would make every request twice) and answered in place of that URL, under the CSP the server sends. The build never holds it. The app goes home from a Tool it has not ported, but only after the main module has loaded. Two probes show that each assertion can come out the other way: the same page with its early fetch taken out, and a second request for the main module.
  - **A failed early request:** with the first request for the main module answered by a 503, the fixture page still renders, after a second request.
  - **Every module fetched early is asked for.** A count cannot show this: a module fetched early and never used is requested once, too. So on the fixture page and on every ported Tool's page, the test also waits for the browser's own `fetch` to be back, which the script does only when the loader has claimed its last early response. No build has a Tool's module yet, so a probe runs a ported Tool's checks on the fixture page with one the app never asks for added to its `<meta>`, and they must fail on this. It shows that the loader asked for each module, not that the Tool then rendered: the parity journeys judge that.
  - **The rest starts after the main module.** With the loader held for three seconds, so that the app cannot ask for anything, the Tool's module must be requested by the page's own script, and not before the main module's response has come. A probe, the same page with the Tool's module first in the meta, is requested before it.
  - **The home page**, once the stamper gives it an early fetch (the test skips until then): the main module before the loader, and the dashboard's module after the main one and before the loader, with each module requested once.
  - **Every ported Tool's own page**, from `PORTED`, the spec filter's keys, where its module must be requested too. So a `port` PR adds no spec and changes no gate file. The route module's single download is judged for the first time by the first port: no build before it has a Tool's module.
  - A wrapper that fetched early but did not hand the response over made the fixture page fail in both engines, with two requests for the main module.

## Byte ceilings

These extend the byte check in `docs/perf/budgets.md` → "CI on `develop`". The same ceiling file and the same two limits apply: 2% over the base branch, and the committed ceiling. The ceiling file is a gate file, so raising a ceiling is a `gates` PR. Its rows are:

- each page (already in `budgets.md`);
- the main wasm module, and each Tool module, keyed by its Tool entry (`HashGeneratorEntry`), not the file hash: dx names a module's file by the function it loads, not by the loader's module name (ADR-0036, "Amended when the app gates were built");
- each Engine bridge, as the sum of the files it ships;
- each worker, as the sum of the files of its folder, measured from the build output, because the perf harness skips requests made inside workers.

The PR that first ships a file sets its row.

- **No name sections.** `build-dioxus.sh` passes dx `--debug-symbols false`, so no module ships its wasm `name` section: dx keeps it under `--wasm-split`, and it cost about 62 KB (brotli) of the main module. The maintainer chose this on 2026-12-08. A browser's stack traces, a panic's included, lose function names. `build-dioxus-fixture.sh` holds the flag.
- **Measuring.** `crates/gates/scripts/measure-bytes.mjs` reads the build: each file's brotli size (quality 11) and raw size, and the same-origin files each page's HTML loads at first, outside HTML comments (its scripts, images, media sources, video posters, stylesheet, preload or icon links, and every module a stamped page's `<meta name="wasm-early-fetch">` names, resolved against the page; the fixture for the last is `measure-bytes-fixture.sh`). An image or source with a `srcset` counts its largest candidate, since which one loads depends on the screen. The main module counts once in a page, even when the HTML preloads it. The scanner models the HTML our own build writes (dx's `index.html` and the stamper's pages), not every way HTML can load a file: markup it does not model, such as `<picture>` source selection, `imagesrcset` preloads, `<template>` contents or `<video preload>`, is modelled by the `gates` PR that first emits it. A wasm, JS or CSS file such markup loads still fails the check as a stray. An image or media file it loads is not counted until then, and the maintainer's read of that PR's diff is what catches it. The `gates` crate (`bytes.rs`) makes the rows from it.
- **Row keys.** `page:<route>` (the HTML, the files it loads, and the main module), `wasm:main`, `wasm:<Tool entry>` for each loader's module, `wasm:chunks`, the sum of the chunks wasm-split shares between modules (each is named `chunk_<n>_split`, and `<n>` can move between builds), `bridge:<name>`, the sum of every file named `assets/bridge-<name>[.<part>]-dxh<hex>.<ext>`, and `worker:<name>`, the sum of every file under `assets/worker-<name>-dxh<hex>/` (ADR-0040 §2 and §6: `dx` ships each worker as a folder asset, and the files inside keep their names). Those files are matched by name, with no list, and two builds of one file fail. A bridge's licences file ("Engine bridges" → "Notices") is in no row: no page fetches it, so it is not page weight (`bytes/bridges.json` and `tests/bridge_rows.rs` prove it). A wasm, JS (`.mjs` too) or CSS file that fits none of these and that no page loads fails the check: a worker file outside a hashed worker folder is such a stray.
- **A worker's folder is named by the build, not by `dx`** (ADR-0040 §2, [#790](https://github.com/boengai/csr-dev-tools/issues/790)). `dx` 0.7.10 puts no hash in a folder asset's name (`FolderAssetOptions::into_asset_options` sets `add_hash: false`), and `/assets/*` is cached as immutable, so the name has to change with the files or a returning visitor keeps a stale worker. `scripts/dioxus/build-workers.ts` (`pnpm run dioxus:workers`) gives each folder of `crates/platform/assets/workers/` the name `worker-<name>-dxh<hash>`, `<hash>` being 16 hex digits of a SHA-256 over its files' paths and bytes, and writes one `asset!()` static per folder into the committed `crates/platform/src/workers/folders.rs`, which `WorkerPackage` reads. An `asset!()` needs a string literal, so the name has to be in Rust source. `dx` copies that folder to `assets/worker-<name>-dxh<hash>/` as it is, so the name above and the byte check's reading of it are one rule. The drift check (`dioxus.yml`, "Worker folder names are what the worker build writes now") fails a `workers/folders.rs` that differs from what the build wrote in that run, or that is not committed, so a worker PR that changes a worker file commits the new name with it. A build that is not reproducible would fail it on every run (a wasm that holds the path of the machine it was built on, for one): the Rust worker build must see to that before the first Rust worker ships.
- **A worker's folder holds exactly its files.** A Rust worker's holds `entry.js`, `<name>.js` and `<name>_bg.wasm` (what `wasm-bindgen --target web --out-name <name>` writes, and the entry the build adds, so no `.d.ts`); the regex worker's, written by the Vite build, holds `entry.js` alone. A missing file fails, so a smaller total from a dropped wasm cannot pass under its ceiling, and so does an extra one, in a subfolder or not, and a second folder of the same worker. The folder's name is read as `worker-<name>-dxh<hex>`, `<name>` in kebab-case. The usual rules hold: a worker with no ceiling fails, and the 2% rule applies. `worker_files.rs` holds the rule, and `bytes/workers.json` with `tests/worker_rows.rs` are its fixture.
- **The per-file limit** ([#240](https://github.com/boengai/csr-dev-tools/issues/240)). Cloudflare Pages takes no file over 25 MiB (26,214,400 B), so the byte check fails a build that holds one (`file-limit`, `file_limit.rs`), whether or not a row covers it. It judges the raw size, which is what is uploaded, and `bytes-jump-accepted` does not lift it. A measurement without a file's raw size fails too. `bytes/oversize.json` with `tests/file_limit.rs` are its fixture, and `measure-bytes-fixture.sh` shows that the raw sizes are measured. A `.onnx` file is not compressed for its brotli size: no row counts it (background-remover's model is 25,888,640 B, and its sha256 pin fixes its bytes), and brotli spends about half a minute on it.
- **The checks.** A measured row with no ceiling fails, and so does a ceiling with no file. A row more than 2% over the base branch fails too (`bytes-jump`), unless the maintainer has put the `bytes-jump-accepted` label on the PR, for a planned jump such as the router's. Then it warns, and the ceiling still holds. The label covers the commits the maintainer saw: it counts only when it was last added after the PR's head was committed, so after a new commit the maintainer removes and re-adds it. Agents never add the label. Removing it does not re-run `dioxus`: adding the `unlabeled` trigger would make the job skip on every other label change, and a skipped run counts as passing. So the maintainer re-runs `dioxus` after removing it. Every ported Tool must have its own `wasm:<Tool entry>` row, or its code landed in main, and its `page:/tools/<key>` row, or the build holds no stamped page for it. They run in `dioxus` (`tests/bytes.rs`, `byte_check`), and the fixtures in `crates/gates/fixtures/bytes/` must fail them.
- **The row check.** It runs in `pr-body`, next to the path check, which sees only that the ceiling file changed. A `port` or `shell` PR may only add rows for its own Tool (`page:/tools/<key>`, `wasm:<Tool entry>`), a `bridge(<name>)` PR only `bridge:<name>`, and a `worker(<name>)` PR only `worker:<name>`. An `app(…)` PR may add only the rows of the modules the app itself loads late, which are no Tool's: `wasm:DashboardEntry`, `wasm:SidebarEntry`, `wasm:PaletteEntry` and `wasm:SettingsEntry` (`ceiling_rows.rs`). A `gates` PR cannot set them ahead of the module, since a row with no file fails the byte check. Changing or removing a row is a `gates` PR. The ceiling file is reached through no symlink, on it or on a folder above, or a later PR would change the rows without touching its path (`tests/app_rows.rs`).

## Cache rule for `/assets/*`

The Dioxus build's `_headers`, which the stamper writes (`scripts/dioxus/headers.ts`), holds two rules: React's cache rule, `/assets/*` with `Cache-Control: public, max-age=31536000, immutable` (`origin/main:public/_headers`), and the CSP for `/*` ("CSP"). Without the first, every hashed file was revalidated on each load, and repeat-load Ready was 14% to 153% over React ([#993](https://github.com/boengai/csr-dev-tools/issues/993), `docs/perf/cutover-run.md`). It is the one header of [#971](https://github.com/boengai/csr-dev-tools/issues/971) the maintainer has decided; the others are still open.

- **Both rules reach a file under `/assets/`.** Cloudflare Pages gives a request every matching rule's headers, and joins one header named twice with a comma ([its headers page](https://developers.cloudflare.com/pages/configuration/headers/): "An incoming request which matches multiple rules' URL patterns will inherit all rules' headers"). The rules set two different headers, so a worker's `entry.js`, a wasm module and the model get the CSP and the cache header, nothing is joined, and the CSP stays on every path it covers. `_headers` has no other `Cache-Control` rule, which the host would join with this one. The stamper's spec (`stamp-build.spec.ts`) holds the file's exact text, and `serve-dioxus-fixture.sh` holds that the CSP reaches `/assets/…` with a cache rule beside it. The local perf server (`e2e/perf/pages-server.ts`) reads the same file, so it answers `/assets/*` with the rule too.
- **Immutable is safe only when a file's name changes with its bytes.** So the byte check fails any file under `assets/` whose own name or folder's holds no content hash (`asset-hash`, `crates/gates/src/asset_names.rs`): `-dxh<hex>` of at least eight digits, ending the name before its extension, or ending the name of a folder it is in. It is judged from `measure-bytes.mjs`'s file list, so it covers every kind of file: wasm and JS modules, a worker's folder, the model, fonts, stylesheets and notices. `tests/asset_names.rs` is its must-fail case: one file of each kind with no hash, and names that only look hashed, must each fail, and a build of hashed files must pass.
- **What the build ships there today** (2026-12-09, 119 files): every module, stylesheet, bridge file and the model hashed by dx (`<stem>-dxh<hex>.<ext>`, 15 or 16 digits), and each worker as a folder the worker build named (`worker-<name>-dxh<hash>/`, "Byte ceilings").
- **A file that must keep its name is not under `assets/`.** Licence notices are the case: the module's banner names `bridge-<name>.LICENSES.txt`, and a stale copy would be kept for a year. `build-dioxus.sh` moves them to `licenses/` ("Engine bridges" → "Notices"), where no cache rule reaches them. The banner carries no directory, so it now names a file that is not beside the module in `assets/`; it is at `/licenses/<that name>`. Another file with a fixed URL does the same, or its `asset!()` takes dx's hash.
- **dx's hash follows the content, proven once.** The check sees that a name holds a hash, not what the hash covers, so a probe build recorded it ([#790](https://github.com/boengai/csr-dev-tools/issues/790) had found that `dx` hashes nothing for a folder). On 2026-12-09, `dx` 0.7.10 built the app, then built it again with one byte added to a bridge's module, the model and the stylesheet, and a line to a licences file. The bridge module went from `bridge-jsonpath-dxh616832f9399f38f.js` to `…dxhe5c05f43e5cafdb2.js`, the model from `modnet-dxh3c221f7a4a6d484.onnx` to `…dxhc9b82b0e3984fac.onnx` and the stylesheet from `stylesheet-dxh813be25cd786f7.css` to `…dxh2233ed74c428610.css`. The licences file, whose `asset!()` turns the hash off, kept its name with new bytes, which is why a notice does not stay under `assets/`. A change to the Rust code moves every wasm module's name too, as the two builds' main modules show. **Revisit when `dx` is upgraded:** run the probe again (ADR-0040, amendment of 2026-12-09).
- **Not checked,** so the reviewer's to catch: that a worker folder's hash covers every file in it (`build-workers.ts` hashes all of them, and its drift check holds the name); a file outside `assets/` that something treats as immutable; and a file the stamper changes after dx, which keeps dx's name. The one today is the script that holds the split loader (`assets/app-dxh<hex>.js`), which `split-loader.ts` patches. Its name holds the bytes dx wrote, and the bundle names the main module's hashed file, so it moves whenever that module does; but a PR that changes only the patch changes the bytes and not the name, and a returning visitor keeps the old script for a year. Such a PR must name the file with a hash of the patched bytes first (the stamper would rewrite each page's reference), or accept that. A new stamper patch of a file under `assets/` is the same case.

## PR kinds

The title starts with the kind. The path check fails a PR that changes a file outside its kind's set. `Cargo.lock` and the generated stylesheet (`crates/ui/assets/stylesheet.css`) may change in any kind except `docs`: Tailwind reads class names from every `.rs` file under `crates/`, so a PR that adds one rebuilds the stylesheet. So may the font notices (`public/licenses/fonts/`, "Font notices"), since the check wants a font's block in the PR that adds or changes the font.

| Kind | Title | May change |
|---|---|---|
| `port` | `port(<key>): …` | `crates/tools/<key>/**`; logic it adds for that Tool in `crates/logic/<name>/**` (never a change to logic another ported Tool already uses); one line each in `crates/app/Cargo.toml` and the Ported Tool list; that Tool's new rows in the ceiling file, `storage.rs` and the #38 goldens; its line in the Dioxus spec filter; its entry in the layout fixtures (`e2e/parity/layout-fixtures.ts`) |
| `split` | `split(<crate>): …` | `crates/logic/<name>/**` and `wasm/crates/<name>/**` |
| `shell` | `shell(<layout>): …` | one shell and the `ui` parts only it needs, under `crates/ui/**`, plus one Tool's `port` set |
| `foundation` | `ui(…)`, `platform(…)`, `bridge(…)`, `persist(…)`, `registry(…)`, `worker(…)`, `app(…)`, `logic(…)` | one primitive, kit, capability, bridge or part, in that crate; `crates/app/Cargo.toml`; the root `Cargo.toml` only to add that crate as a workspace member, when that is its only change (the PR that brings in `crates/ui`, `crates/app` and the other single crates); for an app part, the new row of a module the app loads late, in the ceiling file ("Byte ceilings"); for a bridge, `crates/bridges/**`, its URL in `crates/platform/src/bridges.rs`, `pnpm-lock.yaml` (only as "A bridge PR's lockfile" allows), and its new `bridge:<name>` row in the ceiling file; for a worker, `crates/workers/<name>/**`, its `WorkerPackage` variant in `crates/platform/src/workers.rs`, the generated folder names it reads (`crates/platform/src/workers/folders.rs`), its new `worker:<name>` row in the ceiling file, and the `.gitignore` line for the worker output folders (`crates/platform/assets/workers/`; whichever worker ships the first folder needs it), plus for the regex worker (JavaScript) its source `crates/bridges/js/src/worker-regex.*` and its entry in the Vite library build (`crates/bridges/js/build.ts`, `bridges.json`), and for a Rust worker the worker build, `scripts/dioxus/build-workers.*`, `scripts/dioxus/worker-entry.template.*` and `package.json` (its `dioxus:*` scripts), which the first Rust worker brings and a later one changes only for a build setting or an entry need of its own; for the registry generator and the stamper, `scripts/dioxus/**`, but not the early-fetch script, a gate file. Never a Tool crate |
| `gates` | `gates: …` | gate files, `docs/quality/**`, and an ADR that records the change; or `Cargo.lock` alone, for `cargo update` |
| `docs` | `docs: …` | `docs/**` except `docs/quality/**`, plus `CONTEXT.md`, `CONTRIBUTING.md`, `CLAUDE.md` and `.claude/**` |
| `sync` | `chore: sync main into develop …` | anything, as a merge commit from `main`; skips `cargo-mutants --in-diff` ("Mutation testing") |

- **A bridge PR's lockfile.** React's tree shares `pnpm-lock.yaml`, and no gate judges that tree. So the check (`bridge_lockfile.rs`, over the base branch's tip and the PR's merge result) lets a `bridge(<name>)` PR change only the `crates/bridges/js` importer, and the `packages` and `snapshots` entries that no other importer reaches: it may add entries, and change or remove those only the bridges reached. It fails on any other importer, any other section (`settings`, `overrides`), and an entry another importer reaches. It follows the base's dependency lines to find those entries, compares entries as text, and fails on a lockfile that is not version 9 in the layout pnpm writes, or on a dependency line it cannot follow. Its must-fail cases are `tests/bridge_lockfile.rs`, over `crates/gates/fixtures/lockfile`.
  - This happens in honest work: a bridges package that asked for `style-mod@4.1.2` made pnpm 10.11.0 move React's `@codemirror/view` and `@codemirror/language` from `style-mod@4.1.4` down to it. The fix is a version that leaves React's alone. If no version does, the maintainer decides how the change lands, since no other kind may change `pnpm-lock.yaml`.
- **No hard cap on lines.** A CI warning, not a failure, shows above 1,000 changed lines, not counting generated files and lockfiles.
- **Hand-reviewed `gates` PRs.** The path check and the mixing rule cannot judge three kinds of PR, so the maintainer reviews them by hand. All are titled `gates: …`, and the path check is expected to fail on their code files.
  - **The workspace skeleton PR,** which added the gates themselves along with the first crates ([#63](https://github.com/boengai/csr-dev-tools/pull/63)).
  - **A PR that brings in a deferred gate with the code it judges** (ADR-0036 → "Amended when the gates were built"). The Dioxus build, byte and CSP gates come with the first `crates/app`, the TypeScript and npm licence gates come with the first `crates/bridges/js` or `scripts/dioxus`, the bridge gates with the first bridge package ([#275](https://github.com/boengai/csr-dev-tools/issues/275)), the stylesheet step comes with the first `crates/ui` ([#237](https://github.com/boengai/csr-dev-tools/issues/237), ADR-0034 → "Amendment, 2026-11-29: how the stylesheet is built"), and the gates on stamped pages come with the stamper ([#297](https://github.com/boengai/csr-dev-tools/issues/297), ADR-0036 → "Amended when the stamper was built"). It holds only the smallest code the gate needs, and its body shows the gate's must-fail fixture failing.
  - **A PR that changes a gate together with the shape of a file it reads** that is not a gate file, since neither can change first: keying the spec filter by Tool (ADR-0038 §2, [#81](https://github.com/boengai/csr-dev-tools/issues/81)), and the notices the bridge build writes with the rule that reads them ([#338](https://github.com/boengai/csr-dev-tools/issues/338)).

## The PR body

There is one template per kind in `docs/quality/pr/`, except `sync`, which needs only its title. Agents open PRs with `gh pr create --base develop --body-file docs/quality/pr/<kind>.md`, after filling the template in.

`pr-body` checks:

- **the title's kind prefix,** and for `sync`, that the PR comes from `main`, or from a branch that brings `main` commits the base lacks (a sync with conflicts to resolve);
- **nothing inside an HTML comment counts,** since GitHub hides it;
- **the kind's required headings** (each template's `##` headings);
- **for `port` and `shell`:** a filled case-mapping table;
- **for every kind but `sync`:** a non-empty `## Automated review`.

There is no hand-check section to tick. The merge is the hand check (see "The maintainer" below): a required check that stayed red until the maintainer ticked boxes hid real failures, and a tick proved nothing an agent could not also write (ADR-0036, "Amended when the hand check was dropped").

## Review

### The automated reviewer

- **When:** the agent that wrote the PR runs the `code-review` skill (Standards and Spec) against `develop` before opening it, and fixes what it can.
- **Recorded:** each finding and its outcome (fixed, or why not) goes under `## Automated review`.
- **What it looks for**, beyond the gates:
  - comments that restate the code;
  - names that say nothing;
  - options, parameters and branches added "in case";
  - `#[expect]` reasons that say nothing;
  - style written from a timer or an animation-frame loop (ADR-0034);
  - error paths that reach a toast or a panic instead of the status slot;
  - a case-mapping table that does not match the React spec;
  - code that does not do what the issue or ADR asked.

No AI reviewer runs in CI. That is revisited after the first ten ports.

### The maintainer

- **Only the maintainer merges into `develop`.** Agents never merge, not even `sync` PRs.
- **Before merging, the maintainer checks** (nothing in the PR records it; merging is the record):
  - the hand check in `docs/ux/parity.md` → "The reviewer's hand check": side by side with `main` in GPU Chrome, at desktop and phone width; the golden path and one error case; and how it feels;
  - every new `#[expect]` reason;
  - every gate-file change and every new dependency;
  - the `## Automated review` section;
  - one read of the diff, asking of each new item: "would I have chosen this?"

## Definition of done for a ported Tool

A Tool is ported when all of these hold on `develop`:

1. **The crate.** `crates/tools/<key>` exists, with one Tool entry. The entry returns the view of the shell its registry layout names. A `custom` Tool returns `ToolFrame`'s view, and its registry entry names an ADR that exists.
2. **The logic.** It lives in logic crates. Every React spec case has a Rust test with the same input and expected output, and no mutant survives on a line the port changed.
   - **A bridge-backed Tool** (an engine in JavaScript: jsonpath-plus, mermaid, DOMPurify, Monaco, pdf.js) meets the first half in two places, since no native test can run the engine ([#344](https://github.com/boengai/csr-dev-tools/issues/344)):
     - a case the engine itself evaluates is held by the bridge's own JS spec (`crates/bridges/js/src/*.spec.ts`), with the same input and expected output. A case it lacks is added in a `bridge(<name>)` PR first;
     - what the Tool's own Rust does around the bridge (input shaping, trimming, output formatting) has native Rust tests.

     The PR body's case table names, for each React case, the test that holds it, of either kind. Replaying a corpus through the facade in the browser test runner may be added later ([#909](https://github.com/boengai/csr-dev-tools/issues/909)). No port waits on it.
3. **The gates.** `dioxus` and `pr-body` pass. The only exemptions are `#[expect]`s whose reasons the maintainer accepted.
4. **The browser checks.**
   - Its React journeys run unchanged on Dioxus, with no retries.
   - The contract suite and axe add no failure beyond the a11y baseline.
   - The CSP fixture sees no violation.
5. **Saved inputs.** If the Tool saves input, its #38 golden values pass and its keys are in `storage.rs`.
6. **Bytes.** Its page and module rows are in the ceiling file.
7. **The page.** Its head-stamped page is built at `dist-dioxus/tools/<key>/index.html`, and passes the download test in both engines.
8. **Review.** The automated review is recorded in the PR. The maintainer did the hand check before merging.
9. **The merge.** It landed as one squash-merged `port(<key>)` PR (or as a `shell` PR's proof Tool), merged by the maintainer.
