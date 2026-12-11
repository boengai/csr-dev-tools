# Contributing to CSR Dev Tools

Thank you for your interest in contributing! The site is the Dioxus app: a Cargo workspace of layered crates under `crates/`, compiled to WebAssembly. Since the cutover ([#972](https://github.com/boengai/csr-dev-tools/issues/972)) `main` serves it. The React app in `src/` (with `wasm/`, `vite.config.ts` and the React parts of `e2e/`) is still in the tree but is no longer production. It stays through a soak of at least 7 days, because the Tool list is still generated from `src/constants/tool-routes.ts`, the stylesheet input is `src/index.css`, the parity suite reads it, and it is the rollback target. Retire PRs delete it afterwards, as #972 plans.

## Prerequisites

| Requirement | Version |
|-------------|---------|
| Rust | 1.100.0, pinned in `rust-toolchain.toml` with `clippy`, `rustfmt` and the `wasm32-unknown-unknown` target. Run `rustup toolchain install` in the checkout |
| dx (`dioxus-cli`) | 0.7.10 |
| wasm-bindgen CLI | the version of `wasm-bindgen` in `Cargo.lock` (0.2.117 today) |
| binaryen (`wasm-opt`) | version_129 |
| jq | used by the asset and gate scripts |
| Node.js | >= 24.5.0 |
| pnpm | 10.11.0 |

> **pnpm is required.** This project enforces pnpm via the `packageManager` field in `package.json`. Do not use npm or yarn.

The pinned versions and how CI installs them are in [docs/quality/gates.md](docs/quality/gates.md) ("Pinned tools"). The worker build refuses a `wasm-bindgen` CLI that does not match `Cargo.lock`, and a `wasm-opt` that is not CI's binaryen.

## Getting Started

```bash
# Clone the repository
git clone https://github.com/boengai/csr-dev-tools.git
cd csr-dev-tools

# Install dependencies
pnpm install

# Build the Engine bridges and the Rust workers once, then run `dx serve` for crates/app
pnpm dioxus:serve
```

`dx` prints the address it serves on. A change to a worker needs a restart of `pnpm dioxus:serve` (ADR-0040 §1). `pnpm dioxus:build` makes the production build, as CI and the deploy do, into `dist-dioxus`; with no Rust cache it takes about an hour.

Anything that compiles `platform` (`cargo clippy`, `cargo test`, `dx`) needs the files its `asset!()` calls name. `pnpm dioxus:serve` and `pnpm dioxus:build` build them. For a bare `cargo` run, build them first:

```bash
pnpm run dioxus:assets && pnpm run dioxus:workers
```

To work on the React app in `src/`, run `pnpm dev` instead. It builds the `wasm/` crates and serves <http://localhost:5173>.

## Branches

| Branch | Holds | Takes |
|--------|-------|-------|
| `main` | Production. It serves the Dioxus build from the cutover. Production is deployed by hand (`deploy-production.yml`, `workflow_dispatch`), never by a merge. | The cutover merge from `develop` (a merge commit), then only what #972 plans. The soak rules (#972, step A3): no stored-shape change, no Tool-key change, no deletion of `src/` or `wasm/`, no deploy of anything but fixes. |
| `develop` | The Dioxus app, where work lands today. Every push deploys the Dioxus preview to <https://develop.csr-dev-tools.pages.dev> (not indexed). | Pull requests. After step A2 of #972 and the soak, `develop` is frozen and pull requests target `main`. This guide changes then. |
| `spike/dioxus` | The disposable spike, cut from `develop` | Never merges. Go/no-go kept none of its code; it stays as a reference (ADR-0031). It also deploys a preview to <https://spike-dioxus.csr-dev-tools.pages.dev>. |

- **Open pull requests against `develop`** until step A2 of #972 lands. `dioxus` and `pr-body` run only on pull requests into `develop`, so a pull request into `main` is not judged by them.
- Both `main` and `develop` change through pull requests. The checks are in the next section.
- **Only the maintainer merges into `develop`, and agents never do** (ADR-0036, `docs/quality/gates.md` → "The maintainer"). A pull request is squash-merged, except a `sync` pull request and the cutover pull request, which use a **merge commit**.
- **A change that lands on `main` reaches `develop` in a `sync` pull request** (`chore: sync main into develop …`) with a **merge commit**, not a squash or a cherry-pick. To resolve conflicts, branch from `develop`, merge `main` into it, and open the pull request from there. The `sync` kind may change anything. It skips `cargo-mutants --in-diff` only when its head merges `main` into the base, so that it holds commits that `main` lacks and that the base lacks (`docs/quality/gates.md` → "Mutation testing").

Production is never deployed by a merge. The preview deploys run after a merge to `develop` or `spike/dioxus`.

## Required checks

What the rulesets require is the maintainer's to change; this is what #972 records today.

| Branch | Required | Also runs |
|--------|----------|-----------|
| `main` | `ci`, `tool-freeze` | `lighthouse` |
| `develop` | `ci`, `dioxus` | `pr-body`, `lighthouse` |

`docs/quality/gates.md` calls `pr-body` required, but the `develop` ruleset does not list it yet. A pull request needs it green anyway, because it checks the title's kind and the paths the kind may change. Step A2 of #972 adds `dioxus` and `pr-body` to the `main` ruleset and removes `tool-freeze`.

- **`ci`** (`.github/workflows/ci.yml`, every pull request and every push to `main` and `develop`) is the React pipeline: `pnpm wasm:build`, `pnpm wasm:test`, `pnpm lint`, `pnpm format:check`, `pnpm typecheck`, `pnpm test`, `pnpm build`, `pnpm test:e2e` and `pnpm test:parity`. It runs on every pull request, including one that changes only Rust.
- **`dioxus`** (`.github/workflows/dioxus.yml`, pull requests into `develop`) holds the Rust gates: `dx fmt` and `cargo fmt`, Clippy for the host and `wasm32` with warnings denied, `cargo test` over the gated packages, the layer and manifest checks of the `gates` crate, cargo-deny, cargo-shear, jscpd, cargo-mutants `--in-diff`, oxlint and oxfmt over `crates/bridges/js` and `scripts/dioxus`, the registry and stylesheet drift checks, the Dioxus build, the byte ceilings and the Playwright run under the post-migration CSP (`playwright.dioxus.config.ts`). The full list is in [docs/quality/gates.md](docs/quality/gates.md).
- **`pr-body`** (`.github/workflows/pr-body.yml`, pull requests into `develop`) checks the title's kind, the paths the kind may change, the template's headings and a non-empty `## Automated review`.
- **`tool-freeze`** (`.github/workflows/tool-freeze.yml`, pull requests into `main`) compares the set of Tool keys in `src/constants/tool-routes.ts` with `main`'s and fails when it differs. It checks the keys only: it does not stop other changes under `src/`, and it is no review of a fix. It passes on the cutover pull request, since `src/` is unchanged and both sides hold the same 84 keys. A later PR deletes the workflow and `.github/scripts/check-tool-freeze.sh` once step A2 of #972 has taken `tool-freeze` out of the `main` ruleset.
- **`lighthouse`** (`.github/workflows/lighthouse.yml`) builds and audits the React app. It is not required.

## Working on a Tool

All 84 Tools are ported: there is one crate for each in `crates/tools/`. A change to a Tool is a `port(<key>)` pull request, and one to the logic it calls is a `logic(<name>)` pull request first (see "Pull request kinds").

### Layers

The dependencies run one way (ADR-0035 §2): `app` → `tools/<key>` → `ui` → `platform`, `bridges`, `persist`, `registry`. Pure code lives in `crates/logic/<name>` (package `logic-<name>`), Rust workers in `crates/workers/<name>`, and `crates/bundles/home-widgets` is one lazily loaded module over the home page's default widgets. A Tool crate never depends on another Tool or on `app`, and the browser is reached only through `platform` and `bridges`: a Tool never imports `web_sys`, `js_sys` or `wasm_bindgen`. The `gates` crate checks every edge.

### What a Tool crate holds

`crates/tools/hash-generator` is a small example.

- **`Cargo.toml`**: package `tool-<key>`, `[lints] workspace = true`, and only the dependencies it needs from the layers ADR-0035 §2 allows (`hash-generator` takes `ui`, `registry` and `logic-hash`).
- **`src/lib.rs`**: exactly one `pub static ENTRY`, made by `ui::tool_entry!`, whose entry function is the key in PascalCase plus `Entry` (`HashGeneratorEntry`) and whose module name is the key in snake case. It returns the view of the shell the registry names as the Tool's layout: `ui::shells::transformer`, `codec`, `comparator`, `generator` or `file_processor`. A `custom` Tool returns `ToolFrame`'s view, and its registry entry names an ADR that says why. `tool_entry!` fails the build when the layout does not match the registry.
- **`src/tests.rs`**: the Tool's tests. Pure logic goes in a `logic-<name>` crate with native tests, and the Tool keeps only glue.
- Tools compose from layout shells (ADR-0027). `docs/ux/README.md` and `docs/ux/<layout>.md` describe the layouts and their journeys; they were written for the React shells, and the Rust ones are in `crates/ui/src/shells/`. A Tool builds no dialog of its own, shows bad input in the shell's status slot, and has no `#[component(lazy)]`.

### Files a Tool's pull request touches

The list is the `port` row of "PR kinds" in [docs/quality/gates.md](docs/quality/gates.md), and `pr-body` fails a path outside it. `Cargo.lock`, the generated stylesheet (`crates/ui/assets/stylesheet.css`) and a font's notice (`public/licenses/fonts/`) may also change, in any kind but `docs`:

- `crates/tools/<key>/**`, and logic that only this Tool uses in `crates/logic/<name>/**`;
- `crates/app/Cargo.toml` and the Ported Tool list (`crates/app/src/ported_tools.rs`), one line each, sorted by key;
- the Tool's rows in `docs/perf/byte-ceilings.json` (`page:/tools/<key>` and `wasm:<PascalKey>Entry`);
- its line in the Dioxus spec filter (`e2e/parity/dioxus-filter.ts`) and its bad-input entry in `e2e/parity/layout-fixtures.ts`;
- if it saves input, its keys in `crates/registry/src/storage.rs` and its stored-value goldens (`e2e/stored-values/golden.json`).

Logic that another ported Tool already uses changes in a `logic(<name>)` pull request of its own, merged first. "Definition of done for a ported Tool" in the same file says when a Tool is finished.

### A new Tool key

A new key cannot be added today. The registry is generated from `src/constants/tool-routes.ts` into `crates/registry/src/generated.rs`, and only a `sync` pull request may change `src/constants/tool-routes.ts` (no other kind lists it). `tool-freeze` fails a pull request into `main` that changes the key set, and the soak rules forbid a Tool-key change. How a key is added once the registry source moves into `crates/registry` (a retire step in #972) is not written yet. Open an issue first.

### Pull request kinds

The title starts with the kind, and the path check fails a pull request that changes a file outside the kind's set (`docs/quality/gates.md` → "PR kinds"). Agents open pull requests with `gh pr create --base develop --body-file docs/quality/pr/<kind>.md`, filled in.

| Kind | Title | For |
|------|-------|-----|
| `port` | `port(<key>): …` | One Tool: its crate and its list lines |
| `split` | `split(<crate>): …` | Moving a `wasm/crates/<name>` crate's logic into `crates/logic/<name>` |
| `shell` | `shell(<layout>): …` | One shell with its proof Tool |
| foundation | `ui(…)`, `platform(…)`, `bridge(…)`, `persist(…)`, `registry(…)`, `worker(…)`, `app(…)`, `logic(…)` | One part of one crate |
| `gates` | `gates: …` | Gate files, `docs/quality/**` and the ADR that records the change |
| `docs` | `docs: …` | `docs/**` except `docs/quality/**`, `README.md`, `CONTEXT.md`, `CONTRIBUTING.md`, `CLAUDE.md` and `.claude/**` |
| `sync` | `chore: sync main into develop …` | A merge commit from `main` |

The body follows the template in `docs/quality/pr/` for its kind: its headings, and a non-empty `## Automated review` listing each `code-review` finding and its outcome (every kind but `sync`). Nothing inside an HTML comment counts. A gate file changes only in a `gates` pull request of its own.

### Rust conventions

`docs/quality/gates.md` has the full lists, and `dioxus` fails a pull request that breaks them.

| Rule | Detail |
|------|--------|
| Workspace lints | Clippy `all` and `pedantic` denied; `unsafe` forbidden; `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` and `println!` denied (tests may unwrap); slicing a `str` denied |
| Exemptions | `#[expect(…, reason = "…")]`, never `#[allow]`; the maintainer reads every new one |
| One file per module | No `mod.rs`; a source file is at most 300 lines outside its `#[cfg(test)]` module, and a `#[component]` body at most 80 |
| Formatting | `dx fmt --file <file>` for a file with `rsx!`, then `cargo fmt -p <package>` |
| Browser | No raw browser types outside `platform` and `bridges`; no `Instant::now`, `SystemTime::now`, `thread::spawn` or `thread::sleep` (they panic on `wasm32`; use `platform`'s timers) |
| Components in `ui` | No `class` or `style` prop and no `extends = GlobalAttributes`; a layout tweak goes on a wrapper element, and a real variant is a named prop or enum |
| Classes | Written whole in the source, since Tailwind scans `crates/**/*.rs`; no `style:` strings |
| Comments | No commented-out code; `TODO(#123)` names an issue |

After adding a class, rebuild the committed stylesheet: `crates/gates/scripts/stylesheet.sh crates/ui/input.css crates/ui/assets/stylesheet.css`. CI fails when the file differs from what Tailwind writes.

## TypeScript Conventions

These apply to `src/`, `scripts/dioxus/` and `crates/bridges/js/`. `pnpm lint` (oxlint) and `pnpm format:check` (oxfmt, over `src/`) run in `ci`; `dioxus` runs oxlint with warnings denied and oxfmt over `crates/bridges/js` and `scripts/dioxus`.

| Rule | Example | Checked by |
|------|---------|------------|
| `Array<T>` not `T[]` | `Array<string>` not `string[]` | oxlint |
| No semicolons | | oxfmt |
| Single quotes | | oxfmt |
| Trailing commas | | oxfmt |
| 120 char line width | | oxfmt |
| Alphabetical imports | External first, then type-only `@/types`, then internal `@/` | oxfmt |

In `src/` the code also uses the `@/` path alias for its own imports, named exports (page components are the exception), `motion/react` for animations and `tv()` from `@/utils` for Tailwind variants. Nothing checks those.

## Responsive Breakpoints

This project uses **custom breakpoints** defined in `src/index.css`. The default Tailwind breakpoints (`sm`, `md`, `lg`, `xl`, `2xl`) are removed via `--breakpoint-*: initial`. The Dioxus stylesheet is built from that file (`crates/ui/input.css` imports it), so the same names apply to the classes in `rsx!`.

| Breakpoint | Class prefix | Width | Use case |
|------------|-------------|-------|----------|
| tablet | `tablet:` | 48rem (768px) | Side-by-side layouts, expanded nav |
| laptop | `laptop:` | 80rem (1280px) | Multi-column grids, wider content |
| desktop | `desktop:` | 120rem (1920px) | Full-width layouts, additional columns |

**Never use** `sm:`, `md:`, `lg:`, `xl:`, or `2xl:` — they are not defined and will have no effect.

```rust
// Correct
div { class: "flex flex-col tablet:flex-row" }

// Wrong — these breakpoints do not exist
div { class: "flex flex-col md:flex-row" }
```

## Available Scripts

The Dioxus app:

| Command | Description |
|---------|-------------|
| `pnpm dioxus:serve` | Build the bridges and workers once, then `dx serve` for `crates/app` |
| `pnpm dioxus:build` | Release build with `--wasm-split` into `dist-dioxus`, then the stamper (`crates/gates/scripts/build-dioxus.sh . dist-dioxus`) |
| `pnpm dioxus:assets` | Build the Engine bridges and the regex worker (`crates/bridges/js`) |
| `pnpm dioxus:workers` | Build the Rust workers (`scripts/dioxus/build-workers.ts`) |
| `cargo test -p tool-<key>`, `cargo test -p logic-<name>` | Native tests of one crate. A Tool crate reaches `platform`, so run `pnpm dioxus:assets` and `pnpm dioxus:workers` first; a pure `logic-<name>` crate does not need them |
| `cargo clippy --all-targets -p <package> -- -D warnings` | Clippy as `dioxus` runs it. It also runs for `--target wasm32-unknown-unknown` |
| `crates/gates/scripts/gated-packages.sh` | The packages the gates run over, one per line (`--specs` adds the versions) |
| `node scripts/dioxus/generate-registry.ts` | Rewrite `crates/registry/src/generated.rs` from `src/constants/tool-routes.ts`. CI fails on a stale copy |
| `crates/gates/scripts/stylesheet.sh crates/ui/input.css crates/ui/assets/stylesheet.css` | Rebuild the committed stylesheet |
| `pnpm exec playwright test -c playwright.dioxus.config.ts` | The Dioxus Playwright run, over `dist-dioxus`. Build that first with `pnpm dioxus:build` (its server needs the stamped `_headers`), and install the browsers: `pnpm exec playwright install --with-deps chromium webkit` |

The React app and the shared tooling:

| Command | Description |
|---------|-------------|
| `pnpm dev` | Build the `wasm/` crates, then start the Vite dev server on port 5173 |
| `pnpm build` | Build the `wasm/` crates, then TypeScript check and Vite production build |
| `pnpm lint` | Run oxlint |
| `pnpm lint:fix` | Run oxlint with auto-fix |
| `pnpm format` | Format `src/` with oxfmt |
| `pnpm format:check` | Check formatting of `src/` without writing |
| `pnpm typecheck` | `tsc -b --noEmit`, then the Playwright specs. Use this, not `tsc --noEmit` |
| `pnpm test` | Run unit tests (Vitest). It also runs the specs of `scripts/dioxus` and `crates/bridges/js` |
| `pnpm wasm:test` | Run the `wasm/` crates' Rust tests |
| `pnpm test:e2e` | Run E2E tests (Playwright, against the React dev server) |
| `pnpm test:e2e:ui` | Run E2E tests with Playwright UI |
| `pnpm test:e2e:headed` | Run E2E tests in headed browser |
| `pnpm test:parity` | Run the UX parity suite against the built React site |
| `pnpm preview` | Preview production build on port 5173 |

## Project Structure

```
csr-dev-tools/
├── crates/
│   ├── app/                  # The app: routes, the Ported Tool list (src/ported_tools.rs)
│   ├── bridges/              # Engine bridge facades; js/ holds the npm package that bundles the engines
│   ├── bundles/home-widgets/ # One lazily loaded module over the home page's default widgets
│   ├── gates/                # The gates: custom checks, must-fail fixtures, scripts/
│   ├── logic/<name>/         # Pure Rust logic crates, package logic-<name>
│   ├── persist/              # The restore path for saved inputs (ADR-0032)
│   ├── platform/             # The only crate that touches the browser, with bridges
│   ├── registry/             # The Tool list: generated.rs (generated), storage.rs (the storage keys)
│   ├── tools/<key>/          # One crate per Tool, package tool-<key>
│   ├── ui/                   # Primitives, kits, layout shells, the stylesheet (input.css, assets/)
│   └── workers/<name>/       # Rust workers, package worker-<name>
├── scripts/dioxus/           # Registry generator, worker build, head stamper (TypeScript)
├── e2e/                      # Playwright specs, run against React and, through the spec filter, Dioxus
│   └── parity/               # Layout contract, axe, CSP fixture, dioxus-filter.ts, layout-fixtures.ts
├── docs/                     # ADRs (adr/), the gates (quality/), perf budgets, UX pages
├── .github/workflows/        # ci, dioxus, pr-body, tool-freeze, lighthouse, deploy-preview, deploy-production
├── src/                      # The React app, kept through the soak (see the top of this guide)
├── wasm/                     # React's wasm-pack crates; a split crate is a thin wrapper over crates/logic
├── Cargo.toml                # The one Cargo workspace
├── rust-toolchain.toml
├── playwright.dioxus.config.ts
└── package.json
```

## Testing

### Dioxus

- **Native tests:** `cargo test -p <package>` runs a crate's tests on the host. `platform` returns `Unsupported` there, so `ui` and the Tools test without a browser. A Tool's tests sit in `src/tests.rs`, and its logic's in its `logic-<name>` crate. A port gives every case of the Tool's React spec a Rust test with the same input and output; for a bridge-backed Tool, a case the engine itself evaluates is held by the bridge's JavaScript spec instead (`docs/quality/gates.md` → "Definition of done for a ported Tool").
- **Mutation testing:** `dioxus` runs cargo-mutants `--in-diff` over each changed logic crate and `persist`. No mutant may survive on a changed line.
- **Browser tests:** `platform`'s `wasm32` code runs in headless Chrome (`cargo test -p platform --target wasm32-unknown-unknown --lib --tests`, with `wasm-bindgen-test-runner` as the runner; `docs/quality/gates.md` → "Browser tests").
- **Playwright:** the specs in `e2e/` run against the built site (`dist-dioxus`) under the post-migration CSP, and `e2e/parity/dioxus-filter.ts` says which journeys each ported Tool holds. There are no retries. A port adds no new spec; `docs/ux/parity.md` has the rules, including that they stay in force until the soak ends.

### React (`src/`)

- **Unit tests (Vitest):** `*.spec.ts` beside the source, globals enabled. A spec named `*.dom.spec.ts[x]` runs under jsdom, any other in Node. Run with `pnpm test`.
- **E2E (Playwright):** `pnpm test:e2e` runs `e2e/` in Chromium against the Vite dev server; `pnpm test:parity` runs the parity suite against the built React site (run `pnpm build` first).

## PR Checklist

Copy this into your pull request description when it changes a Tool:

```markdown
- [ ] Title has the kind (`port(<key>): …`) and the body follows `docs/quality/pr/<kind>.md`
- [ ] Every case of the Tool's React spec has a Rust test (or, for a bridge-backed Tool, a bridge spec), and the body maps each to it
- [ ] The Tool's list lines are in `crates/app/Cargo.toml`, `ported_tools.rs`, `byte-ceilings.json`, the spec filter and `layout-fixtures.ts`
- [ ] Saved input: its keys are in `storage.rs` and its goldens pass
- [ ] `dx fmt` and `cargo fmt` leave no diff, and Clippy passes for the host and `wasm32`
- [ ] `cargo test` passes for the packages the change touches
- [ ] Each new `#[expect]` has a reason
- [ ] `## Automated review` lists each `code-review` finding and its outcome
```

`dioxus` and `pr-body` check the rest.
