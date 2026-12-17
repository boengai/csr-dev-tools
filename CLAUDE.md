## What this repo is

A **Dioxus** (Rust, wasm) app: a Cargo workspace of layered crates under `crates/` (ADR-0035). It replaced a React app, which is no longer in the tree (ADR-0041, tag `react-final`); a comment or an ADR that names `src/…` means that tree. PRs target `main`; `develop` is frozen. CI is `docs/quality/gates.md`; the PR kinds and title format are in its "PR kinds" section.

Layers, one direction (ADR-0035 §2): `app` -> `tools/<key>` -> `ui` -> `platform` / `bridges` / `persist` / `registry`; pure code in `crates/logic/<name>`; Rust workers in `crates/workers`. A Tool crate never depends on another Tool or on `app`, and never imports `web_sys`, `js_sys` or `wasm_bindgen`: the browser is reached through `platform` and `bridges`.

## Typecheck command (TypeScript)

Run `pnpm typecheck` (NOT `pnpm tsc --noEmit`). It is `tsc -p tsconfig.node.json && tsc -p e2e/tsconfig.json`: the first checks `scripts/dioxus`, the second the Playwright specs; a bare `tsc` leaves the second out. `crates/bridges/js` has its own `tsconfig.json`, checked by `crates/gates/scripts/ts-gates.sh`. None of it looks at Rust. CI's Rust commands (`cargo clippy`, `cargo test`, `dx fmt`) are listed in `docs/quality/gates.md`; for one crate, `cargo test -p tool-<key>` or `cargo test -p logic-<name>`.

## Adding a new tool

**Adding a Tool is frozen.** The `Tool Freeze` workflow fails a PR into `main` that changes the set of Tool keys (`.github/scripts/check-tool-freeze.sh`), and CI wants every registry key in the ported-Tool list. A new Tool needs the maintainer's decision first. What a Tool consists of, if that decision comes (read `docs/quality/gates.md`, "Definition of done for a ported Tool", and `docs/quality/pr/port.md`):

1. **Registry (outside the Tool's PR).** The list is generated from `scripts/dioxus/tool-routes.ts` into `crates/registry/src/generated.rs` (ADR-0035 §6, ADR-0041). A Tool needs its key in `ToolRegistryKey` (`scripts/dioxus/tool-types.ts`) and an entry in `TOOL_ROUTE_DEFINITIONS` (category, description, emoji, key, `layout`, name, `seo.description`; no `routePath`; `layout` is `transformer`, `codec`, `comparator`, `generator` or `file-processor`, and `custom` also needs `layoutOptOutAdr` naming an ADR). A `port` PR may not touch those files or `generated.rs` (`crates/gates/src/pr_kind.rs`); a `registry` PR regenerates it with `node scripts/dioxus/generate-registry.ts`, and nobody edits it by hand.
2. **Logic.** Pure code goes in `crates/logic/<name>` (package `logic-<name>`) with native tests.
3. **The crate.** `crates/tools/<key>`, package `tool-<key>`, depending on `ui`, `registry`, `logic-*`. Copy the shape of `crates/tools/hash-generator`: one `pub static ENTRY` made by `ui::tool_entry!`, named `<PascalKey>Entry`, which returns the view of the shell for the registry layout (`ui::shells::<layout>`; a `custom` Tool builds on `ui`'s `ToolFrame`). `tool_entry!` checks the entry's layout, name and package against the registry at compile time. Exactly one entry per crate. No `#[component(lazy)]`, no dialog of your own.
4. **The app.** Add the `tool-<key>` dependency to `crates/app/Cargo.toml`, an `entry_view!` arm and the key in `ported_tools![...]` in `crates/app/src/ported_tools.rs`, both sorted by key. CI checks that the Tool directories, the app's dependencies, that list and the registry keys agree.
5. **Rows.** In `docs/perf/byte-ceilings.json`: `page:/tools/<key>` and `wasm:<PascalKey>Entry`. One line in `e2e/parity/dioxus-filter.ts`. An entry in `e2e/parity/layout-fixtures.ts` (a bad-input case). If the Tool saves input, its key in `crates/registry/src/storage.rs` and its stored-value goldens. Layout pages: `docs/ux/README.md` and `docs/ux/<layout>.md`; the shells are under `crates/ui/src/shells/`.

## Common component API rule

Common components in `ui` (`Button`, `CopyButton`, `ToggleButton`, the primitives) take no `class` or `style` prop and no `extends = GlobalAttributes` (ADR-0034 §5). This is enforced: a gate source rule (`docs/quality/gates.md` -> "Source rules") fails the PR, and `Button`'s doctest holds a `compile_fail` example. If a call site needs a layout tweak, wrap it in your own element with its own `class:`; a real variant is a named prop or enum (`ButtonVariant`, `ButtonSize`). Class names are written whole in the source (Tailwind scans `crates/**/*.rs`), never built with `format!`; no `style: "..."` strings. After adding a class, regenerate the committed stylesheet with `crates/gates/scripts/stylesheet.sh` (CI compares it with `crates/ui/assets/stylesheet.css`).

## Async and timing in Rust

The job of dropping a result when a newer run started is done inside the shells (`crates/ui/src/shells/runs.rs`, private to `ui`), so a Tool crate gets it by using a shell; do not hand-roll a counter. `std::thread::sleep` and `Instant::now` trap on wasm32: timers come from `platform::timers` (`Timeout`; dropping it cancels it). Document title and meta tags are set by `crates/app/src/head.rs` from the registry's SEO data, not by a Tool.

## AES blob format

`crates/logic/aes/src/lib.rs` implements it (the primitives are the browser's, in `crates/platform/src/crypto.rs`). Byte 0 is the version (`0x01` = v2, 600k PBKDF2-SHA-256 iterations, then salt 16, IV 12, ciphertext and tag, Base64). Decrypt reads a blob that starts with `0x01` as v2 first and falls back to the legacy v1 layout (no version byte, 100k iterations), so older saved ciphertexts still decrypt. When raising the iteration count, add a new version constant (`VERSION_V3`) next to `VERSION_V2` rather than mutating v2. `crates/logic/aes/tests/javascript/aes.ts` is the React build's implementation, frozen for the differential test.

## Verifying UI changes

Type checking and tests do not prove a feature works: drive the UI in a browser (the `playwright-mcp` tools: `browser_navigate`, `browser_snapshot`, `browser_click` / `browser_type`, `browser_console_messages`) before claiming a UI task done. Exercise the golden path, one edge case, and one unrelated Tool.

- **The dev server.** `pnpm install`, then `pnpm dioxus:serve`. It builds the bridges and workers, then runs `dx serve --platform web --package app` in `crates/app`; open the URL dx prints, at `/tools/<key>`. Needs dioxus-cli 0.7.10 (CI's pin), the pinned Rust toolchain from `rust-toolchain.toml`, `wasm-opt` from the Binaryen release `crates/gates/scripts/install-binaryen.sh` pins (linux-x64; the worker build refuses any other), and a `wasm-bindgen` CLI at the version `Cargo.lock` names (`crates/gates/scripts/wasm-bindgen-cli.sh version Cargo.lock` prints it). The dev server does not head-stamp pages and does not apply the CSP.
- **As deployed.** `pnpm dioxus:build` writes `dist-dioxus` (release, wasm-split, stamped; also needs the tools above and `jq`). `pnpm test:e2e` serves it on `127.0.0.1:4174` under the production CSP and runs the specs; narrow it with `--project`/`--grep` (see `e2e/parity/dioxus-journeys.ts`). To browse it by hand: `node crates/gates/scripts/serve-dioxus.mjs dist-dioxus 4174 docs/quality/post-migration-csp.txt`.
- **Small machines.** `dx serve` compiles the app crate, which depends on all 84 Tool crates, and `dioxus:build` is a fat-LTO release build of the workspace (about 60 to 90 minutes cold on CI). Do not run either on a small or shared machine, and never two at once. The full Playwright run needs Chromium and WebKit. If you cannot run them, say so; do not claim UI success without a verified snapshot. `cargo test -p <crate>` runs on any machine.
