# CSR Developer Tools - Architecture

**Updated:** 2026-12-11 | **Describes:** the tree once the cutover merge (#972) has landed and been deployed

This page is the map. The decisions behind it are ADRs, and the lists that change often (gates, byte ceilings, PR kinds) are in [`docs/quality/gates.md`](quality/gates.md). Where a number below can be counted from the tree, the command is given, because the counts move with every port and every retire PR.

## Architecture Pattern

**A client-side single-page app written in Rust and compiled to WebAssembly with [Dioxus](https://dioxuslabs.com) 0.7.10, as one Cargo workspace of layered crates, one crate per Tool.** There is no server code: the build is a folder of static files (`dist-dioxus`) served by Cloudflare Pages. Each Tool is its own lazily loaded wasm module (ADR-0035 §7), so a visitor downloads the app shell plus the Tools they open.

What changed at cutover, and what did not:

| | Served at the production URL | Source |
|---|---|---|
| The Dioxus app | `main` is deployed by hand (`workflow_dispatch`) and uploads `dist-dioxus` | `crates/` |
| The React app | Not served. Retained until the retire PRs (see "The retained React tree") | `src/`, `wasm/`, `vite.config.ts` |

## Technology Stack

| Category | Technology | Where it is pinned |
|---|---|---|
| UI framework | Dioxus `=0.7.10` (`router`, `web`), compiled to `wasm32-unknown-unknown` | root `Cargo.toml` `[workspace.dependencies]` |
| Language | Rust, edition 2024, toolchain `1.100.0` with `clippy`, `rustfmt` and the wasm32 target | `rust-toolchain.toml` |
| Build tool | `dx` 0.7.10 (`dx build --release --platform web --package app --wasm-split --debug-symbols false`) | `.github/workflows/deploy-production.yml`, `dioxus.yml` |
| wasm tooling | `wasm-bindgen` CLI at the version `Cargo.lock` names, `wasm-opt` from a pinned binaryen release | `crates/gates/scripts/wasm-bindgen-cli.sh`, `install-binaryen.sh` ("Pinned tools" in `gates.md`) |
| Routing | Dioxus router: three routes, `/`, `/tools/:slug`, a catch-all (`crates/app/src/route.rs`) | |
| Styling | Tailwind CSS 4.3.3, a pinned binary run by `crates/gates/scripts/stylesheet.sh`; input `crates/ui/input.css` imports `src/index.css`; output `crates/ui/assets/stylesheet.css` (committed) | ADR-0034 §5 |
| Primitives | Written in `crates/ui` on the browser's own elements (`<dialog>`, native inputs, `popover`): dialog, select, menu, tabs, toast, checkbox, switch, radio, slider, combobox, sortable grid, crop box | ADR-0034 |
| Engines kept as JavaScript | CodeMirror 6, Monaco, Mermaid, DOMPurify, jsonpath-plus, pdf.js, pdf-lib, and one JS regex worker, in `crates/bridges/js` (a pnpm workspace package) | ADR-0033; `crates/bridges/js/package.json` |
| Engines in Rust | `tract-onnx` (background removal), `typst` + `typst-pdf` + `typst-svg` and `krilla` (PDF), `lopdf` (PDF page merge and decrypt), `jsonschema`, `apollo-compiler`, `zip`, `syntect` and the rest of `crates/logic/*` | `crates/logic/*/Cargo.toml` |
| Scripts | TypeScript on Node 24 with `pnpm`: the registry generator, the stamper, the worker builder, the bridge build | `scripts/dioxus/`, `crates/bridges/js/build.ts` |
| Lint and format | `clippy` (workspace lints), `rustfmt`, `oxlint`, `oxfmt` (for the TypeScript that remains) | `Cargo.toml` `[workspace.lints]`, `clippy.toml`, `rustfmt.toml`, `.oxlintrc.json` |
| Unit tests | `cargo test` over explicit `-p` package lists, plus the `gates` crate's own tests | `.github/workflows/dioxus.yml` |
| Browser tests | `wasm-bindgen-test` for `platform`; Playwright for the shared journeys, the CSP run and the download test | `playwright.dioxus.config.ts`, `e2e/parity/` |

## Crate layers

The members of the root `Cargo.toml` are listed by layer. Counts below were made with `find crates/<dir> -mindepth 1 -maxdepth 1 -type d | wc -l` on 2026-12-11.

| Layer | Path | Package | Count | May depend on |
|---|---|---|---|---|
| App | `crates/app` | `app` | 1 | every crate under `crates/`, except the workers and the logic crates only a worker uses (`logic-pdf`, `logic-bcrypt`, `logic-bg-removal`); never `wasm/crates`. The only crate that turns on `dioxus/web` |
| Bundle | `crates/bundles/<name>` | `bundle-<name>` | 1 (`home-widgets`) | Tool crates, `ui`, `registry`; only `app` depends on it |
| Tool | `crates/tools/<key>` | `tool-<key>` | 84 | `ui`, `platform`, `bridges`, `registry`, `logic-*`; never another Tool, never `persist`, never `app` |
| UI | `crates/ui` | `ui` | 1 | `platform`, `bridges`, `registry`, `persist` |
| Platform | `crates/platform` | `platform` | 1 | `web-sys`, `js-sys`, `wasm-bindgen`, Dioxus (to turn events into its opaque types) |
| Bridges | `crates/bridges` | `bridges` | 1 | `wasm-bindgen`, `js-sys` |
| Persistence | `crates/persist` | `persist` | 1 | `serde`, `serde_json` |
| Registry | `crates/registry` | `registry` | 1 | nothing |
| Logic | `crates/logic/<name>` | `logic-<name>` | 76 | other logic crates and pure third-party crates; no Dioxus, no browser crate |
| Worker | `crates/workers/<name>` | `worker-<name>` | 4 (`bcrypt`, `bg-removal`, `json-schema`, `typst`) | `logic-*`, `wasm-bindgen`, `js-sys`, `wasm-bindgen-futures`, `web-sys`; never a dependency of `app` |
| Gates | `crates/gates` | `gates` | 1 (+ a Clippy fixture that is a member, + must-fail workspaces that are not) | anything: it reads the others |
| Legacy wasm | `wasm/crates/<name>` | various | 17 | each depends on a `logic-*` crate (see "The retained React tree") |

How the layers are enforced (ADR-0035 §3, ADR-0036): a native test over `cargo metadata` holds each layer to an allowlist of direct dependencies (`crates/gates/src/layers.rs`), so a Tool cannot name `web-sys` or another Tool. Browser access outside `platform` and `bridges` is held by a Clippy `disallowed_methods` list and by `platform`'s public API handing out only opaque types (`FileRef`, `BlobRef`, `ObjectUrl`, `ElementRef`). Four sets are checked equal in CI: the `crates/tools/*` directories, `app`'s Tool dependencies, `app`'s ported-Tool list, and the registry keys.

```text
Cargo.toml, Cargo.lock, rust-toolchain.toml   one workspace at the root
crates/
  app/        router, app shell, ported-Tool list, Dioxus.toml
  bundles/    one lazy module over several Tools' entries (home widgets)
  tools/      one crate per Tool, glue only
  ui/         primitives, components, shells, kits, frame, entry macro, stylesheet
  platform/   browser APIs behind opaque types; the workers' bridge; each bridge's asset URL
  bridges/    Rust facades over the JS engines; js/ holds the engines themselves
  persist/    restore path for saved inputs, Store trait
  registry/   Tool data (generated), storage-key table (hand-written)
  logic/      pure Rust, native tests
  workers/    separate wasm-bindgen packages
  gates/      the anti-slop checks, scripts and must-fail fixtures
scripts/dioxus/   registry generator, stamper, worker builder (TypeScript)
```

## Application Architecture

```text
[Browser]
  └── stamped HTML page (tools/<key>/index.html or index.html)   <- scripts/dioxus/stamp.ts
        ├── inline early-fetch script: starts main.wasm and the Tool's module together
        └── app wasm (crates/app, mounted on #root)
              ├── Router (crates/app/src/route.rs)
              │     ├── /            Home      -> dashboard (lazy), six default widgets (lazy bundle)
              │     ├── /tools/:slug Tool      -> LazyTool over the Tool's ENTRY (lazy, one module per Tool)
              │     └── /:..segments NotFound
              ├── Frame (route layout): header, navigation drawer, settings, the stars, command palette; toasts via "Toaster"
              ├── Late-loaded shell parts (ui::app): sidebar, command palette, settings dialog + stars
              ├── Registry (crates/registry): Tool list, categories, storage-key table
              └── Platform (crates/platform): storage, clipboard, downloads, files, canvas, crypto, Intl, workers
```

- **Main module** holds the shell, the router, the registry data, `platform`'s core and the primitives drawn at first paint (ADR-0035 §7). Everything else is loaded when first wanted.
- **One lazy entry per Tool.** A Tool crate declares exactly one entry with `ui`'s `tool_entry!` macro, whose value (`ENTRY`) wraps wasm-split's `lazy_loader!`. The macro checks at compile time that the module name is the key in snake case, the entry is `<PascalKey>Entry`, the crate is `tool-<key>`, and the returned `ToolView<L>` carries the layout marker the registry names for that key (ADR-0035 amendment "the Tool entry", ADR-0036 §7). Route splitting (`dioxus/wasm-split`, `#[component(lazy)]`) is banned.
- **`ported_tools!`** (`crates/app/src/ported_tools.rs`) lists the Tool keys, one per line, and an `entry_view!` arm per key renders `LazyTool { entry: tool_<key>::ENTRY.later() }`. All 84 registry keys are listed. A new Tool is first a key in the registry (a `ToolRegistryKey` entry and a `ToolRoute` in `src/constants/tool-routes.ts`, then `scripts/dioxus/generate-registry.ts` rewrites `generated.rs` with the `ToolKey` variant, until the retire PRs), then one crate directory, one line in `crates/app/Cargo.toml` and one line (plus an arm) in that file. `tool_entry!` does not compile for a key the registry lacks. The first build also needs ceilings for the Tool's rows in `docs/perf/byte-ceilings.json` (`page:/tools/<key>` and `wasm:<Tool entry>`): a measured row with no ceiling fails the byte check.
- **Home widgets bundle.** The six default dashboard widgets (`base64-codec`, `json-formatter`, `jwt-decoder`, `regex-tester`, `unix-timestamp`, `uuid-generator`) share one extra module, `bundle-home-widgets`, so the first visit pays one round trip, not six (ADR-0035 amendment "a bundle layer"). The stamper skips fetching it when `localStorage` already holds a saved dashboard layout.
- **A crashed Tool** shows `Crash` (`crates/app/src/crash.rs`): "Something went wrong!" and a Show/Hide Error button, as React's router error component did.

### Routing

| Path | Page | Loading |
|---|---|---|
| `/` | Home: dashboard of Tool tiles and the saved dashboard layout | `ui::app::LazyDashboard`, widgets bundle |
| `/tools/:slug` | One Tool, inline in a page `Card` with its name as the heading | `LazyTool`, one module per Tool |
| anything else | `NotFound` | built in |

The static host serves a stamped `tools/<key>/index.html` for each Tool, and the home page for unknown URLs. A request under `/assets/` that matches no file gets a real 404 from `assets/404.html` (see "Deploy shape").

### The registry

`crates/registry/src/generated.rs` holds, as data only (no components, no function pointers), a `ToolKey` enum, a `TOOLS` table of every Tool's key, name, category, emoji, description, SEO text, layout (`Layout::Transformer`, `Codec`, `Comparator`, `Generator`, `FileProcessor`, `Custom`) and, for `custom`, the ADR that says why; plus `CATEGORY_ORDER`, `RENAMED_KEYS`, `SITE_ORIGIN` and `HOME_HEAD`. `crates/registry/src/storage.rs` is hand-written: every key and key pattern the site may write to `localStorage` is a `StorageKey` that can only be built there.

**The generated file is still derived from React's sources.** `scripts/dioxus/generate-registry.ts` reads `src/constants/tool-routes.ts`, `src/constants/site.ts` and the root `index.html`, and CI fails when regenerating leaves a diff. This is why `src/` stays after cutover. The generator is deleted, and `generated.rs` becomes the source, in the retire PRs (ADR-0035 §6 and "Handed on").

Layout counts in `generated.rs`: `grep -c 'layout: Layout::Transformer' crates/registry/src/generated.rs` and the same for the other five variants. On 2026-12-11: 27 transformer, 27 custom, 12 codec, 8 generator, 8 file-processor, 2 comparator (84).

### `ui`

One crate, modules (`crates/ui/src/lib.rs`): `primitives`, `components`, `shells`, `kits`, `frame`, `entry`, `handoff`, `saved_text`, `text`, and `app` (behind the features `app-home`, `app-palette`, `app-settings`, which `app` turns on so that each late-loaded part links only when asked). `STYLESHEET` is the `asset!()` for the generated stylesheet, linked in the static head so the first frame is styled. The full list is in [`component-inventory.md`](component-inventory.md).

- **Every Tool renders inside a frame.** An entry returns a sealed `ToolView<L>`, which only a shell or `ToolFrame` can build, so a Tool cannot skip the frame. Only a `custom` Tool builds its view with `ToolView::frame` or `ToolView::tiled`.
- **Shell per layout:** `transformer`, `codec`, `comparator`, `generator`, `file_processor`, each with constructors per variant (for example `ToolView::transformer_saved`, `generator_random_list`, `file_processor_batch`). The shell owns the layout order, the status slot, the copy and download placement and the empty state (`docs/ux/`).
- **Kits** hold family code that more than one Tool uses (markup-to-PDF, sortable PDF), so "no Tool imports another" never pushes copies into Tools.
- **Common components take no `class` or `style`** (ADR-0034 §5). A different look is a named variant enum (`ButtonVariant`, `ButtonSize`, `CardVariant`, `ToggleVariant`, `SelectSize`, `DialogSize` and so on).
- **Shared state is context** defined in `ui` and provided by `app`: the toast channel, the Tool presentation (`ToolPresentation::Dialog` or `Page`), settings and the saved dashboard layout (`ui::app::Settings`, `ui::app::Dashboard`).

### State and persistence

Saved inputs are read where they are (ADR-0032): the Dioxus build reads the existing `localStorage` keys and shapes and writes them back in the same shape, so the retained React build (rollback target) still reads whatever Dioxus wrote.

- **`crates/persist`** is the restore path and runs natively: laying a stored value over the Tool's defaults, the four ported migrations, envelope versions, the lone-surrogate pass, and the handoff channel. Golden-value tests (`crates/persist/tests/golden_values`) run captured React values through it.
- **A shell turns saving on** by being given a `StorageKey` (`transformer_saved`, `comparator_saved`, ...). A `custom` Tool uses `ui::saved_text` (`use_saved_text`, `use_saved_value`). `persist` defines the `Store` trait, and `ui` implements it over `platform`'s storage calls (`crates/ui/src/shells/local_store.rs`).
- **A failed write never panics** (ADR-0032 §7). Saved inputs belong to one origin, so production keeps serving from the same Pages origin (ADR-0032 §9); `deploy-production.yml` checks that the build's canonical URL is that origin before it uploads.

### Engines, bridges and workers

- **`platform`** has one module per browser capability, not per Tool (`clipboard`, `download`, `file`, `image`, `crypto`, `intl`, `storage`, `timers`, `head`, `worker`, ...). On the host target every call returns `Error::Unsupported`, so `ui` and Tools build and run native tests.
- **Bridges** (`crates/bridges`): one Rust facade module per JS engine (`codemirror`, `dompurify`, `jsonpath`, `mermaid`, `monaco`, `pdf_lib`, `pdfjs`). The engine itself is a file of its own in `crates/bridges/js` (`bridges.json` lists the outputs), built by `pnpm dioxus:assets` into `crates/platform/assets/bridges/` (gitignored) and loaded on first use. `platform` holds each bridge's `asset!()` URL and the facade takes it as a string. Tool code never imports `wasm_bindgen`, `js_sys` or `web_sys`.
- **Workers** are separate `wasm-bindgen --target web` packages (ADR-0040): `bcrypt`, `bg-removal` (MODNet on `tract-onnx`), `json-schema` and `typst` (PDF compile), plus the JS regex worker built with the bridges. `pnpm dioxus:workers` (`scripts/dioxus/build-workers.ts`) builds them, then names each worker folder `worker-<name>-dxh<hash>` from a hash of its files and writes `crates/platform/src/workers/folders.rs`. One typed worker bridge in `platform` carries the message protocol for all of them.
- **Heavy engines stay out of `app`:** `logic-pdf`, `logic-bcrypt` and `logic-bg-removal` are reached only through their workers, and CI checks neither `pdf` nor `typst-library` is in the app's dependency tree.

## Styling Architecture

- **Tailwind CSS v4**, CSS-first, from `src/index.css` (`@theme`, OKLCH colours, dark only). `crates/ui/input.css` imports it with the scan moved from `src/` to `crates/**/*.rs`, leaving out `crates/gates` and `crates/logic`.
- **Class names are written whole** in the Rust source; nothing is assembled with `format!` from fragments, because Tailwind reads the source text. A misspelt utility class in a Rust file is not an error: Tailwind generates nothing for it, and the element goes unstyled. The stylesheet step catches a stylesheet that is out of date and a Tailwind error in the CSS, not a typo.
- **The stylesheet is committed** (`crates/ui/assets/stylesheet.css`), because `asset!()` does not compile without it. CI rebuilds it and fails on any difference. `ui` tells dx not to minify it: dx's minifier would rewrite `oklch()` as `lab()`.
- **Custom breakpoints** `tablet:` (48rem), `laptop:` (80rem), `desktop:` (120rem); the default `sm:` to `2xl:` are removed (`src/index.css`).
- **Motion is plain CSS** (ADR-0034 §6), reduced motion respected (§8).

## Build Pipeline

```text
pnpm install
  -> pnpm dioxus:assets     bridges and the regex worker (Vite) -> crates/platform/assets/
  -> pnpm dioxus:workers    Rust workers: cargo build, wasm-bindgen, wasm-opt; folders named by hash
  -> dx build --release --platform web --package app --wasm-split --debug-symbols false
  -> licence notices moved from assets/ to licenses/
  -> node scripts/dioxus/stamp.ts <out>      head-stamps the pages, writes _headers and assets/404.html
```

`crates/gates/scripts/build-dioxus.sh <checkout> <out>` runs that whole sequence, and is what `deploy-production.yml`, `deploy-preview.yml` and the `dioxus` check call (`pnpm dioxus:build` is `build-dioxus.sh . dist-dioxus`). Locally: `pnpm dioxus:serve` runs the two asset steps and `dx serve --platform web --package app`. A cold release build takes 60 to 90 minutes on CI, so read `gates.md` before changing the build.

- **Profiles.** `[profile.release]` stays as wasm-pack (React's wasm) needs it. `[profile.wasm-release]` is for dx: `lto = "fat"`, `codegen-units = 16`, `panic = "abort"`, `opt-level = "z"`. Fat LTO is required for wasm-split to keep Tool code out of the main module.
- **The stamper** (`scripts/dioxus/stamp.ts`, ADR-0035 amendment "the stamper") writes, over dx's output: a `tools/<key>/index.html` for every Tool with its own title and meta tags, the home page's head, the inline early-fetch script (hashed into the CSP), `_headers` and `assets/404.html`. It reads `src/constants/tool-routes.ts` and React's `vite-plugins/prerender.ts` (`renderRouteHtml`) to do so. Details: "Head-stamped pages" in `gates.md`.
- **Byte ceilings** (`docs/perf/byte-ceilings.json`, a gate file): one row per page (`page:<route>`), the main module (`wasm:main`), each Tool and late-loaded module (`wasm:<Tool entry>`), shared chunks (`wasm:chunks`), each bridge (`bridge:<name>`) and each worker (`worker:<name>`). A measured row with no ceiling fails; so does a ceiling with no file; a row more than 2% over the base branch fails unless the maintainer labels the PR `bytes-jump-accepted`. Cloudflare Pages takes no file over 25 MiB, and the byte check fails one. Sizes are brotli quality 11 (`crates/gates/scripts/measure-bytes.mjs`).
- **No `name` section** ships: `--debug-symbols false` drops it, so stack traces in the browser have no function names.

## Deploy shape

- **Host:** Cloudflare Pages, project `csr-dev-tools`, origin `https://csr-dev-tools.pages.dev` (`SITE_ORIGIN`, `PRODUCTION_URL`).
- **Folder:** `dist-dioxus`: the stamped pages, `assets/` (content-hashed wasm modules, bridges, the stylesheet, worker folders, the background-removal model), `licenses/`, the files from `public/` that dx copies (`public_dir = "../../public"` in `crates/app/Dioxus.toml`: icons, manifest, `robots.txt`, `sitemap.xml`), and `_headers`.
- **`_headers`** (`scripts/dioxus/headers.ts`): a cache rule, `/assets/*` as `public, max-age=31536000, immutable`, and, for `/*`, the CSP from `docs/quality/post-migration-csp.txt` with the early-fetch script's hash added to `script-src`, plus `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin` and `Permissions-Policy` (camera, microphone, geolocation, payment, usb off). Immutable is safe only because the byte check fails any file under `assets/` whose name or folder has no content hash; `assets/404.html` is the one exemption.
- **CSP:** `default-src 'self'`, `script-src 'self' 'wasm-unsafe-eval'` plus the Cloudflare insights host, no `unsafe-eval`, `worker-src 'self'`, `frame-ancestors 'none'`, `object-src 'none'`. The Playwright `csp` project serves the build under it and fails any test that sees a `securitypolicyviolation`, in a worker as well as the page.
- **Workflows** (`.github/workflows/`):

| Workflow | Runs on | What it does |
|---|---|---|
| `dioxus.yml` | pull requests into `develop` | Required check `dioxus`: format, Clippy, tests, must-fail fixtures, `cargo-deny`, `cargo-shear`, `jscpd`, mutants, TypeScript gates, stylesheet, the Dioxus build, byte check, Playwright under the CSP |
| `pr-body.yml` | pull requests into `develop` | The path check (PR kind against changed files) and the PR body check |
| `ci.yml` | pull requests, pushes to `main` and `develop` | Required check `ci`: the React app's wasm build and tests, lint, format, typecheck, unit tests, `pnpm build`, Playwright e2e and parity runs. Still runs while `src/` is retained |
| `tool-freeze.yml` | pull requests into `main` | Fails if the Tool keys in `src/constants/tool-routes.ts` differ from `main`'s (`.github/scripts/check-tool-freeze.sh`) |
| `deploy-preview.yml` | push to `develop` | Builds with `build-dioxus.sh` and deploys `dist-dioxus` to `https://develop.csr-dev-tools.pages.dev/`, which is not indexed |
| `deploy-production.yml` | `workflow_dispatch` only, and only from `main` | Same build, `check-deployment.mjs --build-only`, `wrangler pages deploy dist-dioxus --project-name=csr-dev-tools --branch=main`, then `check-deployment.mjs` against the live URL. Production changes only at the upload step |
| `lighthouse.yml` | pull requests | Lighthouse CI on the React build (`pnpm build`) |

  Which branch day-to-day PRs target, and which checks `main` requires, changes in the order set out in #972. Until step A2 there, PRs still target `develop`, and `dioxus` and `pr-body` run only on PRs into `develop`.

## Testing Strategy

- **Native tests first.** Logic, `persist`, `registry` and most of `ui` run under `cargo test` with no browser. `platform`'s browser behaviour runs under `wasm-bindgen-test` and Playwright. Each port PR carries its tests ("A port PR includes" in `gates.md`); `cargo-mutants --in-diff` runs on changed lines.
- **The `gates` crate** checks layers, manifests, source rules, the layout guard, PR kinds and paths, byte rows and PR bodies, and each check has a must-fail fixture under `crates/gates/fixtures/`.
- **Playwright** (`playwright.dioxus.config.ts`): `csp`, `downloads` and `downloads-webkit` projects, and the parity projects, which run the shared journeys in `e2e/` against `dist-dioxus`. `e2e/parity/layout-contract.spec.ts` walks the Tool list through `e2e/parity/tools.ts`, which still reads `src/constants/tool-routes.ts`; `a11y-baseline.json` is the accessibility ratchet. The rule in [`docs/ux/parity.md`](ux/parity.md) stays in force until the soak ends.

## The retained React tree

The React app is still in the repository after cutover. It is not production. It stays through a soak of at least 7 days (the plan in #972), and the retire PRs delete it afterwards. Until then it is the rollback target, and the following still read it:

| What | Still in the tree | What reads it |
|---|---|---|
| React app | `src/` (including `src/components`, `src/utils`, `src/hooks`), `index.html`, `vite.config.ts`, `vitest.config.ts`, `tsconfig*.json`, `public/` | `ci.yml` (build, lint, tests); `lighthouse.yml`; the rollback path |
| Tool list | `src/constants/tool-routes.ts`, `src/constants/site.ts`, `index.html` | `scripts/dioxus/generate-registry.ts` writes `crates/registry/src/generated.rs` from them; `tool-freeze.yml` compares the keys with `main` |
| Stylesheet input | `src/index.css` | `crates/ui/input.css`; `crates/gates/scripts/stylesheet.sh` |
| Page head | `vite-plugins/prerender.ts` | `scripts/dioxus/stamp-build.ts` (`renderRouteHtml`) |
| Static files | `public/` | `dx` copies it into `dist-dioxus` (`public_dir`) |
| wasm crates | `wasm/crates/*` (17 thin `#[wasm_bindgen]` wrappers over `logic-*` crates), `wasm/scripts/build.sh`, `wasm/vendor/syntect` | React's `pnpm wasm:build`; `logic-pdf`'s tests use the vendored syntect through the root `[patch.crates-io]` |
| End-to-end specs | `e2e/*.spec.ts` and `e2e/platform/` (React-era journeys, which the Dioxus run also uses) and `e2e/parity/` | `playwright.config.ts` (React), `playwright.parity.config.ts`, `playwright.dioxus.config.ts` |

The React-era architecture (TanStack Router, Zustand, Radix, Motion, a hand-written registry in `src/constants/tool-registry.ts`) is not described here. Read the code in `src/`, or this file at the commit before cutover, if you need it.

## Where to read next

| Question | Read |
|---|---|
| Why a workspace of layered crates | ADR-0035 |
| Which engines are Rust and which stay JavaScript; the interop boundary | ADR-0033 |
| How saved inputs are read and kept compatible | ADR-0032 |
| The UI foundation: primitives, modal frame, styling | ADR-0034 |
| Port order and slicing | ADR-0038 |
| Workers | ADR-0040 |
| The gates, PR kinds, byte ceilings, CSP | ADR-0036, `docs/quality/gates.md` |
| The cutover | Issue #972 (the cutover plan) |
| Vocabulary | `CONTEXT.md` |
