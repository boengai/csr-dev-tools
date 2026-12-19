# ADR 0041 — Retire the React app: `main` holds the Dioxus build only

- **Status:** Accepted
- **Date:** 2026-12-17

## Context

The cutover merged `develop` into `main` (#1119) as a merge commit,
`a4515c2a`. Its first parent, `6a847e26`, is the last React-only `main` and
carries the tag `react-final`. From that commit on,
`deploy-production.yml` builds `dist-dioxus` only, so the React code is no
longer shipped.

[Issue 972](https://github.com/boengai/csr-dev-tools/issues/972) planned to
keep `src/` through a soak of 7 to 14 days and to delete it in later PRs: it
was the registry's source, the parity reference and the rollback target. On
2026-12-17 the maintainer decided to remove it right away.

- **What made that possible:** the Dioxus build and its tests read only a
  few files under the React app's folders. Each could move.
- **What a rollback needs:** the fast one is Cloudflare's, to the deployment
  of `react-final`, and needs nothing from the tree. The slow one is
  `git revert -m 1 a4515c2a`, which now comes after a revert of the PR that
  made this change.

## Decision

### 1. The React app and its build are deleted

`src/`, the root `index.html`, `vite.config.ts` and its prerenderer,
`wasm/crates/` and `wasm/scripts/`, `scripts/wasm-test.mjs`, the React
Playwright configs, the React dependencies, the `lighthouse` workflow and the
React steps of `ci` are gone. `public/` stays: `dx` copies it into the build.
`public/_headers` is gone, since the stamper writes the build's own.

`wasm/vendor/syntect` stays where it is. It is the patched crate of the root
`[patch.crates-io]`, which the Dioxus build uses.

### 2. What the Dioxus build read from React moved

| Was | Is |
|---|---|
| `src/constants/tool-routes.ts`, `site.ts`, `src/types/constants/tool-registry.ts` | `scripts/dioxus/tool-routes.ts`, `site.ts`, `tool-types.ts` |
| `vite-plugins/prerender.ts`, `renderRouteHtml` | `scripts/dioxus/render-route-html.ts` |
| the root `index.html`, for the home page's head | `crates/app/index.html`, with the title of `crates/app/Dioxus.toml` |
| `src/index.css` | `crates/ui/theme.css` |
| `src/test/fixtures/pdf/` | `crates/logic/pdf-decrypt/tests/fixtures/pdf/` |
| `src/test/fixtures/resample-pillow.*` | `crates/logic/resample/tests/data/` |
| `src/utils/aes.ts`, for the blob's differential test | `crates/logic/aes/tests/javascript/aes.ts`, a frozen copy |

A `registry(…)` pull request may change `scripts/dioxus/**`, so it may now
change the Tool table; before, only a `sync` pull request could. `tool-freeze`
still fails a change to the set of keys.

The registry is still generated. ADR-0035 §6 says the Rust file becomes the
source at cutover; that is left for a later change, because
`generate-registry.ts`, the stamper, the e2e suites and `tool-freeze` all
read the TypeScript table.

### 3. The answers React gave are frozen

The corpora under `crates/**/tests/` and `e2e/stored-values/golden.json` hold
what the React build answered. The Rust tests still read them. The scripts
that wrote them by running React code are deleted: they can be read and run
in a checkout of `a4515c2a`, which holds both React and the crates. The
generators that need no React stay. The deliberate differences from React
stay listed in each Tool's `differences.json`.

The same holds for `e2e/parity/a11y-baseline.json`, the axe failures the
React build had: it can only shrink, by hand.

### 4. What is left of the checks

- `ci` runs the repository's TypeScript: oxlint, oxfmt, `tsc` and Vitest. It
  installs the pinned Rust toolchain for the one spec that runs `rustfmt`.
- `dioxus` runs on pull requests into `main` as well as `develop`. It holds
  the Rust gates, the build, the byte ceilings and the Playwright run.
- The nine toast keyboard journeys on the Chmod Calculator page had only run
  on React. The `dioxus` run picks them up now.
- `pr-body` gets `main` in a `gates` pull request of its own, after this one:
  its path check cannot judge this one.
- `tool-freeze` stays, and reads the Tool table at its new path.
- Lighthouse is not run any more. It measured the React build. The `dioxus`
  run keeps axe and the byte ceilings; performance timings are taken by hand
  with `e2e/perf`.

### 5. Old paths in text

Comments, ADRs and performance runs that name `src/…`, `wasm/crates/…` or
`main`'s React code mean the tree at `react-final`. They are history and are
not rewritten.

### 6. The same bytes ship

The `dist-dioxus` build has to be what `main` built before. Two things about
the build are easy to break from outside `crates/`:

- `dx` minifies with esbuild, which reads the root `tsconfig.json` and
  `package.json` above the files it minifies. So `tsconfig.json` stays a list
  of references with no `compilerOptions` (a `strict` there adds
  `"use strict"` to the regex worker), and `package.json` keeps
  `sideEffects`, which esbuild also reads.
- `asset!()` names its symbol by where it stands in its source file, so an
  edit above one, a comment included, changes the wasm.

The `dist-dioxus` of one commit is not the same twice: `dx`'s wasm-split
places code in different chunks from run to run, so chunk bytes and names
differ, and with the names the pages that preload them. To compare two
commits, build one of them twice, and compare the compiler's unsplit
`app.wasm` as well. For this change the unsplit wasm is byte-identical to
`main`'s, and no built file differs that does not also differ between two
builds of `main`.

## Consequences

- One app, one build, one Playwright run. A fix is made once.
- There is no React build to compare against. The parity rules that named it
  as the reference now describe behaviour the tests hold, not a second site.
- A slow rollback is two reverts, in order: this change, then
  `git revert -m 1 a4515c2a`. Together they give the `react-final` tree.
- The `split` and `sync` PR kinds have nothing left to do, and `develop` has
  no further use. Removing them, and freezing or deleting `develop`, are
  separate changes.
- `dioxus` should become a required check on `main`, and `tool-freeze` can
  leave its ruleset. Both are the maintainer's to change.

## Amendment, 2026-12-20: what changed after the retirement

Three things this record calls separate, or says are gone, have moved since.
The text above is kept as it was decided.

- **Lighthouse runs again (§4).** It runs on the Dioxus build, in the last
  steps of the `dioxus` job, not in a workflow of its own
  ([#1137](https://github.com/boengai/csr-dev-tools/pull/1137);
  `docs/quality/gates.md` → "Lighthouse").
- **`develop` and the `split` and `sync` PR kinds are gone**
  ([#1135](https://github.com/boengai/csr-dev-tools/pull/1135)). `main` is the
  only branch.
- **`dioxus` is a required check on `main`,** with `ci`, `tool-freeze` and
  `pr-body` (`docs/quality/gates.md` → "Required checks").
