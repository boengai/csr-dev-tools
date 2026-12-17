# CSR Developer Tools - Source Tree Analysis

**Updated:** 2026-12-11 | **Describes:** the tree once the cutover merge (#972) has landed and been deployed

The shipped app is the Dioxus workspace under `crates/`. The React app (`src/`, `wasm/`, the Vite and Vitest configs) is retained until the retire PRs, because the registry is still generated from `src/constants/tool-routes.ts`, the stylesheet input is `src/index.css`, and it is the rollback target. "Retained React tree" below marks each part and what still reads it. Counts were taken on 2026-12-11 with `find ... | wc -l`; they move with every port and retire PR, so recount before quoting one.

## Project Root

```text
csr-dev-tools/
├── Cargo.toml              # ★ The one Cargo workspace (members listed by layer). A gate file
├── Cargo.lock              # Shared by the Dioxus crates and the retained wasm/ crates
├── rust-toolchain.toml     # Pinned toolchain (1.100.0, wasm32 target, clippy, rustfmt)
├── clippy.toml, rustfmt.toml, deny.toml, .jscpd.json   # Gate configuration (gate files)
├── crates/                 # ★ The Dioxus workspace (see below)
├── scripts/
│   ├── dioxus/             # Registry generator, stamper, worker builder (TypeScript, Node)
│   └── wasm-test.mjs       # Retained React: runs the wasm/ crates' tests
├── e2e/                    # Playwright specs, shared by both builds (see below)
├── docs/                   # ADRs, quality gates, perf budgets, UX specs, this folder
├── public/                 # Static files; dx copies them into the build (public_dir)
├── dist-dioxus/            # Build output of the Dioxus app (gitignored); this is what is deployed
├── .github/
│   ├── workflows/          # ci, dioxus, pr-body, tool-freeze, lighthouse, deploy-preview, deploy-production
│   └── scripts/            # check-tool-freeze.sh
├── package.json            # pnpm scripts: dioxus:assets, dioxus:workers, dioxus:build, dioxus:serve, plus the React ones
├── pnpm-workspace.yaml     # One package: crates/bridges/js
├── playwright.dioxus.config.ts   # Dioxus run: csp, downloads, downloads-webkit, parity projects
├── playwright.parity.config.ts   # Parity harness (retained React)
├── playwright.config.ts          # React e2e (retained)
├── .oxlintrc.json, .oxfmtrc.json, .npmrc, tsconfig*.json   # TypeScript tooling (scripts, bridges, retained React)
├── CLAUDE.md, CONTEXT.md, CONTRIBUTING.md, README.md       # Contributor and agent docs
│
│   # Retained React tree: not production, deleted by the retire PRs
├── src/                    # React app (see "Retained React tree")
├── wasm/                   # Thin wasm-pack wrappers (17 crates) and the vendored syntect patch
├── index.html, vite.config.ts, vitest.config.ts, vite-plugins/, lighthouserc.cjs
└── ...
```

## The Dioxus workspace (`crates/`)

Layer rules: [`architecture.md`](architecture.md) → "Crate layers", ADR-0035.

```text
crates/
├── app/                    # ★ Entry point. package `app`
│   ├── Dioxus.toml         #   dx configuration (public_dir = ../../public)
│   ├── index.html          #   The page dx builds from; the stamper adds the head tags
│   ├── build.rs            #   Links the wasm without wasm-ld's string tail merging
│   ├── tests/              #   index_html.rs: index.html's head must follow React's head
│   └── src/
│       ├── main.rs         #   Launches the router on #root, provides context, mounts Toaster
│       ├── route.rs        #   Route enum: `/`, `/tools/:slug`, `/:..segments`
│       ├── frame.rs        #   Route layout: header, drawer, settings, stars, palette
│       ├── home.rs, pages.rs   # Home page; Tool page and NotFound
│       ├── ported_tools.rs #   ★ The ported-Tool list: one key per line, plus an arm per key
│       ├── head.rs, history.rs, scroll.rs, shortcut.rs, crash.rs, icons.rs
│       └── frame_tests.rs, test_dom/   # tests
├── bundles/
│   └── home-widgets/       # package `bundle-home-widgets`: one lazy module over the six default widgets' Tools
├── tools/                  # 84 Tool crates, `tool-<key>`, one per directory named by its key
│   ├── README.md           #   (a file so the workspace glob has a match; cargo skips it)
│   └── <key>/              #   Cargo.toml, src/lib.rs: one `tool_entry!` entry, glue only
├── ui/                     # package `ui`: everything a Tool is drawn with
│   ├── input.css           #   Tailwind input (imports src/index.css; scans crates/**/*.rs)
│   ├── assets/stylesheet.css   # Generated, committed
│   └── src/
│       ├── primitives/     #   dialog, select, menu, tabs, toast, checkbox, switch, radio, slider, combobox, sortable grid, crop box, sheet (each with a behaviour list, <name>.md)
│       ├── components/     #   Button, Card, CopyButton, TextField, TextareaField, CodeField, ... (inventory: component-inventory.md)
│       ├── shells/         #   transformer, codec, comparator, generator, file_processor
│       ├── kits/           #   markup_to_pdf, sortable_pdf
│       ├── frame/          #   ToolFrame, ToolPresentation
│       ├── entry/          #   ToolView, layout markers, `tool_entry!`, LazyTool
│       ├── app/            #   Late-loaded app parts: dashboard layout, widgets, sidebar, palette, settings, stars
│       └── handoff.rs, saved_text.rs, text.rs, mod_key.rs
├── platform/               # package `platform`: browser APIs behind opaque types, one module per capability
│   ├── src/                #   clipboard, download, file, image, crypto, intl, storage, timers, head, worker/, workers/folders.rs, ...
│   └── assets/             #   Built bridges and worker folders (gitignored; written by `pnpm dioxus:assets` and `dioxus:workers`)
├── bridges/                # package `bridges`: Rust facades, one per JS engine
│   ├── src/                #   codemirror, dompurify, jsonpath, mermaid, monaco, pdf_lib, pdfjs
│   └── js/                 #   ★ The engines themselves: a pnpm package (bridges.json, build.ts, src/*.ts)
├── persist/                # package `persist`: restore path for saved inputs (src/, tests/golden_values)
├── registry/               # package `registry`
│   └── src/                #   generated.rs (from src/constants/tool-routes.ts), storage.rs (hand-written key table)
├── logic/                  # 76 crates, `logic-<name>`: pure Rust, native tests
├── workers/                # `worker-bcrypt`, `worker-bg-removal`, `worker-json-schema`, `worker-typst`
└── gates/                  # package `gates`: the anti-slop checks
    ├── src/                #   One module per check (layers, manifests, bytes, paths, pr_kind, pr_body, ...)
    ├── tests/              #   Tests and must-fail cases
    ├── fixtures/           #   Must-fail inputs (workspaces, bytes, csp, npm, ts, ...), plus a Clippy fixture crate
    └── scripts/            #   build-dioxus.sh, build-assets.sh, measure-bytes.mjs, check-deployment.mjs, serve-dioxus.mjs, stylesheet.sh, ...
```

Counts to recheck: `find crates/tools -mindepth 1 -maxdepth 1 -type d | wc -l` (84), `find crates/logic -mindepth 1 -maxdepth 1 -type d | wc -l` (76), `find crates/workers -mindepth 1 -maxdepth 1 -type d | wc -l` (4).

### `scripts/dioxus/` (TypeScript, run by Node)

| File | Purpose |
|---|---|
| `stamp.ts`, `stamp-build.ts` | Run after dx: write each Tool's `tools/<key>/index.html`, the home page's head, the early-fetch script, `_headers`, `assets/404.html`, and rename the patched loader script by content hash |
| `headers.ts` | The text of `_headers`: the `/assets/*` cache rule, the CSP (from `docs/quality/post-migration-csp.txt`) and three security headers |
| `early-fetch.ts`, `wasm-early-fetch.js` | The inline script that starts the main module and the Tool's module together, and its hash for the CSP |
| `split-loader.ts` | Patches dx's script that loads split modules |
| `not-found-page.ts`, `home-head.ts` | The `assets/404.html` page; reading the home page's eight head values |
| `generate-registry.ts`, `registry.ts` | Write `crates/registry/src/generated.rs` from `src/constants/tool-routes.ts`, `src/constants/site.ts` and `index.html` |
| `build-workers.ts`, `worker-entry.template.js` | Build the Rust workers and name each worker folder by a hash of its files |
| `content-name.ts` | Names a file by a hash of its final bytes (used for the patched loader script) |
| `*.spec.ts`, `*.fixture.ts` | Tests of the above, run in `ci` |

### Where each build step lives

| Step | Command | Defined in |
|---|---|---|
| Bridges and regex worker | `pnpm dioxus:assets` | `crates/bridges/js/build.ts` |
| Rust workers | `pnpm dioxus:workers` | `scripts/dioxus/build-workers.ts` |
| Stylesheet | `crates/gates/scripts/stylesheet.sh` | `crates/ui/input.css`, pinned Tailwind 4.3.3 |
| Full build into `dist-dioxus` | `pnpm dioxus:build` | `crates/gates/scripts/build-dioxus.sh` |
| Dev server | `pnpm dioxus:serve` | `package.json` (`dx serve --platform web --package app`) |
| Serve a build under the CSP | `crates/gates/scripts/serve-dioxus.mjs` | used by `playwright.dioxus.config.ts` |

## Tests and end-to-end specs

```text
e2e/
├── *.spec.ts               # Per-Tool and per-category journeys (retained from React; the Dioxus run uses them too)
├── platform/               # home, navigation
├── helpers/                # Shared fixtures and selectors
└── parity/                 # Parity harness: csp, wasm-downloads, layout-contract, a11y (+ a11y-baseline.json), screenshots, loading
                            #   dioxus-filter.ts lists the Tools the Dioxus run covers; layout-fixtures.ts holds each Tool's bad-input case
```

Native tests live beside the code (`src/**/tests`, `tests/` in a crate). `crates/persist/tests/golden_values` holds the stored-value contract's golden values. `docs/perf/byte-ceilings.json` is the byte-ceiling file (a gate file).

## Retained React tree

Not production after cutover. Kept for the soak and the rollback; the retire PRs delete it (#972, "What to retire afterwards"). Do not add features here.

```text
src/                        # React app: main.tsx, App.tsx, routes.tsx, index.css
├── constants/
│   ├── tool-routes.ts      # ★ Still the source of the Tool list: scripts/dioxus/generate-registry.ts, stamp-build.ts, tool-freeze.yml, e2e/parity/tools.ts read it
│   ├── site.ts             #   Still read by the registry generator (categories, renamed keys, origin)
│   └── tool-registry.ts    #   React's lazy component map (React only)
├── index.css               # ★ Still the stylesheet input: crates/ui/input.css imports it
├── components/             # React components (common/, feature/)
├── utils/, hooks/, pages/, types/, workers/, wasm/, diagram/, test/
vite-plugins/prerender.ts   # ★ Still called by scripts/dioxus/stamp-build.ts (renderRouteHtml) for each Tool's head
index.html                  # Read by the registry generator and the stamper for the home page's head values
wasm/
├── crates/                 # 17 thin wasm-bindgen wrappers; each depends on a crates/logic/* crate
├── scripts/build.sh        # React's wasm-pack build
└── vendor/syntect/         # Patched third-party crate, used through the root [patch.crates-io] and logic-pdf's tests
```

| Retained file | Read by |
|---|---|
| `src/constants/tool-routes.ts`, `src/constants/site.ts`, `index.html` | `scripts/dioxus/generate-registry.ts`, the registry drift check in `dioxus` |
| `src/constants/tool-routes.ts` | `scripts/dioxus/stamp-build.ts`, `tool-freeze.yml`, `e2e/parity/tools.ts` |
| `src/index.css` | `crates/ui/input.css`, `crates/gates/scripts/stylesheet.sh` |
| `vite-plugins/prerender.ts` | `scripts/dioxus/stamp-build.ts` |
| `public/` | `dx` (`public_dir`) |
| the rest of `src/`, `vite.config.ts`, `vitest.config.ts`, `playwright.config.ts` | `ci.yml`, `lighthouse.yml`, and the rollback build |

## Critical Folders

| Folder | Purpose | Key files |
|---|---|---|
| `crates/app/src/ported_tools.rs` | Which Tools the app serves | one key per line, plus an `entry_view!` arm per key |
| `crates/tools/<key>/` | One Tool | `Cargo.toml`, `src/lib.rs` |
| `crates/ui/src/` | Everything a Tool is drawn with | `shells/`, `components/`, `primitives/`, `entry.rs` |
| `crates/registry/src/` | Tool data and the storage-key table | `generated.rs`, `storage.rs` |
| `crates/persist/` | Restore path for saved inputs | `src/restore.rs`, `tests/golden_values` |
| `crates/bridges/js/` | The JavaScript engines | `bridges.json`, `src/*.ts` |
| `crates/gates/` | The mechanical checks and their scripts | `src/layers.rs`, `scripts/build-dioxus.sh` |
| `scripts/dioxus/` | Stamper, registry generator, worker builder | `stamp.ts`, `generate-registry.ts` |
| `docs/quality/` | The gates, the CSP, the PR body templates | `gates.md`, `post-migration-csp.txt`, `pr/` |
| `docs/perf/` | Budgets and the byte-ceiling file | `byte-ceilings.json`, `budgets.md` |
| `docs/adr/` | Decisions, kept as history | 0031 to 0040 for the Dioxus build |

## Entry Points

| Entry Point | File | Purpose |
|---|---|---|
| Application | `crates/app/src/main.rs` | Launches Dioxus on `#root` with the router |
| Routes | `crates/app/src/route.rs` | `/`, `/tools/:slug`, catch-all |
| Tool list | `crates/app/src/ported_tools.rs` | The Tools the router can open |
| Tool metadata | `crates/registry/src/generated.rs` | Name, category, emoji, SEO and layout of every Tool |
| Stylesheet | `crates/ui/assets/stylesheet.css` | Built from `src/index.css` by `stylesheet.sh` |
| Build | `crates/gates/scripts/build-dioxus.sh` | Assets, workers, `dx build`, stamper |
| Deploy | `.github/workflows/deploy-production.yml` | Manual dispatch from `main`; uploads `dist-dioxus` to Cloudflare Pages |
