# A prerendered static shell on one Tool page

What it does to the first load of JSON Formatter to put the shell Dioxus renders first into the HTML as static markup, so that the page paints when its stylesheet lands and not when `app_bg.wasm` has downloaded. A prototype on one page, measured on 2026-12-23 against `origin/main` at `a294326b`, 19:42 to 20:13 (+07), in one session on one machine.

**Not shipped.** No code under `crates/`, `scripts/site/` or `e2e/` changes; the markup was captured and injected into a copy of `dist`. The scripts and raw runs are in [runs/prerendered-shell/](runs/prerendered-shell/). The method is [README.md](README.md)'s and [first-load-timing.md](first-load-timing.md)'s: the same throttle, the same `trace-load.mjs`, the same harness.

## Answer

**The hypothesis held for first paint and not for Ready.** FCP moved from 2,824 to 1,480 ms (-1,344 ms, -47.6%), 43 ms after the site's stylesheet lands (1,437 ms). Ready, LCP and First result did not move earlier: they are 58 to 64 ms later (+1.3% to +1.4%). The hand-over to Dioxus is clean.

- **First paint.** `trace-load.mjs`, 10 loads each: FCP 2,824 (2,816-2,844) before, 1,480 (1,472-1,488) after. The harness's Lighthouse run, 10 loads each: 2,877 (2,849-2,901) before, 1,509 (1,496-1,524) after (-1,369 ms, -47.6%). Desktop: 621 to 452 ms (-27.2%). The floor is the stylesheet: the HTML arrives at 594 ms and the page cannot paint before the CSS, which shares the line with `app.js` and the main module and is in at 1,437 ms.
- **What is painted at 1.5 s is only the header.** The loading state Dioxus renders first holds the header (menu, back to home, Search, GitHub, Settings) and the loading emoji, and no title: the Tool's heading and description come with the Tool's own module, at about 4.1 s in both builds. So the shell is a signal that the page is alive, and its buttons do nothing for 1.4 s (until the hand-over at 2,858 ms). Speed Index did not improve (3,419 to 3,495), because the header is a small part of what the final frame shows.
- **Ready is slightly later, and the markup's own weight is not the reason.** Ready 4,435 (4,427-4,451) before, 4,499 (4,366-4,540) after in the trace runs; 4,439 to 4,497 in the harness. The static text paints at 1.48 s, and Chrome then requests the Space Mono file (16.5 kB, `fonts.gstatic.com`) at once, in front of the main module. In the empty-`#root` page that request goes out only after Dioxus renders, at 2.8 s. The 16.5 kB is 88 ms on this profile's line and the 1.8 kB of extra HTML 9 ms: +97 ms, which is how much later the main module's last byte is in half of the loads (+95 ms; in the other half, +48 ms, because the icon requests then come later and part of their 7.2 kB is not on the line before the module ends). See "The main module arrives later".
- **Hand-over.** `dioxus-web` 0.7.10 does not clear `#root`: it appends after what is there. With the markup in a `display: contents` wrapper and one CSS rule that hides the wrapper once it has a later sibling, no frame shows both, nothing moves (CLS 0 in all 20 Lighthouse loads of each build and no layout-shift entry in 5 screencast loads of each), and the screenshots of the static markup, of Dioxus's own first render and of the shell build after the hand-over are identical pixel for pixel, at 412x823 and at 1280x800.
- **What it costs.** HTML 2,883 to 4,643 B as sent (+1,760 B, +61%) on every page that has it, in a `page:` row each. The static `<img>` of the loading emoji must not be left as it is: with the saucer's 622 kB request in the HTML, Ready moves from 4,443 to 5,937 ms (+1,494 ms) because the emoji takes the line from the main module.

## Setup

- `origin/main` at `a294326b`, `pnpm build` under `flock /tmp/claude-1000/heavy-build.lock`, with `CARGO_TARGET_DIR` set to a copy of another worktree's `wasm-release` and `wasm32-unknown-unknown` folders (the build took 6.5 minutes; the output is the same code, with another path in the WebAssembly's strings). `dist` was copied to `base-dist`.
- Machine: AMD Ryzen 7 7800X3D, Chromium 156.0.8078.4 (Playwright's), Lighthouse 13.6.0 (the harness's), Node 24.5.0, shared with the user's ComfyUI (not touched). `free -m` showed 14 GB available and a one-minute load average of 1.2 or less before each step; [clock-first.txt](runs/prerendered-shell/clock-first.txt), `clock-start.txt` and `clock-end.txt` show rate 1.00000 and no drift before, during and after.
- The runs were interleaved as in [first-load-timing.md](first-load-timing.md): base, shell, base, shell for `trace-load.mjs` (two runs of 5 loads per build), then the same order for `e2e/perf/measure.ts` (two runs of 5 rounds per build), each step under the lock ([drive-measure.sh](runs/prerendered-shell/drive-measure.sh), progress in `progress.txt`).
- The harness does not list JSON Formatter. A scratch entry (`json-formatter`, Ready the editor `[data-slot="tool-surface"] .cm-content`, no interaction) was added to `e2e/perf/pages.ts` for the run and is not committed: [harness-json-formatter-page.patch](runs/prerendered-shell/harness-json-formatter-page.patch). The "First result" of this page is therefore the editor again, and is read as a second Ready.

## What `dioxus-web` does at launch

`crates/app/src/main.rs` launches with `dioxus::web::Config::new().rootname("root")` and no hydration. In `dioxus-web` 0.7.10:

- `WebsysDom::new` (`src/dom.rs:58-66`) takes `document.get_element_by_id("root")`; with no such element it logs an error and mounts to a detached `body`.
- The interpreter's `initialize(root)` (`dioxus-interpreter-js` 0.7.10, `src/ts/core.ts:36-48`) sets `nodes = [root]` and `stack = [root]` and writes `data-dioxus-id="0"` on the root. It reads nothing of what is inside.
- Without hydration, `launch` calls `virtual_dom.rebuild(&mut websys_dom)` and flushes the edits (`src/lib.rs:164-166`). The edits end in `appendChildren(0, n)`, which is `root.appendChild(el)` for each new top-level node (`core.ts:177-182`). Nothing in the crate calls `replaceChildren`, `textContent =`, `innerHTML =` or `removeChild` on the root.
- Hydration is the branch `if should_hydrate` (`lib.rs:75`, `web_config.hydrate || cfg!(feature = "hydrate")`). It needs the `hydrate` feature and the server's `data-node-hydration` attributes; with the config flag and no feature it panics ("Hydration is not enabled", `lib.rs:161`). This app has neither.

So **existing children of `#root` are kept, and Dioxus's nodes are added after them**. A static shell in `#root` is therefore followed by a second shell, and has to be hidden or removed by something else. Also: `data-dioxus-id` is the interpreter's, and the static markup must not carry one.

## Capture and injection

Everything is in `docs/perf/runs/prerendered-shell/`.

1. [capture-shell.mjs](runs/prerendered-shell/capture-shell.mjs) loads `/tools/json-formatter/` from `base-dist` (served by the harness's `pages-server.ts`, the production headers) at 412x823 under slow 4G, and takes `#root`'s `innerHTML` from a `MutationObserver` callback that sees the first child of `#root`: a microtask after Dioxus's edit batch, before the Tool's module (which arrives 1.2 s later) has put anything in the Tool surface (`.cm-content` is absent, checked). It is the shell plus the loading state: [captured-shell.html](runs/prerendered-shell/captured-shell.html), 5,237 characters. The same capture at 1280x800 is byte-identical: the shell is responsive by CSS only, so one fragment serves every viewport.
2. [inject-shell.mjs](runs/prerendered-shell/inject-shell.mjs) cleans it ([shell-markup.html](runs/prerendered-shell/shell-markup.html), 4,851 characters) and writes it into `shell-dist/tools/json-formatter/index.html` in place of `<div id="root"></div>`, with a `<style>` before `</head>`:
   - the comments (`<!--placeholder-->`, Dioxus's marker for an empty node) and every `data-dioxus-id` go;
   - `id="app-shell"` goes, so that the id is not in the document twice;
   - the loading emoji (`<picture>` with a `<source>` and an `<img>` of `fonts.gstatic.com`, 622 kB) becomes `<picture class="shrink-0"><img alt="" width="200" height="200" src="data:image/gif;base64,…">`: the same 200 by 200 box, no request. `img-src` allows `data:`. Dioxus's own `<img>` asks for the emoji when it renders, as before. `--keep-image` leaves it as captured, for the variant below;
   - the script checks that nothing is left that the production CSP refuses: no `<script>`, no inline handler (`on…=`), no `style=""`, no frame or object. It found none: the shell is `class` attributes and inline `<svg>`, which `style-src 'unsafe-inline'` and `img-src` never see.
3. The HTML is `shell-dist`'s only change: 8,034 to 13,030 B raw, 2,883 to 4,643 B brotli 4 (the harness server's setting, and Pages').

The buttons in the markup have no handlers, and the one link (`/`) is a plain link: a click before the hand-over does nothing, or loads the page afresh.

## The hand-over

Dioxus appends after the static markup, so the smallest change that is clean is on the side of the static markup, and it needs no script:

```html
<style>#root>[data-static-shell]{display:contents}#root>[data-static-shell]:not(:last-child){display:none}</style>
…
<div id="root"><div data-static-shell>…the markup…</div></div>
```

- `display: contents` gives the wrapper no box, so the markup's children lay out in `#root` exactly as Dioxus's do (its `header`, `main` and the toast region are `#root`'s children in both builds).
- `:not(:last-child)` is false while the wrapper is alone and true from the moment Dioxus has appended its first node. Dioxus's edits are applied in one task, so the style recalculation of the next frame sees both changes at once: no frame holds two shells. The `<style>` is inline, which `style-src 'unsafe-inline'` (ADR-0034) already allows: **no change to the CSP, `_headers` or a hash.**
- The wrapper stays in the DOM, hidden: after the hand-over `document.querySelectorAll('header')` finds two elements, one with `display: none`. A Playwright locator that is strict about `header` or `main` without a role would see two; role queries skip a hidden element. A real implementation should remove it ("What a real implementation needs").

The alternative the brief named, a removal from the early-fetch script, was not built: it needs a second inline script, that is a second hash for the stamper to write into `_headers` and for `serve-site.mjs` to accept (it takes the committed early-fetch script's hash and refuses any other `_headers` CSP). A scratch CSP copy would have been the way to test it here.

### Pixel for pixel

[pixel-compare.mjs](runs/prerendered-shell/pixel-compare.mjs), result in [pixel-compare.json](runs/prerendered-shell/pixel-compare.json). Three screenshots of the loading page at each of two viewports (412x823 at 1.75x, 1280x800 at 1x), compared channel by channel in a Chromium canvas:

- **A**: `base-dist`, Dioxus running, the Tool's module and the CodeMirror bridge held back so that the page stays in the loading state;
- **B**: `shell-dist` with `app.js` and the main module refused: only the static markup is on screen;
- **C**: `shell-dist` with Dioxus running, the same module held back: after the hand-over.

| Viewport | Pixels | A against B (static markup against Dioxus's first render) | A against C (base against the shell build after the hand-over) |
| --- | --: | --: | --: |
| 412x823 at 1.75x | 1,038,240 | 0 differ | 0 differ |
| 1280x800 | 1,024,000 | 0 differ | 0 differ |

Google Fonts was refused in all three, so that every run uses the same fallback face, and the emoji request was answered with a transparent GIF. With Space Mono loaded the text is drawn in it in both builds, a second or two after the first paint; that swap was not compared pixel by pixel. `facts` in the JSON: one visible `header` and `main` in each state, no duplicate id, no horizontal scroll.

## Timing

### `trace-load.mjs`

JSON Formatter, mobile profile (slow 4G, 4x CPU, throttle applied in the browser), `--ready '[data-slot="tool-surface"] .cm-content'`, 10 loads of each build (two runs of 5, interleaved). Median with the lowest and highest load in brackets. [trace.md](runs/prerendered-shell/trace.md) is the output of [summarize-trace.mjs](runs/prerendered-shell/summarize-trace.mjs).

| ms since navigation start | base | shell | change in the median |
| --- | --: | --: | --: |
| HTML received | 586 (584-590) | 594 (594-598) | +8 (+1.4%) |
| Google Fonts stylesheet received | 1,288 (1,263-1,492) | 1,278 (1,262-1,318) | -11 |
| `app.js` received | 1,420 (1,413-1,425) | 1,421 (1,420-1,421) | +1 |
| Own stylesheet received | 1,437 (1,427-1,441) | 1,437 (1,436-1,437) | 0 |
| **FCP** | 2,824 (2,816-2,844) | **1,480 (1,472-1,488)** | **-1,344 (-47.6%)** |
| `app_bg.wasm` last byte | 2,732 (2,729-2,736) | 2,827 (2,780-2,828) | +95 (+3.5%) |
| JSON Formatter module `.wasm` last byte | 3,931 (3,916-3,940) | 3,996 (3,861-4,003) | +64 |
| CodeMirror bridge received | 4,377 (4,369-4,385) | 4,445 (4,306-4,473) | +68 |
| **Ready** | 4,435 (4,427-4,451) | 4,499 (4,366-4,540) | +64 (+1.4%) |
| **LCP** (the last candidate) | 4,456 (4,448-4,472) | 4,520 (4,388-4,560) | +64 (+1.4%) |
| Ready minus FCP | 1,609 (1,595-1,631) | 3,026 (2,890-3,060) | +1,416 |

The shell's `app_bg.wasm` last byte is one of two values, about 2,780 and 2,827 ms (five loads each); the base's is always 2,729 to 2,736. "The main module arrives later" says why.

### The harness (Lighthouse and usable)

`e2e/perf/measure.ts --pages json-formatter --runs 5`, two runs per build in the order base, shell, base, shell, so 10 rounds each. Mobile unless it says desktop. [compare.md](runs/prerendered-shell/compare.md) has the tables as printed; the CPU index of the two builds is 3,291 and 3,386 on mobile (3% apart) and 3,367 and 3,364 on desktop.

| | base | shell | change in the median |
| --- | --: | --: | --: |
| FCP | 2,877 (2,849-2,901) | 1,509 (1,496-1,524) | -1,369 (-47.6%) |
| LCP | 4,523 (4,495-4,578) | 4,578 (4,552-4,598) | +55 (+1.2%) |
| Ready | 4,439 (4,398-4,463) | 4,497 (4,427-4,522) | +58 (+1.3%) |
| First result (the editor again) | 4,456 (4,415-4,479) | 4,515 (4,444-4,539) | +59 (+1.3%) |
| Ready, repeat load | 853 (836-878) | 867 (846-884) | +14 (+1.6%) |
| Speed Index | 3,419 (3,394-3,522) | 3,495 (3,476-3,516) | +76 (+2.2%) |
| Total blocking time | 52 (39-62) | 89 (76-105) | +37 |
| **CLS** | 0 (all 10) | 0 (all 10) | 0 |
| FCP, desktop | 621 (605-636) | 452 (430-759) | -169 (-27.2%) |
| LCP, desktop | 891 (856-907) | 870 (852-889) | -21 (-2.4%) |
| **CLS**, desktop | 0 (all 10) | 0 (all 10) | 0 |

- **Speed Index** is later by 76 ms: the first paint is a header on a dark page, a few percent of the final frame, and the Tool lands as late as before.
- **Total blocking time** is counted from FCP, which is 1.3 s earlier in the shell build, so more of the load falls inside its window. That is the likely reason it is higher (52 to 89 ms); which tasks were counted was not checked. The traced loads (`--mode trace`, 6 of each build, `tracemode-*.json`) show 10 ms more main-thread time before the module's end in the shell build (198 to 208 ms: the extra style, layout and paint of the shell, and 2 ms of HTML parsing), and 122 ms of main-thread time before its FCP against 293 ms in the base.
- The LCP element is the CodeMirror placeholder in both builds. The static shell's first LCP candidate (the "Search" text, 644 bytes at 1,484 ms) is replaced by Dioxus's own at the hand-over and by the editor's later.

## CLS and the hand-over, frame by frame

[filmstrip.mjs](runs/prerendered-shell/filmstrip.mjs) loads the page under the same throttle with a screencast on and a `requestAnimationFrame` loop that records, whenever it changes, whether the static wrapper is displayed, whether Dioxus's nodes are in, and how many `header` elements are visible and how tall. Five loads of each build ([film/](runs/prerendered-shell/film/)); the screencast adds work, so these are not timed runs.

- **Layout shifts: 0 entries in all 10 loads.** Lighthouse's CLS is 0 in all 20 loads of each build (10 mobile, 10 desktop).
- **Frames with both shells:** 0 of 10 loads. In every shell load the states are `static`, then, in one step, `dioxus` with the wrapper hidden. The visible header is 1 element, 48 px high, in every state of every load of both builds (the base has none until Dioxus's).
- **Hand-over time (first rAF with Dioxus's nodes in):** base 2,810 to 2,820 ms (median 2,816), shell 2,848 to 2,900 ms (median 2,858): 42 ms later, which is the main module's late arrival.
- The wrapper is left behind, hidden, in every shell load (`staticShellsLeft: 1`).

[filmstrip.png](runs/prerendered-shell/filmstrip.png) is one load of each build, a cell per 100 ms from 1,300 to 4,600 ms (nothing is on screen in either build before 1,500 ms, except the page's dark background). Top: the base. Bottom: the shell; the header is there from 1,500 ms. The red cell is the first at or after Dioxus's first render in that load (2,900 ms in both): the picture does not change there, in either build, apart from the header appearing in the base. The emoji appears at 3,700 ms in both, when its first bytes are in, and the editor at 4,100 to 4,200 ms.

![A cell per 100 ms from 1,300 to 4,600 ms, base above and shell below](runs/prerendered-shell/filmstrip.png)

## The main module arrives later

The same bytes cross the line in both builds, in a different order. [network-events.mjs](runs/prerendered-shell/network-events.mjs) records every request and chunk from the DevTools protocol (`net-base.json`, `net-shell.json`, three loads each; the Resource Timing list does not show every request), and three things differ before the main module's end:

| | base | shell | moves the module's end by (at 188,744 B/s) |
| --- | --: | --: | --: |
| HTML | 8,034 B raw, 2,883 sent | 13,030 raw, 4,643 sent | +1,760 B, +9 ms |
| Space Mono, latin, woff2 (`fonts.gstatic.com`, priority VeryHigh) | requested at 2,804 ms, after Dioxus renders | requested at 1,446 to 1,450 ms, when the static text first paints | +16,520 B, +88 ms |
| `favicon.svg` and `favicon.ico` (7.2 kB) | requested at 1,453 and 2,058 ms: both before the module's end | in 1 load of 3, as in the base (1,464 and 2,064 ms); in 2 of 3, `favicon.svg` is requested at 2,261 to 2,299 ms, after the font, and `favicon.ico` at 3,450 ms, after the module's end | 0, or up to -5.2 kB (-28 ms) and part of the svg's 2 kB |

The module's last byte in the three loads of `network-events.mjs`: 2,731, 2,732, 2,732 in the base; 2,776, 2,780, 2,827 in the shell. The font and the HTML alone are +97 ms: the load where the icons stay in front of the module (2,827) is +95. In the other two the `.ico` is out of the window and the module's end is +44 to +48. The 10 timed loads give the same two values, 2,780 and 2,827, five times each. Taking the CPU slowdown out (`trace-load-cpu1.mjs`: `trace-load.mjs` with `Emulation.setCPUThrottlingRate` at 1, [trace-cpu1.md](runs/prerendered-shell/trace-cpu1.md), 10 loads each, one load of each build an outlier) leaves the shift as it was (+92 ms, FCP 2,756 to 1,456), so it is bytes on the wire and not main-thread time.

So **the shell moves the font request in front of the module**: the text it paints needs Space Mono (`display=swap`: the fallback face is drawn first, and Space Mono replaces it when it arrives, at 2.3 s in the shell, 3.8 s in the base), and Chrome asks for the font file as soon as text is laid out. A real implementation could win those 88 ms back, but not by a rule of the shell's: by serving the font from the site and preloading it low, or by delaying the Google Fonts stylesheet; it was not tried. Why the icons move is not known: Chrome fetches the icons at the first paint, and the order with the font file differs from load to load.

## Variants

- **The emoji left in the markup** (`inject-shell.mjs --keep-image`, `shell-img-dist`; `trace-load.mjs`, 6 loads of each build, [trace-image.md](runs/prerendered-shell/trace-image.md)): the HTML now asks for the saucer's 622 kB. FCP is 1,544 ms, but `app.js` and the stylesheet arrive at 1,484 and 1,500 ms, the main module's last byte at 4,091 ms (+1,359) and **Ready at 5,937 ms (+1,494, +33.6%)**. A static shell must not reference the loading image.
- **CPU slowdown 1x**: above.

## What a real implementation needs

1. **A source of the markup per page that cannot drift from Dioxus's render.**
   - *How many fragments.* One for every Tool page (the capture of Hash Generator and of Image Converter is the same bytes as JSON Formatter's once `data-dioxus-id` is removed; the frame, the header and the loading state are the router's layout and the Tool shell's, not the Tool's), and one for `/` (7,861 characters at 412x823: a header without the back link, and another loading state). The 404 page and the Tool pages of the other layouts' loading states are not captured. So 2 to 3 fragments, not 85.
   - *Build-time SSR* (`dioxus-ssr` rendering the layout and the loading state, called from or beside `scripts/site/stamp.ts`) is the direct way, but the shells and `Frame` are wasm-only today: `Metas::read`, the scroll-memory and palette-key hooks and `platform` reach the browser while rendering, so a native render needs `cfg` seams and a second crate target for `app`. It is a change to `ui`, `app` and the gates, in several PRs.
   - *Capture at build time*, as `capture-shell.mjs` does, needs none of that: after `dx build`, the build loads one Tool page and `/` in headless Chromium with the Tool's module held back, takes `#root`'s `innerHTML`, cleans it by the rules in `inject-shell.mjs`, and the stamper writes it into every page of that shape. The fragment is by construction what the Dioxus build renders; a header change needs no second edit. It adds a Chromium run to `pnpm build` (CI has Chromium for the e2e job; the 60-to-90-minute cold build would hardly notice) and the build is no longer a pure function of `dist` and Node.
2. **Keeping it in sync.** With a capture at build time, the thing to guard is the cleaning, and a gate of this prototype's own kind does it: a check that the cleaned `innerHTML` of Dioxus's loading state is the stamped fragment, and `pixel-compare.mjs`'s A-against-B-against-C comparison at two viewports for one Tool and for `/`. With SSR, the same two checks are the only thing that finds a hook that renders differently in the browser and on the server.
3. **The stamper and its gates.** `scripts/site/early-fetch.ts:158` fails a page whose `#root` is not empty ("index.html has no empty #root"), `stamp-build.spec.ts` (lines 83, 171, 477) and the fixtures of `sitemap-fixture.sh`, `check-deployment-fixture.mjs`, `lighthouse-fixture.sh` and `serve-site-fixture.sh` hold the empty `<div id="root"></div>`: each changes. The head-stamped Tool page is rendered by `renderRouteHtml`; the fragment joins it there.
4. **CSP.** None, as built: no script, no handler, no `style=""`, an inline `<style>` (allowed by `style-src 'unsafe-inline'`) and a `data:` image (allowed by `img-src`). Removing the wrapper by script instead would add one `sha256` to `_headers` and to `serve-site.mjs`'s expectations, a `gates` PR with its must-fail fixture.
5. **Removing the leftover.** Leaving a hidden duplicate in the DOM has to be dealt with: either a tiny removal that runs when Dioxus's first node appears (a `MutationObserver` on `#root`, which sees the append as a microtask, before the frame), or `crates/app/src/main.rs` emptying `#root` immediately before `launch` (the app crate may use `web_sys`; `launch` rebuilds in the same task, so the browser should not paint between the two; **not tried**). The second needs no script in the HTML.
6. **The loading image, the font, and the icons.** The static `<img>` must have no source until Dioxus draws it (as built here), the Space Mono request that the first text paint brings forward costs 88 ms of the main module (above), and the icon requests come in another order.
7. **A static shell is not interactive.** The header's buttons do nothing for 1.4 s on this profile. Marking the wrapper `inert` would at least stop focus and make taps explicit; the Search and Settings buttons could remember a tap and act on it after the hand-over, which is more code in `app`. Not built.
8. **Bytes.** +1,760 B of brotli on every page that has the fragment, in a `page:/tools/<key>` row each (`docs/perf/byte-ceilings.json`, 84 Tool rows and the home row): the rows that are tight need a `gates` PR to raise them.
9. **An ADR.** It changes what the stamper's rule (an empty `#root`, `early-fetch.ts`; ADR-0035 §6) and ADR-0033's CSP reasoning say, and a page's first paint becomes the static shell's. It needs the maintainer's decision first, since FCP is the only number it improves.
10. **Not covered here.** Safari and Firefox (the CSS used, `display: contents`, `:last-child` and `:not()`, is in both, but nothing was run in them), the real host (Pages sends 103 early hints and HTTP/3, so the CSS may arrive earlier than 1,437 ms), a stored setting that changes the first render (`Settings::unread` is provided above the router; no stored value was looked for), the `/` page (only its markup was captured), and a run with Space Mono loaded in the pixel comparison.

## Reproduce

Scripts and raw results are in [runs/prerendered-shell/](runs/prerendered-shell/): `capture-shell.mjs`, `inject-shell.mjs`, `pixel-compare.mjs`, `filmstrip.mjs`, `contact-sheet.mjs`, `network-events.mjs`, `summarize-trace.mjs`, `trace-load-cpu1.mjs`, and the three drivers (`drive-measure.sh`, `drive-extra.sh`, `drive-diag.sh`). The drivers carry the paths of the machine that ran them. The two builds are `base-dist` (the build) and `shell-dist` (`cp -R`, then `inject-shell.mjs <captured.html> shell-dist json-formatter`); `trace-load.mjs` is the one in [runs/first-load-timing/](runs/first-load-timing/). The harness needs the scratch entry in `harness-json-formatter-page.patch` applied to `e2e/perf/pages.ts` and reverted afterwards.
