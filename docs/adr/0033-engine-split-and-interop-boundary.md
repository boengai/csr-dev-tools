# ADR 0033 — Which engines move to Rust, and the interop boundary for the rest

- **Status:** Accepted
- **Date:** 2026-11-27
- **Amended:** 2026-11-27. Trial 1 (hayro) failed, and the pdf.js facade
  takes a document handle. See [the amendment](#amendment-2026-11-27-the-hayro-trial).
  Trial 2 (hayro-write) failed too, so pdf-lib stays for the merge. See
  [its amendment](#amendment-2026-11-27-the-hayro-write-trial).
- **Amended:** 2026-11-28. Trial 3 (tract) passed with a port condition, so
  tract replaces transformers.js. The ONNX Runtime exception ends when
  background-remover's port ships. See
  [its amendment](#amendment-2026-11-28-the-tract-trial).
- **Amended:** 2026-11-29. background-remover self-hosts the MODNet model,
  pinned by sha256, so the Hugging Face hosts leave `connect-src` when its
  port ships. See
  [its amendment](#amendment-2026-11-29-the-background-removal-model-is-self-hosted).
- **Amended:** 2026-11-29. Self-hosted Monaco needs no CSP change if the
  bridge creates its workers through `getWorker` only. See
  [its amendment](#amendment-2026-11-29-monaco-under-the-post-migration-csp).
- **Amended:** 2026-11-29. `platform` owns each bridge's `asset!()` URL,
  the Bridge facade takes that URL, and the bridge build and output check
  of Decision 3 are built. See
  [its amendment](#amendment-2026-11-29-how-a-bridge-is-built-and-shipped).
- **Amended:** 2026-12-07. The tract worker misses the 1.25× latency bar
  on an x86 desktop. The maintainer accepted that, so background-remover
  ships on it. See
  [its amendment](#amendment-2026-12-07-the-tract-latency-miss-on-x86).
- **Amended:** 2026-12-11. The maintainer decided the headers the Dioxus
  site sends at the cutover, and what the CSP still allows (#971). See
  [its amendment](#amendment-2026-12-11-the-headers-the-dioxus-site-sends-971).
- **Amended:** 2026-12-13. The caller picks the CodeMirror bundle, not the
  facade from `language`. See
  [its amendment](#amendment-2026-12-13-the-caller-picks-the-codemirror-bundle-332).
- **Amended:** 2026-12-21. The fp16 MODNet model misses the 45 dB fidelity
  bar, so background-remover keeps the fp32 model (#1184). See
  [its amendment](#amendment-2026-12-21-the-fp16-model-trial-1184).

## Context

The map ([issue 5](https://github.com/boengai/csr-dev-tools/issues/5))
is Rust-first: a JavaScript engine is replaced by Rust wherever a viable
replacement exists, and stays behind a thin interop boundary only where
none does. Parity is the bar: all 84 tools, the same URLs, head-stamped
pages, saved inputs still loading, and behaviour as frozen on `main`.

Two research tickets set the options:

- [Issue 9](https://github.com/boengai/csr-dev-tools/issues/9) sorted 18
  engines into 7 replace, 4 keep and 7 trial
  ([findings](https://github.com/boengai/csr-dev-tools/blob/research/rust-replacements-for-js-engines/docs/research/rust-replacements-for-js-engines.md)).
- [Issue 10](https://github.com/boengai/csr-dev-tools/issues/10) found
  that `dx` has no npm support and no worker build step. Its esbuild pass
  inlines relative imports but hashes only the entry file, and it does not
  rewrite URLs inside JS
  ([findings](https://github.com/boengai/csr-dev-tools/blob/research/dioxus-npm-and-workers-interop/docs/research/dioxus-npm-and-workers-interop.md)).

ADR-0031 already fixed one pattern from the spike: a typed `wasm-bindgen`
bridge to CodeMirror, with no `document::eval`.
[Issue 21](https://github.com/boengai/csr-dev-tools/issues/21) decided the
rest in conversation on 2026-11-27. The facts below were gathered in that
session on `develop` at `6d31de79`, by reading the code and package
tarballs and by running scratch pages and the built app in Chrome. The
notes themselves are not kept in the repo.

- **Monaco is loaded from a CDN with no pin of our own.** The repo never
  calls `loader.config`, so `@monaco-editor/loader` 1.7.0 falls back to
  its built-in `cdn.jsdelivr.net/npm/monaco-editor@0.55.1/min/vs`. It
  injects `<script>` tags with no integrity hash. From 0.56, Monaco's ESM
  build exposes the TypeScript API only as the top-level `typescript`
  namespace. 0.55.1 and 0.57 both bundle TypeScript 5.9.3.
- **Two bugs on `main`.**
  - `ScriptTarget.ES2022` does not exist in Monaco, so the playground's
    target is undefined and its output is ES5-style. This was checked at
    runtime, and the e2e test does not catch it.
  - DOMPurify strips the `foreignObject` labels from flowchart, class, ER
    and state diagrams in the mermaid renderer. This was checked in the
    built app.
- **Mermaid as one file is large.** With elk, katex, cytoscape and every
  diagram type inlined, it measured 5.17 MB raw and 1.43 MB gzip. Today's
  lazy flowchart path is about 187 kB gzip.
- **Two DOMPurify copies ship today**: 3.4.12 inside mermaid and 3.4.16 in
  the app. Mermaid's global hooks change the output of a shared instance.
- **CodeMirror cannot take add-on language modules.** A second copy of
  `@codemirror/state` breaks its `instanceof` checks. Only db-diagram
  passes a language (JSON, SQL).
- **ONNX Runtime's `.wasm` cannot be self-hosted.** At 26,861,777 bytes it
  is over Cloudflare Pages' 25 MiB per-file limit, and the deploy deletes
  it.
- **`'unsafe-eval'` has one certain user, `ajv`.** `ajv` is replaced.
  Mermaid, DOMPurify, jsonpath-plus and a self-hosted Monaco were checked
  and need none. ONNX Runtime contains an embind `new Function`, and
  whether CPU inference calls it was not checked.
- **All image encoding runs through `canvas.toBlob` today,** for PNG,
  JPEG, WebP and AVIF alike (`src/utils/canvas.ts`).
- **The issue 9 research left out several built-ins.** These are `RegExp`
  (Regex Tester), WebCrypto, `Intl`, `JSON`, `URL`, `atob`/`btoa`,
  `encodeURIComponent`, `TextDecoder`, `localeCompare`, local-time `Date`,
  and UTF-16 string length.

## Decision

### 1. The engine split

**Replaced by Rust:**

| Engine | Replacement |
|---|---|
| `ajv` | `jsonschema` |
| `graphql` | `apollo-compiler` |
| `jszip` | `zip`, store mode only |
| Canvas pixel maths | a straight port of [`src/utils/resample.ts`](https://github.com/boengai/csr-dev-tools/blob/react-final/src/utils/resample.ts) and its reduction plan in [`src/utils/canvas.ts`](https://github.com/boengai/csr-dev-tools/blob/react-final/src/utils/canvas.ts), Pillow-faithful (ADR-0025). This is the only pixel arithmetic our own code does today |
| `pdf-lib`, image to PDF | `krilla`, already in the `pdf` crate's tree |
| `react-image-crop` | a hand-built Dioxus component |
| `@dnd-kit/*` | a hand-built sortable grid, not `dioxus-dnd` (ADR-0031's "own primitives" condition) |
| `@xyflow/react` | a hand-built graph canvas for db-diagram, with no trial, as its own build issue. `@xyflow/system` is the fallback only if a written bar for pan and zoom feel fails. The contract, the bar and the slicing are in [ADR-0039](0039-db-diagram-canvas-is-hand-built.md) |
| `@huggingface/transformers` and ONNX Runtime (background removal) | `tract-onnx` running MODNet fp32 in a Rust worker. The tract trial (#44) passed, under a memory condition (see [the amendment](#amendment-2026-11-28-the-tract-trial)) |

**Kept as JavaScript, behind the boundary below:**

| Engine | Why it stays |
|---|---|
| CodeMirror 6 | No Rust code editor exists. |
| Monaco | It keeps the playground's diagnostics, emit, completion and hover. No Rust option keeps IntelliSense, so the `tsrs` trial is cancelled. |
| `mermaid` | `mmdr` covers 23 of 32 diagram types and has no wasm build. It gets no trial until that changes. |
| DOMPurify | It sanitises with the same parser that renders the result. On a security boundary, Rust-first gives way, so the `ammonia` trial is cancelled. |
| `pdf-lib`, page merge | The hayro-write trial (#43) failed: hayro-write drops every annotation, and lopdf is 1.77× pdf-lib in brotli bytes (see [the amendment](#amendment-2026-11-27-the-hayro-write-trial)). The image-to-PDF half is still replaced by `krilla`. |
| `pdfjs-dist` | The hayro trial (#42) failed on bytes: hayro 0.9.0 is 3.26× the size of pdf.js in brotli bytes (see [the amendment](#amendment-2026-11-27-the-hayro-trial)). |
| `jsonpath-plus` | Parity means today's syntax: `^`, `~`, `@string()` and the shorthands. RFC 9535 crates drop them, and saved expressions would change meaning. The trial is cancelled. |

**Platform APIs, reached through `web-sys` / `js-sys` with no JS file:**

- The image codecs: decoding, and lossy WebP and AVIF encoding.
- Every other canvas operation, as today, called from Rust through the
  platform layer: `drawImage` (crop, rotate, favicon and splash drawing),
  `fillRect` plus `drawImage` (the background-removal composite),
  `getImageData` (the colour picker), `putImageData` (the mask), and
  `toBlob` for every output format, PNG and JPEG included. This keeps
  output files byte-identical and the JPEG quality scale the same, which
  matters because image-compressor shows the output size.
- Canvas `fillText` for placeholder and splash text, which avoids
  bundling a font.
- WebCrypto, including `randomUUID` and `getRandomValues`.
- `Intl`.

JS `RegExp` stays for user-supplied patterns only, because Regex Tester
tests JavaScript regex. It is not a Platform API: it runs in the small JS
regex worker (see 4 and 5), so a runaway pattern is killed by terminating
the worker. A Rust worker calling `js_sys::RegExp` would load wasm only to
call JS.

**Three trials**, each its own research ticket on the map, with a corpus
and a pass bar written before it starts. They run in this order:

1. `hayro` rendering in place of `pdfjs-dist`. **Failed on 2026-11-27,**
   so pdf.js stays (see [the amendment](#amendment-2026-11-27-the-hayro-trial)).
2. `hayro-write` merge in place of `pdf-lib`'s `copyPages`, with `lopdf`
   run as a second candidate. **Both failed on 2026-11-27,** so pdf-lib
   stays for the merge (see
   [the amendment](#amendment-2026-11-27-the-hayro-write-trial)).
3. `tract-onnx` with MODNet in place of transformers.js. **Passed on
   2026-11-28,** with a port condition, so tract replaces it (see
   [the amendment](#amendment-2026-11-28-the-tract-trial)).

If a trial fails, the JS engine stays behind the boundary. A trial must
finish before its tools are ported, not before porting starts.

### 2. The boundary

- **Bridges.** All kept JS lives in one directory, as one TypeScript
  **engine bridge** per library. Each bridge exports a tiny API: either an
  opaque handle with its own lifecycle, or pure functions. The lifecycle is
  `mount` / `update` / `destroy` for an engine that mounts into the page,
  and `open` / `close` for one opened document (pdf.js).
- **Facades.** Each bridge is bound once, by a typed
  `#[wasm_bindgen(module = …)]` **bridge facade** in Rust.
- **Tool code.** Tool and shell code calls only facades and the platform
  layer. It never imports `wasm_bindgen`, `js_sys` or `web_sys`, and
  `document::eval` is banned. The lint that enforces this belongs to
  [#25](https://github.com/boengai/csr-dev-tools/issues/25). Where the
  layer and the bridge directory live (a module or a crate, and which
  path) belongs to [#20](https://github.com/boengai/csr-dev-tools/issues/20).
- **Platform layer.** Wrappers for WebCrypto, `Intl`, canvas and codecs,
  the clipboard, files, `URL`, downloads, `localeCompare` and local-time
  `Date` sit beside the facades.
- **Logic stays browser-free,** so `cargo test` runs natively. Anything
  that depends on locale or timezone is passed in (a collator closure, an
  offset) rather than called.
- **The bridges' npm packages are declared in their own package** in a new
  `pnpm-workspace.yaml`, not in the root `package.json`. When React is
  deleted, that manifest is the list of what JavaScript remains.
- **Facades are shaped around outputs, not library objects.** This lets a
  trial win replace a facade's implementation without touching tool code.
- **Errors.** Every facade returns `Result<_, BridgeError>`:
  - `Load` shows in the shell's status slot, and the next action retries.
  - `Engine` carries the library's message unchanged, because the mermaid
    auto-fix and the Monaco markers parse it.
- **Load failures are retried, not cached.** One loader shim, the only
  non-library JS in the directory besides the regex worker, caches each
  URL's `import()` but drops a rejection. This is what today's code does:
  `PdfBytesPreview` for pdf.js, and `retryableOnce`
  ([`src/workers/retryable-once.ts`](https://github.com/boengai/csr-dev-tools/blob/react-final/src/workers/retryable-once.ts))
  for wasm init. The spike's `loading ??= import(url)` kept a failure until
  reload.

The facades decided now:

- **CodeMirror:** `mount(parent, opts, on_change) -> Handle`, with
  `update(opts)`, `set_value(doc)` and `destroy()`.
  - `opts` carries `doc`, `placeholder`, `id`, `aria_label`,
    `aria_labelledby`, `language` (`None | Json | Sql`), `size`
    (`Default | Compact`), `disabled` (mapped to `editable`), `height` and
    `min_height`.
  - Each content attribute is set only when given.
  - `update` reconfigures `disabled` and `language`.
  - Rust owns the disabled styling and `data-testid="code-input-<name>"`.
  - The `CodeInput` props and values no caller passes are dropped:
    `readOnly`, `onBlur`, `maxHeight` and `block={false}`. Editors stay
    full width.
- **Monaco:** a playground bridge that owns both editors, the compiler
  options, the markers and the emit call.
- **Mermaid:**
  - `render(code) -> {svg, diagram_type}`. The SVG is already sanitised,
    and a failure rejects with today's message string.
  - The bridge owns the fixed `initialize` config, the `%%{…}%%`
    stripping and id generation. Frontmatter config is still honoured.
  - It runs on the main thread, because mermaid measures text in the
    document.
  - SVG to PNG stays outside the bridge, in the platform layer.
- **DOMPurify:** a standalone bridge for the markup pane, separate from
  mermaid's own copy.
  - A Rust `SanitizedMarkup` type can be created only by the two
    sanitising facades, and the pane accepts only that type.
  - Markup is sanitised once, with no second pass in the pane, and empty
    input is not sent.
- **jsonpath-plus:** `evaluate(json_text, path) -> [{path, value_json}]`,
  with `JSON.parse` and `JSON.stringify(v, null, 2)` inside the bridge and
  `eval: 'safe'` pinned.
- **pdf.js** takes a document handle: `open(bytes) -> Result<Doc, BridgeError>`,
  then `doc.page_count()`, `doc.render_page(index, scale)` with a 0-based
  `index`, and `doc.close()`.
  - `Doc` is an opaque handle for one opened file, not a pdf.js object.
    The file is parsed once, and all its pages share one set of font and
    glyph caches. pdf.js and hayro both work this way, so either can sit
    behind it.
  - `render_page` returns `Result<_, BridgeError>` with the page as a PNG
    image, which is what `PdfBytesPreview` and combine-pdf's thumbnails
    show today. Whether it crosses as a data URL or a platform object URL
    is left to the first port.
  - `close` frees the document inside pdf.js's worker, and dropping the
    handle does the same. `PdfBytesPreview` does this today with
    `loadingTask.destroy()`. combine-pdf's thumbnails never free theirs,
    and the port closes them too.
  - This replaces the stateless `page_count(bytes)` and
    `render_page(bytes, index, scale)` (amended 2026-11-27).
- **pdf-lib,** for combine-pdf's merge: `merge(url, &[Source { bytes, pages }])
  -> Result<Merged { page_count, pdf, skipped }, BridgeError>`. `skipped`
  holds the index of each entry whose file pdf-lib could not read, and `pdf`
  is empty when no page was taken. The hayro-write trial failed, so pdf-lib
  is what sits behind it.

### 3. Build, bundle and load

- **One file per bridge.** A Vite library build, run by `pnpm` before
  `dx`, turns each bridge into one self-contained ES module with no
  imports and no shared chunks. This closes `dx`'s hash gap under
  `/assets/* immutable`.
  - The output is a build artifact and is not committed.
  - `dx` hashes each module as an asset.
- **URLs come from Rust.** A bridge loads with `import()` on first need.
  Its URL, and the URLs of each library's own workers and wasm, are passed
  in from Rust's `asset!()`.
- **The CI check parses every bridge output.** A text grep is not enough,
  because mermaid's grammar data and Monaco's worker strings contain
  `from` and `import(`. CI fails on:
  - any static `import` or `export … from`;
  - any `import()` whose target is written as a fixed string;
  - any `new URL('…', import.meta.url)`.

  A computed `import()` is allowed only from an allow-list of output
  files (one entry for each import, amended 2026-12-06; it was per bridge),
  with a comment naming the URL it reaches. There are three: Monaco's diff
  module, pdf.js's fallback worker, and the decoder fallback inside pdf.js's
  own worker file, which imports a JBIG2 or JPEG 2000 decoder from a `wasmUrl`
  that no `asset!()` gives, as React's build gives none (amended 2026-12-06, when the pdf.js bridge shipped the
  worker as a file of its own). ONNX Runtime's module left the
  list when the tract trial passed. Each bridge
  also declares the exact files its build emits, and any other file fails
  CI.
- **CodeMirror** ships as two full bundles: a plain one, and one with JSON
  and SQL that only db-diagram uses, for all of its editors. The facade
  picks between them from `language`. (The caller picks, amended
  2026-12-13.)
- **Mermaid** ships as one file. This is a known cost (see Consequences).
  Leaving elk out would break `layout: elk`. If the page is ever
  measured and misses, the named fallback is a chunk folder owned by
  mermaid. Whether `dx` can ship one is not verified.
- **Monaco is self-hosted and pinned exactly.**
  - The preferred version is 0.55.1's ESM build, which has no behaviour
    drift, if it passes the CSP check in 6. Otherwise 0.57.x, through its
    `typescript` namespace.
  - `editor.worker` and `ts.worker` are module workers with `asset!()`
    URLs, and no `blob:`.
  - Vite's dead fallbacks are stripped, including a duplicate 6.9 MB
    `ts.worker`.
  - The codicon font is inlined as `data:`, and the CSS gets its own
    `asset!()` URL.
  - `globalAPI` stays on for the e2e hook.
  - The read-only output pane does not start a second `ts.worker`.
- **When a bridge starts downloading:**
  - **Prefetch when the route resolves,** for every route that mounts an
    editor or renderer on first load: the codec, comparator and
    markup-to-PDF shells, regex, bcrypt, protobuf, graphql, db-diagram,
    and mermaid with a restored draft.
  - **On first use,** for interaction-only bridges: DOMPurify on
    markdown-preview and svg-viewer, and the db-diagram import panels.
  - **When the file button is pressed,** for the pdf.js bridge and its
    worker file, in Combine PDF and Image to PDF (amended 2026-12-18,
    [#1099](https://github.com/boengai/csr-dev-tools/issues/1099)). The
    sortable-PDF kit calls `bridges::pdfjs::warm` as the picker opens, so
    the downloads overlap the time the person takes to choose. A visitor
    who never presses the button downloads neither, which is why this is
    not a prefetch on route resolution. pdf-lib, which only Combine PDF's
    Download needs, still loads at the first merge.
  - **On idle after Ready,** for the home page's CodeMirror (the Format
    dialog).
  - **Not in the inline early-fetch script**
    ([`docs/perf/wasm-early-fetch.md`](../perf/wasm-early-fetch.md)).
    Its `fetch()` hand-off never sees `import()`, and editing the script
    changes its CSP hash.
  - **`<link rel="modulepreload">`** is a remedy to try under
    [`budgets.md`](../perf/budgets.md)'s adoption rule, not a default.

### 4. Workers

- **One typed Rust worker bridge and one protocol for every worker,**
  whatever language the worker is written in. It ports the invariants of
  the Worker bridge in [`CONTEXT.md`](../../CONTEXT.md)
  ([`src/wasm/worker-bridge.ts`](https://github.com/boengai/csr-dev-tools/blob/react-final/src/wasm/worker-bridge.ts)) as they
  are:
  - message ids, with one listener per worker;
  - `{id, result}`, `{id, error}` and a non-terminal `{id, progress}`
    envelope;
  - transfer lists;
  - a worker error rejects every pending call and drops the worker;
  - any abort terminates the worker and rejects every pending call with
    a typed `Cancel` or `Timeout`;
  - workers are created lazily.
- **Four kinds of worker:**
  1. **Rust workers** (bcrypt, the Typst PDF compile). Each is a separate
     small `wasm-bindgen --target web` package, spawned as a module
     worker. The single-bundle trick is not used, because it loads the
     whole app into every worker.
  2. **The regex worker**, a tiny JS worker in the bridge directory,
     because it must run JS `RegExp`.
  3. **Library-owned workers** (Monaco, pdf.js), which live inside their
     bridges.
  4. **A JS library run in our worker.** It is a self-contained entry
     module from the same build, spawned by the worker bridge. No tool
     uses this kind now: transformers.js was its only user, and the tract
     trial passed, so background removal is a Rust worker (kind 1).
- **The same work runs in workers as today:** regex, bcrypt, the PDF
  compile and model inference. Pixel work, including the Rust resample
  and the background-removal colour composite, runs on the main thread.
  Background removal's mask resizes and alpha composite stay in its
  worker, as they are on `main`. A tool gets a new worker only if its port
  misses the TBT budget.
- **Regex parity, kept exactly:**
  - a 2000 ms timeout, armed after spawn;
  - the latest call wins;
  - the same timeout message;
  - `MAX_MATCHES` 5000;
  - a `SyntaxError` returned inside the result.

  The unused `cancelRegex` is dropped.
- **No wasm threads.** Dioxus issue
  [#5551](https://github.com/DioxusLabs/dioxus/issues/5551) (threading
  rustflags break `dx` assets) is open, and threads would need COOP/COEP.

### 5. Built-ins and behaviour parity

- **One rule.** If a tool shows a built-in's output, the port reproduces
  it exactly, in one of two ways:
  - **Through the platform layer,** where the output depends on the
    browser's locale, timezone or ICU data: `localeCompare`, local-time
    `Date`, `toLocaleString` / `toString`, and `Intl`.
  - **In Rust, with a differential test** against the JS behaviour, where
    the output is pure: WHATWG `URL` (the `url` crate), forgiving
    `atob`/`btoa`, `encodeURIComponent`, `TextDecoder` BOM and fatal
    mode, and UTF-16 `length`.
- **`RegExp` runs JS only for user-supplied patterns** (Regex Tester).
  The roughly 152 regexes the app writes itself move to `regex`, or to
  `fancy-regex` where a lookahead needs it. Classes whose output matters
  are written out explicitly: JS `\s` includes U+FEFF and Rust's does
  not. Each port gets a parity test.
- **JSON follows each tool's `main` engine.**
  - Tools already on a Rust crate (JSON Formatter) keep `serde_json`.
  - Tools that show JS-reserialised JSON (escaped JSON, env, the JWT
    display, restore-json) use a shared `js_json` module. It parses with
    `serde_json` and serialises the JS way: integer-like keys first, and
    ECMAScript number formatting. A differential test runs it against
    Node over a corpus.
- **Outside parity:** the wording of error messages from `jsonschema` and
  `apollo-compiler`, and JSON parse error text. Valid/invalid verdicts,
  error paths and locations, and result data are inside parity. The tests
  that pin message text are rewritten to test behaviour. This difference
  follows from replacing the engine, so it is not a `ux-improvement` under
  [#24](https://github.com/boengai/csr-dev-tools/issues/24). The Playwright
  specs still pass unchanged: the GraphQL spec checks only that the error
  names a line (`/line/i`), so the Rust port keeps the line number in its
  message.
- **The two bugs on `main` are fixed on `main` first,** each as its own
  `main` bug ticket, following the branching rule from
  [#16](https://github.com/boengai/csr-dev-tools/issues/16). The bridges
  then copy `main`'s fixed config:
  - the playground's target becomes ESNext or Latest, with an e2e
    assertion on the output's shape;
  - mermaid gets `htmlLabels: false`, which keeps the PNG canvas
    untainted, with an e2e check on the label text.

### 6. CSP acceptance

Each bridge's tool journey must run with zero `securitypolicyviolation`
events under the post-migration CSP:

- no `'unsafe-eval'`;
- no jsdelivr and no `script-src blob:`. The ONNX Runtime exception,
  which needed both, ends when background-remover's port ships. Monaco's
  jsdelivr entries go when it is self-hosted (see Consequences).

The background-remover journey decides whether `'unsafe-eval'` can go
(see [the tract amendment](#amendment-2026-11-28-the-tract-trial)).
When the headers change belongs to cutover. The mechanical gate that runs
this check belongs to [#25](https://github.com/boengai/csr-dev-tools/issues/25).

## Considered options

- **CodeMirror for the playground, with `tsrs` in a worker.** It would
  lose completion and hover, and `tsrs` is a prerelease WASI build.
- **RFC 9535 for JSONPath.** It drops syntax users have saved.
- **`ammonia` for sanitising.** It uses a different parser from the
  browser that renders the result, has no SVG profile, and had a
  mutation-XSS fix this year.
- **`@xyflow/system` for db-diagram.** It provides only pan, zoom and drag
  maths. Every node, edge, handle, minimap and control would still be
  ours.
- **`dioxus-dnd`.** It is four months old with about 1.3k downloads, and
  ADR-0031 already chose our own primitives.
- **`resvg` with a bundled font for placeholder text.** It is a visible
  font change and more bytes.
- **Grepping bridge output for imports.** It gives false positives on
  mermaid and Monaco.
- **One CodeMirror bundle with every language.** It puts db-diagram's SQL
  bytes on every editor page.
- **One shared DOMPurify instance.** Mermaid's hooks leak into
  markdown-preview's output.
- **Monaco from the CDN.** The loader's injected, unhashed `<script>` tags
  cannot meet the build rule.
- **Every regex through `js_sys::RegExp`.** It would make all logic
  browser-bound and stop native tests.

## Consequences

- **No feature is lost.** What changes visibly is the error wording in
  `json-schema-validator` and `graphql-schema-viewer`, and JSON parse
  error text.
- **Harder to build:** db-diagram (about 2,000 lines of React today),
  image-cropper and the sortable grids. These are new Dioxus components,
  not bridges.
- **Heavier:**
  - Mermaid's first render, at about 1.43 MB gzip against about 187 kB.
  - TypeScript Playground's own bytes, at about 1.1 MB gzip of Monaco
    that the CDN used to serve.

  Neither page is budgeted, so each byte ceiling is set by its first port
  PR.
- **No tool waits on a trial.** combine-pdf ports with the pdf.js bridge
  for its previews and the pdf-lib bridge for its merge, and the
  image-to-pdf previews port with the pdf.js bridge. background-remover
  ports as a Rust worker running tract, under the memory condition in
  [the tract amendment](#amendment-2026-11-28-the-tract-trial).
- **Handed to their owners, with no decision here:**
  - **The map's Cutover item:** removing CSP sources and fixing the stale
    [`public/_headers`](https://github.com/boengai/csr-dev-tools/blob/react-final/public/_headers) comments.
    - **Once Monaco is self-hosted:** its jsdelivr entries in
      `script-src`, `style-src` and `font-src`, and `worker-src blob:`.
      Monaco is the only user of `worker-src blob:`.
    - **When background-remover's port ships, which ends the ONNX Runtime
      exception:** `script-src blob:`, and the jsdelivr entries in
      `script-src` and `connect-src` that Monaco does not need. Also
      `https://huggingface.co https://*.huggingface.co https://*.hf.co`
      in `connect-src`, since the port serves the model itself, and a
      README credit line for the model (see
      [the hosting amendment](#amendment-2026-11-29-the-background-removal-model-is-self-hosted)).
    - **Once `ajv` is gone and the background-remover journey passes
      without it (Decision 6):** `'unsafe-eval'`.
    - **Depending on how the port reads data URIs:** `connect-src data:`.
      `connect-src blob:` has no user that was found.
  - **[#22](https://github.com/boengai/csr-dev-tools/issues/22):** the
    Dioxus `style:` rule, and the CSS playgrounds' `'unsafe-inline'`.
  - **[#24](https://github.com/boengai/csr-dev-tools/issues/24):** the
    playground's e2e rework, including its silent `if (m)` guard, and
    adding the playground to the perf pages.
  - **The byte check in [#25](https://github.com/boengai/csr-dev-tools/issues/25):**
    a ceiling for each bridge and worker file. The
    planned check skips requests made inside workers.
  - **The map's item on the existing `wasm/` crates:** the Typst and
    bcrypt crates as Rust workers.

## Amendment, 2026-11-27: the hayro trial

[Issue 42](https://github.com/boengai/csr-dev-tools/issues/42) ran trial 1
against a corpus and a pass bar written into the ticket before any run.
Every check had to pass. **The bytes check failed,** so pdf.js stays
behind its engine bridge
([write-up](https://github.com/boengai/csr-dev-tools/blob/research/hayro-render-trial/docs/research/hayro-render-trial.md)).

- **The judged build** is hayro 0.9.0 with its standard fonts and CMaps
  compiled in: 1,358,095 bytes brotli. pdfjs-dist 6.4.299's
  `pdf.min.mjs` plus `pdf.worker.min.mjs` are 417,068 bytes brotli, so
  hayro is 3.3× the size.
- **Even without the fonts and CMaps** it is 833,817 bytes, 2× pdf.js.
  - That build has no fonts to fall back on for non-embedded standard
    fonts, and no predefined CMaps. pdf.js falls back to system fonts. So
    it is not the build the bar judges.
  - It is still 1.6× pdf.js plus its optional `jbig2.wasm` and
    `openjpeg.wasm` (517,422 bytes, which `main` does not ship). That is
    the reading most favourable to hayro.
- **The two largest parts** are the compiled-in fonts and CMaps (524,278
  bytes brotli, more than all of pdf.js) and `fearless_simd`. Its scalar
  fallback is monomorphised per caller (830,757 bytes before compression),
  and the crate is linked in two versions, 1.3.0 and 0.7.0. No single part
  explains the gap.
- **The hayro the app already ships doesn't offset this.**
  `wasm/crates/pdf` pulls in hayro 0.4.0 through Typst, but that is a
  different version in the separate Typst worker. It shares no code with a
  renderer on the Tool's page.
- **The no timeout, OOM or trap check passed** on all 19 corpus files,
  run in Node at scale 0.6.
  - Nothing trapped, ran out of memory or took over 10 s on a page. Peak
    linear memory was 90 MiB.
  - The margin on time is thin: the arXiv paper's figure pages took up to
    9.2 s on a loaded machine.
  - Files with an empty user password decrypt with RC4-128 (R3), AES-128
    (R4) and AES-256 (R6).
  - Locked, truncated and non-PDF input returns an error.
- **Not run:** visual parity, render time and main-thread blocking. Once
  bytes had failed, none of them could change the verdict.

The trial's harness rendered from a document handle, which is also how
pdf.js works. With the stateless facade, every page would re-parse the
file and lose the font and glyph caches. That is why the pdf.js facade in
Decision 2 now takes a handle, whichever engine is behind it. A later hayro
release can still replace the implementation without touching Tool code.

## Amendment, 2026-11-27: the hayro-write trial

[Issue 43](https://github.com/boengai/csr-dev-tools/issues/43) ran trial 2
against a corpus and a pass bar written into the ticket before any run. Each
check meant "no worse than pdf-lib on `main`", and being better counted as
a pass. Both candidates failed, so pdf-lib stays behind its engine bridge
([write-up](https://github.com/boengai/csr-dev-tools/blob/research/hayro-write-merge-trial/docs/research/hayro-write-merge-trial.md)).

- **hayro-write 0.9.0 fails on annotations and output size.** It
  rebuilds each page from its MediaBox, CropBox, Rotate, `/Group`, content stream and Resources,
  and never writes `/Annots`.
  - So every link, form widget and markup annotation is lost. pdf-lib
    keeps them all.
  - 0.3.0, the version already in the `pdf` crate's tree through Typst,
    does the same.
  - It also grows small files: `edge-std14-rotate-crop` came out 2.11×
    pdf-lib's size, against a ceiling of 1.5× for any one merge.
  - Its bytes pass: 131,335 brotli, against 160,340 for pdf-lib and its
    dependencies as shipped.
- **lopdf 0.47.0 fails on bytes.** It is 283,447 bytes brotli, 1.77×
  pdf-lib.
  - Its encoding and decryption dependencies stay linked even with default
    features off.
  - It keeps every annotation. Its output was 0.82× pdf-lib's size over
    merges M1–M5, or 0.97× without the encrypted inputs, for which
    pdf-lib's output is blank.
  - It loads a file locked with a user password without an error, and
    drops that file's pages without reporting it.
- **Both decrypt files with an empty user password.** Today pdf-lib's
  `ignoreEncryption` writes blank pages for them. That is a bug on
  `main`, filed as [#61](https://github.com/boengai/csr-dev-tools/issues/61).
  As with #45 and #46, it is fixed on `main` first, and the pdf-lib
  bridge copies the fix.
- **What pdf-lib's merge keeps today:** every page annotation, but none of
  the catalog: `/AcroForm`, `/Outlines`, `/Names` and `/Dests` are all
  dropped. So no GoTo link in a merged file works, and form fields lose
  their `/AcroForm`. The port keeps this behaviour, since it is the
  parity baseline.
- **Not run:** the rendered page-fidelity check. Both candidates had
  already failed, and it could not change the verdict. Both candidates
  matched pdf-lib's page geometry on every page of M1–M5. In M6, the only
  difference is the blank page pdf-lib writes for the locked file.

## Amendment, 2026-11-28: the tract trial

[Issue 44](https://github.com/boengai/csr-dev-tools/issues/44) ran trial 3
against a corpus and a pass bar written into the ticket before any run.
Each check meant "no worse than transformers.js on `main`". tract
passed every judged check, under a port condition the maintainer ruled
on in #44, so it replaces transformers.js and ONNX Runtime
([write-up](https://github.com/boengai/csr-dev-tools/blob/research/tract-bg-removal-trial/docs/research/tract-bg-removal-trial.md)).

- **The judged build** is `tract-onnx` 0.23.10, running MODNet's fp32
  model in a Rust worker. It is built with `+simd128` and no threads.
  - **Why not the agreed pin:** that was 0.22.6, and it cannot load the
    model, because support for `Resize` with `pytorch_half_pixel`
    only arrived in 0.23.5. The maintainer ruled to judge 0.23.10 instead.
  - **What it runs on each image:** the normalisation and the uint8
    conversion run in Rust.
  - **What runs in the worker:** both of the mask's resizes (canvas
    `drawImage`) and the full-size alpha composite. That matches what
    transformers.js does in its worker on `main`. The colour composite
    stays on the main thread. Decision 4 says the same.
  - **The plan cache:** tract cannot keep H and W symbolic through
    MODNet's `Resize`, so it optimises a plan for each new input size.
    That costs about 100 ms, and the judged latency figures include it.
- **The results:**

  | Check | Bar | tract |
  |---|---|---|
  | Mask fidelity | ≥ 45 dB, or ≥ the floor | 59.7–96.4 dB PSNR, no pixel off by more than 1/255 |
  | Cold start | ≤ 1.25× | 0.88× |
  | Warm latency | ≤ 1.25× | up to **1.23×** |
  | Bytes (brotli) | ≤ transformers.js | 2,301,198 against 4,155,073 for transformers.js with ONNX Runtime's `.mjs` and `.wasm` (0.55×) |

- **Port condition: memory.** tract's wasm memory grows with the model
  input's width and never shrinks.
  - **How far it grows:** the corpus panorama, a 3104×512 input, peaks
    at 946 MiB, under the bar's 1 GiB. A 16384×512 input reaches 3.55 GiB,
    and on 0.23.11 it traps where ONNX Runtime finishes.
  - **What the port must do:** cap the model input, either with an error
    or with a documented downscale, and recycle the worker after a run
    that grew its memory.
- **The latency margin is thin.** The port PR re-measures latency against
  the 1.25× bar, with the same alternating method.
- **No case for changing the model's dtype** (reported, not judged).
  tract cannot load the published `model_quantized.onnx`. ONNX Runtime's
  q8 masks score 5.4–43.1 dB against fp32 and visibly lose foreground.
- **Self-hosting is possible.** The fp32 model is 25,888,640 bytes, which
  is 325,760 under the Pages per-file limit. Whether to self-host stays
  with the background-remover decision (decided in
  [the hosting amendment](#amendment-2026-11-29-the-background-removal-model-is-self-hosted)).
- **`'unsafe-eval'`:**
  - **Today's journey:** the React journey passes under the shipped CSP
    without `'unsafe-eval'`. ONNX Runtime's embind `Function(…)` was
    not reached in it. That narrows the open question in Context but does
    not prove the path is never taken.
  - **The tract glue** has no `eval` and no `Function`, so after the
    port only `ajv` needs `'unsafe-eval'`.
- **Deviations from the bar:**
  - The noise floor came from WebKit instead of Firefox, which would not
    launch on the trial machine. It decided nothing, because every image
    cleared 45 dB.
  - ONNX Runtime's memory was not measured, so the 1 GiB line was applied
    as an absolute limit.
  - The bad-input cases ran in Node, on the same wasm build.
  - Cold start was measured on the vite dev server.

## Amendment, 2026-11-29: the background-removal model is self-hosted

[Issue 79](https://github.com/boengai/csr-dev-tools/issues/79) settled the
hand-off that this ADR's Consequences and the tract amendment left open.
On `main`, transformers.js fetches `Xenova/modnet` from Hugging Face's
`resolve/main` with no revision, so the bytes can change under us, and
`connect-src` allows three Hugging Face hosts only for that fetch.

- **The port self-hosts the model.** Hugging Face's
  `onnx/model.onnx` (fp32) is served from our own origin.
  - **Why:** no third party sees the visitor's request, which matches the
    README's privacy and offline claims; no Hugging Face outage or rate
    limit can break the Tool; and `connect-src` loses three Hugging Face
    hosts, two of them wildcards.
  - **What it costs:** a 25,888,640-byte file in every build output,
    325,760 bytes of room under the 25 MiB
    per-file limit, and the licence duty below.
- **The bytes are pinned.**
  - **The pin:** revision `fa2fa546052fba4c08921230a26cc69a333fca12`, with
    sha256
    `07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9`,
    the file the tract trial judged.
  - **The test:** a native test in the Tool crate reads the committed file
    from disk and checks it against the pinned sha256, kept as a `const`
    in the crate. Reading it at run time keeps the file out of the test
    binary.
  - **Changing it:** moving the pin is a PR that updates the file, the
    `const` and this section together.
- **The file is committed** as a plain git file under
  `crates/tools/background-remover/assets/`, inside the `port` PR's own
  paths, as `wasm/crates/pdf/assets/fonts/` already does for fonts.
  - Git LFS was not chosen, because every checkout would need LFS and it
    has bandwidth quotas.
  - Downloading the file at build time was not chosen either, because it
    keeps the Hugging Face dependency in every build.
- **The licence travels with it.** The model is Apache-2.0, as is upstream
  [MODNet](https://github.com/ZHKKKe/MODNet). The licence text sits beside
  the model under `assets/LICENSES/`, naming `Xenova/modnet` and MODNet.
  It is served in the build next to the model. A README credit line
  follows at cutover (the Cutover item above), since no PR kind written on
  `develop` may change the README (`docs/quality/gates.md` → PR kinds).
- **There is no fallback to Hugging Face.** If our copy fails to load or
  parse, the Tool shows an error. The worker does not re-hash the model,
  because it is served from our origin under a content-hashed name, and
  corrupt bytes already fail tract's parse. A check in the worker would
  not stop altered weights either: whoever can change our origin's
  responses can change the worker that runs the check.
- **Caching:**
  - The worker keeps the model in Cache Storage, keyed by its
    content-hashed URL, and deletes older model entries when it stores a
    new one.
  - Once its own copy is stored, it deletes transformers.js's
    `transformers-cache`, about 26 MB that the React Tool left behind. A
    rollback to React then downloads the model once more, which is slower
    but still safe.
- **A gate for the Pages limit.**
  [#240](https://github.com/boengai/csr-dev-tools/issues/240), a `gates`
  PR that blocks the port, fails the build when any file in `dist-dioxus`
  is over 25 MiB, with a must-fail fixture. Today nothing checks the
  limit. The byte check makes no row for the model, which no page loads,
  and its pin already fixes its size. The same PR removes the three
  Hugging Face hosts from the post-migration CSP
  (`docs/quality/post-migration-csp.txt`).
- **Nothing yet proves the port makes no Hugging Face request.** The
  background-remover journey (`e2e/image-tools.spec.ts`) stops at the
  upload area, and the CSP fixture does not see a violation inside a
  worker. So the `port` PR runs a removal in the browser on the Dioxus
  build, served under the post-migration CSP, and shows in its body that
  the model came from our origin. A journey that runs a removal is a
  change to a shared spec, so it lands on `main` first
  ([`docs/ux/parity.md`](../ux/parity.md)), and it is not decided here.
- **React on `main` is unchanged.** `main` is frozen, so the React Tool
  keeps its unpinned Hugging Face fetch until cutover.
- **No dtype change.** The published `model_fp16.onnx` (12,984,781 bytes)
  would halve the download and remove the worry about room under the
  limit, but nobody has tested it, so it stays a revisit trigger (see
  "Revisit when").

## Amendment, 2026-11-29: shipping worker packages

[Issue 78](https://github.com/boengai/csr-dev-tools/issues/78) settled how
worker packages are built, named, fetched and byte-checked:
[ADR-0040](0040-shipping-worker-packages.md).

- **Decision 2:** besides the loader shim and the regex worker, the one
  other non-library JS we write is the worker entry template,
  `scripts/dioxus/worker-entry.template.js`. It is a build input, not
  bridge code, and it lives outside `crates/bridges/js/`. The build
  generates one `entry.js` from it into each Rust worker package.
- **Decision 4:** Rust workers are built by `scripts/dioxus/build-workers.ts`
  before `dx` and shipped as folder assets. The regex worker is one more
  entry in Decision 3's Vite library build. Neither is early-fetched.

## Amendment, 2026-11-29: Monaco under the post-migration CSP

[Issue 77](https://github.com/boengai/csr-dev-tools/issues/77) asked what
the self-hosted Monaco bridge needs from the post-migration CSP
([write-up](../research/monaco-under-post-migration-csp.md)).

- **No CSP change.** Self-hosted Monaco 0.55.1, 0.57.0 and 0.58.0 ran the
  playground journey with zero violations under
  [`post-migration-csp.txt`](../quality/post-migration-csp.txt) as written:
  - on the page, in Chromium and WebKit;
  - inside the workers, in Chromium only. WebKit reports no violations
    inside workers, so its clean result there proves nothing.

  Firefox was not run; its Playwright build would not launch on the
  test machine.
- **The version stays 0.55.1.** It passes the CSP check in 6, which is
  the condition Decision 3 set.
- **The bridge must create both workers through
  `MonacoEnvironment.getWorker` only,** returning
  `new Worker(url, { type: 'module' })` with the `asset!()` URLs from
  Decision 3. This is what Decision 3's "no `blob:`" means in practice:
  - From 0.57.0, `getWorkerUrl` wraps the URL in a `blob:` worker, which
    `worker-src 'self'` blocks. 0.56 was not checked.
  - With no hook set, 0.57 and later also try a `blob:` worker, and
    0.55.1 quietly runs the editor worker on the main thread.
  - **The CSP check alone cannot catch that last case.** On 0.55.1 with
    no hook, the journey passes with zero violations and the editor
    worker on the main thread. So the bridge's own test asserts that
    both workers start, same-origin, from the `asset!()` URLs (one
    `editor.worker` and one `ts.worker`, which also checks the output
    pane starts no second `ts.worker`).
  - `MonacoEnvironment` is set before the Monaco module evaluates, because
    Monaco reads it (and `globalAPI`) then.
- **`style-src 'unsafe-inline'` stays, and Monaco needs it.** It writes
  `<style>` elements for themes, token colours and icons, and `style`
  attributes on editor lines through HTML strings. It has no nonce
  option, and a nonce cannot cover attributes. Without the keyword the
  editor loads but is unusable. This settles ADR-0034 §11's "possibly the
  engine bridges" for Monaco: it is one of them. Our own Rust code still
  does not need the keyword.
- **Nothing in Decision 6 is needed:** no `'unsafe-eval'`, no wasm, no
  jsdelivr, and no `script-src blob:`. No request left the origin during
  load and emit, the only steps whose requests were listed; the other
  steps were checked for violations only, and `connect-src` allows a few
  hosts, so the bridge PR's journey confirms the rest. The
  codicon font stays inlined as `data:` (Decision 3), which `font-src`
  already allows.
- **The Cutover item stands as written** in Consequences: once Monaco is
  self-hosted, its jsdelivr entries and `worker-src blob:` go, and
  `style-src 'unsafe-inline'` stays.
- **Not decided here:** the CSP gate does not see violations inside
  workers, and TypeScript runs in one. Whether the gate grows a
  worker-side channel (a report endpoint in `serve-dioxus.mjs`, say)
  belongs to [#25](https://github.com/boengai/csr-dev-tools/issues/25).
  Until it does, the bridge's clean worker result is a Chromium result.
- **Caveat:** the test harness was a code-split Vite app, not the single-file
  bridge served by `dx`. The directives involved are all `'self'`, but
  the bridge PR's own CSP run is the proof.

## Amendment, 2026-11-29: how a bridge is built and shipped

[Issue 275](https://github.com/boengai/csr-dev-tools/issues/275) held the
gate changes the first Engine bridge needs. The maintainer decided its open
choices, and the gates were built with a probe bridge.

- **`platform` owns every bridge's `asset!()`,** in
  `crates/platform/src/bridges.rs`, as it owns the worker ones
  ([ADR-0040](0040-shipping-worker-packages.md) §2). This settles who calls
  `asset!()` in Decision 3's "URLs come from Rust".
  - The bridge build writes each bridge's module under
    `crates/platform/assets/bridges/`, which is gitignored, because
    `asset!()` cannot reach outside its crate
    ([ADR-0035](0035-dioxus-workspace-and-crate-layers.md) §11).
  - **The Bridge facade takes the URL** and does the `import()`.
    `bridges` stays on `wasm-bindgen` and `js-sys`, with no Dioxus
    dependency. `js-sys`'s `futures` feature awaits the Promise that
    `import()` returns.
  - A caller that may use both `platform` and `bridges` hands the one's
    URL to the other.
  - Each `asset!()` turns dx's minifier off, so the bytes the output check
    parsed are the bytes that ship. The bridge build minifies instead.
    Vite keeps the whitespace of an ES library, so its Rolldown output
    option removes it.
  - Rejected: a Dioxus dependency for `bridges`, and `asset!()` in `ui`,
    which would put the build's output and every bridge PR inside
    `crates/ui`.
- **The package and the build.** `crates/bridges/js` is a package of the new
  `pnpm-workspace.yaml` (Decision 2). Its `bridges.json` declares each
  bridge's entry and the exact files it emits, named
  `bridge-<name>[.<part>].<ext>`. `build.ts` makes one Vite library build
  per bridge, so no two can share a chunk. It names each one's stylesheet
  `bridge-<name>.css`, since Vite would name them all for the package. It
  empties its output directory, so it refuses any but the default that is
  in or around the checkout or the package, or holds more than bridge
  outputs.
- **The build hook.** `pnpm dioxus:assets` runs it before every cargo step
  that compiles `platform`, and in each checkout `build-dioxus.sh` builds,
  the base branch's included. CI builds its own checkout's before the cargo
  gates, so it tells that one `build-dioxus.sh` run to skip them
  (`DIOXUS_ASSETS_BUILT=1`). The worker build of ADR-0040 §1 joins the
  same script.
- **The output check** is Decision 3's, parsed with Vite's parser
  (`docs/quality/gates.md` → "Engine bridges"). The allow-list covers
  computed `import()` only. It is a gate file and holds the three Decision 3
  names. The check also fails when what `dist-dioxus` ships differs from
  what it parsed, and when a bridge's source imports a package its
  `package.json` does not list in `dependencies`, which the licence check
  would not see.
  - The bridges package may hold no symlink, `node_modules` aside: Vite
    follows one, so an import through it reads as local and can bundle
    outside files.
  - A bridge's source may not hold what Vite bundles without leaving an
    import to read: `import.meta.glob`, `require`, or an `import()` or
    `new URL(…, import.meta.url)` of anything but a fixed string or a
    name. A fixed URL there is held to the same rule as an import.
- **The lockfile.** React and the bridges share `pnpm-lock.yaml`. A
  `bridge(<name>)` PR may change only the bridges importer and the entries
  no other importer reaches (`docs/quality/gates.md` → "PR kinds").
- **Bytes.** A bridge's row is `bridge:<name>`, the brotli-11 sum of every
  file it ships. A `bridge(<name>)` PR adds that row itself. CodeMirror's
  two bundles are two bridges, `codemirror` and `codemirror-lang`, with a
  row each.
- **Where dx 0.7.10 puts the loader shim.** A trial facade bound a snippet
  with `#[wasm_bindgen(module = "/js/loader.js")]`. dx bundled it into
  `app-dxh….js`, with no file of its own. So the shim needs no byte row,
  and its computed `import()` is in the app's JavaScript, which the output
  check does not read.
- **What linking costs `wasm:main`,** in brotli bytes, from local macOS
  builds on this PR's first base (`f01ee86f`):
  - each `asset!()` in a linked crate adds about 200 B, whether or not
    anything reads it. dx ships the file either way, so a bridge's row can
    land before its first caller;
  - a trial that also linked the facade into `app`, called its loader at
    startup and formatted the URL there added 4,490 B, over the 2% rule.
    Which part costs that was not isolated. The facade is not built yet:
    it lands with the first bridge.
- **The probe bridge** is the smallest code the gates run on: one exported
  function, which nothing calls.
- **Not verified:** no browser has run a bridge on the Dioxus build.
  Decision 6's check needs a Tool journey, and no Tool calls a bridge yet,
  so the browser proof is deferred to
  [#272](https://github.com/boengai/csr-dev-tools/issues/272).

## Amendment, 2026-11-30: a bridge carries its packages' notices

Review of the DOMPurify bridge
([#337](https://github.com/boengai/csr-dev-tools/pull/337)) found that the
bridge build dropped every licence notice
([#338](https://github.com/boengai/csr-dev-tools/issues/338)). The
CodeMirror bridge carried none either.

- **A bridge that bundles packages ships a licences file beside its
  module,** `bridge-<name>.LICENSES.txt`. It has one section per package,
  with the name, version, licence id and the text of each licence and
  notice file. A package with no such file, or no licence id, fails the
  build.
- **The module starts with a comment that names that file,** and the build
  keeps the legal comments in the packages' own code.
- **Code a package holds from elsewhere gets a section too.** DOMPurify's
  dist holds Babel's regenerator helpers, named by a legal comment
  (`regenerator-runtime … license (MIT)`), and no `package.json` gives
  their notice. `embedded-licences.json`, in the bridges package, maps the
  name such a comment opens with to a licence id and a committed licence
  text, with where the text came from. A legal comment that names a licence
  and leads with no bundled package must have an entry, or the build and the
  check fail.
- **It is a file the bridge declares and ships.** `bridges.json` lists it,
  and `platform` gives it an `asset!()` with dx's hash suffix off, so it
  ships under the name the module's comment gives. dx 0.7.10 hashes an
  asset's name by default. With four such bridges, the calls add about 600 B of
  brotli to `wasm:main`, and each new one adds more.
- **No page fetches it,** so it is in no byte row.
- **React is not the model here.** Its Vite build drops every legal comment
  and writes no licences file. That is a gap on `main`, left as it is.
- **Rejected: legal comments alone.** The CodeMirror and Lezer packages ship
  none, so their MIT notices would still be missing.
- **Rejected by the maintainer: the texts inside each module.** It grew
  `bridge:dompurify` by about 72%, and every user would download the
  texts.
- **Rejected: a copy step after dx** in `build-dioxus.sh`. It adds nothing
  to `wasm:main`, but any other way of building would have to repeat it,
  and `asset!()` is already how every bridge file ships.
- **The output check judges it,** from its own reading of the bridges
  package and each `package.json`, not from what the build says it bundled
  (`docs/quality/gates.md` → "Engine bridges" → "Notices", which also lists
  what no rule reads).

## Amendment, 2026-12-07: the tract latency miss on x86

The tract amendment asked the port to re-measure latency against the bar
of 1.25× transformers.js on `main`. The background-removal worker
([#174](https://github.com/boengai/csr-dev-tools/issues/174)) misses it on
an x86 desktop
([issue 890](https://github.com/boengai/csr-dev-tools/issues/890)).
**The maintainer accepted the miss** on 2026-12-07, so
background-remover ships on the tract worker.

- **How it was measured.** AMD Ryzen 7 7800X3D, WSL2, headless Chromium
  (Playwright 1.64). Both workers ran in one page on the same files and
  model. Warm figures are the median of 15 rounds, with the engine that
  goes first alternating.

  | Image | Size | `main` ms | Rust ms | Ratio |
  |---|---|---|---|---|
  | portrait | 2448×3264 | 1618 | 2291 | 1.42 |
  | group | 2048×1365 | 1627 | 2462 | 1.51 |
  | product | 4419×2946 | 1940 | 2519 | 1.30 |
  | animal | 1290×1689 | 1339 | 2070 | 1.55 |
  | PNG with alpha | 421×576 | 1329 | 2105 | 1.58 |
  | small | 330×220 | 1500 | 2364 | 1.58 |
  | large | 8256×5504 | 2992 | 3252 | 1.09 |
  | all seven (sum of medians) | | 12345 | 17063 | **1.38** |

  - **Ordinary photos:** 1.30× to 1.58× warm. The large one is 1.09×.
  - **A wide panorama** (4096×669, one run each, twice): about 1.5×.
  - **Cold** (a new browser context, model and runtime from a local
    server, the portrait, median of 7): 2505 ms against 2743 ms,
    **1.10×**, within the bar.
- **The trial's machine passed.** [Issue 44](https://github.com/boengai/csr-dev-tools/issues/44)
  measured 1.04× to 1.23× warm and 0.88× cold on an Apple M3 Pro.
- **The likely cause, not proven.** A CPU profile (Node) of one run puts
  65% of the time in tract's `sys_wasm_f32_8x8` matrix kernel, 12% in
  resize and 9% in packing for the convolutions. That kernel keeps 16
  accumulators live. x86 has 16 SIMD registers and the M3 has 32, so on
  x86 it spills. Nobody changed the kernel to show it.
- **What was tried, with no gain worth taking** (2054 to 2178 ms in Node
  for every variant): fat LTO at `-Oz` and at `-O3`, `-O3` without LTO,
  and relaxed SIMD. tract 0.23.11 was 2% to 4% faster, and is the release
  that trapped on a 16384-wide input in the trial. `main` is
  single-threaded too (no COOP/COEP), so threads are not the difference.
- **What it costs a visitor:** about 0.5 to 0.8 s more per photo on that
  machine. The runtime's download is about 2.2 MB against about 4.2 MB.
  Both also download the same fp32 model (25,888,640 bytes) once.
- **Not measured:** a second x86 machine, such as a mid-range laptop, and
  the Rust worker on Apple Silicon.
- **The bar itself is unchanged.** A later trial, of a new model or dtype,
  is still judged at 1.25×.

## Revisit when

- A hayro release, with its standard fonts and CMaps compiled in or
  fetched on demand, is no larger than pdf.js in brotli bytes (417,068
  for pdfjs-dist 6.4.299). That reopens trial 1 on that release. The
  timeout, OOM and trap check is re-run, and the three unrun checks would
  then have to pass.
- A hayro-write release copies `/Annots` and fits the output-size bar, or
  lopdf makes encoding and decryption optional, comes within 160,340
  bytes brotli, and returns an error for a file it cannot decrypt. That
  reopens trial 2, and the render check would then have to run.
- `mmdr` gains a wasm build and full diagram coverage.
- A Rust code editor or a TypeScript language service reaches the
  browser.
- Monaco is upgraded. 0.57 moved `getWorkerUrl` onto `blob:`, so the
  CSP journey runs again on the new version, workers included.
- `dx` gains npm bundling, a worker build step, or chunk-aware hashing.
- The background-remover port cannot meet the tract amendment's memory
  condition. That reopens trial 3. Its latency miss on x86 was accepted
  (the amendment of 2026-12-07).
- tract gains a matrix kernel that suits x86's 16 SIMD registers. The
  latency comparison of the 2026-12-07 amendment is then run again.
- A tract release keeps H and W symbolic through MODNet's `Resize`, or
  loads the published q8 model.
- We choose to move the model's pin, for example because `Xenova/modnet`
  publishes a fixed `model.onnx`. The new file must fit the Pages per-file
  limit (the gate in #240 checks it) and pass the tract trial's fidelity
  and latency bars again.
- Someone wants a smaller download. The published `model_fp16.onnx`
  failed its trial (the amendment of 2026-12-21). Another smaller file
  would need the same trial, or the maintainer would first have to change
  the fidelity bar.

## Amendment, 2026-12-11: the headers the Dioxus site sends (#971)

[Issue 971](https://github.com/boengai/csr-dev-tools/issues/971) asked which
cache and security headers the Dioxus build sends once it replaces React, and
which sources of the CSP React needed that it does not. A proposal was built
from `develop` and served locally under it: all 85 routes, and the Dioxus
journeys (485), the persistence journeys (64) and the CSP fixture's checks (6)
in Chromium, with the Background Remover model run, the Regex Tester worker
and a remote image in Markdown Preview driven on their own, since no journey
runs them. The sources were then taken out one at a time. **The maintainer
approved the proposal as written, with every recommended choice.**

- **The CSP** is Decision 6's without the two Cloudflare Insights hosts (no
  page carries the beacon, on the preview or on production) and without
  `connect-src data:` (no ported Tool fetches a data URL), and with
  `frame-src 'none'`. Every other source stays, because removing it breaks a
  Tool: `'unsafe-inline'` styles (CodeMirror, Monaco, Mermaid, the Markdown
  pane), Google Fonts' two hosts (Space Mono and the emoji), `font-src data:`
  (Monaco's icon font), `img-src data:` and `blob:` (data-URI, QR and image
  tools, every object-URL preview), `'wasm-unsafe-eval'` and the early-fetch
  hash. `img-src https:` **stays** (choice 2): narrowing it to
  `https://fonts.gstatic.com` fails Markdown Preview's remote-image check and
  nothing else, but it is the one way left for a page to send data out. A host
  that turns Cloudflare Web Analytics on adds the two Insights sources back.
- **Three headers** beside the CSP, on every path: `X-Content-Type-Options:
  nosniff`, `Referrer-Policy: strict-origin-when-cross-origin` (React's) and a
  `Permissions-Policy` that turns off the camera, microphone, geolocation,
  payment and USB, which no Tool uses.
- **Not sent** (choices 4 and 5): `Strict-Transport-Security` (`http://` is
  already a `301` to `https://`; `*.pages.dev` cannot be preloaded by this
  project; set it in a custom domain's zone, without `preload` at first), the
  three cross-origin isolation headers (nothing needs isolation, and
  `COEP: require-corp` blocks remote images from hosts without CORP),
  `upgrade-insecure-requests`, CSP reporting and `X-Frame-Options`.
- **Cache.** The `/assets/*` immutable rule stays. Every file there has a
  content hash in its name or its folder's (the byte check), HTML and the
  fixed-name files keep Pages' revalidating default. A returning React visitor
  keeps React's immutable files under names the Dioxus pages never ask for,
  its `localStorage`, and a Cache Storage copy of the old model that the
  Dioxus worker deletes. React never shipped a service worker and Dioxus
  registers none, so nothing old takes the new site over.
- **A missing file under `/assets/` is a real 404** (choice 3). Pages answered
  `200`, the home page's HTML and `immutable`, for any missing path, on
  production React too. A browser that fetched a module while it was missing
  then kept the HTML under that URL for a year, and a reload did not help
  (reproduced locally in Chromium: the crash screen stayed after the file came
  back). The build gets `assets/404.html`: Pages' docs give a missing path
  under a directory that holds a `404.html` a real `404` and leave every other
  path on the app shell. A top-level `404.html` was not chosen because it turns
  the fallback off everywhere, and a mistyped page would stop landing on the
  home page. The file is the one name under `assets/` without a hash, and the
  byte check exempts exactly it (512 bytes brotli at most). Pages' docs do
  not say whether `_headers` reaches that `404`, so it was read from the
  `develop` preview: `404`, `Cache-Control: no-store`, the CSP and the three
  headers of the `/*` rule, and not the `/assets/*` rule, so the answer is not
  immutable. The preview step reads this on every deploy.
- **Self-hosting Space Mono** (choice 6), which would take Google's two hosts
  out of the CSP, is a follow-up after the cutover, with the font's notice and
  a repeat of the budget run.
- **Not tested.** Firefox and Safari, and Pages itself for anything the preview
  step does not read. Actions no journey drives, and Mermaid Renderer's new-tab
  handoff under a COOP header.

**Revisit when:** a Tool needs a camera, a microphone or another feature the
`Permissions-Policy` turns off; Cloudflare Web Analytics is switched on; the
site moves to a custom domain (HSTS); the Google Fonts hosts leave the page;
`img-src https:` is narrowed.

## Amendment, 2026-12-12: two Tools sanitise twice (#336)

Decision 2 says markup is sanitised once, with no second pass in the pane. That
was written before one case was known: React's SVG Viewer sanitises twice, and
a single pass is not the same
([issue 336](https://github.com/boengai/csr-dev-tools/issues/336)). Its
`computeSvg` runs DOMPurify with the SVG profile, and Download saves that. The
preview and Copy use a second run of the markup profile over the result. The
second pass changed one of the 41 inputs React accepted, out of 82 tried. That
one's first result started with a `<style>`, which the HTML parser then moves
out of the body, so a single pass would show and copy a `<style>` that React
drops. The port's job is parity, so the maintainer chose to sanitise twice.

- **Decision 2:** the `markup` output sanitises once, as written, and so does a
  PDF preview page (`sanitize_typst_page`). SVG Viewer and Mermaid Renderer
  sanitise twice: `sanitize_svg` (or `sanitize_diagram`, for Mermaid's SVG)
  first, and `sanitize_markup` over its result for the preview and Copy. Download
  saves the first result. Each pass returns a `SanitizedMarkup`, and the second
  reads the first's `as_str()`. The two passes are in the shell's output
  (`crates/ui/src/shells/transformer/markup/svg.rs`, and `diagram/output.rs`
  with `crates/tools/mermaid-renderer/src/draw.rs`), so a Tool still cannot
  render unsanitised markup.
- **Empty input is still not sent,** for either pass.
- **"The two sanitising facades"** are four now: `sanitize_markup`,
  `sanitize_svg`, `sanitize_diagram` and `sanitize_typst_page`, each with
  React's config for its case (`crates/bridges/src/dompurify.rs`).

## Amendment, 2026-12-13: the caller picks the CodeMirror bundle (#332)

Decision 3 says the facade picks between the two CodeMirror bundles from
`language`. It cannot
([issue 332](https://github.com/boengai/csr-dev-tools/issues/332)).
db-diagram's DBML editor has no language and still takes the second bundle, so
that its page loads one CodeMirror, and a plain code field has no language
either. **The maintainer chose to keep the code as it is** and to amend the
decision to match it.

- **The caller picks the bundle,** by the URL it hands to the facade:
  `platform::bridges::CODEMIRROR` or `CODEMIRROR_LANG`. The shared code field
  (`crates/ui/src/components/code_field/editor.rs`) passes the first, and
  db-diagram's editors (`crates/tools/db-diagram/src/panels/code.rs`) the
  second.
- **`Options::language` (`None | Json | Sql`) picks only the highlighting**
  (`crates/bridges/src/codemirror.rs`).
- **A language asked of the plain bundle is `BridgeError::Engine`,** not silent
  plain text.
- **The facade does not catch the opposite mistake.** A db-diagram editor given
  `CODEMIRROR` with no language works, and the page then downloads both bundles.
- **Rejected:** a facade that takes both URLs, with a way for the DBML editor to
  ask for the second bundle with no language.

## Amendment, 2026-12-21: the fp16 model trial (#1184)

[Issue 1184](https://github.com/boengai/csr-dev-tools/issues/1184) tried
`Xenova/modnet`'s `onnx/model_fp16.onnx` in place of the fp32 model, to
halve the download. **It misses the fidelity bar, so nothing ships.** The
model, its pin and the worker stay as they are.

- **The file:** 12,984,781 bytes at the pinned revision
  `fa2fa546052fba4c08921230a26cc69a333fca12`, sha256
  `25f165da9bfd30830a575f1f0490f1acd995975cb349bc02f3d79332e1fe5cf6`.
  Its input and output are `f32`; its weights and most of its graph are
  `f16`.

| Check | Bar | Result |
|---|---|---|
| tract loads it | loads and runs | **not as it is.** It does with the two load-time changes below |
| Mask fidelity against fp32 | ≥ 45 dB on every image | **fail:** 35.0 to 78.2 dB, two of eight images under 45 dB |
| Warm latency against fp32 | ≤ 1.25× | pass: 1.00× to 1.06× |

- **Loading.** tract 0.23.10 refuses the file at its first `Cast`: the graph
  names a batch size on its inner tensors, which does not unify with the
  input's 1. With `with_ignore_value_info(true)` it loads, but then runs in
  `f16`, for which tract has fast kernels on Arm only: 132 to 151 s for one
  512×672 image in a native x86 build, against 0.94 s for fp32. Converting
  to `f32` when each plan is built
  (`tract_core::floats::FloatPrecisionTranslator`, on the typed model)
  brings it back to 0.92 s. With both changes the worker's wasm grows by
  408 bytes, and on fp32 its pixels are identical to today's. Neither change
  is kept, since no file needs them.
- **Fidelity.** PSNR of the uint8 mask at the original size, peak 255, over
  the tract trial's eight images, each run through the shipped worker on
  fp32 and the changed worker on fp16, in headless Chromium:

  | Image | Size | PSNR | Largest difference | ONNX Runtime, fp16 against fp32 |
  |---|---|---|---|---|
  | portrait | 2448×3264 | 53.2 dB | 44/255 | 62.6 dB |
  | group | 2048×1365 | 46.7 dB | 97/255 | 46.1 dB |
  | product | 4419×2946 | **44.4 dB** | 36/255 | 47.0 dB |
  | animal | 1290×1689 | 63.4 dB | 6/255 | 53.6 dB |
  | PNG with alpha | 421×576 | **35.0 dB** | 81/255 | 35.9 dB |
  | small | 330×220 | 74.5 dB | 1/255 | 70.2 dB |
  | large | 8256×5504 | 78.2 dB | 1/255 | 72.9 dB |
  | panorama | 4096×669 | 55.5 dB | 51/255 | 51.7 dB |

  - **The loss is in the file, not in tract.** The last column is ONNX
    Runtime's own fp16 and fp32 masks, a check that is not judged: it
    compares masks at the model's size, from inputs resized by Pillow and
    not by a canvas. It moves on the same images.
  - **By eye,** at 900 px on a flat colour, the two cutouts of each failing
    image look alike.
  - **The bar's other arm was not applied.** The tract trial passed a mask
    at 45 dB or at the noise floor, which is how far one model's mask moves
    between Chrome and WebKit. #1184 and "Revisit when" set 45 dB alone for
    this trial. The tract trial's floors for the two failing images were
    28.5 dB (product) and 20.9 dB (PNG), so with that arm both would pass.
    Using it for a change of model would be the maintainer's decision.
- **Latency.** AMD Ryzen 7 7800X3D, WSL2, headless Chromium (Playwright
  1.64). The fp32 and fp16 workers ran in one page on the same files, warm,
  median of 15 rounds, with the one that goes first alternating.

  | Image | fp32 ms | fp16 ms | Ratio |
  |---|---|---|---|
  | portrait | 2279 | 2399 | 1.05 |
  | group | 2439 | 2563 | 1.05 |
  | product | 2499 | 2506 | 1.00 |
  | animal | 2057 | 2174 | 1.06 |
  | PNG with alpha | 2097 | 2213 | 1.06 |
  | small | 2354 | 2478 | 1.05 |
  | large | 3580 | 3580 | 1.00 |
  | panorama | 9362 | 9486 | 1.01 |
  | all eight (sum of medians) | 26667 | 27398 | 1.03 |

  - **Cold start** with the model from a local server (portrait, median of
    7): 2760 ms against 2812 ms, 1.02×.
  - **Memory:** a fresh worker's wasm memory after one image was 204 to
    252 MiB on fp16 and 213 to 264 MiB on fp32, and 745 against 766 MiB on
    the panorama.
  - The latency bar here is against fp32 on tract, as #1184 states it. It
    is not the comparison with `main`'s ONNX Runtime of the 2026-12-07
    amendment.
- **Repeating it.** The corpus is `harness/corpus.tsv` of the tract trial,
  at the tag `archive/research/tract-bg-removal-trial`. Wikimedia has since
  renamed the file behind images 6 and 7 to
  `Praying woman in Evangel Pentecostal Church, Quebec City, Canada.jpg`;
  image 6 is its 330 px thumbnail, and both sha256 values still match.

