# CSR Developer Tools - Development Guide

**Updated:** 2026-12-11

This guide is written for the state after the cutover merge: `main` serves the **Dioxus** build (the Rust/WASM app under `crates/`), and production is deployed by hand from `main` (`deploy-production.yml`, `workflow_dispatch`). The React app (`src/`, `wasm/`, `vite.config.ts`, `vitest.config.ts`, `playwright.config.ts`, the React parts of `e2e/`) is **still in the tree but is not production**. It stays through a soak of at least 7 days because the registry is generated from `src/constants/tool-routes.ts`, the stylesheet input imports `src/index.css`, the parity suite and the React `ci` and `tool-freeze` workflows still run, and it is the rollback target. Retire PRs delete it later. The plan and its decisions are in [#972](https://github.com/boengai/csr-dev-tools/issues/972).

Where this guide gives a version or a count, it names the file that holds it. Read that file if the two disagree.

## Which tree is which

| Tree | Where | Status |
|------|-------|--------|
| Dioxus workspace | `crates/**`, `scripts/dioxus/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` | The live site. The code you change for a Tool, a shell or the app. |
| Engine bridges | `crates/bridges/js` (a pnpm package, `bridges-js`) | JavaScript engines the Rust app calls (CodeMirror, Monaco, Mermaid, DOMPurify, JSONPath, pdf-lib, pdf.js), built by Vite into one module each. |
| React app | `src/`, `wasm/`, `vite.config.ts`, `vitest.config.ts`, `tsconfig.app.json`, `playwright.config.ts`, `playwright.parity.config.ts` | Retained, not production. It still builds and tests, and still feeds the Dioxus build (registry source, stylesheet input). |
| Shared | `e2e/`, `public/`, `docs/` | The Playwright specs run on Dioxus through `playwright.dioxus.config.ts`; `public/` is copied into the build by `crates/app/Dioxus.toml`. |

The branch model today: day-to-day pull requests still target `develop`, because the `dioxus` and `pr-body` workflows run only on pull requests into `develop` until the plan's step A2 adds `main` to them. After A2 and the soak, `develop` is frozen and pull requests target `main`. See [CONTRIBUTING.md](../CONTRIBUTING.md#branches) and [#972](https://github.com/boengai/csr-dev-tools/issues/972) for what is true when you read this.

## Prerequisites

| Requirement | Version | Where it is pinned |
|-------------|---------|--------------------|
| Rust | 1.100.0, with `clippy`, `rustfmt` and the `wasm32-unknown-unknown` target | `rust-toolchain.toml`. `rustup toolchain install` in the repo reads it. |
| Rust edition | 2024 | `[workspace.package]` in the root `Cargo.toml` |
| Node.js | >= 24.5.0 (CI uses 24) | `engines` in `package.json`. Node runs the TypeScript scripts (`node scripts/dioxus/generate-registry.ts`) without a build step. |
| pnpm | 10.11.0 | `packageManager` in `package.json` |
| `dx` (dioxus-cli) | exactly 0.7.10 | `.github/workflows/dioxus.yml` (`dioxus-cli@0.7.10`); the `dioxus` crates are pinned to `=0.7.10` in the root `Cargo.toml` (ADR-0031) |
| `wasm-bindgen` CLI | the version of `wasm-bindgen` in `Cargo.lock` (0.2.117 today) | `crates/gates/scripts/wasm-bindgen-cli.sh version Cargo.lock` prints it. The worker build fails on another version. |
| binaryen (`wasm-opt`) | `version_129` | `crates/gates/scripts/install-binaryen.sh` (linux-x64 only; it checks a sha256). The worker build fails when `wasm-opt --version` differs, because another release writes other bytes. |
| `jq` | any | `build-assets.sh` and `gated-packages.sh` call it |
| Chrome and `chromedriver` | the runner image's | Only for `platform`'s browser tests ([gates.md](quality/gates.md) "Browser tests"). Set `CHROMEDRIVER` for a local run. |
| Playwright browsers | `chromium`, `webkit` | `pnpm exec playwright install --with-deps chromium webkit`, only for the Playwright runs |

Tailwind is not on the list: `crates/gates/scripts/stylesheet.sh` downloads the pinned standalone binary (4.3.3, linux-x64 and macos-arm64) and checks its sha256 before every run. The wasm-pack toolchain is needed only for the retained React app (`pnpm wasm:build`; CI installs wasm-pack 0.15.1 and the same binaryen release).

The tools CI installs, and their versions, are the table in [gates.md](quality/gates.md) "Pinned tools" (cargo-deny, cargo-shear, cargo-mutants, jscpd).

## Installation

```bash
git clone https://github.com/boengai/csr-dev-tools.git
cd csr-dev-tools

rustup toolchain install        # reads rust-toolchain.toml
pnpm install                    # pnpm only
```

Install `dx` 0.7.10 and the `wasm-bindgen` CLI at the `Cargo.lock` version yourself, and put binaryen `version_129` on `PATH`. CI installs both through the pinned `taiki-e/install-action` (`dioxus-cli@0.7.10`, through its `cargo-binstall` fallback; the `wasm-bindgen` CLI at the lockfile's version, checksummed) and binaryen through `install-binaryen.sh`.

## Run the Dioxus app

```bash
pnpm dioxus:serve
```

The script builds the Engine bridges and the regex worker (`pnpm run dioxus:assets`), then the Rust workers and the worker folder names (`pnpm run dioxus:workers`), then runs `dx serve --platform web --package app` from `crates/app`. `dx` prints the address it serves.

`crates/platform`'s `asset!()` calls name files that are built, not committed (the bridges, the regex worker, the Rust workers). Cargo does not compile `platform`, and so `ui`, the Tool crates and `app`, until `pnpm run dioxus:assets` and `pnpm run dioxus:workers` have run once (`crates/gates/scripts/build-assets.sh .` runs both when the checkout has them). The same goes for `cargo clippy` and `cargo test` over those crates.

`crates/platform/src/workers/folders.rs` is generated by `dioxus:workers` and committed. CI fails if it is stale, so commit what the script writes.

## Scripts

### `package.json` scripts for the Dioxus build

| Command | Description | Weight |
|---------|-------------|--------|
| `pnpm dioxus:assets` | Build the Engine bridges and the regex worker (`crates/bridges/js`, Vite) | light |
| `pnpm dioxus:workers` | Build the Rust workers (`cargo build`, `wasm-bindgen`, `wasm-opt`) and name each worker folder with a hash of its files | builds with `cargo`; slow on a cold target directory |
| `pnpm dioxus:serve` | The two above, then `dx serve` | dev build; heavy the first time |
| `pnpm dioxus:build` | `crates/gates/scripts/build-dioxus.sh . dist-dioxus`: the release build with `--wasm-split --debug-symbols false`, then the stamper (`scripts/dioxus/stamp.ts`) head-stamps the pages and writes `_headers`. Output is `dist-dioxus/`. | **heavy**: fat LTO. CI takes 60 to 70 minutes with no Rust cache, 9 to 16 minutes with a warm one ([gates.md](quality/gates.md), #916). Do not run it beside another build on a small machine. |

### Other commands for the Dioxus tree

| Command | Description | Weight |
|---------|-------------|--------|
| `node scripts/dioxus/generate-registry.ts` | Rewrite `crates/registry/src/generated.rs` from `src/constants/tool-routes.ts`, `src/constants/site.ts` and `index.html`. CI fails on any diff. | light |
| `crates/gates/scripts/stylesheet.sh` | Rebuild `crates/ui/assets/stylesheet.css` from `crates/ui/input.css`, which imports `src/index.css` and scans `crates/**/*.rs`. Commit the result: adding a class name in any `.rs` file can change it. | light (downloads Tailwind once) |
| `crates/gates/scripts/ts-gates.sh` | oxlint and oxfmt over `crates/bridges/js` and `scripts/dioxus`, the npm licence rule, and a typecheck of the bridges package | light |
| `pnpm exec playwright test -c playwright.dioxus.config.ts` | The Playwright run against `dist-dioxus` under the post-migration CSP (a local server on port 4174, `crates/gates/scripts/serve-dioxus.mjs`). Needs `pnpm dioxus:build` first. | **heavy**: a full build, then the browsers |

### React scripts (retained)

These still work on the retained React tree. They are not part of the live site.

| Command | Description |
|---------|-------------|
| `pnpm dev` | Build the WASM crates in dev mode, then start Vite on `http://localhost:5173` |
| `pnpm build` | `wasm:build`, then `tsc -b`, then `vite build`. Needs `wasm-pack` and `wasm-opt` on `PATH`. Heavy. |
| `pnpm preview` | Preview the Vite build on port 5173 |
| `pnpm lint`, `pnpm lint:fix` | oxlint (over the whole repo), with or without fixes |
| `pnpm format`, `pnpm format:check` | oxfmt over `src/` only |
| `pnpm typecheck` | `tsc -b --noEmit && tsc -p e2e/tsconfig.json`. Use this, not a bare `tsc --noEmit`: the root `tsconfig.json` has `"files": []` and typechecks nothing on its own. |
| `pnpm test` | Vitest, single run |
| `pnpm wasm:build`, `pnpm wasm:build:dev`, `pnpm wasm:test` | Build or test React's wasm-pack crates under `wasm/` |
| `pnpm test:e2e`, `pnpm test:e2e:ui`, `pnpm test:e2e:headed` | Playwright against the React build (`playwright.config.ts`) |
| `pnpm test:parity` | The parity harness against the React build (`playwright.parity.config.ts`), no retries |

## Checks before you push a Rust change

CI's `dioxus` job runs every gate over the **gated packages**, by name, never with `--workspace`: `crates/gates/scripts/gated-packages.sh` lists them (every member under `crates/` except the gates crate's fixtures, plus the `wasm/crates` wrappers that depend on a `logic-*` crate). The order and the full list are in [gates.md](quality/gates.md) "Required checks". The core of it, in bash, after `pnpm install` and `crates/gates/scripts/build-assets.sh .`. Save it as a script and run it with `bash -e`, so that a failed step stops the rest and the exit status is the failure's (pasted into a shell without `errexit`, a passing `cargo test` at the end would hide an earlier failure):

```bash
set -euo pipefail
# The gated packages. Check each lookup: with no -p flag cargo takes the whole workspace,
# fixtures included.
packages=$(crates/gates/scripts/gated-packages.sh)
specs=$(crates/gates/scripts/gated-packages.sh --specs)   # name@version, which clippy and test need
: "${packages:?gated-packages.sh printed nothing}" "${specs:?gated-packages.sh --specs printed nothing}"
gated=$(sed 's/^/-p /' <<<"$packages" | tr '\n' ' ')
gated_specs=$(sed 's/^/-p /' <<<"$specs" | tr '\n' ' ')

# Formatting: dx fmt on each file that has rsx! (shown for one Tool crate), then cargo fmt, then no diff
for file in $(grep -rls --include='*.rs' 'rsx!' crates/tools/hash-generator); do dx fmt --file "$file"; done
cargo fmt $gated
git diff --exit-code

# Clippy (host and wasm32) and tests
cargo clippy $gated_specs --all-targets -- -D warnings
cargo clippy $gated_specs --all-targets --target wasm32-unknown-unknown -- -D warnings
cargo test $gated_specs
```

Clippy over every gated package and `cargo test` over all of them are **heavy**. While you work, run the one crate you changed (`cargo test -p logic-hash`, `cargo clippy -p tool-hash-generator --all-targets -- -D warnings`) and leave the full set to CI. A logic crate (`crates/logic/*`) holds pure Rust with native tests and compiles without the browser asset files.

The rest of the job (cargo-deny, cargo-shear, jscpd, cargo-mutants `--in-diff`, the must-fail fixtures, the registry and worker-folder drift checks, the stylesheet check, the build, the byte check, the CSP run) is described in [gates.md](quality/gates.md). `cargo-mutants` and the build are the slowest; CI runs them.

### Lints and exemptions

- Lints are `[workspace.lints]` in the root `Cargo.toml`, `clippy.toml` and `rustfmt.toml`; all are gate files, changed only in a `gates` PR.
- The only exemption form is `#[expect(<lint>, reason = "<a sentence>")]` on the smallest item. `#[allow]` is denied.
- One file per module: no `mod.rs`.
- Browser code stays in `platform` and `bridges`. A Tool crate takes no `web-sys`, `js-sys` or `wasm-bindgen`, and never another Tool (ADR-0035 §2; `crates/gates/tests/layers.rs` checks the edges).

## Crates

The workspace is one `Cargo.toml` at the root (ADR-0035). Dependencies run one way:

| Layer | Path | Package |
|-------|------|---------|
| App | `crates/app` | `app`: `Dioxus.toml`, the router, the shell, the ported-Tool list (`src/ported_tools.rs`) |
| Bundle | `crates/bundles/<name>` | `bundle-<name>`: one lazy module over several Tool entries (today `home-widgets`; ADR-0035, amendment of 2026-12-10) |
| Tool | `crates/tools/<key>` | `tool-<key>`: one Tool entry, glue only (84 of them) |
| UI | `crates/ui` | `ui`: primitives, components, the layout shells, the frame, the stylesheet |
| Platform | `crates/platform` | `platform`: every browser API, with opaque types out |
| Bridges | `crates/bridges` | `bridges`: Rust facades over the Engine bridges in `crates/bridges/js` |
| Persistence | `crates/persist` | `persist`: the restore path and the `Store` trait |
| Registry | `crates/registry` | `registry`: the Tool list (`generated.rs`) and the storage-key table (`storage.rs`) |
| Logic | `crates/logic/<name>` | `logic-<name>`: pure Rust, native tests (76 of them) |
| Worker | `crates/workers/<name>` | `worker-<name>`: wasm-bindgen worker packages (`bcrypt`, `bg-removal`, `json-schema`, `typst`), never a dependency of `app` |
| Gates | `crates/gates` | The checks themselves, their must-fail fixtures and `scripts/` |

`wasm/crates/*` are React's wasm-pack packages. Where a package's logic has moved into `crates/logic`, it stays as a thin wrapper that React builds.

## Testing

| Kind | Where | How it runs |
|------|-------|-------------|
| Logic | `crates/logic/*` | Native `cargo test -p logic-<name>`. Every case of a Tool's React spec has a Rust test with the same input and expected output. |
| Saved inputs | `crates/persist/tests/golden_values/` and `e2e/persistence.spec.ts` | Native golden suite in `cargo test`; the Playwright spec seeds React-written values on the Dioxus build |
| Browser, Rust | `crates/platform/tests/browser.rs` | `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner CHROMEDRIVER=<path to chromedriver> cargo test -p platform --target wasm32-unknown-unknown --lib --tests`, in headless Chrome (the `Browser tests` step of `dioxus.yml`; [gates.md](quality/gates.md) "Browser tests") |
| Gates | `crates/gates/tests/` | `cargo test -p gates`; they run each check's must-fail fixture and the real tree |
| Bridges and build scripts | `crates/bridges/js/src/*.spec.ts`, `scripts/dioxus/*.spec.ts` | Vitest, through the root `vitest.config.ts` (`pnpm test`), which matches every `*.spec.ts` outside `e2e/`; React's `ci` job runs them |
| Journeys | `e2e/*.spec.ts` | Playwright. The Dioxus run takes the Tools named in `e2e/parity/dioxus-filter.ts` |
| Contract, a11y, CSP | `e2e/parity/` | The layout contract reads the registry; `a11y-baseline.json` is the ratchet; the CSP fixture fails a test on a violation |
| Retained React unit tests | `src/**/*.spec.ts(x)` | `pnpm test` (Vitest), the same run as the row above |

## Adding or changing a Tool

The Dioxus recipe is spread over these, read them before you start:

- [ADR-0035](adr/0035-dioxus-workspace-and-crate-layers.md) §4 (one crate per Tool), §6 (the registry) and §7 (the lazy Tool entry);
- [ADR-0038](adr/0038-port-order-and-slicing.md) (how work is sliced);
- [docs/ux/README.md](ux/README.md) and `docs/ux/<layout>.md`: every Tool declares a `layout` and is built from that layout's shell;
- [gates.md](quality/gates.md) "Definition of done for a ported Tool" and "PR kinds".

What the code enforces: four sets must agree: the `crates/tools/*` directories, `app`'s Tool dependencies, `app`'s ported-Tool list, and the registry keys (ADR-0035 §3).

Tool metadata (key, name, category, emoji, description, layout, SEO text) is still written in `src/constants/tool-routes.ts`. `node scripts/dioxus/generate-registry.ts` turns it into `crates/registry/src/generated.rs`, so a change there needs the regenerated file in the same PR. The plan keeps the Tool key set unchanged through the soak ([#972](https://github.com/boengai/csr-dev-tools/issues/972)); moving the registry source into `crates/registry` is on the retire list.

## Styling

The stylesheet is Tailwind 4 with the theme in `src/index.css`, built for Dioxus by `crates/gates/scripts/stylesheet.sh` (ADR-0034 §5). The values below are in that file.

- **Colour space:** OKLCH throughout. Primary is purple (`oklch(0.55 0.22 310)`).
- **Font:** Space Mono. **Theme:** dark only (`color-scheme: dark`).
- **Radius:** `--radius-sm: 4px`, `--radius-card: 6px`.
- **Breakpoints:** Tailwind's defaults are removed. Use `tablet:` (48rem), `laptop:` (80rem) and `desktop:` (120rem); `sm:`, `md:`, `lg:`, `xl:` and `2xl:` have no effect.

## Retained React tree: code style

These rules apply to `src/`. oxlint and oxfmt also run, with warnings denied, over `crates/bridges/js` (with `.oxlintrc.json`) and `scripts/dioxus` (with `crates/gates/oxlint-no-npm.json`, which extends `.oxlintrc.json` and bans npm imports) through `ts-gates.sh`.

- **oxlint** (`.oxlintrc.json`): `typescript/array-type` as `Array<T>`, `typescript/no-explicit-any`, `no-console` as a warning, the `react` hook and key rules, and `jsx-a11y` rules.
- **oxfmt** (`.oxfmtrc.json`): print width 120, 2 spaces, no semicolons, single quotes, trailing commas everywhere, sorted imports, Tailwind class sorting (including `tv()`).
- **Exact dependency versions:** `.npmrc` has `save-exact=true`, so `pnpm add` pins.
- **React only:** type declarations live in `src/types/` and conditional classes use `tv()` variants; see `CLAUDE.md` and `CONTRIBUTING.md` for the React tool recipe while it is retained.

## Environment

No `.env` file and no API keys: the app is 100% client-side. The one large asset, the background-removal model, is served from the site's own origin. For an editor, `.vscode.example/settings.json` configures the oxc extension for the TypeScript parts.

## Git conventions

- A pull request title starts with its kind (`port(<key>):`, `split(<crate>):`, `shell(<layout>):`, `ui(…)` and the other foundation kinds, `gates:`, `docs:`, `chore: sync main into develop`). The path check fails a PR that changes a file outside its kind's set. The list is [gates.md](quality/gates.md) "PR kinds", and the body templates are in `docs/quality/pr/`.
- Branch strategy: [CONTRIBUTING.md](../CONTRIBUTING.md#branches).
- A change to a gate file is a `gates` PR (the list is in [gates.md](quality/gates.md) "Gate files").
