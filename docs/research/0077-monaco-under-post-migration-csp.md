# Research 0077: Can self-hosted Monaco run under the post-migration CSP?

- **Issue:** [#77](https://github.com/boengai/csr-dev-tools/issues/77). It blocks [#217](https://github.com/boengai/csr-dev-tools/issues/217) (`bridge(monaco)`) and [#218](https://github.com/boengai/csr-dev-tools/issues/218) (`port(typescript-playground)`).
- **Date:** 2026-11-29.
- **Inputs:**
  - [ADR-0033](https://github.com/boengai/csr-dev-tools/blob/develop/docs/adr/0033-engine-split-and-interop-boundary.md): Decision 3, Decision 6 and Consequences.
  - [ADR-0034 §11](https://github.com/boengai/csr-dev-tools/blob/develop/docs/adr/0034-ui-foundation-on-the-platform.md).
  - [`docs/quality/post-migration-csp.txt`](https://github.com/boengai/csr-dev-tools/blob/develop/docs/quality/post-migration-csp.txt).
  - [`docs/quality/gates.md` → CSP](https://github.com/boengai/csr-dev-tools/blob/develop/docs/quality/gates.md).
  - `e2e/typescript-playground.spec.ts`.
- **Evidence tags:**
  - **[test]** means it was seen in the scratch harness described under [Method](#method).
  - **[source]** means it was read in Monaco or VS Code source at a pinned commit, or in a spec.

## Question

Monaco injects `<style>` elements and has used `worker-src blob:`. What does the self-hosted Monaco bridge need from the post-migration CSP? Is that acceptable under ADR-0034 §11 and ADR-0033 Decision 6?

## Short answer

**Yes, and the post-migration CSP needs no change.** Self-hosted Monaco ran the playground's journey with zero CSP violations under `post-migration-csp.txt` exactly as written. That held on 0.55.1, 0.57.0 and 0.58.0 (the current `latest`) **[test]**:

- **on the page,** in Chromium and WebKit;
- **inside the workers,** in Chromium only. WebKit reports no violations from inside a worker at all, as the must-fail control showed (see [Method](#method)). The journey covered diagnostics, emit, completion, hover, the read-only output pane, the find widget and a theme switch.

That result holds only if the bridge meets two conditions:

1. **Create both workers through `MonacoEnvironment.getWorker`**, returning `new Worker(<same-origin asset URL>, { type: 'module' })`.
   - On 0.57 and later, `getWorkerUrl` wraps the URL in a `blob:` bootstrap worker. `worker-src 'self'` then blocks it [test][source].
   - With no `MonacoEnvironment` at all:
     - 0.57 also tries a `blob:` worker and is blocked;
     - 0.55.1 quietly runs the editor worker on the main thread [test].
2. **`style-src` keeps `'unsafe-inline'`.** Monaco needs it for both kinds of inline style:
   - `<style>` elements (`style-src-elem`), which carry the theme, the token colours and the codicon glyph rules;
   - `style="…"` attributes in markup written with `innerHTML` (`style-src-attr`), which position the view lines.

   Without it the editor still runs but cannot be used: there are no token colours, no theme background and no icons, and the lines are drawn on top of each other [test]. Monaco has no nonce hook [source]. A nonce would not cover the attributes anyway [source], and hashes cannot match styles that change at runtime.

ADR-0034 §11 already keeps `'unsafe-inline'` and names "possibly the engine bridges … Monaco injects `<style>` elements". This research confirms that entry; it adds no new exception.

ADR-0033 Decision 6 forbids `'unsafe-eval'`, jsdelivr and `script-src blob:`. Monaco needs none of them [test][source].

## Method

The harness is a throwaway project in the session scratchpad. It is not committed.

- **Builds:**
  - A Vite 8.3.4 production build of `monaco-editor` **0.55.1**, **0.57.0** and **0.58.0**, each with:
    - a TypeScript editor;
    - a read-only `javascript` output editor;
    - `ScriptTarget.ESNext`;
    - `globalAPI: true`;
    - Monaco's CSS as a linked stylesheet.
  - `editor.worker` and `ts.worker` are separate module-worker files. Their URLs reach `MonacoEnvironment` as runtime strings (`?worker&url`). This mirrors ADR-0033's `asset!()` shape.
  - `MonacoEnvironment` is set in a module imported before Monaco, because `editor.api.ts` reads `globalAPI` while the module evaluates ([vscode@86f5a62f `editor.api.ts` L53](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/editor/editor.api.ts#L53)).
  - A third build, 0.57.0 with the codicon font inlined as `data:`, also ran clean under variant A.
- **Server:** a small Node server sends the CSP header on **every** response, worker scripts included. That matters because a worker loaded from the network runs under its own response's policy. Only a local-scheme worker other than `blob:`, such as `data:`, takes a copy of its creator's policy ([HTML, initialize a worker global scope's policy container](https://html.spec.whatwg.org/multipage/browsers.html#initialize-worker-policy-container)).
- **CSP variants:**
  - **A:** `post-migration-csp.txt` verbatim, plus `report-uri`.
  - **B:** A without `'unsafe-inline'` in `style-src`.
  - **Worker modes:** each variant also ran with `getWorker` (the default), with `getWorkerUrl`, and with no worker hooks.
- **How violations were captured:**
  - a `securitypolicyviolation` listener on the page;
  - a listener inside each worker, which forwards events to the server and is loaded before Monaco's worker module;
  - `report-uri` reports;
  - console errors and page errors.
- **Controls, which must fail:**
  - `eval` on the page and inside a same-origin module worker;
  - a `<style>` element under variant B.

  **Chromium** reported all three, the worker `eval` through both the worker's own event and `report-uri`. **WebKit** blocked the worker `eval` but reported **nothing** from inside the worker, by either channel. So "zero worker violations" is **verified in Chromium only**. In WebKit only the page side is verified.
- **Browsers:** Playwright 1.64.0 (the repo's version), with Chromium revision 1248 and WebKit revision 2370. Firefox 1555 would not launch in this environment ("Could not find profile folder"), so it was not tested. ADR-0034 hit the same problem.
- **Journey checks:**
  - a diagnostic marker for `const n: number = "x"`;
  - emit through `getTypeScriptWorker().getEmitOutput`, which kept `const`/arrow syntax;
  - the completion list after `greet("a").`;
  - the hover text `const greet: (name: string) => string`;
  - `actions.find` opens the find widget;
  - `setTheme('vs-dark')`;
  - the computed token colours and line positions;
  - `document.fonts` status for codicon;
  - `page.workers()` and every network request.

### Results

| Run | Engine | Journey | Violations |
|---|---|---|---|
| A, 0.55.1, `getWorker` | Chromium, WebKit | all pass; 4 token colours (5 dark); codicon loaded | **0**: page, worker, `report-uri` in Chromium; page only in WebKit |
| A, 0.57.0, `getWorker` | Chromium, WebKit | all pass | **0**, same scope |
| A, 0.58.0, `getWorker` | Chromium, WebKit | all pass | **0**, same scope |
| A, 0.58.0, `getWorkerUrl` | Chromium | the language worker passes; the editor worker is blocked | `worker-src blob:` ×1 |
| B, 0.58.0 | Chromium | as for B on 0.55.1 / 0.57.0 below | `style-src-attr` 100, `style-src-elem` 7 |
| A, 0.57.0, `getWorker`, codicon as `data:` | Chromium | all pass | **0** |
| A, 0.55.1, `getWorkerUrl` | Chromium | all pass | **0** (0.55.1 calls `new Worker(url)` directly) |
| A, 0.57.0, `getWorkerUrl` | Chromium, WebKit | the language worker passes; the editor worker is blocked; 3 unhandled rejections | `worker-src blob:` ×1 |
| A, 0.55.1, no hooks | Chromium | all pass; the editor worker falls back to the main thread (console warning) | 0 |
| A, 0.57.0, no hooks | Chromium | as for `getWorkerUrl` | `worker-src blob:` ×1 |
| B, 0.55.1 / 0.57.0 | Chromium | markers, emit, completion and hover still work; no token colours; transparent theme background; codicon not loaded; lines overprinted (each view line at the same `top`; one earlier 0.57.0 run kept the line offsets but still lost colours and icons) | `style-src-attr` ≈100, `style-src-elem` 6–7 |
| B, 0.57.0 | WebKit | as for Chromium (codicon loaded) | `style-src-attr` 89, `style-src-elem` 7 |

- **Workers:** `page.workers()` under A showed `ew-*.js` once and `tw-*.js` twice, all same-origin. The second TS worker belongs to the `javascript` output pane, which is what ADR-0033 Decision 3 tells the bridge to avoid.
- **Network:** no request left the origin.

## Findings

### 1. `style-src`

- **Monaco creates `<style>` elements and fills them with `textContent`** [source]. `createStyleSheet` calls `document.createElement('style')` and appends it ([vscode@86f5a62f (0.55.1) `domStylesheets.ts` L50-L51](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/domStylesheets.ts#L50-L51); unchanged at [vscode@c132f72a (0.58.0) L42-L43](https://github.com/microsoft/vscode/blob/c132f72ae9f5ff80093e7d722c36f03755865b20/src/vs/base/browser/domStylesheets.ts#L42-L43)). `createCSSRule` inserts into that element's `sheet` ([L139](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/domStylesheets.ts#L139)). A CSP-blocked `<style>` has no `sheet` [test], so those rules are dropped as well.
- **The standalone theme service writes everything into these elements** [source]: the theme CSS, the token colour classes and the codicon glyph CSS. It writes them once globally and once per editor container ([vscode@6a598d4a (0.57.0) `standaloneThemeService.ts` L253-L257, L275-L298](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/standalone/browser/standaloneThemeService.ts#L253-L298)). This is why variant B loses the colours, the background and the icons [test].
- **View lines are written as HTML strings with `style="top:…"`** [source] ([vscode@6a598d4a `viewLine.ts` L189](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/browser/viewParts/viewLines/viewLine.ts#L189)). They are assigned through `innerHTML` ([`viewLayer.ts` L384, L521](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/browser/view/viewLayer.ts#L521)). Under `style-src-attr` these attributes are blocked, which explains the ≈100 `style-src-attr` violations and the overprinted lines [test].
- **There is no nonce support** [source]:
  - no `cspNonce` option;
  - no `<meta property="csp-nonce">` read;
  - `createStyleSheet` never sets `nonce`.

  The only `nonce` strings in the 0.55.1, 0.57.0 and 0.58.0 ESM builds are attribute allow-lists in the bundled DOMPurify and the HTML language service's attribute docs. This was checked with `grep -rE "cspNonce|csp-nonce|\.nonce\s*="` over each package's `esm/`.
- **A nonce could not cover attributes anyway** [source]. CSP3 §6.7.3.3 says: "Nonces only apply to inline script and inline style, not to attributes of either element" ([CSP3, WD 2026-10-27](https://www.w3.org/TR/2026/WD-CSP3-20261027/#match-element-to-source-list)). Style attributes can match only `'unsafe-hashes'` plus a hash of each exact value, and the `top:` values change with every scroll.
- **Styles set through the CSSOM need nothing** [source]. Monaco also sets many styles through `element.style`, for example `FastDomNode.setTop` assigns `domNode.style.top` (`fastDomNode.js` in the 0.57.0 ESM). The CSP never blocks CSSOM writes (ADR-0034's probe). Only its `<style>` elements and its HTML-string `style` attributes need the keyword.
- **What does not need `'unsafe-inline'`** [test]:
  - Monaco's static CSS, including `codicon.css`, which bundles into one linked stylesheet (`'self'`);
  - the codicon `.ttf`, served from `'self'` or inlined as `data:`. Both run clean, and `font-src` already allows both.

### 1a. How this sits with the Dioxus side

Per ADR-0034 §11, our own Rust code sets styles only through the CSSOM (`style.setProperty`, constructed stylesheets), so it never needs `'unsafe-inline'`. After this research, the keyword is held by two things:

- the user-content panes (the markup pane, and possibly the Typst preview);
- Monaco.

The ADR-0034 lint ("no `style: "…"` string attribute, and no `<style>` element, in our own code") covers Rust and bridge glue only, not library code inside a bridge. Monaco's injection does not breach it, and the lint cannot police it. That is consistent with §11's "Dropping `'unsafe-inline'` later is a decision about those, not about our own code."

### 2. `worker-src` and `blob:`

- **`'self'` never matches `blob:`** [source]. CSP3 §6.7.2.8 says: "If url's scheme is "blob", return "Does Not Match"" ([CSP3 §6.7.2.8](https://www.w3.org/TR/2026/WD-CSP3-20261027/#match-url-to-source-expression)). A `blob:` worker therefore needs `worker-src blob:`, which the post-migration CSP removed.
- **0.55.1** (vscode@86f5a62f, `webWorkerFactory.ts`) [source]:
  - `MonacoEnvironment.getWorker` is returned as is ([L42-L43](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/webWorkerFactory.ts#L42-L43)).
  - `getWorkerUrl` goes straight into `new Worker(url, {type:'module'})` ([L45-L47](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/webWorkerFactory.ts#L45-L47)).
  - Only the `esmModuleLocation` fallback builds a `blob:` bootstrap ([L51-L54, L61-L95](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/webWorkerFactory.ts#L51-L95)).
  - The standalone editor worker's `esmModuleLocation` is `undefined` ([`standaloneServices.ts` L1079](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/editor/standalone/browser/standaloneServices.ts#L1079)). With no hooks it throws, and the editor falls back to the main thread [test].
- **0.57.0 and 0.58.0** (identical files at vscode@6a598d4a and @c132f72a) [source]:
  - `StandaloneWebWorkerService._createWorker` uses `getWorker` when it returns a worker ([L12-L22](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/standalone/browser/services/standaloneWebWorkerService.ts#L12-L22)).
  - Otherwise it calls `super._createWorker`, which always passes the URL, `getWorkerUrl`'s included ([L31-L48](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/standalone/browser/services/standaloneWebWorkerService.ts#L31-L48)), through `getWorkerBootstrapUrl`. That builds a `Blob`, and `createBlobWorker` starts it ([`webWorkerServiceImpl.ts` L33-L38, L76-L80, L83-L122](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/platform/webWorker/browser/webWorkerServiceImpl.ts#L33-L122)).
  - So on 0.57 and later, **only `getWorker` avoids `blob:`** [source][test].
- **Language workers** take a separate path in monaco-editor's `workers.ts` [source]:
  - the order is `getWorker`, then `getWorkerUrl` passed to `new Worker(url)` directly, then the language's own `createWorker` ([v0.55.1 `src/common/workers.ts` L55-L88](https://github.com/microsoft/monaco-editor/blob/v0.55.1/src/common/workers.ts#L55-L88); [v0.57.0 `src/internal/common/workers.ts` L55-L88](https://github.com/microsoft/monaco-editor/blob/v0.57.0/src/internal/common/workers.ts#L55-L88));
  - TypeScript's fallback is `new Worker(new URL('./ts.worker', import.meta.url), {type:'module'})` ([v0.55.1 `workerManager.ts` L65](https://github.com/microsoft/monaco-editor/blob/v0.55.1/src/language/typescript/workerManager.ts#L65); [v0.57.0 L65](https://github.com/microsoft/monaco-editor/blob/v0.57.0/src/languages/features/typescript/workerManager.ts#L65)).

  None of these uses `blob:`, which is why the language worker survived the `getWorkerUrl` run on 0.57 [test]. When `getWorker` is set, the `new URL(…, import.meta.url)` fallback is dead code. ADR-0033 Decision 3 already strips it, and the bridge CI check forbids it.

### 3. `script-src`: eval and wasm

No `new Function`, `Function(`, indirect `eval(`, string `setTimeout` or `WebAssembly` was found in the 0.55.1, 0.57.0 or 0.58.0 ESM builds [source]:

- `lifecycle.js` matches only on the class name `FunctionDisposable`;
- `lib/lib.js` matches only on text in the bundled `.d.ts` strings;
- the 9 MB `typescriptServices.js` has no `new Function`, `Function("…")` or `eval(`.

Monaco ran with no `'unsafe-eval'` and used no wasm [test]. So `script-src 'self'` covers Monaco. The bundles and the module workers' static imports are all same-origin, and every worker gets the same header [test].

### 4. `connect-src` and `img-src`

- **Network:** the TypeScript worker carries its `lib.*.d.ts` inside `lib.js` and fetches nothing. No request left the origin, and no `connect-src` violation occurred [test].
- **Fetch sites:** `fetch`/`XMLHttpRequest` appear only in the JSON worker (schema download), the CSS language service, `network.js` and inline completions [source]. The playground uses none of them.
- **Images:** Monaco's CSS uses `data:image/png` and `data:image/svg+xml` backgrounds [source], and `img-src` already allows `data:`.

### 5. Trusted Types

The post-migration CSP has no `trusted-types` or `require-trusted-types-for` directive, so nothing is needed today. For a later decision [source]:

- **Policies Monaco creates,** the same list in each of the 0.55.1, 0.57.0 and 0.58.0 ESM builds:
  - `defaultWorkerFactory`;
  - `diffEditorWidget`;
  - `diffReview`;
  - `domLineBreaksComputer`;
  - `editorGhostText`;
  - `editorViewLayer`;
  - `richScreenReaderContent`;
  - `standaloneColorizer`;
  - `stickyScrollViewLayer`;
  - `tokenizeToString`;
  - the bundled DOMPurify's `dompurify` (with an optional `#suffix`).
- **Host hook:** `MonacoEnvironment.createTrustedTypesPolicy` takes over policy creation ([vscode@c132f72a `trustedTypes.ts` L11-L20](https://github.com/microsoft/vscode/blob/c132f72ae9f5ff80093e7d722c36f03755865b20/src/vs/base/browser/trustedTypes.ts#L11-L20)).
- **Overlap:** the app's own DOMPurify also creates `dompurify`, so a future `trusted-types` line would need `'allow-duplicates'` or the hook.

### 6. The TypeScript worker

`ts.worker` needs nothing beyond the editor worker's needs [test][source]:

- a same-origin module script, so `worker-src 'self'`;
- same-origin imports, so `script-src 'self'`;
- no eval;
- no network.

The bridge should not start a second `ts.worker` for the output pane, as ADR-0033 Decision 3 already says. This is about bytes and CPU, not the CSP.

### 7. The CSP gate's blind spot in workers

`gates.md` says a violation inside a worker "fires on the worker, and it does not see that". That is a real gap for this bridge, because TypeScript runs in `ts.worker`.

- **Chromium:** a worker-side `securitypolicyviolation` listener and `report-uri` both caught a must-fail `eval` [test].
- **WebKit:** neither caught it [test].

Today's Monaco clean result in workers is therefore a Chromium result. The gate would not notice a regression in workers unless it adds a worker-side channel, such as a `report-uri`/`report-to` endpoint in `serve-dioxus.mjs` that the fixture checks. That is a gates decision for its owner; it is not made here.

### 8. Notes on `e2e/typescript-playground.spec.ts`

The CSP does not affect this spec, given `globalAPI: true`. Notes for the #218 rework:

- **`setTsEditorContent` reads `window.monaco`.** `globalAPI` puts it there ([vscode@6a598d4a `editor.api.ts` L53](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/editor.api.ts#L53)). The comment "makes Monaco available as window.monaco after CDN load" goes stale.
- **The `if (m)` guard still hides a missing global.** If Monaco fails to load, for example because of a CSP block, the helper silently does nothing. The Dioxus CSP fixture would catch a page-level block, but not one inside a worker (Finding 7).
- **Selectors:** `.monaco-editor` and `.view-lines` stay, because Monaco stays (`docs/ux/parity.md`).

### 9. Versions: what "pinned" means here

| Source | Version |
|---|---|
| React app at runtime | **0.55.1** from jsdelivr. `@monaco-editor/loader` 1.7.0's default `paths.vs` ([loader@49397b07 `src/config/index.js` L3](https://github.com/suren-atoyan/monaco-loader/blob/49397b07c84a764a239012e784fae9372af8949a/src/config/index.js#L3)) injects an unhashed `<script>` ([`src/loader/index.js` L87](https://github.com/suren-atoyan/monaco-loader/blob/49397b07c84a764a239012e784fae9372af8949a/src/loader/index.js#L87)). |
| Lockfile (`main` and `develop`) | **0.57.0**, only as the peer of `@monaco-editor/react` 4.7.0 (types; not loaded at runtime) |
| ADR-0033 Decision 3 | prefers the **0.55.1** ESM build, with **0.57.x** as the fallback |
| npm `latest` today | **0.58.0**. Run in the harness with the same results as 0.57.0. Its two worker-service files are byte-identical to 0.57.0's (vscode source), and so is its published `domStylesheets.js`. |

The CSP answer is the same for all three.

## CSP delta table

| Directive | Post-migration value | Monaco needs | Change? |
|---|---|---|---|
| `default-src` | `'self'` | — | No |
| `script-src` | `'self' 'wasm-unsafe-eval' https://static.cloudflareinsights.com` (+ early-fetch hash) | `'self'` (bundle and module-worker imports). No `'unsafe-eval'`, no `blob:`, no jsdelivr. | **No** |
| `style-src` | `'self' 'unsafe-inline' https://fonts.googleapis.com` | `'self'` for the linked CSS. **`'unsafe-inline'`** for `<style>` (theme, tokens, codicon glyphs) **and** `style="…"` attributes (view lines). A nonce or hash is not possible. | **No** (keeps `'unsafe-inline'`, as ADR-0034 §11 already decided) |
| `font-src` | `'self' data: https://fonts.gstatic.com` | the codicon font from `'self'` or `data:` | No |
| `img-src` | `'self' data: blob: https:` | `data:` (CSS backgrounds) | No |
| `connect-src` | `'self' data: …huggingface… cloudflareinsights` | nothing (the TS libs are bundled) | No |
| `worker-src` | `'self'` | `'self'`, **only if** both workers come from `MonacoEnvironment.getWorker` with same-origin URLs. `getWorkerUrl` (≥0.57) or no hook (0.57) needs `blob:`. | **No**, with the bridge condition |
| `trusted-types` / `require-trusted-types-for` | absent | — (policy names listed in Finding 5 if ever added) | No |
| `object-src`, `base-uri`, `form-action`, `frame-ancestors` | unchanged | — | No |

## Options

1. **Keep the CSP and give the bridge two conditions (recommended).** The conditions are `getWorker` only, and `'unsafe-inline'` stays.
   - **For:** zero violations, tested. No new exception. It matches ADR-0033 Decision 3 ("module workers with `asset!()` URLs, and no `blob:`") and ADR-0034 §11.
   - **Against:** Monaco becomes a confirmed second reason, after the markup pane, why `'unsafe-inline'` cannot be dropped.
2. **Add `worker-src blob:` back and use `getWorkerUrl` or the defaults.**
   - **For:** simpler wiring.
   - **Against:** it reopens a source the post-migration CSP deliberately removed, and buys nothing, because `getWorker` works on every version.
   - Rejected.
3. **Drop `'unsafe-inline'` and patch Monaco to use a nonce.**
   - **For:** a stricter `style-src-elem`.
   - **Against:**
     - It means a fork of VS Code's `createStyleSheet` and its clones.
     - It does not fix `style-src-attr`: the view lines would need a rewrite to the CSSOM, deep in the renderer.
     - Mermaid and SVG Viewer content still need `'unsafe-inline'` (ADR-0034 §11).
   - Not viable.
4. **Hashes or `'unsafe-hashes'`.**
   - **Against:** the theme CSS changes with the theme, and the `top:` attribute values change on every scroll. Hashes cannot list values like that.
   - Not viable.
5. **Run Monaco in a sandboxed `<iframe>` with its own looser policy,** so the app's `style-src` could drop `'unsafe-inline'` once the markup pane does the same.
   - **For:** it isolates the exception.
   - **Against:**
     - It breaks the DOM contract the e2e spec relies on (`.monaco-editor`, `window.monaco`).
     - It adds a messaging layer.
     - The markup pane would still need it.
   - Revisit only if ADR-0034's "drop `'unsafe-inline'`" decision is ever taken.

## Recommendation

Take **Option 1**. Record it as an amendment to ADR-0033. Its only CSP-facing changes are the bridge conditions. The ADR-0034 §11 line goes from "possibly" to "confirmed" for Monaco.

**On the version:** ADR-0033 Decision 3 prefers 0.55.1 "if it passes the CSP check in 6". It passes, so the condition is met and 0.55.1 stays the choice. 0.57.x and 0.58.0 pass too, so the fallback is not needed for CSP reasons.

**Draft amendment text** (for the owner to place; no ADR was edited):

> **Amendment, 2026-11-29: Monaco under the post-migration CSP (#77).**
>
> Self-hosted Monaco 0.55.1, 0.57.0 and 0.58.0 ran the playground journey with zero violations under `post-migration-csp.txt` unchanged: on the page in Chromium and WebKit, and inside the workers in Chromium (WebKit does not report violations inside workers). See `docs/research/0077-monaco-under-post-migration-csp.md`.
>
> 0.55.1 therefore meets Decision 3's condition ("if it passes the CSP check in 6") and stays the preferred version.
>
> The Monaco bridge must:
>
> - create `editor.worker` and `ts.worker` only through `MonacoEnvironment.getWorker`, returning `new Worker(url, { type: 'module' })` with `asset!()` URLs. It must never use `getWorkerUrl`, because from 0.57.0 that wraps the URL in a `blob:` worker. 0.56 was not checked. It must never leave the hook unset.
> - set `MonacoEnvironment` before the Monaco module evaluates.
>
> `style-src 'unsafe-inline'` is required by Monaco, both for `<style>` and for `style` attributes. Monaco has no nonce hook, and a nonce cannot cover attributes, so ADR-0034 §11's "possibly the engine bridges" is confirmed for Monaco.
>
> The CSP gate does not see violations inside workers (WebKit reports none at all). The Monaco journey's clean result in workers is a Chromium result.

**Proposed issue updates** (for the owner; no issue was edited):

- **#217 `bridge(monaco)`.** Add to Notes:
  - workers via `getWorker` only, as above;
  - `MonacoEnvironment` is set before Monaco is imported;
  - `globalAPI: true`;
  - the output pane must not start a second `ts.worker`;
  - the CSS is linked, and the codicon is `'self'` or `data:`;
  - no CSP change is needed.

  Optionally, add a bridge test that loads both workers under the post-migration CSP and fails on a worker-side `securitypolicyviolation`, as the scratch harness did. That covers the gap in Finding 7, at least in Chromium.
- **#218 `port(typescript-playground)`.** Note that #77 found no CSP change. The spec's `window.monaco` comment goes stale, and its `if (m)` guard should fail loudly (handed on from #24).
- **Map item "Cutover", from ADR-0033 Consequences:** "Once Monaco is self-hosted" holds as written. Remove the jsdelivr entries from `script-src`, `style-src` and `font-src`, and remove `worker-src blob:`. Keep `style-src 'unsafe-inline'`.

## Open questions

1. **Firefox was not tested,** because its Playwright build would not launch here. Firefox's worker CSP handling is the remaining unknown.
2. **Should the CSP gate grow a worker-side channel** (Finding 7), and does WebKit ever report violations inside workers? That is a gates/#25 decision.
3. **A future `trusted-types` directive** would need the policy list in Finding 5 and a plan for the duplicate `dompurify` policy name.
4. **The harness was a Vite app build with code splitting,** not the single-file library bridge served by `dx` and `serve-dioxus.mjs`. A single file does not change the directives involved, which are all `'self'`, but the bridge PR's own CSP run is the real proof.
5. **The request listing covered load and emit only.** Completion, hover, the find widget and the theme switch were checked for violations, not for network requests. No `connect-src` violation occurred during them.

## Sources

**Specs**

- W3C, *Content Security Policy Level 3*, Working Draft 2026-10-27:
  - [§6.7.2.8 "Does url match expression…"](https://www.w3.org/TR/2026/WD-CSP3-20261027/#match-url-to-source-expression) (`'self'` never matches `blob:`);
  - [§6.7.3.3, the nonce note](https://www.w3.org/TR/2026/WD-CSP3-20261027/#match-element-to-source-list);
  - [§6.1.15 `style-src-attr`](https://www.w3.org/TR/2026/WD-CSP3-20261027/#directive-style-src-attr);
  - [§6.2.2 `worker-src`](https://www.w3.org/TR/2026/WD-CSP3-20261027/#directive-worker-src).
- WHATWG HTML, [initialize a worker global scope's policy container](https://html.spec.whatwg.org/multipage/browsers.html#initialize-worker-policy-container).
- MDN, [`style-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/style-src) and [`worker-src`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/worker-src).

**Monaco and VS Code source**

- **Commit map:** monaco-editor 0.55.1 maps to vscode `86f5a62f`, 0.57.0 to `6a598d4a` and 0.58.0 to `c132f72a`. These are the `vscodeCommitId` values in each npm package's `package.json`, confirmed to resolve on GitHub.
- **vscode:**
  - `src/vs/base/browser/domStylesheets.ts` ([@86f5a62f](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/domStylesheets.ts), [@c132f72a](https://github.com/microsoft/vscode/blob/c132f72ae9f5ff80093e7d722c36f03755865b20/src/vs/base/browser/domStylesheets.ts));
  - [`webWorkerFactory.ts` @86f5a62f](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/base/browser/webWorkerFactory.ts);
  - [`standaloneServices.ts` @86f5a62f](https://github.com/microsoft/vscode/blob/86f5a62f058e3905f74a9fa65d04b2f3b533408e/src/vs/editor/standalone/browser/standaloneServices.ts#L1079);
  - [`standaloneWebWorkerService.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/standalone/browser/services/standaloneWebWorkerService.ts);
  - [`webWorkerServiceImpl.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/platform/webWorker/browser/webWorkerServiceImpl.ts);
  - [`standaloneThemeService.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/standalone/browser/standaloneThemeService.ts);
  - [`viewLine.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/browser/viewParts/viewLines/viewLine.ts#L189);
  - [`viewLayer.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/browser/view/viewLayer.ts);
  - [`trustedTypes.ts` @c132f72a](https://github.com/microsoft/vscode/blob/c132f72ae9f5ff80093e7d722c36f03755865b20/src/vs/base/browser/trustedTypes.ts);
  - [`editor.api.ts` @6a598d4a](https://github.com/microsoft/vscode/blob/6a598d4a13031703d483d103c1d934a36ad27971/src/vs/editor/editor.api.ts#L53).
- **microsoft/monaco-editor:**
  - [v0.55.1 `src/common/workers.ts`](https://github.com/microsoft/monaco-editor/blob/v0.55.1/src/common/workers.ts);
  - [v0.55.1 `src/language/typescript/workerManager.ts`](https://github.com/microsoft/monaco-editor/blob/v0.55.1/src/language/typescript/workerManager.ts);
  - [v0.57.0 `src/internal/common/workers.ts`](https://github.com/microsoft/monaco-editor/blob/v0.57.0/src/internal/common/workers.ts);
  - [v0.57.0 `src/languages/features/typescript/workerManager.ts`](https://github.com/microsoft/monaco-editor/blob/v0.57.0/src/languages/features/typescript/workerManager.ts).
- **Published packages:** the npm `monaco-editor` 0.55.1, 0.57.0 and 0.58.0 ESM builds, used for the nonce, eval, fetch and Trusted Types greps.
- **suren-atoyan/monaco-loader** 1.7.0 (`gitHead` `49397b07`): [`src/config/index.js`](https://github.com/suren-atoyan/monaco-loader/blob/49397b07c84a764a239012e784fae9372af8949a/src/config/index.js) and [`src/loader/index.js`](https://github.com/suren-atoyan/monaco-loader/blob/49397b07c84a764a239012e784fae9372af8949a/src/loader/index.js#L87).

**Repo**

- `origin/develop`:
  - `docs/adr/0033-engine-split-and-interop-boundary.md`;
  - `docs/adr/0034-ui-foundation-on-the-platform.md`;
  - `docs/quality/post-migration-csp.txt`;
  - `docs/quality/gates.md`;
  - `docs/ux/parity.md`.
- `main`: `public/_headers` and `e2e/typescript-playground.spec.ts`.
