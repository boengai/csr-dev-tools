# First-load timing, before and after the bundle-size work

Where the first-load time goes, measured on the build before the bundle-size work of [#1186](https://github.com/boengai/csr-dev-tools/issues/1186) (`f7051514`) and the build after it (`2341677e`). The question is which part of the first load to work on next: the download, WebAssembly compile and instantiate, Dioxus start-up and first render, or CSS blocking. Measured 2026-12-22, 12:14 to 15:15 (+07), in one session. The method is [README.md](README.md)'s and [budgets.md](budgets.md)'s. The page-by-page comparison is the harness (`e2e/perf/measure.ts`), unchanged; the breakdown is a small script added with this report, [trace-load.mjs](runs/first-load-timing/trace-load.mjs). Nothing here is a budget check: no budget names this comparison, and the builds are served as shipped, with the loading image, not as the budget runs do.

## Answer

**The work took 5.0% to 5.7% off first paint on all seven pages (152 to 174 ms), and 3.3% to 4.8% off Ready (155 to 227 ms)**, on the mobile profile, medians of 10. The repeat load did not move (-18 to +9 ms, inside its spread). Desktop first paint moved 11 to 36 ms.

- **The first load is a download.** On `/` and on JSON Formatter, 97% of the time to first paint (FCP) passes before the last byte of `app_bg.wasm` arrives (2,732 of 2,812 ms after the work). The 80 to 100 ms after it holds everything the browser does with the module: finishing the compile, instantiating, Dioxus start-up, the first render and the paint. The main thread is busy for about 280 ms of the 2,820 before FCP.
- **The arithmetic of the throttle explains the gain to the millisecond.** The work cut `app_bg.wasm` from 280,319 to 250,471 bytes as the host sends it. At the profile's 188,744 B/s that is 158 ms; FCP moved 158 ms (2,970 to 2,812 on `/`). The bytes in the window before FCP, 290,791 after the work, cost 1,541 ms, and the first byte of the module cannot arrive before the HTML (586 ms) and the profile's 562.5 ms of latency are paid. Every kilobyte before FCP costs 5.3 ms.
- **WebAssembly compiles while it streams.** The loader calls `WebAssembly.instantiateStreaming` on the early-fetch response, the server sends `application/wasm`, and the call settles 16 to 19 ms after the last byte.
- **CSS does not block first paint here.** The HTML holds an empty `<div id="root">`. Nothing paints until Dioxus renders the shell, 1.3 s after the stylesheet and Google Fonts CSS have arrived.
- **After FCP, a loading image competes with the Tool's own bytes.** A Noto emoji from `fonts.gstatic.com` (621.9 kB on a Tool page, 340.6 kB on `/`) is requested when the shell first renders, after the main module is in, and shares the profile's bandwidth with the Tool's module and bridge. With it blocked, Ready minus FCP is 323 ms shorter on JSON Formatter and 618 ms shorter on `/`.
- **Brotli 11 instead of the host's 4 would move FCP 271 to 291 ms and Ready 279 to 539 ms**, on top of the work, on the three pages measured.

## Before and after

Mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser), median of 10 with the lowest and highest sample in brackets: two runs of 5 rounds for each build, in the order before, after, before, after. Change is after minus before. FCP and LCP are Lighthouse's, which read 48 to 50 ms later than the page's own paint entry (`/` before: 3,018 against 2,970); Ready and First result are the harness's hooks ([README.md](README.md) "What is measured").

### First paint and largest paint

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 3,018 (3,002-3,230) | 2,862 (2,846-2,877) | -156 (-5.2%) | 5,464 (5,448-11,705) | 5,247 (5,209-5,271) | -217 (-4.0%) |
| hash-generator | 3,035 (3,019-3,091) | 2,867 (2,853-2,883) | -168 (-5.5%) | 3,671 (3,645-3,700) | 3,519 (3,491-3,538) | -152 (-4.1%) |
| escaped-json-stringifier | 3,031 (3,012-3,047) | 2,864 (2,846-2,873) | -167 (-5.5%) | 4,847 (4,822-4,882) | 4,654 (4,649-4,669) | -193 (-4.0%) |
| image-converter | 3,037 (3,017-3,044) | 2,863 (2,851-2,881) | -174 (-5.7%) | 4,667 (4,647-4,698) | 4,480 (4,441-4,497) | -188 (-4.0%) |
| uuid-generator | 3,023 (3,009-3,053) | 2,872 (2,852-2,908) | -152 (-5.0%) | 3,719 (3,702-3,747) | 3,567 (3,541-3,602) | -152 (-4.1%) |
| json-diff-checker | 3,025 (3,016-3,041) | 2,859 (2,842-2,945) | -165 (-5.5%) | 4,731 (4,708-4,761) | 4,416 (4,394-4,602) | -315 (-6.7%) |
| number-base-converter | 3,022 (3,004-3,043) | 2,868 (2,856-2,898) | -154 (-5.1%) | 3,585 (3,563-3,605) | 3,435 (3,429-3,467) | -149 (-4.2%) |

### Ready and first result

| Page | Ready before | Ready after | Ready change | First result before | First result after | First result change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 5,135 (5,059-5,148) | 4,908 (4,877-4,911) | -227 (-4.4%) | 6,955 (6,947-6,964) | 6,757 (6,749-6,759) | -198 (-2.9%) |
| hash-generator | 3,323 (3,314-3,364) | 3,165 (3,164-3,167) | -158 (-4.8%) | 3,721 (3,705-3,812) | 3,555 (3,546-3,564) | -166 (-4.5%) |
| escaped-json-stringifier | 4,714 (4,700-4,728) | 4,558 (4,536-4,565) | -156 (-3.3%) | 5,138 (5,116-5,170) | 4,975 (4,960-4,988) | -164 (-3.2%) |
| image-converter | 4,331 (4,222-4,353) | 4,153 (4,080-4,161) | -178 (-4.1%) | 4,511 (4,400-4,556) | 4,334 (4,249-4,340) | -177 (-3.9%) |
| uuid-generator | 3,461 (3,449-3,469) | 3,294 (3,286-3,346) | -167 (-4.8%) | 3,464 (3,451-3,472) | 3,297 (3,289-3,352) | -167 (-4.8%) |
| json-diff-checker | 4,653 (4,630-4,663) | 4,495 (4,454-4,512) | -159 (-3.4%) | 5,110 (5,085-5,123) | 4,947 (4,913-4,990) | -163 (-3.2%) |
| number-base-converter | 3,242 (3,238-3,248) | 3,088 (3,086-3,101) | -155 (-4.8%) | 3,604 (3,592-3,615) | 3,450 (3,441-3,493) | -154 (-4.3%) |

### Repeat load, Speed Index and blocking time

| Page | Ready, repeat before | Ready, repeat after | Ready, repeat change | Speed Index before | Speed Index after | Speed Index change | TBT before | TBT after | TBT change |
| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| home | 817 (808-892) | 805 (798-813) | -12 (-1.5%) | 3,843 (3,829-4,397) | 3,699 (3,678-3,718) | -144 (-3.7%) | 0 (0-8,219) | 0 (0-0) | 0 |
| hash-generator | 796 (790-857) | 786 (776-796) | -11 (-1.3%) | 2,924 (2,906-2,944) | 2,821 (2,796-2,839) | -103 (-3.5%) | 0 (0-0) | 0 (0-0) | 0 |
| escaped-json-stringifier | 861 (856-913) | 865 (849-875) | 4 (0.5%) | 3,655 (3,635-3,682) | 3,530 (3,512-3,546) | -125 (-3.4%) | 39 (37-56) | 38 (36-42) | -1 (-3.0%) |
| image-converter | 795 (790-816) | 787 (784-804) | -7 (-0.9%) | 3,888 (3,874-3,915) | 3,737 (3,710-3,754) | -151 (-3.9%) | 0 (0-0) | 0 (0-0) | 0 |
| uuid-generator | 810 (795-834) | 793 (786-828) | -18 (-2.2%) | 3,035 (3,019-3,075) | 2,939 (2,917-2,957) | -96 (-3.2%) | 0 (0-0) | 0 (0-0) | 0 |
| json-diff-checker | 870 (863-906) | 880 (856-889) | 9 (1.1%) | 3,573 (3,552-3,594) | 3,443 (3,425-3,484) | -129 (-3.6%) | 53 (50-65) | 52 (50-105) | -1 (-1.5%) |
| number-base-converter | 789 (780-801) | 781 (776-787) | -8 (-1.1%) | 2,926 (2,905-2,943) | 2,821 (2,816-2,850) | -105 (-3.6%) | 0 (0-0) | 0 (0-0) | 0 |

Total blocking time is 0 on five pages and 38 to 53 ms on the two with CodeMirror. One sample of `/` before (round 3 of the second run) read LCP 11,705 ms and TBT 8,219 ms; its median is unaffected ("Other programs on the machine").

### Desktop profile

Dense 4G, 1x CPU. [budgets.md](budgets.md) tracks desktop only, because it varies more. Image Converter's LCP is bimodal on desktop (about 800 or 1,100 ms), which is why its change is 20%.

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 654 (630-702) | 618 (602-636) | -35 (-5.4%) | 1,306 (1,290-1,342) | 1,269 (1,237-1,299) | -37 (-2.8%) |
| hash-generator | 656 (636-821) | 626 (604-640) | -30 (-4.5%) | 863 (840-1,016) | 833 (809-852) | -30 (-3.5%) |
| escaped-json-stringifier | 647 (632-668) | 619 (605-636) | -29 (-4.4%) | 1,072 (1,062-1,101) | 1,046 (1,026-1,068) | -26 (-2.4%) |
| image-converter | 648 (634-663) | 612 (608-807) | -36 (-5.6%) | 1,163 (1,142-1,184) | 926 (800-1,120) | -237 (-20.4%) |
| uuid-generator | 642 (631-660) | 627 (606-687) | -16 (-2.5%) | 834 (815-854) | 824 (798-883) | -10 (-1.3%) |
| json-diff-checker | 642 (634-659) | 614 (605-782) | -28 (-4.3%) | 1,167 (1,150-1,185) | 1,123 (834-1,168) | -44 (-3.8%) |
| number-base-converter | 638 (631-658) | 627 (619-637) | -11 (-1.7%) | 829 (812-846) | 818 (805-828) | -11 (-1.4%) |

### Own first-load bytes

The harness's "First load" table ([report.md](runs/first-load-timing/report.md)), compressed kB of this site's own requests, before then after: home 580.7 to 542.4, Hash Generator 387.6 to 356.5, Escaped JSON Stringifier 557.7 to 525.3, Image Converter 499.4 to 465.4, UUID Generator 412.2 to 379.6, JSON Diff 544.0 to 512.4, Number Base Converter 374.6 to 342.9. That is 30.7 to 38.3 kB less on every page: the main module's 29.8 kB, the rest from the Tool's own module.

## Where the time goes

Two pages, both builds, mobile profile. The pages' own clock, in milliseconds since navigation start, from [trace-load.mjs](runs/first-load-timing/trace-load.mjs): a fresh mobile context, the same CDP throttle as `e2e/perf/usable.ts`, hooks installed before the page's scripts that record each WebAssembly call and the first child of `#root`, and the page's `PerformanceObserver` and Resource Timing entries. 10 loads each. Ready is the hook of the page's harness entry (six widgets on `/`); JSON Formatter is not one of the harness's seven pages, so its hook is the CodeMirror editor in the Tool surface.

| ms since navigation start, median (min-max) of 10 | `/` before | `/` after | JSON Formatter before | JSON Formatter after |
| --- | --: | --: | --: | --: |
| HTML received | 586 (585-587) | 586 (585-587) | 586 (586-587) | 586 (583-587) |
| `app_bg.wasm` requested (early-fetch script) | 602 (601-607) | 603 (601-607) | 601 (599-606) | 601 (599-603) |
| Google Fonts stylesheet received | 1,270 (1,261-1,278) | 1,266 (1,261-1,294) | 1,270 (1,262-1,318) | 1,269 (1,262-1,287) |
| `app.js` received | 1,421 (1,419-1,428) | 1,421 (1,419-1,421) | 1,421 (1,420-1,421) | 1,421 (1,418-1,422) |
| Own stylesheet received | 1,437 (1,429-1,444) | 1,436 (1,429-1,437) | 1,436 (1,430-1,437) | 1,437 (1,434-1,437) |
| `instantiateStreaming` called for the main module | 1,432 (1,431-1,439) | 1,432 (1,430-1,434) | 1,431 (1,431-1,434) | 1,432 (1,428-1,434) |
| `app_bg.wasm` last byte | 2,883 (2,882-2,891) | 2,732 (2,731-2,733) | 2,883 (2,882-2,884) | 2,732 (2,729-2,733) |
| `instantiateStreaming` settled | 2,902 (2,900-2,908) | 2,748 (2,747-2,749) | 2,902 (2,901-2,902) | 2,749 (2,746-2,749) |
| First child of `#root` | 2,951 (2,948-2,956) | 2,794 (2,792-2,800) | 2,957 (2,955-2,977) | 2,798 (2,796-2,800) |
| **FCP** | 2,970 (2,968-2,976) | 2,812 (2,808-2,816) | 2,980 (2,976-3,000) | 2,818 (2,816-2,820) |
| First lazy module's `.wasm` last byte (Dashboard on `/`, JSON Formatter) | 3,828 (3,781-3,830) | 3,606 (3,542-3,631) | 4,107 (4,083-4,115) | 3,925 (3,901-3,941) |
| CodeMirror bridge received | - | - | 4,540 (4,512-4,544) | 4,377 (4,353-4,390) |
| Loading image (`fonts.gstatic.com`) received | 6,228 (6,221-6,229) | 6,030 (6,022-6,031) | 7,484 (7,475-7,485) | 7,326 (7,323-7,326) |
| **Ready** (the harness's hook) | 5,138 (5,113-5,141) | 4,899 (4,861-4,908) | 4,596 (4,567-4,602) | 4,431 (4,407-4,446) |
| **LCP** | 5,444 (5,428-5,468) | 5,214 (5,168-5,236) | 4,616 (4,588-4,620) | 4,452 (4,428-4,468) |

How to read it:

- **0 to 586 ms: the HTML.** The profile's 562.5 ms of latency, and 2.8 kB. The early-fetch script in the head starts `app_bg.wasm` 15 to 17 ms after the HTML is complete; nothing earlier can start it.
- **603 to 2,732 ms (after): the main module.** `app.js`, the stylesheet and the Google Fonts CSS download beside it, 33 kB together, and are done by 1,270 to 1,437 ms. The module's bytes then have the line to themselves.
- **2,732 to 2,812 ms (after): everything that is not the network.** 16 to 17 ms to settle the compile and instantiate, 46 to 49 ms from there to the first child of `#root`, 18 to 20 ms to the paint.
- **After FCP, to Ready.** The Tool's module and, for CodeMirror pages, the bridge (`bridge-codemirror`, 124.9 kB). The early-fetch script asks for them while the main module has about one round trip left, at about 2,230 ms.

### What the bytes explain

The throttle is `SLOW_4G`: 1,474.56 kbps, which `usable.ts` applies as 188,744 B/s, and 562.5 ms of latency. The module is requested at 603 ms, so its first byte can arrive at about 1,165 ms. Dividing the bytes that cross the line before the module's last byte by the rate:

| Build | Bytes before the last byte of `app_bg.wasm` (module, `app.js`, stylesheet, Google Fonts CSS, icons) | At 188,744 B/s | Plus 1,165 ms | Observed last byte |
| --- | --: | --: | --: | --: |
| Before, brotli 4 | 320,741 | 1,699 ms | 2,864 ms | 2,883 ms |
| After, brotli 4 | 290,791 | 1,541 ms | 2,706 ms | 2,732 ms |
| After, brotli 11 (scratch server) | 238,116 | 1,262 ms | 2,427 ms | 2,454 ms |

The arithmetic is within 27 ms of what was observed in each row. The two icons, `favicon.svg` (2.0 kB) and `favicon.ico` (5.2 kB), are requested at about 1,450 and 2,050 ms, while the module is still arriving, and are in the totals of the first two rows (the third row has the one that arrived): 7.2 kB, 38 ms of the line. Each is fetched a second time after FCP; [README.md](README.md) "What is measured" names a router that rewrites the URL as the cause of such a repeat.

### Does WebAssembly compile while it streams?

Yes.

- **The server sends `application/wasm`.** `pages-server.ts` does, by extension, and so does the live host: `curl -I` of the live `app_bg-….wasm` answers `content-type: application/wasm` with `content-encoding: br` and `cache-control: public, max-age=31536000, immutable`.
- **The glue streams.** The loader's `An` function in `app.js` calls `WebAssembly.instantiateStreaming(response, imports)` for a `Response`, and falls back to `arrayBuffer()` and `WebAssembly.instantiate` only if that throws. The early-fetch script ([wasm-early-fetch.js](../../scripts/site/wasm-early-fetch.js)) hands the loader its own `fetch()` promise, so the response the loader streams is the one that started at 603 ms. The hook saw `instantiateStreaming` and no other WebAssembly API for the main module, and for each Tool's module (`l()` in the split loader).
- **When it starts.** `instantiateStreaming` is called at 1,432 ms, 11 ms after `app.js` is received, so the module's first bytes sit in the early fetch's response, unread, until then. The trace shows `wasm.StartStreamingCompilation` at 1,428 to 1,433 ms, and 222 `wasm.OnBytesReceived` events from there to the end of the load (the main module and the Tool's, 7 ms of main thread in all); `wasm.ValidateFunctionsStreaming` runs on 11 to 12 worker threads from about 1,580 ms.
- **How it ends.** The call settles 16 to 19 ms after the last byte: `wasm.FinishStreaming` takes 8 to 9 ms and `wasm.AsyncInstantiate` 6 ms on the main thread.
- **Functions compile on first use.** `wasm.CompileLazy` is 1,366 calls and 39 to 45 ms of main thread over the whole load (the main module and the Tool's), and 26 to 34 ms of it falls between the last byte and FCP.

### What FCP paints

The HTML holds `<div id="root"></div>` and a module script, no text. The page is empty until Dioxus renders. The first paint is the shell: at FCP `#root` has three children and 6 characters of text (`Search`) on `/`, 9 (an emoji and `Search`) on a Tool page, with four or five icons ([paint-home.json](runs/first-load-timing/paint-home.json), [paint-json.json](runs/first-load-timing/paint-json.json)). The Tool's own content comes later: its module's last byte is 0.8 to 1.1 s after FCP.

### The main thread

Six loads of each page with Chromium's tracer on (categories `devtools.timeline`, `v8`, `v8.wasm`, `blink.user_timing`, `loading`). Tracing slows the page a little: FCP reads 2,820 against 2,812 untraced. The rows overlap (a lazy compile happens inside a call), so they do not add up.

| ms, median of 6 traced loads | `/` before | `/` after | JSON Formatter before | JSON Formatter after |
| --- | --: | --: | --: | --: |
| FCP of the traced load | 2,980 | 2,820 | 2,986 | 2,826 |
| Last byte of `app_bg.wasm` | 2,881 | 2,730 | 2,882 | 2,731 |
| **Navigation start to the last byte**: main thread busy, ms | 198 | 193 | 198 | 194 |
|   of which running scripts (`EvaluateScript`) | 28.1 | 27.9 | 24.6 | 24.2 |
|   of which parsing HTML | 8.4 | 9.2 | 6.9 | 6.6 |
| **Last byte to FCP**: wall time, ms | 96.5 | 89.8 | 103 | 94.0 |
|   main thread busy | 93.9 | 84.9 | 103 | 93.1 |
|   JS to wasm calls (`FunctionCall`): start-up and the first render | 48.8 | 43.6 | 51.6 | 46.3 |
|     inside or next to them: V8 compiling wasm functions on first call (`wasm.CompileLazy`) | 30.6 | 26.4 | 33.8 | 29.9 |
|   finishing the streaming compile (`wasm.FinishStreaming`) | 8.8 | 7.9 | 8.7 | 8.1 |
|   instantiating (`wasm.AsyncInstantiate`) | 6.5 | 6.0 | 6.4 | 6.0 |
|   style and layout | 8.9 | 9.1 | 11.7 | 11.3 |
|   paint and commit | 3.4 | 2.2 | 3.0 | 3.1 |

The main thread is busy for 193 to 198 ms of the 2.73 s before the last byte, and 85 to 103 ms of the 90 to 103 ms after it, at 4x CPU slowdown. The work took 7 to 9 ms off the second part and at most 5 ms off the first; the trace does not say why.

### CSS

Two stylesheets are in the head, the site's (16.6 kB, 113.3 kB uncompressed) and Google Fonts' `css2` (0.6 kB). Both block rendering, and both are in by 1,270 and 1,437 ms, 1.4 s before FCP. They do not delay the paint because there is nothing to paint before the shell is rendered; their 17.2 kB is part of the 290,791 above. Parsing the author stylesheet is about 4 ms of main thread, and style and layout together are 14 to 17 ms up to FCP. Neither page requested the Space Mono font files in this run.

### `app.js`

80,994 bytes, 15,917 as sent, minified (esbuild's style: five lines, short names, no comments). Script evaluation before the last byte of the module (the inline early-fetch script and `app.js`) is 24 to 28 ms of main thread, and V8's compile of JavaScript about 1 ms. Split by top-level statement ([split-js.py](runs/first-load-timing/split-js.py), approximate):

| Part | Bytes | Share |
| --- | --: | --: |
| `_t()`: the table of imports for the main module, about 500 wrappers (`F:function(){return s(function(t,e){…})}`), each key one or two characters | 47,593 | 59% |
| The interpreter's decoder of the binary edit buffer (the class that extends the base interpreter) | 8,139 | 10% |
| The wasm-split table: one `l("/./assets/module_….wasm", …)` entry per module | 7,072 | 9% |
| The base interpreter: node stack, templates, resize and intersection observers | 3,613 | 4% |
| The export object of the split modules | 945 | 1% |
| `setAttribute` helpers (two copies, 805 and 808 bytes) and the boolean-attribute lists (two copies, 472 each) | 2,557 | 3% |
| The rest, 80 statements: the split loader `l()` (785), the `instantiateStreaming` helper `An` (754), the init functions (482, 325), the value and error helpers | 11,074 | 14% |

It is on the line in the first window: 15.9 kB is 84 ms of the throttle's bandwidth, and it is received at 1,421 ms.

### The loading image

On a Tool page the loading state shows a 621.9 kB Noto emoji from `fonts.gstatic.com` (the saucer); on `/` the widgets' robot, 340.6 kB ([budgets.md](budgets.md) "Without the emoji images"). It is requested when the shell first renders (2,798 ms on JSON Formatter after the work, 66 ms after the main module's last byte) and shares the profile's bandwidth with the Tool's module, the bridge and the favicon requests until it is done at 6.0 to 7.5 s, long after Ready. Blocking it with `page.route` (the harness's budget runs removed it by editing the build instead), five loads each:

| Page (build) | FCP, with the image | FCP, image blocked | Ready, with | Ready, blocked | Ready minus FCP, with | Ready minus FCP, blocked | Difference after FCP |
| --- | --: | --: | --: | --: | --: | --: | --: |
| JSON Formatter | 2,818 | 2,792 | 4,431 | 4,081 | 1,613 | 1,289 | -323 |
| `/` | 2,812 | 2,788 | 4,899 | 4,256 | 2,087 | 1,468 | -618 |
| JSON Formatter, before build | 2,980 | 2,948 | 4,596 | 4,231 | 1,616 | 1,283 | -332 |

The image is requested after the main module's last byte, so FCP cannot depend on it. FCP is 24 to 32 ms earlier in the blocked runs, and the cause was not found (interception with `page.route` is a suspect); the last column takes it out by subtracting each load's own FCP. Before and after the work the image costs the Tool page the same, 323 to 332 ms. On `/` it costs 618 ms, 12.6% of Ready.

## The brotli-11 what-if

[#1191](https://github.com/boengai/csr-dev-tools/issues/1191) asks whether to serve files at brotli 11. A scratch copy of `e2e/perf/pages-server.ts` compressed at quality 11, window 22 (the host's quality 4, window 18, is `BROTLI_PARAMS`), with every file under 3 MB compressed before the first request so that the compression is not inside a response; the copy was not committed. What the page needs, on the after build:

| What the host sends | brotli 4 (Pages) | brotli 11 | Smaller by |
| --- | --: | --: | --: |
| HTML, `/tools/json-formatter/` | 2,882 | 2,383 | 499 (17.3%) |
| `app_bg.wasm` | 250,471 | 208,511 | 41,960 (16.8%) |
| `app.js` | 15,917 | 13,576 | 2,341 (14.7%) |
| stylesheet | 16,640 | 13,535 | 3,105 (18.7%) |
| JSON Formatter module | 84,623 | 71,569 | 13,054 (15.4%) |
| CodeMirror bridge | 124,942 | 104,930 | 20,012 (16.0%) |
| Dashboard module (`/`) | 68,537 | 60,445 | 8,092 (11.8%) |
| Home widgets module (`/`) | 180,822 | 151,533 | 29,289 (16.2%) |

Three pages through the harness, five rounds each, after build, brotli 4 then brotli 11 in the same session (14:43 to 15:11):

| Page | FCP br4 | FCP br11 | FCP change | LCP br4 | LCP br11 | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 2,849 (2,837-2,871) | 2,578 (2,575-2,601) | -271 (-9.5%) | 5,234 (5,212-5,247) | 4,710 (4,675-4,758) | -524 (-10.0%) |
| hash-generator | 2,864 (2,858-2,882) | 2,586 (2,581-2,603) | -277 (-9.7%) | 3,512 (3,506-3,518) | 3,245 (3,220-3,253) | -267 (-7.6%) |
| escaped-json-stringifier | 2,876 (2,871-2,891) | 2,585 (2,573-2,596) | -291 (-10.1%) | 4,669 (4,645-4,689) | 4,242 (4,205-4,245) | -427 (-9.1%) |

| Page | Ready br4 | Ready br11 | Ready change | First result br4 | First result br11 | First result change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 4,908 (4,894-4,917) | 4,370 (4,360-4,378) | -539 (-11.0%) | 6,757 (6,755-6,762) | 6,210 (6,194-6,219) | -547 (-8.1%) |
| hash-generator | 3,166 (3,163-3,168) | 2,887 (2,885-2,887) | -279 (-8.8%) | 3,558 (3,547-3,562) | 3,277 (3,274-3,280) | -281 (-7.9%) |
| escaped-json-stringifier | 4,559 (4,513-4,559) | 4,059 (4,039-4,066) | -500 (-11.0%) | 4,979 (4,924-4,983) | 4,485 (4,449-4,490) | -494 (-9.9%) |

Both tables are also in [compare-brotli.md](runs/first-load-timing/compare-brotli.md). On the page's own clock, brotli 11 moves FCP from 2,812 to 2,536 ms on `/` and from 2,818 to 2,540 ms on JSON Formatter (10 loads each), and Ready from 4,899 to 4,371 and from 4,431 to 3,953. The FCP change is the arithmetic above: 52,675 fewer bytes before FCP, 279 ms, observed 276 ms. Whether the host can serve brotli 11 is the open question of #1191; nothing here measured the host.

## Where the time goes

At the end of the work, on the mobile profile:

1. **21% of FCP is the HTML's round trip** (586 of 2,812 ms), and the module cannot be asked for before it; 0.6% is the 17 ms from there to the module's request.
2. **76% is the main module's download**: 2,129 ms from request to last byte, about 562 ms of it latency and 1,541 ms the 290.8 kB that crosses the line before it, at 188.7 kB/s.
3. **3% is the browser's work after the last byte**: 80 ms, mostly Dioxus start-up and first render, in JavaScript calls into the module, with the lazy compile inside them.
4. **The main thread is idle most of the wait**: busy 7% of the 2.7 s before the last byte, and nothing queues behind a script or a stylesheet.
5. **After FCP, Ready is the Tool's bytes** (JSON Formatter: the module 84.6 kB and the bridge 124.9 kB, 1,111 ms at full rate) **plus the loading image**, which takes 323 ms off the Tool page's Ready and 618 ms off `/` when it is not there.

What each lever moves, from what was measured here (none of it is a recommendation):

| Lever | FCP | Ready | How it was measured |
| --- | --: | --: | --- |
| 1 kB less before FCP | 5.3 ms | the same, when it is in the first window | the throttle's rate; matched by the work's 29.8 kB and 158 ms |
| The work of #1186 (main module -29.8 kB, Tool modules -0.9 to -8.5 kB) | -152 to -174 ms | -155 to -227 ms | the harness, 7 pages, 10 rounds |
| Host at brotli 11 | -271 to -291 ms | -279 to -539 ms | scratch server, 3 pages, 5 rounds, and 10 loads of 2 pages |
| No loading image | none | -323 ms (Tool page), -618 ms (`/`), after FCP | `page.route`, 5 loads |
| The two favicon requests inside the window (7.2 kB) | about -38 ms | none | the throttle's rate; not measured by removing them |
| Compile and instantiate | at most 16 to 19 ms (last byte to settled) | none | the hook and the trace |

## Does the session count?

budgets.md's three reasons to discard a session. This is not a budget run, and two runs per build are fewer than its three, so the rules are applied where they can be.

- **CPU index.** The two builds' pooled mobile medians differ by 0.2% to 0.6% on every page (limit 5%): `/` 3,437 / 3,449, Hash Generator 3,438 / 3,452, Escaped JSON Stringifier 3,438 / 3,459, Image Converter 3,453 / 3,459, UUID Generator 3,453 / 3,460, JSON Diff 3,451 / 3,462, Number Base Converter 3,451 / 3,465 (before / after). The per-run medians are in [compare.md](runs/first-load-timing/compare.md).
- **Noisy runs.** The two run medians of each build differ, at most, by 0.73% on FCP (limit 3.8%), 0.46% on LCP (10%), 0.64% on Ready (1.8%) and 1.47% on the repeat load (9.6%), on any page, for both builds. The rule asks for three runs; there are two.
- **Power or sleep.** A desktop CPU on mains power, not recorded: WSL2 cannot report it. The load sampler and the clock logger each wrote a line every 30 s for the whole session with no gap over 31 s, so the machine did not sleep.

### Other programs on the machine

The user's ComfyUI (port 8188) is on this machine and was not touched. The 1-minute load average had a median of 0.82, a 90th percentile of 1.40 and a peak of 3.15 on 12 CPUs; memory available stayed above 4,000 MB ([load.txt](runs/first-load-timing/load.txt)). From 13:16 to 13:38 its Python process was among the busiest three in `load.txt` (`ps`'s average over its life: 38% to 66% of a core) and held up to 8.4 GB, which covers the last four minutes of the first run of the after build, and the first 18 minutes of the second run of the before build. Each run's start and its load are in [progress.txt](runs/first-load-timing/progress.txt) and [progress-breakdown.txt](runs/first-load-timing/progress-breakdown.txt); every timing step ran under `/tmp/claude-1000/heavy-build.lock`, so no build ran during one. Samples that left their group in those windows: `/` before round 3 (FCP 3,230 ms, LCP 11,705, TBT 8,219), a few desktop samples (Hash Generator before round 3, FCP 821 against 656; Image Converter after round 5, FCP 807 against 614; UUID Generator after round 5; JSON Diff after round 5). Nothing was discarded, and no median moves because of them: the first and second run of each build agree to 0.73% or better.

## The clock

[check-clock.py](runs/check-clock.py) read 1.00000 in every window of a two-minute check before the first build was measured, with a worst window of 0.000%. It then logged the whole session with `--log` ([clock.txt](runs/first-load-timing/clock.txt)): 363 windows of 30 s from 12:14 to 15:15, with rates from 0.99999 to 1.00001. The wall clock differed from the monotonic one by -0.4 to +0.4 ms; 11 windows read 0.05 ms or more. No timing is affected.

## What was measured

- **Before**: `f7051514`, `pnpm build` made before this session, in `~/.cache/csr-bundle/base-dist-f7051514` (not rebuilt here). 230 files, 109,358,733 bytes, dist hash `0815b06e`. `app_bg-dxhd0ffccc352f69662.wasm` is 726,887 bytes, 280,319 as the harness's host model sends it (brotli 4, window 18) and 232,779 at brotli 11 ([bundle-size-baseline.md](bundle-size-baseline.md)).
- **After**: `origin/main` at `2341677e`, built with `pnpm build` in this worktree (12:05 to 12:11, under the heavy-build lock), wasm-bindgen CLI 0.2.117. 230 files, 106,736,243 bytes, dist hash `9af3577a`. `app_bg-dxh2c832e726570a5a5.wasm` is 650,825 bytes, 250,471 as sent and 208,511 at brotli 11, window 22, by Node's zlib (the issue's figure, 208,597, differs by 86 bytes: another encoder).
- **Hash note**: the two builds were made on different paths and a `dist` hash only repeats on the same paths ([README.md](README.md)).
- **Harness**: `e2e/perf` at `2341677e` (unchanged by this PR). Chromium 156.0.8078.4 (Playwright's), Lighthouse 13.6.0, Node 24.5.0, AMD Ryzen 7 7800X3D, 12 CPUs and 16 GB visible to WSL2.
- **Served as shipped**: the host model of `pages-server.ts` over HTTP/2, brotli quality 4, `_headers` as stamped. The loading image and the Google Fonts CSS came live from the internet, through the throttle. The cutover runs removed the images; these do not, so no number here compares with [cutover-run-4.md](cutover-run-4.md).
- **Samples**: the harness, 7 pages, `--runs 5`, four steps in the order before, after, before, after ([drive-harness.sh](runs/first-load-timing/drive-harness.sh), [run-step.sh](runs/first-load-timing/run-step.sh)); 10 samples per page and profile for each build. The breakdown: 10 loads per page and build (6 traced), five for the image-blocked loads, ([drive-breakdown.sh](runs/first-load-timing/drive-breakdown.sh), [drive-trace-windows.sh](runs/first-load-timing/drive-trace-windows.sh)). The three pages through the harness at brotli 4 and 11 ran after the breakdown, in that order.
- **Version of the script**: `trace-load.mjs` was extended twice during the session, and the committed file is the last version. The `plain-*` loads ran before the trace's two time windows and `#root`'s text were added; the `trace2-*` loads ran with the windows; the two `paint-*` files ran with both. The additions only record more; the timings they report are the same code.

## Not measured, and limits

- **The deployed host.** Never compared: a past comparison of deployed against localhost faked a 600 ms gap. The host's brotli 4, HTTP/3, larger headers and 103 Early Hints are not reproduced, so what an early hint for `app_bg.wasm` would take off the 586 ms before the request is not known.
- **A real phone.** The CPU is slowed 4x in Chromium; Safari and a real iPhone's compile and start-up were not measured ([wasm-early-fetch.md](wasm-early-fetch.md) still owes that).
- **Off-main-thread work.** The trace's main-thread sums leave out V8's worker threads (`wasm.ValidateFunctionsStreaming`), which on a phone with fewer cores could take longer.
- **The other 77 Tools**, their own modules and bridges; the Typst, background-removal and other workers.
- **Two runs per build, not three.** The spread is small (the tables give each page's lowest and highest sample), but budgets.md's rule of three runs is not met, and the breakdown has 10 loads (6 traced, 5 with the image blocked) per page and build.
- **One build of each.** The samples are repeat loads of the same files.
- **Lighthouse's trace** was not used for the breakdown; Chromium's own tracer was, through CDP.
- **No change was made** to the site, the harness or the builds.

## Repeating it

From a worktree at `origin/main`, with the build tools of [CLAUDE.md](../../CLAUDE.md) on `PATH`: `pnpm install --frozen-lockfile`, `pnpm build`, copy `dist`. Check the clock with `python3 docs/perf/runs/check-clock.py`. Then, for each build in turn, `node e2e/perf/measure.ts <dist> <out.json> --site "<name and commit>" --runs 5`, and `node docs/perf/runs/first-load-timing/compare.mjs <dir>` over the files (it pools every `before-*.json` and `after-*.json`). The breakdown: `node docs/perf/runs/first-load-timing/trace-load.mjs <dist> <out.json> --page /tools/json-formatter/ --ready '[data-slot="tool-surface"] .cm-content' --runs 10`, with `--mode trace` for the traced loads, `--block-emoji` for the blocked image, and `--server <path to a scratch pages-server.ts>` for another compression; `breakdown.mjs` prints the time table. The scratch server of the brotli-11 what-if was a copy of `e2e/perf/` (so that `measure.ts` could use it too) with `BROTLI_PARAMS` set to window 22 and quality 11, and a loop before `createSecureServer` that calls `loadAsset` on every file under 3 MB. `drive-breakdown.sh` names it as `e2e/perf-b11/`; it was deleted before this commit.

## Files

All in [runs/first-load-timing/](runs/first-load-timing/) unless noted:

| File | What |
| --- | --- |
| `before-{a,b}.json`, `after-{a,b}.json` | the harness's four runs, 7 pages, 5 rounds each |
| `report.md`, `compare.md` | `report.ts` over the four, and `compare.mjs`: medians, spread and change per page |
| `plain-*.json` | the page-side timings of 10 loads: `plain-{before,after}-{home,json}`, the same with `-noemoji` (5 loads), and `plain-after-b11-{home,json}` for the brotli-11 server |
| `trace2-*.json` | the traced loads, 6 each, with the trace summed in two windows |
| `harness-after-br4-c.json`, `harness-after-br11-c.json`, `compare-brotli.md` | the three-page harness run at brotli 4 and 11 |
| `paint-home.json`, `paint-json.json` | what `#root` holds at FCP |
| `trace-load.mjs`, `breakdown.mjs`, `compare.mjs`, `split-js.py` | the breakdown script, its table printer, the harness comparison and the `app.js` splitter |
| `run-step.sh`, `drive-*.sh`, `sample.sh` | what ran the session |
| `clock.txt`, `load.txt`, `progress.txt`, `progress-breakdown.txt` | clock rate and wall-clock steps, load and memory every 30 s, and each step's start and end |
| [check-clock.py](runs/check-clock.py) | the clock check and logger |
