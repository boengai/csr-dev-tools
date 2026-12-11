# CSR Developer Tools - Project Overview

**Updated:** 2026-12-11

## Executive Summary

CSR Developer Tools is a **100% client-side** single-page application that provides browser-based developer utilities. All processing happens locally in the user's browser with zero server dependencies, ensuring complete data privacy. It has **84 developer tools** across 12 categories.

The live site is the **Dioxus** build: a Rust application compiled to WebAssembly, in a single Cargo workspace under `crates/`. `main` serves it from the cutover, and production is deployed by hand (`deploy-production.yml`, `workflow_dispatch`). The earlier React/TypeScript app (`src/`, `wasm/`) remains in the repository, not live, through a soak of at least 7 days. It is the rollback target and still supplies three inputs to the Dioxus build: the Tool list (`src/constants/tool-routes.ts`), the stylesheet input (`src/index.css`) and the parity suite. Retire PRs delete it afterwards. The plan is [#972](https://github.com/boengai/csr-dev-tools/issues/972); the decision to migrate is [ADR-0031](./adr/0031-migrate-to-dioxus.md).

## Project Identity

| Field | Value |
|-------|-------|
| **Name** | csr-dev-tools |
| **License** | MIT |
| **Repository Type** | Monolith: one Cargo workspace plus one pnpm workspace |
| **Project Type** | Web (client-side Dioxus single-page app, WebAssembly) |
| **Rust toolchain** | 1.100.0, edition 2024 (`rust-toolchain.toml`) |
| **Package Manager** | pnpm 10.11.0 |
| **Node.js Requirement** | >= 24.5.0 |

## Tool Categories (84 tools)

Counts come from `src/constants/tool-routes.ts`, which is the source of the generated registry (`crates/registry/src/generated.rs`); there is one crate per Tool in `crates/tools/`.

| Category | Count | Examples |
|----------|-------|---------|
| Code | 16 | CSS Formatter, JSON to TypeScript, SQL Formatter, Mermaid Renderer, Protobuf Codec, TypeScript Playground |
| Data | 16 | JSON Formatter, JSON Diff, JSON/CSV/YAML/TOML/XML converters, DB Diagram, Combine PDF |
| Image | 13 | Background Remover, Favicon Generator, Splash Screen Generator, Image Converter, SVG Viewer |
| Security | 8 | AES Encrypt/Decrypt, Bcrypt Hasher, Hash and HMAC Generators, RSA Key Generator, Certificate Decoder |
| Text | 8 | Regex Tester, Text Diff, Lorem Ipsum, Word Counter, Text Case Converter |
| CSS | 6 | Flexbox Playground, Grid Playground, Animation Builder, Gradient Generator, Box Shadow Generator |
| Encoding | 5 | Base64 Codec, JWT Decoder, URL Encoder/Decoder, URL Parser, Number Base Converter |
| Time | 4 | Unix Timestamp, Cron Parser, Crontab Generator, Timezone Converter |
| Generator | 3 | Password, UUID, QR Code |
| Color | 2 | Color Converter, Color Palette Generator |
| Unit | 2 | PX to REM, Aspect Ratio Calculator |
| Network | 1 | IP Subnet Calculator |

Each Tool declares a `layout`, and is built from that layout's shell: 27 `transformer`, 27 `custom`, 12 `codec`, 8 `generator`, 8 `file-processor` and 2 `comparator`. A `custom` Tool is built by hand and names an ADR that says why ([docs/ux/README.md](./ux/README.md)).

## Technology Stack Summary

| Category | Technology | Version | Source |
|----------|-----------|---------|--------|
| **UI Framework** | Dioxus (web) | =0.7.10, pinned exactly | root `Cargo.toml` |
| **Build tool** | `dx` (dioxus-cli), release build with `--wasm-split` | 0.7.10 | `.github/workflows/dioxus.yml` |
| **Language** | Rust | 1.100.0, edition 2024 | `rust-toolchain.toml` |
| **Browser bindings** | wasm-bindgen | 0.2.117 | `Cargo.lock` |
| **Styling** | Tailwind CSS (standalone binary, OKLCH theme) | 4.3.3 | `crates/gates/scripts/stylesheet.sh` |
| **JavaScript engines** | CodeMirror 6, Monaco 0.55.1, Mermaid 12.1.0, DOMPurify 3.4.16, jsonpath-plus 11.2.0, pdf-lib 1.17.1, pdfjs-dist 6.4.299 | | `crates/bridges/js/package.json` |
| **Rust workers** | bcrypt, bg-removal (MODNet on tract), json-schema, typst (PDF compile) | | `crates/workers/*` |
| **Bridge and worker build** | Vite, `wasm-bindgen`, `wasm-opt` (binaryen version_129) | | `crates/bridges/js`, `scripts/dioxus/build-workers.ts` |
| **Scripts** | TypeScript run by Node (registry generator, stamper, worker build) | TypeScript 7.0.2 | `scripts/dioxus/`, `package.json` |
| **Lint and format** | clippy, rustfmt, `dx fmt`; oxlint 1.87.0, oxfmt 0.72.0 | | `clippy.toml`, `rustfmt.toml`, `package.json` |
| **Gate tools** | cargo-deny, cargo-shear, cargo-mutants, jscpd | see [gates.md](./quality/gates.md) "Pinned tools" | `.github/workflows/dioxus.yml` |
| **E2E and parity tests** | Playwright | 1.64.0 | `package.json` |
| **Hosting** | Cloudflare Pages, static files only | | `.github/workflows/deploy-*.yml` |

The retained React app uses React 19.3.0, Vite 8.3.4, Vitest 5.0.3, TanStack Router, Zustand, Radix UI, `motion` and the other dependencies in `package.json`. It is not part of the live site.

## Architecture Type

**Layered Rust workspace** with one lazy module per Tool ([ADR-0035](./adr/0035-dioxus-workspace-and-crate-layers.md)).

- Dependencies run one way: `app`, bundles, Tools, `ui`, `platform` and `bridges`, `persist`, `registry`, logic crates. Workers stand apart and are never a dependency of `app`. A native test over `cargo metadata` enforces the edges.
- The registry (`crates/registry`) is data only and is generated from `tool-routes.ts` until the registry source moves into the crate.
- Each Tool is a crate (`crates/tools/<key>`) with one lazy Tool entry; `dx` splits each into its own WebAssembly module (`--wasm-split`). The list of ported Tools is `crates/app/src/ported_tools.rs`.
- Pure logic lives in `crates/logic/<name>` with native tests.
- All browser APIs sit in `crates/platform`; JavaScript engines sit behind the facades in `crates/bridges` ([ADR-0033](./adr/0033-engine-split-and-interop-boundary.md)). A Tool never imports `web-sys`, `js-sys` or `wasm-bindgen`.
- Saved inputs are `localStorage` values read where they are, with the shapes React wrote ([ADR-0032](./adr/0032-saved-inputs-are-read-where-they-are.md)); `crates/persist` restores them natively.
- After `dx`, a stamper (`scripts/dioxus/stamp.ts`) writes a head-stamped page for each Tool (`tools/<key>/index.html`) and the `_headers` file, so each page has its own title and description before any code runs.
- All processing is client-side: no server or API layer.

## Key Architectural Constraints

1. **Zero server dependencies:** all tools run 100% in the browser.
2. **Layer edges are checked:** a Tool crate takes no browser crate and no other Tool, a logic crate takes no workspace layer.
3. **No `#[allow]`:** the only exemption is `#[expect(<lint>, reason = "...")]` on the smallest item.
4. **Gate files change only in a `gates` PR:** lints, `Cargo.toml`, workflows, the byte-ceiling file and the CSP ([gates.md](./quality/gates.md) "Gate files").
5. **Bytes are budgeted:** every ported Tool's page and module have a row in `docs/perf/byte-ceilings.json`.
6. **One policy for headers:** the post-migration CSP (`docs/quality/post-migration-csp.txt`) is what the Dioxus Playwright run serves, and the stamper's `_headers` carries it, which the preview and production deploys check.

## Related Documentation

- [Architecture](./architecture.md)
- [Source Tree Analysis](./source-tree-analysis.md)
- [Component Inventory](./component-inventory.md)
- [Development Guide](./development-guide.md)
- [Anti-slop gates](./quality/gates.md)
- [Documentation index](./index.md)
