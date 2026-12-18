# Starting the WebAssembly download early

> **Status:** a measurement report, kept as history. The early-fetch script it decided on is current: `scripts/dioxus/wasm-early-fetch.js`, written into each page by the stamper and tested by `e2e/parity/wasm-downloads.spec.ts`. The React builds it compares against were removed after the cutover ([ADR-0041](../adr/0041-retire-the-react-app.md)); read its numbers as measured on those days.

The answer to [Safari downloads preloaded WebAssembly twice](https://github.com/boengai/csr-dev-tools/issues/35), measured 2026-11-27. It is the first go condition of [ADR-0031](../adr/0031-migrate-to-dioxus.md). The script is now `scripts/dioxus/wasm-early-fetch.js`, which the stamper (`scripts/dioxus/stamp-build.ts`, through `early-fetch.ts`) inlines in the home page and in every Tool page, and its test is `e2e/parity/wasm-downloads.spec.ts`. `docs/quality/gates.md` → "Head-stamped pages" says how both work today. This file keeps the measurements that chose the design.

## Answer

**Do not preload WebAssembly with `<link rel="preload" as="fetch">`. Start it with `fetch()` from a small inline script, first in the head, and hand that promise to the loader.**

- Every engine then downloads each module once. A Playwright test checks this in Chromium and WebKit on the three spike pages.
- It passed every budget against React, and the remedy's adoption rule against the preload-tag build, in a session that counts.
- It needs one `'sha256-…'` hash in the `script-src` of `_headers`. The same script as a file in `/assets` needs no CSP change, but it **fails** the FCP budget.

**Decided 2026-11-27: the hash is accepted.** The issue says the fix must not "loosen the CSP". The hash allows exactly one more script, with fixed bytes, and no `'unsafe-inline'`. The maintainer agreed this is not loosening; the only variant without a hash fails the budget.

**Still owed:** a check on a real iPhone. Safari on macOS and in the iOS Simulator are confirmed below. The budgets and the Playwright test ran in Playwright's WebKit build (Playwright 1.64).

## What WebKit does with a preload tag

The loader that `dx` writes calls `fetch(url)` for the main module and for each route module. Chromium answers that call from a matching preload. WebKit starts a second request.

No form of the tag changes that. On Hash Generator, with both responses held for 400 ms so that neither request could be answered from the other's cache entry, requests per module were:

| Tag | WebKit | Chromium |
|---|--:|--:|
| `as="fetch" type="application/wasm" crossorigin` (the spike's) | 2 | 1 |
| `as="fetch" crossorigin` | 2 | 1 |
| `as="fetch" type="application/wasm"` | 2 | 2 |
| `as="fetch"` | 2 | 2 |
| `as="fetch" crossorigin="use-credentials"` | 2 | 2 |
| the spike's, with `href` spelled as the loader spells it (`/./assets/…`) | 2 | 1 |
| `rel="prefetch"` | 1 | 2 |

WebKit made one request under `rel="prefetch"`. Whether that request started early was not checked. Chromium doubles it either way, so it is not a remedy.

## The remedy

Each tool page names its early modules in a `<meta>` and runs this script, both straight after `<meta charset>`:

```html
<meta name="wasm-early-fetch" content="/assets/<main>.wasm /assets/<route>.wasm">
<script>…</script>
```

```js
(() => {
  const meta = document.querySelector('meta[name="wasm-early-fetch"]')
  if (!meta) return
  const nativeFetch = window.fetch
  const key = (url) => new URL(url, location.href).href
  const started = new Map()
  for (const url of meta.content.split(' ')) {
    const response = nativeFetch(url)
    response.catch(() => {})
    started.set(key(url), response)
  }
  window.fetch = function (input, init) {
    const url = typeof input === 'string' && init === undefined ? key(input) : ''
    const response = started.get(url)
    if (!response) return nativeFetch.apply(this, arguments)
    started.delete(url)
    if (!started.size) window.fetch = nativeFetch
    return response.catch(() => nativeFetch(input))
  }
})()
```

This is `dioxus/js/wasm-early-fetch.js` as measured, at `f68cef16`. What matters in it:

- **It is the same request the loader would make**, a plain `fetch(url)`, so there is nothing for an engine to match or miss.
- **`window.fetch` is wrapped only until each early response has been handed over once.** The loader's URLs are hard-coded in `dx`'s output, so the hand-off is done at `fetch` and the loader is not patched. A later call for the same URL, a call with options, and a failed early request all go to the real `fetch`.
- **The URLs are in the `<meta>`, not in the script**, so the script is the same bytes on every page and one hash covers them all. The build computes the hash from the script and writes it into `_headers`. The CSP keeps no `'unsafe-inline'`, and nothing uses `document::eval`.
- **It sits above every stylesheet.** A script below a stylesheet waits for that stylesheet, and the head links one from Google Fonts.
- **What the spike did with the route module** is superseded by "Staged" below: the main module at once, and the rest once the main module has about a round trip left.

If the real port can pass the promise to the loader's init directly, it should, and drop the `fetch` wrapper. The requirement is one request, started before the loader's JavaScript arrives.

## Real Safari on macOS

Safari 27.2 on macOS, driven through `safaridriver` on 2026-11-27, against the same two local builds. Requests were counted at the server, which held each `.wasm` response for 400 ms. Every load used a fresh origin, so nothing came from an earlier load's cache.

| Build | Page | Main module | Route module |
|---|---|--:|--:|
| Preload tags | Hash Generator | 2 | 1 |
| Preload tags | Escaped JSON Stringifier | 2 | 1 |
| Preload tags | Image Converter | 2 | 1 (not preloaded) |
| Inline script | all three | 1 | 1 |

- **Safari downloads the preloaded main module twice**, as Playwright's WebKit does. Resource Timing shows a `link` and a `fetch` entry of 531,282 bytes each.
- **The preloaded route module reached the server once.** Its second entry is a `fetch` of 300 bytes: the preload had finished by the time the loader asked, so the HTTP cache answered. Playwright's WebKit, with both requests in flight together, downloaded it twice. So in Safari the route module's second download depends on timing, and the main module's does not.
- **With the inline script every module is requested once,** and all three pages render, so Safari accepts the script under its CSP hash.

This was an automated run, not the network panel, and one load per page.

## Safari in the iOS Simulator

Xcode 27.2, 2026-11-27, the same two builds and the same server-side count. Each page was opened with `simctl openurl` on a fresh origin. The Simulator runs iOS's WebKit on the Mac, not on a phone. Requests for the main module, then the route module:

| Build | Page | iOS 18.4 (iPhone 16), one load | iOS 27.0 (iPhone 18 Pro), four loads |
|---|---|--:|--:|
| Preload tags | Hash Generator | 2, 2 | 2, 1 in three loads; 1, 1 in one |
| Preload tags | Escaped JSON Stringifier | 2, 2 | 2, 1 in all four |
| Preload tags | Image Converter | 2, 1 (not preloaded) | 1, 1 in all four |
| Inline script | all three | 1, 1 | 1, 1 in all four |

- **iOS 18.4 downloads every preloaded module twice,** as Playwright's WebKit does.
- **iOS 27.0 downloads the preloaded main module twice on most loads, not all.** When the preload had finished before the loader asked, the cache answered instead. The preload tags are therefore unreliable there, not always doubled.
- **With the inline script every module is requested once on both versions,** on every load, and the pages render.

## The test

`dioxus/e2e/wasm-downloads.spec.ts`, in the `spike` (Chromium) and `spike-webkit` projects of `dioxus/playwright.config.ts`. It is `e2e/parity/wasm-downloads.spec.ts` now, in the `downloads` and `downloads-webkit` projects of `playwright.dioxus.config.ts`, and it runs over every ported Tool's page. On each of the three pages it holds every `.wasm` response and the loader's JavaScript for 400 ms, then asserts that:

- every module was requested exactly once, and
- the main module was requested before the loader arrived.

The second assertion is what stops a build with no early download from passing.

| Build | Chromium | WebKit |
|---|---|---|
| Preload tags (the spike's) | 3 of 3 pass | 3 of 3 fail: two requests per preloaded module |
| No early download | 3 of 3 fail: main module requested late | 3 of 3 fail, the same |
| Early fetch, inline script | 3 of 3 pass | 3 of 3 pass |
| Early fetch, script file | 3 of 3 pass | 3 of 3 pass |

The whole Dioxus Playwright run passes with the inline script, 17 of 17. The Dioxus CI workflow installs WebKit for it.

## Measured as a remedy

By the method in [budgets.md](budgets.md): mobile profile, no emoji, four builds alternating in one session, three runs of five rounds, so each number is the median of 15.

- **Builds:** React `4f82adf8`, the tip of `main`, and one `dx` output (Dioxus `7b865710`, the spike's adopted build) stamped three ways: preload tags, inline script, script file. The stamped pages are the only difference between the three.
- **Session:** 2026-11-27, 01:02 to 03:30, MacBook with an M3 Pro, AC power throughout, `caffeinate -dims`, no sleep or wake event, no failed measurement.
- **It counts.** Pooled mobile CPU index medians are within 0.6% between builds. React's run medians spread at most 0.6% on FCP, 0.4% on Ready and 0.6% on repeat Ready. On LCP they spread 5.4% and 0.3% on the first two pages and 14.0% on Image Converter, which is the one exception `budgets.md` allows: that LCP is checked against React's lowest run median, 4,198 ms.
- **Not measured:** the builds as shipped, with their emoji images. `budgets.md` asks for that in the same session, tracked only. The stamped head is the only thing that changed, and the spike's as-shipped runs stand for the rest.
- **Raw results:** [runs/issue-35/](runs/issue-35), with the pooled tables in [report.md](runs/issue-35/report.md).

### Inline script against React

| Page | FCP | LCP | Ready | Ready, repeat | TBT | CLS |
|---|--:|--:|--:|--:|--:|--:|
| Limit | +5% | +10% | +5% | +10% | +50 ms | 0.01 |
| Hash Generator | −5.4% | −39.3% | −45.2% | −33.2% | 0 ms | 0.000 |
| Escaped JSON Stringifier | −3.4% | −41.3% | −14.1% | −29.4% | +14 ms | 0.000 |
| Image Converter | −11.7% | +1.3% (lowest React run) | −11.4% | −31.4% | 0 ms | 0.000 |

Accessibility, best practices and SEO scores equal React's on every page. **Every budget passes.**

### Adoption rule: inline script against the preload tags

| Page | Ready (limit +1%) | First result (limit +3.6%) | FCP, for information |
|---|--:|--:|--:|
| Hash Generator | −0.2% | −0.1% | +1.3% |
| Escaped JSON Stringifier | +0.1% | +0.1% | +0.7% |
| Image Converter | −0.1% | 0.0% | −0.3% |

**The rule passes.** FCP is 20 to 34 ms later on two pages. The page's HTML is 0.3 kB larger compressed.

### The script file fails

The same script as `/assets/wasm-early-fetch-<hash>.js`, with the CSP untouched:

| Page | FCP against React (limit +5%) | Ready against the preload tags (limit +1%) |
|---|--:|--:|
| Hash Generator | +9.8% | +16.3% |
| Escaped JSON Stringifier | +11.6% | +10.5% |
| Image Converter | +3.6% | +11.2% |

On slow 4G the extra request costs about 440 ms before any module starts. It is not an option.

## Staged: the rest starts a round trip before the main module ends

Added 2026-12-10, from the cutover run ([cutover-run.md](cutover-run.md)). The script above started every module at once. On slow 4G that was the cause of two misses: Number Base Converter's small Tool module shared bandwidth with the 737 kB main module, so the main module, which draws the first paint, came later (FCP +12.7% over React); and the 125 kB CodeMirror bridge was asked for only after the Tool's module ran, a round trip after everything else (Escaped JSON Stringifier's Ready +12.3%, JSON Diff's +10.0%).

The committed script is `scripts/dioxus/wasm-early-fetch.js`; its `<meta>` is now:

```html
<meta name="wasm-early-fetch" content="/assets/<main>.wasm" data-size="737051" data-later="/assets/<route>.wasm /assets/bridge-codemirror-….js">
```

- **`content`** is what the byte check counts as the page's own bytes: the main module, and the Tool's own module only when it is at most 128 KiB (Number Base Converter's alone). The script starts only its first module at once; the rest of `content` waits for the release below, as `data-later` does.
- **`data-size`** is the main module's uncompressed size.
- **`data-later`** is started when the main module has about one round trip left: the Tool's module when it is over 128 KiB, and the CodeMirror bridge the Tool's module names. A `.wasm` starts as a `fetch` that the loader takes over, as before. A `.js` bridge starts as an injected `<link rel="modulepreload">`, which the app's `import()` reuses. (A `rel="preload"` for a `.wasm` is still never written: WebKit downloads it twice.)
- **The rule:** the script reads a clone of the main module's body and releases the rest when `(size − received) × (time per byte so far) ≤ the time to the headers`. Started later than that, the link idles for a round trip (Number Base Converter's Ready +19.7%); started with the main module, the bytes share its bandwidth.
- **The home page** fetches the main module at once and the dashboard's and six default widgets' modules after it. No bridge: with the page, it cost Ready about 500 ms. A `fetch` with `priority: 'low'` changed nothing in the harness.

Measured with the cutover harness (slow 4G, 4× CPU, medians of 5 interleaved rounds, load average 1.0 to 4.7):

"Before" is the build before the staging. For Number Base Converter that is the main module and the Tool's module started together; for the two CodeMirror pages it started the main module alone, so the staged build's gain there is the bridge, and the Tool's module, started a round trip earlier; for the home page it had no early fetch.

| Page | Metric | React | Before | Staged |
|---|---|--:|--:|--:|
| Number Base Converter | FCP | 3,038 | 3,411 (+12.3%) | 3,130 (+3.0%) |
| | Ready | 4,910 | 3,365 | 3,362 |
| | First result | 6,504 | 3,752 | 3,730 |
| Escaped JSON Stringifier | Ready | 5,059 | 5,691 (+12.5%) | 4,475 (−11.5%) |
| JSON Diff Checker | Ready | 4,996 | 5,553 (+11.2%) | 4,404 (−11.9%) |
| Home | FCP | 3,351 | 3,747 (+11.8%) | 3,179 (−5.1%) |
| | LCP | 5,403 | 8,340 (+54.4%) | 6,559 (+21.4%) |
| | Ready | 5,270 | 8,095 (+53.6%) | 6,318 (+19.9%) |

The home page's LCP and Ready stay over their budgets: the six widgets' modules are 237 kB of code each Tool module copies, and nothing in the early fetch removes bytes. [#994](https://github.com/boengai/csr-dev-tools/issues/994) holds the options. #994 then put the six widgets in one module (`HomeWidgetsEntry`), which the home page starts after the dashboard's and leaves out for a visitor with a saved layout; [cutover-run-2.md](cutover-run-2.md) has the home page within its budgets.

## What the port must keep

- The inline script and its `<meta>`, first in the head of every tool page and the home page, with its hash added to `script-src` by the build. The hash is computed from the script's bytes, so it changes whenever the script does; never add `'unsafe-inline'` instead.
- The two-engine download test, running in CI.
- No `<link rel="preload">` for a `.wasm` file.
