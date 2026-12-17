# ADR 0040 — Worker packages: built before `dx`, shipped as folder assets, loaded on spawn

- **Status:** Accepted
- **Date:** 2026-11-29
- **Amended:** 2026-12-07. A worker's build settings, and a handler that
  waits (#174). See
  [its amendment](#amendment-2026-12-07-a-workers-build-settings-and-a-handler-that-waits-174).
- **Amended:** 2026-12-07. `dx` re-minifies the JavaScript inside a folder
  asset. See [its amendment](#amendment-2026-12-07-dx-re-minifies-a-folder-assets-scripts-200).
- **Amended:** 2026-12-06. The gates PR (#251) settled two of the points
  not verified. See [its amendment](#amendment-2026-12-06-what-the-gates-pr-verified).
- **Amended:** 2026-12-06. The maintainer settled #790: the build names a
  worker folder with a hash, because `dx` does not. See [its amendment](#amendment-2026-12-06-the-build-names-the-worker-folder-790).
- **Amended:** 2026-12-06. The worker bridge (#173) fixed the worker side of
  the protocol, and a probe build showed that `dx` does not hash a folder
  asset's name. See [its amendment](#amendment-2026-12-06-the-worker-bridge-and-what-a-probe-build-showed).

## Context

[Issue 78](https://github.com/boengai/csr-dev-tools/issues/78) asks how a
worker package is built, named, fetched and byte-checked next to `dx`'s
output, and where the JS regex worker sits in the build. It was decided in
conversation on 2026-11-29. It blocks the worker bridge
([#173](https://github.com/boengai/csr-dev-tools/issues/173)) and, through
it, every worker: regex
([#200](https://github.com/boengai/csr-dev-tools/issues/200)), bcrypt
([#203](https://github.com/boengai/csr-dev-tools/issues/203)), the Typst
PDF compile ([#213](https://github.com/boengai/csr-dev-tools/issues/213))
and background removal
([#174](https://github.com/boengai/csr-dev-tools/issues/174)).

- **What is already settled:**
  - ADR-0033 §4: one typed Rust worker bridge and one protocol. Rust
    workers are separate `wasm-bindgen --target web` packages spawned as
    module workers. The regex worker is a tiny JS worker in the bridge
    directory. Workers are created lazily.
  - ADR-0033 §3: a Vite library build, run by `pnpm` before `dx`, turns
    each bridge into one self-contained ES module. URLs come from Rust's
    `asset!()`. Nothing uses `blob:`.
  - ADR-0035: worker crates are `crates/workers/<name>`, package
    `worker-<name>`, never a dependency of `app`. The regex worker's
    source lives in `crates/bridges/js/`. Build scripts are TypeScript in
    `scripts/dioxus/`, and output goes to `dist-dioxus/`.
  - `docs/quality/gates.md` → Byte ceilings: each worker's wasm and JS
    files get a row, measured from the build output, and the PR that first
    ships a file sets its row. The post-migration CSP has
    `worker-src 'self'`.
- **What is missing:**
  - Nothing on `develop` builds a Rust worker. CI installs `wasm-pack`
    only for React.
  - `dx` 0.7.10 has no worker build step. Assets generated into `OUT_DIR`
    by a `build.rs` arrive only in 0.8.0-alpha.1.
  - The byte check has no worker row kind. A worker file today fails as a
    stray.
- **Facts the decision leans on:**
  - The workspace has one `Cargo.lock`, which pins `wasm-bindgen` 0.2.117
    for the app and the workers alike. The `wasm-bindgen` CLI must match
    the crate's version exactly.
  - `asset!()` on a folder hashes the folder's contents into the folder
    name, and the files inside keep their names (issue 10's research, not
    yet proven on 0.7.10).
  - `--target web` glue does not start itself: something must call its
    `init()`. A module worker that awaits `init()` before setting
    `onmessage` can drop messages posted while it loads. React avoids
    this: its worker sets the handler synchronously and runs `init` lazily
    inside it, through `retryableOnce`.
  - A worker fetched over the network takes its CSP from its own response,
    not from the page.

## Decision

### 1. Building a Rust worker

- **One script, run before `dx`.** `scripts/dioxus/build-workers.ts`
  runs in `pnpm dioxus:build` and `pnpm dioxus:serve`, in the same slot as
  the Vite bridge build. For each crate under `crates/workers/`:
  1. `cargo build -p worker-<name> --target wasm32-unknown-unknown
     --profile wasm-release`;
  2. `wasm-bindgen --target web`;
  3. `wasm-opt -Oz`.
- **The CLI matches the lockfile it builds.** The script reads
  `wasm-bindgen`'s version from the `Cargo.lock` of the checkout it
  builds and fails if the installed CLI differs. CI installs that exact
  CLI and a pinned binaryen (`ci.yml` already pins binaryen
  `version_129`). The byte check also builds the base branch, so on a PR
  that bumps `wasm-bindgen` CI installs the base lockfile's CLI as well,
  and each build uses the CLI its own lockfile names.
- **Each worker sets its own flags.** A crate declares them in its
  `Cargo.toml`, for example:

  ```toml
  [package.metadata.worker]
  target-features = ["simd128"]
  ```

  The script sets `RUSTFLAGS` for that one `cargo build` and passes the
  matching flag to `wasm-opt` (`--enable-simd`). A crate without the block
  gets the defaults. A workspace-wide `RUSTFLAGS` or `.cargo/config` would
  reach `dx`'s app build too.
- **Dev loop.** `pnpm dioxus:serve` builds the bridges and workers once,
  then starts `dx serve`. A worker change needs a restart. There is no
  watcher.

### 2. Shipping and naming

- **Each worker is a folder asset, the regex worker too.** Builds write
  each worker to a gitignored folder, `crates/platform/assets/workers/worker-<name>/`,
  because `asset!()` cannot reach outside its crate (ADR-0035 §11), and
  `dx` ships the folder through `asset!()`. `dx` 0.7.10 does not hash a
  folder's name, so `build-workers.ts` does, as `worker-<name>-dxh<hash of its
  files>`, and writes it into the committed `crates/platform/src/workers/folders.rs`
  that holds the `asset!()` literals (#790). The files inside keep their names,
  so the glue's relative URL for its wasm still resolves.
- **Every worker starts at `entry.js`** in its folder, so the bridge spawns
  every kind the same way.
- **One enum holds every worker URL.** The `asset!()` calls live in
  `platform`, next to the worker bridge, as one closed enum:
  `WorkerPackage { Regex, Bcrypt, Typst, BgRemoval }`. A match over it is
  exhaustive, and it is the one list of workers. Each worker's PR adds its
  own variant.
- **The folder hash is proven once.** `/assets/*` is cached as immutable,
  so a folder name that did not change with its files would serve a stale
  worker for good. The first PR that ships any worker folder, the regex
  worker or a Rust one, proves it before it merges: it builds, changes one
  byte of a file in the folder (`entry.js` for the regex worker), rebuilds,
  checks that the folder name changed, and shows the result in its PR
  body. The naming script's own tests and a probe build did this for the
  naming (amendment of 2026-12-06, #790), so a worker PR shows its own
  folder's name and the change to it. The first Rust worker PR repeats the proof with a change to the
  wasm alone, even if the regex worker proved it first, because a wasm-only
  change is what a Rust fix ships. `dx` is pinned at `=0.7.10`, so this holds until
  a `dx` upgrade (see Revisit when).

### 3. Starting a worker

- **A generated entry module.** The script writes `entry.js` into each
  package from one template, `scripts/dioxus/worker-entry.template.js`.
  The entry:
  - sets `onmessage` synchronously, so no early message is lost;
  - starts `init()` on the first message, inside a once-promise that is
    reset on failure, so a load failure is retried and not cached
    (ADR-0033 §2);
  - hands each message to one exported Rust function.
- **The bridge spawns `<folder>/entry.js`** as a module worker, from its
  `WorkerPackage` URL.
- **The protocol stays in Rust.** The exported handler's name and how the
  worker side of the protocol is shaped are #173's.
- **The template is a build input, not bridge code.** It is not in
  `crates/bridges/js/`. ADR-0033's amendment of 2026-11-29 names it
  beside Decision 2's loader shim and regex worker.

### 4. The regex worker

- **One more entry in the Vite library build** that builds the bridges.
  It comes out as one self-contained ES module with no imports, written
  as `entry.js` into `crates/platform/assets/workers/worker-regex/`. It
  passes the same output-parse check as the bridges and is in the
  declared-files list.
- **It holds the regex logic in TypeScript:** `MAX_MATCHES` 5000, and a
  `SyntaxError` returned inside the result (ADR-0033 §4, regex parity).
- **It ships as the `worker-regex` folder** through its `asset!()` in the
  same `WorkerPackage` enum.

### 5. Fetching

- **Worker files are never early-fetched or prefetched.** They are not in
  the early-fetch `<meta>` or script, and not prefetched when the route
  resolves. They download when the worker is first spawned, which is lazy,
  as on `main`. The early-fetch hand-off wraps the page's `fetch` and
  could not reach a worker anyway.
- **The stamper ignores `worker-*` folders** when it picks early-fetch
  URLs.
- **Prefetch or `modulepreload` is a remedy, not a default,** under
  `budgets.md`'s adoption rule, as for bridges.

### 6. Byte checks

- **One row per worker, `worker:<name>`:** the brotli-11 sum of every file
  in its folder (wasm, glue and entry, or the regex worker's one file),
  measured from `dist-dioxus` after `dx`.
- **Files are matched by name.** Any path under `assets/worker-<name>-dxh*`
  is in the row `worker:<name>`. There is no list to keep in step.
- **Each worker folder holds exactly its expected files.** A Rust
  worker's folder holds `entry.js`, `<name>.js` and `<name>_bg.wasm`; the
  regex worker's holds `entry.js`. A missing or extra file fails the byte
  check, so a smaller total from a dropped wasm cannot pass under its
  ceiling.
- **The usual rules hold.** A worker file whose row has no ceiling fails,
  and the 2% jump check applies. A `worker(…)` PR may add its own
  `worker:<name>` row, as a `port` PR adds its Tool's rows; changing a
  row stays a `gates` PR.

### 7. CSP inside workers

- **Worker responses carry the same CSP as pages.** `_headers` and the
  CSP the Dioxus Playwright project serves cover `/assets/*`. Every Rust
  worker needs `'wasm-unsafe-eval'`, and the background-removal worker
  fetches its self-hosted model under `connect-src 'self'` (ADR-0033,
  amendment of 2026-11-29 on the model).
- **The CSP fixture catches violations inside workers.** Today it listens
  for `securitypolicyviolation` on pages only, and a violation inside a
  worker fires on the worker (`docs/quality/gates.md` → CSP).
- **Its must-fail check covers a worker.** `e2e/parity/csp.spec.ts` gains
  a `test.fail()` test that starts a module worker which breaks the CSP,
  for example with an inline `eval`. The worker catches the error itself
  and posts back that it is done; the test waits for that and asserts
  nothing, so no thrown error can satisfy `test.fail()` and only the
  fixture can fail it, as with the page-level must-fail test. Those would
  still pass if the fixture missed worker violations, so only this one
  proves it.

### 8. Which PR ships what

- **A `gates` PR, before the worker bridge,** filed as its own issue,
  which blocks #173, #200, #203, #213 and #174. Everything in it is a gate
  file or `docs/quality/**`:
  - the `worker:<name>` row kind in the byte check, with the
    expected-files rule of section 6;
  - the CSP fixture catching violations inside workers, with a
    must-fail test whose violation is raised and caught inside a worker
    (section 7);
  - the `wasm-bindgen` CLI and binaryen pins in CI, with their rows in
    the pinned-tools table, since `.github/workflows/**` is a gate file;
    the base-branch build uses the CLI its own lockfile names (section 1);
  - `build-dioxus.sh` and `dioxus.yml` running the bridge and worker
    builds before `dx` and before every step that compiles `platform`,
    through `pnpm` scripts that later PRs fill in, with the npm
    dependencies installed in the base-branch worktree too, so the base
    build still reaches the byte comparison;
  - the row check letting a `worker(…)` PR add its own `worker:<name>`
    row;
  - widening the `worker(…)` PR kind to what a worker PR touches:
    `crates/workers/<name>/**`; the worker's `WorkerPackage` variant in
    `crates/platform`; its new row in `docs/perf/byte-ceilings.json`; for
    the regex worker, its file under `crates/bridges/js/` and its entry in
    the Vite library build; and, for
    the first Rust worker only, `scripts/dioxus/build-workers.ts`, the
    entry template, the `dioxus:*` scripts in `package.json` and the
    `.gitignore` line for the worker output folders;
  - these rules, written into `docs/quality/gates.md`.
- **#173 (the worker bridge)** brings the `WorkerPackage` enum. Both live
  in `crates/platform` (ADR-0035 §8), so it is a `platform(worker)` PR,
  not a `bridge(…)` one, and the issue is retitled to match.
- **The first Rust worker PR** (whichever of #203, #213 and #174 comes
  first) brings `build-workers.ts`, the entry template, the
  `pnpm dioxus:build` and `dioxus:serve` wiring.
- **#200 (the regex worker)** adds its entry to the Vite library build.
  The first bridge PR brings that build.
- **The folder-hash proof** (section 2) goes in whichever worker PR
  merges first, regex or Rust.

## Considered options

- **`wasm-pack`.** React uses it, with the `release` profile. It goes away
  with React, and a second build path for the same packages adds nothing.
- **A `build.rs` writing into `OUT_DIR`.** `dx` ships such assets only
  from 0.8.0-alpha.1.
- **A step after `dx` that copies packages in under our own hashed names.**
  It breaks ADR-0033's "URLs come from Rust" and needs its own URL
  stamping.
- **A ready handshake in the protocol** instead of a synchronous
  `onmessage`. It adds an invariant the React bridge does not have.
- **A hand-written entry per worker.** The entries would differ only in
  the glue's file name.
- **Prefetching the large workers (Typst, tract) when the route
  resolves.** `main` does not, and no budget asks for it yet.
- **One byte row per file.** A worker's files ship and change together,
  and the glue is a few kilobytes beside the wasm.
- **A CI gate that rebuilds after changing a file** to prove the folder
  hash. It doubles the build for a fact that changes only with `dx`.

## Consequences

- **The worker build has two paths:** Rust workers through
  `build-workers.ts`, and the regex worker through the Vite library build.
  Both feed `asset!()`, and both end in the same enum and the same row
  kind.
- **`pnpm dioxus:build` gains a step and two pinned tools.** CI installs
  the `wasm-bindgen` CLI and binaryen.
- **A `wasm-bindgen` bump moves the app and every worker together,**
  because they share one lockfile, and the CLI pin moves with it.
- **The first Rust worker PR is larger** than the workers after it.
- **ADR-0035 §2 and its Consequences** now point here instead of at the
  map's Workers item. **ADR-0033** gains an amendment that names the entry
  template beside Decision 2's loader shim and regex worker.

## Not verified

- That `asset!()` on a folder hashes its contents into the folder name on
  `dx` 0.7.10. The first worker PR proves it (section 2). If it does
  not, the fallback is a content hash in the folder name written by
  `build-workers.ts`, which this ADR would then be amended to record.
- That a module worker drops messages posted while a top-level `await` is
  pending in every browser. The synchronous `onmessage` makes the question
  moot.
- That `_headers` on the static host applies the CSP to `/assets/*`
  responses. The `gates` PR checks it.
- The folder's exact name shape, `assets/worker-<name>-dxh<hex>/`. It is
  inferred from how `dx` 0.7.10 names files, and section 6's match depends
  on it. The first worker PR confirms it with the hash proof.
- That `taiki-e/install-action` has checksummed manifests for the
  `wasm-bindgen` CLI and binaryen. If not, they take the exception
  gates.md → Pinned tools already allows for jscpd and dx.
- Whether `asset!()` fails to compile when its folder is missing. If it
  does, every CI step that compiles `platform` (clippy, tests, mutants)
  must run the bridge and worker builds first. The `gates` PR orders CI
  that way anyway (section 8).

## Revisit when

- `dx` is upgraded: re-prove the folder hash, and that a file's `dx` hash follows its content (amendment of 2026-12-09).
- `dx` gains a worker build step, or assets generated by `build.rs`
  (0.8.0-alpha.1 and later).
- A worker needs threads (Dioxus #5551, COOP/COEP).
- A worker misses a budget on its first spawn, which would make prefetch
  worth trying.

## Amendment, 2026-12-06: what the gates PR verified

The `gates` PR of section 8 (#251) checked two points of "Not verified".

- **`taiki-e/install-action` and the pins.** The action has a checksummed
  manifest for the `wasm-bindgen` CLI, every release, so the CLI is installed
  through it at the lockfile's version with no exception. It has none for
  binaryen, which is not on crates.io either, so jscpd's and dx's exception
  (`cargo-binstall`) does not apply. `crates/gates/scripts/install-binaryen.sh`
  downloads the release and checks it against a sha256 it holds, as the
  Tailwind script does. Both are in `docs/quality/gates.md` → "Pinned tools".
- **`_headers` and `/assets/*`.** The build's `_headers` holds the CSP for
  `/*`, which matches `/assets/…` and a worker folder's files, and
  `serve-dioxus.mjs` refuses a `_headers` that does not and sends the CSP on
  every response. Its fixture fetches files under `/assets/` and checks it.
  The static host's own reading of `_headers` is the repo's model of it
  (`readHeaderRules`), as before.
- **Section 7's fixture** listens for a violation inside a worker with a
  listener the CSP run's server puts in front of each script a worker asks for
  (`Sec-Fetch-Dest: worker`), not with `page.on('worker')`, which attaches
  after the worker's first task.
- **Section 6's folders** are measured from the build output as
  `assets/worker-<name>-dxh<hex>/<file>`; a Rust worker's `<name>.js` and
  `<name>_bg.wasm` are what `wasm-bindgen --target web --out-name <name>`
  writes, so the build script passes that and ships no `.d.ts`.

## Amendment, 2026-12-06: the worker bridge, and what a probe build showed

The worker bridge PR (#173, `platform(worker)`) brings `platform::worker` and
`platform::workers`. Section 3 left two things to it, and its work settled a
third point of "Not verified".

- **The bridge.** `WorkerBridge::new(package)` (or `WorkerBridge::shared(package)`,
  the page's one bridge to that package) spawns `<folder>/entry.js` as a module
  worker on the first call, and again after the worker was dropped. `call(payload,
  options)` sends at once and returns a future of `Result<Payload, WorkerError>`.
  A `Payload` is text or bytes; `CallOptions` holds a timeout and a progress
  callback; `cancel()` terminates the worker. Nothing in the API is a `web-sys`
  type, and on the host every call is `WorkerError::Unsupported`. The state
  machine has no browser in it, so its rules run in native tests, and the bridge
  is proven in a browser on a stand-in worker (`gates.md` → "Browser tests").
- **The worker side of the protocol (section 3's "stays in Rust").** The request
  is `{ id, payload }`, the payload a string or a `Uint8Array`, and the reply is
  one of `{ id, result }` (a string or a `Uint8Array`), `{ id, error }` (a
  string) and `{ id, progress }` (a number, not an end). The generated `entry.js`
  sets `onmessage` synchronously, starts `init()` on the first message, and hands
  each payload to the package's one exported function, **`handle(payload,
  progress)`**, which returns a string or bytes, or throws. A thrown error is an
  `{ id, error }`, except a `WebAssembly.RuntimeError` (a panic), which the entry
  lets escape: the worker's `error` event fires, and the bridge drops a worker
  whose memory a trap left half-written and ends every call in flight. A
  `Uint8Array` result's buffer is transferred, not copied; the bridge transfers
  the request's bytes the same way. An `id` that no call in flight has, and a
  message with no numeric `id`, are ignored.
- **Abort.** Any abort, `cancel()` or a call's timeout, terminates the worker and
  ends every call in flight with `Cancelled` or `TimedOut`, since termination is
  the only way to stop a runaway synchronous job (regex, #200; the JSON Schema
  deadline, #725). A call whose future is dropped is forgotten and its late reply
  ignored; the worker goes on. Dropping the last `WorkerBridge` handle terminates
  the worker.
- **The folder is not hashed (#790).** Section 2's "the folder name carries the
  content hash" does not hold on `dx` 0.7.10. A probe build over a folder of
  `entry.js`, `probe.js` and `probe_bg.wasm` shipped it as `assets/worker-probe/`
  with `AssetOptions::folder()` and with `.with_hash_suffix(true)` alike
  (`FolderAssetOptions::into_asset_options` sets `add_hash: false`), the files
  inside keeping their names. With `/assets/*` cached as immutable, that serves
  a stale worker for good, and the byte check's `worker-<name>-dxh<hex>` reading
  would call the folder a stray. Section 2's fallback, a content hash in the
  folder name written by the build, is the first worker PR's to settle, with
  the options in #790; the bridge spawns whatever URL `WorkerPackage` gives it.

## Amendment, 2026-12-06: the build names the worker folder (#790)

The maintainer chose option 1 of #790, and the second amendment's "the first
worker PR settles it" is settled.

- **The name.** `scripts/dioxus/build-workers.ts` (`pnpm run dioxus:workers`,
  run after `dioxus:assets`) renames each folder under
  `crates/platform/assets/workers/` from `worker-<name>` to
  `worker-<name>-dxh<hash>`, the hash being 16 hex digits of a SHA-256 over the
  folder's files, their paths and their bytes. A change to any file, or a file
  added, removed or renamed, changes the name.
- **Rust sees it through a generated file.** `asset!()` takes a string literal,
  so the build writes one `asset!()` static per folder into
  `crates/platform/src/workers/folders.rs`, committed, and `WorkerPackage`'s URLs
  read it. CI fails a copy that is not what the build wrote in that run, or that
  is not committed. Section 6's `worker-<name>-dxh<hex>` reading holds as
  written: `dx` ships the folder under the name it is given.
- **Why not the other two options.** A `build.rs` hash with `?v=` would have
  left the folder unhashed and changed the byte check's name rule; a hashed JS
  asset per worker would have given up the files keeping their names, which the
  glue's relative wasm URL relies on.
- **Proof.** The script's tests (`build-workers.spec.ts`), and a probe build
  recorded on #790: a stand-in worker folder through the real script, `dx
  build --release --platform web --package app --wasm-split` and the CSP run's
  server, where the bridge spawned it in Chromium and a file change moved the
  folder's name in `dist`.
- **Left to the first Rust worker.** The wasm must come out the same on every
  machine, or the committed name differs from CI's on every run: it builds with
  `--remap-path-prefix` for the checkout and the cargo home. Section 1 is
  unchanged otherwise.

## Amendment, 2026-12-07: `dx` re-minifies a folder asset's scripts (#200)

The regex worker is the first JavaScript worker, and its release build showed
that `dx` 0.7.10 does not copy the files of a folder asset: it gives each one the
default options of its extension, so a `.js` file goes through `esbuild
--minify` (and `--bundle` when it has `import` or `export`), and nothing in
`asset!()` turns that off. The first Rust worker's PR saw the same on its glue.

- **Section 4's output check** still parses the entry the Vite build wrote, and
  now parses the one `dx` ships as well, under the same rules. It no longer
  compares their bytes.
- **What ties the two** is the folder's name: it hashes the bytes the build
  wrote (amendment of 2026-12-06, #790), and the shipped folder must have it.
- **The `worker:<name>` byte row** is measured from the build output, as before,
  so it counts `dx`'s bytes.
- **Revisit when** `dx` is upgraded, with the folder hash (see "Revisit when").

## Amendment, 2026-12-09: the Dioxus `_headers` caches `/assets/*` (#993)

Section 2 and the #790 amendment say `/assets/*` is cached as immutable, which
held for React's `public/_headers` and not for the Dioxus build: the stamper's
`_headers` held the CSP alone, so every hashed file under `/assets/` was
revalidated on a repeat load, and the cutover run found repeat-load Ready 14% to
153% over React (#993, `docs/perf/cutover-run.md`). The maintainer approved
React's one rule for the Dioxus build, `/assets/*` with
`Cache-Control: public, max-age=31536000, immutable`, and nothing else of #971.

- **The rule** is written by `scripts/dioxus/headers.ts` beside the CSP. A file
  under `/assets/` matches both rules and gets both headers, so a worker's
  `entry.js` keeps its CSP (section 7).
- **The name must change with the bytes of every file there.** The byte check
  now fails a file under `assets/` with no `-dxh<hex>` in its own name or its
  folder's (`asset-hash`, `docs/quality/gates.md` → "Cache rule for
  `/assets/*`"). Today that is every file but the licence notices.
- **Notices move out.** A notice keeps its name, which a module's banner gives,
  and `asset!()` with the hash off ships it unhashed. `build-dioxus.sh` moves
  those to `licenses/`, which no rule caches.
- **A file's `dx` hash follows its content.** The probe of this amendment, with
  `dx` 0.7.10: a byte added to a bridge module, the model and the stylesheet gave
  each a new name; a notice with the hash off kept its name. The folder hash of
  the #790 amendment is the worker build's, not `dx`'s, and its drift check holds
  it. **Revisit when `dx` is upgraded**, with the folder hash: build twice with
  one byte changed in a file of each kind, and compare names.

## Amendment, 2026-12-07: a worker's build settings, and a handler that waits (#174)

The background-removal worker is the first that needs a build setting and
the first that waits on the browser.

- **Section 1's `[package.metadata.worker]`** holds `target-features`, as
  written there, and also `opt-level` and `codegen-units`, which the build
  passes as `cargo build --config profile.wasm-release.…`, for that
  worker's build alone. `wasm-release` is built for size (`opt-level =
  "z"`), and the latency bar of ADR-0033's tract amendment was met by a
  build for speed. A key the script does not know fails the build.
- **Section 3's handler** may return a promise. The entry awaits it and
  runs one request at a time, in the order they came, so a handler that is
  waiting is not entered again.
- **A trap inside such a promise** is thrown from the glue's own
  microtask, not from the entry's call: it reaches the worker's `error`
  event as any uncaught error does, which has the bridge drop the worker.

