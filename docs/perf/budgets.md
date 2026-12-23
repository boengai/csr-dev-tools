# Performance budgets

What a build must meet to count as "no measured regression", decided in [What are the performance budgets?](https://github.com/boengai/csr-dev-tools/issues/17) before the migration's spike was measured, with one rule amended at [Go or no-go?](https://github.com/boengai/csr-dev-tools/issues/19) (see "Noisy reference runs"). The method is in [README.md](README.md). The migration is over: the Dioxus build passed all 49 page-and-budget cells in [cutover-run-4.md](cutover-run-4.md) (the cutover run, [cutover-run-2.md](cutover-run-2.md), is the frozen reference), production serves it, and the React app was removed ([ADR-0041](../adr/0041-retire-the-react-app.md)).

Two things check a build against this page. **Bytes** are checked by CI on every pull request ("CI byte check" below). **Timings** are checked by hand with the harness in `e2e/perf/`, at the milestones under "What a miss means"; no workflow runs them, because a CI runner is too noisy.

## How a build is compared

- **Against a reference, in the same session.** Every timing budget is a tolerance over a reference build measured on the same machine in the same session, never over a table from another day. The reference is the previous release, built from its commit. The React numbers of [cutover-run-2.md](cutover-run-2.md) are the frozen reference for the first budget check after the cutover. They are measured as the budgets are, without the emoji images, in the pooled median of 15. [react-baseline.md](react-baseline.md) includes the emoji and was measured on another machine, so it is context and noise only, not a limit to meet. Those numbers come from one machine on one day, which [cutover-run-2.md](cutover-run-2.md) names, so a measurement taken elsewhere is compared with the previous release, built and measured in the same session.
- **Alternating, 15 samples, on AC power.** Measure the builds in turn (reference, build, reference, build): three runs of five rounds each, so each number is the median of 15. Follow the machine rules in [README.md](README.md): the machine stays awake and on AC power.
- **Per page.** Every page passes or fails on its own. Pages are never averaged.
- **Mobile profile.** Budgets apply to the mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser). Desktop numbers are tracked only, because they vary by 14 to 27% between runs on the baseline machine.
- **Without the emoji images.** Budget runs remove every Noto emoji image from **both** builds. These are the loading saucer on tool pages and the robot on home and in Image Converter's processing step. Until [#1204](https://github.com/boengai/csr-dev-tools/issues/1204) they came from `fonts.gstatic.com` (621.9 kB and 340.6 kB); now they are the site's own files, `/assets/flying-saucer-dxh<hash>.WEBP` (460.7 kB), `/assets/robot-dxh<hash>.WEBP` (109.3 kB) and `/assets/thinking-face-dxh<hash>.WEBP` (55.6 kB), which a run blocks with `page.route(…, route => route.abort())` in both builds (a build from before #1204 is blocked at `https://fonts.gstatic.com/s/e/notoemoji/**`).
  - Both builds drop the same images, for example with a build flag. Do not shorten a string inside a `.wasm` file, because that corrupts it. The React runs used the `data:` swap described in [react-baseline.md](react-baseline.md).
  - Check the result: the `requests` list in each build's bytes results has no request under `fonts.gstatic.com/s/e/notoemoji/` and none for the three files above.
  - Each build is also measured as shipped, in the same session, tracked only.
  - The site keeps the emoji. Removing them is for budget runs only ([How is UX parity proven?](https://github.com/boengai/csr-dev-tools/issues/24), [parity.md](../ux/parity.md)).

## Pages

The budgets apply to seven pages: home, Hash Generator, Escaped JSON Stringifier, Image Converter, UUID Generator, JSON Diff and Number Base Converter (`PERF_PAGES` in `e2e/perf/pages.ts`). The first three were the migration's spike.

## Budgets

Each limit is on the median of the build under test, against the reference median for the same page.

| Metric | Limit |
|--------|-------|
| FCP | at most 5% above the reference |
| LCP | at most 10% above the reference |
| Ready | at most 5% above the reference |
| Ready, repeat load | at most 10% above the reference |
| TBT | at most 50 ms above the reference |
| CLS | at most 0.01 |
| Lighthouse accessibility, best practices, SEO | no lower than the reference |

For context, the noise the React baseline recorded between runs is: FCP 1.9%, LCP 5.0%, Ready 0.9% and Ready on repeat load 4.8%. Every limit sits above it. TBT (0 to 27 ms) and CLS (0.000) are near zero today, so their limits are absolute. They catch WebAssembly compiling on the main thread and an empty root that fills in late.

Both the first load and the repeat load are budgeted. WebAssembly makes the first download larger and the repeat load cached, so leaving out either one hides a problem: a large module or a broken cache. A build that puts hashed files outside `/assets/` must ship a `_headers` cache rule for that path (see [README.md](README.md)).

For scale, on the baseline numbers for all seven pages, which include the emoji: 5% of FCP is about 150 ms, 10% of LCP is 490 to 700 ms, 5% of Ready is 230 to 290 ms, and 10% of the repeat load is about 105 ms.

### Tracked only

These are recorded beside the reference with no pass or fail:

- First result. It includes 50 to 400 ms of Playwright driving the page.
- Own bytes and requests, and third-party bytes. On slow 4G their cost already shows up in the budgeted timings.
- The Lighthouse performance score and Speed Index.
- Every desktop number.
- Each build measured as shipped, with its emoji images.
- Build time and output size.
- The uncompressed size of the main WebAssembly file ([Do tool pages prerender their body or only their head?](https://github.com/boengai/csr-dev-tools/issues/26)). No report table shows it. Read the file's size in `dist`, or its `decoded` entry in the `requests` list of the bytes results.

## When a session counts

Discard a session and measure again if any of these happens. A rule that names React reads "the reference build" now.

- **CPU index.** On any page, the two builds' pooled mobile CPU index medians, as printed by `report.ts`, differ by more than 5%. This is Lighthouse's `benchmarkIndex`.
- **Power or sleep.** The machine was not on AC power throughout, or it slept. The harness does not record this. On macOS, keep `pmset -g batt` output from before and after each run, and check `pmset -g log` for sleep and wake events during the run.
- **Noisy reference runs.** The reference's three run medians spread by more than twice the baseline noise on any budgeted page: FCP over 3.8%, LCP over 10%, Ready over 1.8%, or Ready on repeat load over 9.6%.
  - Spread is the highest of the three run medians minus the lowest, divided by the lowest. This is how the baseline's Noise table was computed.
  - The pooled report does not show per-run medians. Run `node e2e/perf/report.ts <run>.json` once per reference file, or read `lighthouse[page].mobile.metrics.{fcp,lcp}.median` and `usable[page].{ready,repeatReady}.median` from each file.
  - **One exception: the React build's Image Converter LCP.** Its single loads landed near 4,210, 4,520 or 4,780 ms, so its run medians spread about 6 to 13% in every spike session, whatever the session's quality. The frozen React numbers carry this exception; a reference built from the Dioxus tree is judged by the general rule.
    - If it is the only reference number over its limit, the session still counts.
    - Image Converter's LCP budget is then checked against the reference's **lowest** run median, the strictest of the three, instead of its pooled median.
    - The CPU index and power rules still apply.
    - Decided in [Go or no-go?](https://github.com/boengai/csr-dev-tools/issues/19), which ADR-0031 records.

## What a miss means

The migration's spike treated every budget as a stop condition, with a remedy order for FCP and LCP: a WebAssembly preload, a smaller or split module, then a placeholder ([Do tool pages prerender their body or only their head?](https://github.com/boengai/csr-dev-tools/issues/26), [Go or no-go?](https://github.com/boengai/csr-dev-tools/issues/19), ADR-0031). That is over. Today:

- **At the end of a batch of work that changes the app shell or how Tools load**, and on any pull request that does, the budgets are re-measured by hand against the previous release. A miss opens an issue; it does not stop other work.
- **A remedy for a miss** is adopted only if Ready after it is no more than 1% above Ready before it, and First result after it is no more than 3.6% above (twice its baseline noise of 1.8%). A placeholder can make Ready come too early, so First result is the check against that. Before and after are measured like the budgets: in one session, alternating, three runs of five rounds, medians of 15.
- **A tracked number** never blocks a pull request.
- **A byte miss** is caught by CI, below.

## CI byte check

Timings on a CI runner are noisy and cannot be compared with a baseline, so the check CI runs is on bytes, which do not vary between runs. It is part of the `dioxus` check, which runs on pull requests into `main` and `develop`. The Lighthouse workflow was removed with the React app, so nothing in CI measures performance or SEO scores any more ([ADR-0041](../adr/0041-retire-the-react-app.md)); accessibility (axe) is still checked by the Playwright run.

- **Byte check.** For every page, home and all 84 tool pages, it measures the site's own compressed first-load bytes, read from the build (see "How it is measured" below), and fails a pull request if either:
  - the page grew by more than 2% over the base branch, or
  - the page is over its ceiling in the committed ceiling file, `docs/perf/byte-ceilings.json`.

  The 2% rule catches a sudden jump, and the ceiling file stops slow creep. A planned jump gets the `bytes-jump-accepted` label from the maintainer, added after its last commit: the 2% rule then warns instead of failing, and the ceilings still hold. The ceiling file is a gate file ([ADR-0036](../adr/0036-mechanical-gates-keep-slop-out-of-develop.md)): to raise a ceiling, open a `gates` pull request of its own, so review sees the change. A `port` or `shell` pull request only adds rows for its own Tool.

  The wasm modules, Engine bridge files and worker files get rows under the same rules ([docs/quality/gates.md](../quality/gates.md) "Byte ceilings"). Every page gets its ceiling from the pull request that first ships it.
- **How it is measured.** It does not use the harness, whose `measure.ts` runs Lighthouse every round on seven pages. Instead it reads the build ([docs/quality/gates.md](../quality/gates.md) "Byte ceilings"). A page's bytes are the brotli sizes of its HTML, the same-origin files the HTML loads, the main wasm module, and each module its early-fetch `<meta>` lists in `content`: the main module, and the Tool's own module when it is at most 128 KiB uncompressed ([docs/quality/gates.md](../quality/gates.md) "Head-stamped pages"). That is not the harness's "Own total": it misses what a page fetches only after it starts. The script starts some modules later and the page's row does not count them: a Tool's module over 128 KiB, the CodeMirror bridge it needs, and the home page's dashboard and default-widgets modules (`data-later`). Each has a row of its own instead (`wasm:<Tool entry>`, `bridge:<name>`), under the same two limits.
- **Timing budgets** are checked by hand with the harness, at the milestones above.

These rules have no ADR of their own. The numbers are cheap to change, so this file and the issues are the record. ADR-0031 cites the Image Converter LCP exception because the go decision depended on it.
