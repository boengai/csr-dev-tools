# CSR Developer Tools - Documentation Index

**Updated:** 2026-12-18

## Project Overview

- **Type:** Monolith: one Cargo workspace of layered crates (`crates/`)
- **Primary Language:** Rust (toolchain 1.100.0, edition 2024); TypeScript for the Engine bridges and the build scripts
- **Framework:** Dioxus 0.7.10 (pinned exactly), built with `dx` 0.7.10 to WebAssembly
- **Architecture:** One crate per Tool, a generated registry, one lazy WASM module per Tool
- **Constraint:** 100% client-side -- zero server dependencies
- **Scale:** 84 developer tools across 12 categories (`crates/tools/*`, `scripts/dioxus/tool-routes.ts`)
- **Live site:** <https://csr-dev-tools.pages.dev>, deployed by hand from `main` (`deploy-production.yml`, dispatched by the maintainer only). Pull requests target `main`, the only branch. A push to `main` also deploys the preview of its tip, <https://next.csr-dev-tools.pages.dev> (`deploy-preview.yml`; not indexed).
- **History:** the React app this one replaced was removed after the cutover ([ADR-0041](./adr/0041-retire-the-react-app.md)); its last tree is the tag `react-final`.

## Quick Reference

- **Entry Point:** `crates/app/src/main.rs`; the Tool list is `crates/app/src/ported_tools.rs`
- **Tool list source:** `scripts/dioxus/tool-routes.ts`, turned into `crates/registry/src/generated.rs` by `scripts/dioxus/generate-registry.ts`
- **Crate layers:** app, bundle, tool, ui, platform, bridges, persist, registry, logic, worker ([ADR-0035](./adr/0035-dioxus-workspace-and-crate-layers.md))
- **Styling:** Tailwind CSS 4 (OKLCH theme in `crates/ui/theme.css`), built to `crates/ui/assets/stylesheet.css` by `crates/gates/scripts/stylesheet.sh`
- **JavaScript engines:** CodeMirror, Monaco, Mermaid, DOMPurify, JSONPath, pdf-lib and pdf.js, bundled by `crates/bridges/js`
- **Workers:** four Rust workers (`bcrypt`, `bg-removal`, `json-schema`, `typst`) and a regex worker in JavaScript
- **Quality gates:** the `dioxus`, `pr-body` and `ci` checks ([gates](./quality/gates.md))
- **Browser tests:** Playwright (`playwright.dioxus.config.ts` for the Dioxus build)

## Generated Documentation

- [Project Overview](./project-overview.md) -- Executive summary, categories, tech stack
- [Architecture](./architecture.md) -- Architecture patterns, layers, state management
- [Source Tree Analysis](./source-tree-analysis.md) -- Annotated directory structure, critical folders
- [Component Inventory](./component-inventory.md) -- UI components categorized
- [Development Guide](./development-guide.md) -- Setup, commands, which are heavy, testing, adding tools
- [Requirements](./requirements.md) -- Requirements for the epic of five tools, with their acceptance criteria

If a generated page disagrees with the code, the code is the reference.

## Decisions, Quality and Experience

- [Architecture Decision Records](./adr/) -- one file per decision, kept as history. Start with [ADR-0031](./adr/0031-migrate-to-dioxus.md) (the migration), [ADR-0035](./adr/0035-dioxus-workspace-and-crate-layers.md) (crate layers), [ADR-0036](./adr/0036-mechanical-gates-keep-slop-out-of-develop.md) (gates) and [ADR-0040](./adr/0040-shipping-worker-packages.md) (workers)
- [Anti-slop gates](./quality/gates.md) -- the required checks, PR kinds, byte ceilings, CSP, deploys
- [PR body templates](./quality/pr/docs.md) -- one per kind (`docs`, `foundation`, `gates`, `port`, `shell`)
- [UX layout contract](./ux/README.md) -- one page per layout, and [UX rules](./ux/parity.md), the rules the browser journeys hold every Tool to
- [Performance](./perf/README.md) -- how a build is measured, and the [budgets](./perf/budgets.md)
- [Research](./research/monaco-under-post-migration-csp.md) -- Monaco under the post-migration CSP (history)

## Existing Documentation

- [README.md](../README.md) -- Project overview, features, setup instructions
- [CONTRIBUTING.md](../CONTRIBUTING.md) -- Branches, how to contribute
- [CONTEXT.md](../CONTEXT.md) -- The shared vocabulary of the codebase
- [CLAUDE.md](../CLAUDE.md) -- Instructions for coding agents
- [LICENSE](../LICENSE) -- MIT License

## Getting Started

```bash
# Prerequisites: Rust 1.100.0 (rust-toolchain.toml), Node.js >= 24.5.0, pnpm 10.11.0,
# dx 0.7.10, the wasm-bindgen CLI at the Cargo.lock version, binaryen version_129, jq

# Install
rustup toolchain install
pnpm install

# Develop (builds the bridges and workers, then runs dx serve)
pnpm dioxus:serve

# Build the deployable site into dist-dioxus/ (heavy: 60-70 minutes with no Rust cache in CI)
pnpm dioxus:build
```

The checks to run before a push, which commands are heavy, and the `pnpm` scripts are in the [Development Guide](./development-guide.md).

## Tools (84 across 12 categories)

| Category | Count | Examples |
|----------|-------|----------|
| Code | 16 | CSS Formatter, JSON to TypeScript, Mermaid Renderer, Protobuf Codec, SQL Formatter, TypeScript Playground |
| Data | 16 | JSON Formatter, JSON Diff, JSON/CSV/YAML/TOML/XML converters, DB Diagram, Combine PDF, OG Preview |
| Image | 13 | Background Remover, Favicon Generator, Splash Screen Generator, Image Converter, SVG Viewer |
| Security | 8 | AES Encrypt/Decrypt, Bcrypt Hasher, Hash Generator, HMAC Generator, RSA Key Generator |
| Text | 8 | Regex Tester, Text Diff, Word Counter, Lorem Ipsum Generator, Text Case Converter |
| CSS | 6 | Flexbox Playground, Grid Playground, Animation Builder, Gradient Generator, Box Shadow Generator |
| Encoding | 5 | Base64 Codec, JWT Decoder, URL Encoder/Decoder, URL Parser, Number Base Converter |
| Time | 4 | Unix Timestamp, Cron Parser, Crontab Generator, Timezone Converter |
| Generator | 3 | Password Generator, QR Code Generator, UUID Generator |
| Color | 2 | Color Converter, Color Palette Generator |
| Unit | 2 | PX to REM, Aspect Ratio Calculator |
| Network | 1 | IP Subnet Calculator |
