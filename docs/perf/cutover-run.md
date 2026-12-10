# The cutover budget run

The seven-page budget run that [budgets.md](budgets.md) requires before cutover ("After go"), for [cutover: commit the seven-page performance budget run against React](https://github.com/boengai/csr-dev-tools/issues/970), measured 2026-12-09. The method is [README.md](README.md)'s and [budgets.md](budgets.md)'s, unchanged: the harness in `e2e/perf/` ran as it is on `develop`.

## Answer

> **Superseded.** The fixes for these four issues landed and the run was repeated: the Dioxus build passes all 49 cells in the second run, [cutover-run-2.md](cutover-run-2.md). This report stays as it was, as history, apart from this note and the clock check and the `PATH` note under "Repeating the run".

**The Dioxus build does not pass the budgets.** Four groups of budgets miss on a valid session, and each has its own issue. TBT, CLS and the three Lighthouse scores pass on all seven pages.

| Miss | Pages | Dioxus against React | Limit | Issue |
|------|-------|---------------------:|------:|-------|
| Ready on repeat load | all seven | +13.9% to +153.1% | +10% | [#993](https://github.com/boengai/csr-dev-tools/issues/993) |
| FCP, LCP and Ready | home | +12.7%, +52.7%, +52.6% | +5%, +10%, +5% | [#994](https://github.com/boengai/csr-dev-tools/issues/994) |
| Ready | Escaped JSON Stringifier, JSON Diff | +12.3%, +10.0% | +5% | [#995](https://github.com/boengai/csr-dev-tools/issues/995) |
| FCP | Number Base Converter | +12.7% | +5% | [#996](https://github.com/boengai/csr-dev-tools/issues/996) |

Thirteen of the 49 page-and-budget cells miss. Every miss is over its limit in all three runs ("Each miss, run by run"), so none is noise. Nothing was optimised in this task.

The repeat-load miss has one measured cause. The Dioxus build's `_headers` holds the CSP and nothing else, so its hashed files under `/assets/` are revalidated on every load, where React's `_headers` marks them immutable. With React's one rule added to a copy of the Dioxus build ("Tracked only: the cache rule"), repeat Ready falls to 812 to 968 ms on every page, 21 to 31% under React.

## What was measured

- **React**: `main` at `b23d97fd`. It differs from the baseline's `c3983f81` by the fixes `main` took since, and every number is against `b23d97fd`, measured in this session.
- **Dioxus**: `develop` at `e1eeb95a`, built with `crates/gates/scripts/build-dioxus.sh` (dx 0.7.10 release with `--wasm-split`, wasm-bindgen CLI 0.2.117, then the head stamper), which is what the preview deploy builds. `dist` is 229 files, 110,270,969 bytes; the main wasm is 727,086 bytes uncompressed, 281,584 compressed.
- **Machine**: AMD Ryzen 7 7800X3D, 12 CPUs and 20 GB visible to WSL2 (Linux 6.18). Chromium 156.0.8078.4 (Playwright), Lighthouse 13.6.0, Node 24.5.0, harness at commit `e1eeb95a`. This is not the baseline's M3 Pro, which is why the budgets compare builds inside one session and never against the baseline tables.
- **When**: 2026-12-09, 17:24 to 21:13 (+07). Load average at the start 0.66.
- **Samples**: three runs of five rounds for each build, alternating React, Dioxus, React, Dioxus, React, Dioxus, so every number is the median of 15. No measurement failed in any of the six runs. The raw results are in [runs/cutover/](runs/cutover/), and `node e2e/perf/report.ts` over them gives [report.md](runs/cutover/report.md).

### Which targets, and why

**Local production builds of both, served by the harness's `pages-server.ts`**, not the deployed preview against production.

- [README.md](README.md) measures a built `dist` and has no option for a remote site. [react-baseline.md](react-baseline.md) ("What to know", item 5) measured the CDN against the local server and found the CDN 4.4 to 4.6% slower to Ready, so a deployed Dioxus preview against a local React build, or the reverse, would put that difference into the verdict.
- The emoji images have to be removed from both builds, and a deployment cannot be edited.
- The preview was checked as the same thing: a Tool page and a hashed `.wasm` both answer `cache-control: public, max-age=0, must-revalidate`, which is what `pages-server.ts` sends for a build whose `_headers` has no cache rule, so the local serve reproduces what the preview does.

### Without the emoji images

Both builds were measured with every Noto emoji image removed, as budgets.md requires. The unchanged `dist` of each was kept, and measured as shipped afterwards ("Tracked only").

- **React** (`dist/assets/NotoEmoji-*.js`, two places): the prefix `https://fonts.gstatic.com/s/e/notoemoji/latest/` replaced by `data:image/webp;base64,UklGRg#`, as react-baseline.md describes.
- **Dioxus** (`app_bg-*.wasm`, one place, the string `NotoEmoji` builds its URL from): the same prefix replaced by a `data:` URL of **the same length**, `data:image/webp;base64,UklGRgAAAAAAAAAAAAAAAAA#`, so no byte of the module moves. [strip-emoji-dioxus.mjs](runs/cutover/strip-emoji-dioxus.mjs) does it and fails if it finds nothing to replace. Nothing else holds the string.
- **Checked**: none of the six budget runs' `requests` lists has a request under `fonts.gstatic.com/s/e/notoemoji/` (the two as-shipped runs have them).

### Served as deployed

`dist/assets/ort-wasm-*.wasm` was deleted from the React build, as the deploy workflows do. Each build keeps its own `_headers`. React's holds an immutable cache rule for `/assets/*`; Dioxus's, written by the stamper, holds the CSP.

## Results

Medians of 15 on the mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser). Each cell is React, then Dioxus. The raw tables (Lighthouse, bytes, desktop, Speed Index) are in [report.md](runs/cutover/report.md); this table is [budget-check.md](runs/cutover/budget-check.md), the output of [budget-check.mjs](runs/cutover/budget-check.mjs), which applies budgets.md to the six files.

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | Accessibility / best practices / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,250 → 3,664 (+12.7%) ❌ | 5,359 → 8,184 (+52.7%) ❌ | 5,207 → 7,944 (+52.6%) ❌ | 1,246 → 3,153 (+153.1%) ❌ | 38 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **miss** |
| hash-generator | 3,007 → 3,084 (+2.6%) ✅ | 5,177 → 4,365 (-15.7%) ✅ | 5,064 → 4,028 (-20.4%) ✅ | 1,169 → 1,888 (+61.6%) ❌ | 39 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **miss** |
| escaped-json-stringifier | 3,010 → 3,092 (+2.7%) ✅ | 5,546 → 4,632 (-16.5%) ✅ | 5,036 → 5,656 (+12.3%) ❌ | 1,214 → 2,525 (+108.0%) ❌ | 134 → 55 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **miss** |
| image-converter | 3,016 → 3,090 (+2.4%) ✅ | 4,860 → 4,956 (+2.0%) ✅ | 4,553 → 4,627 (+1.6%) ✅ | 1,160 → 1,892 (+63.2%) ❌ | 0 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **miss** |
| uuid-generator | 3,022 → 3,091 (+2.3%) ✅ | 6,458 → 4,515 (-30.1%) ✅ | 5,032 → 4,183 (-16.9%) ✅ | 1,177 → 1,896 (+61.1%) ❌ | 37 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **miss** |
| json-diff-checker | 3,004 → 3,090 (+2.9%) ✅ | 5,504 → 4,551 (-17.3%) ✅ | 5,006 → 5,506 (+10.0%) ❌ | 1,223 → 2,539 (+107.7%) ❌ | 158 → 65 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **miss** |
| number-base-converter | 3,008 → 3,388 (+12.7%) ❌ | 5,033 → 3,694 (-26.6%) ✅ | 4,901 → 3,307 (-32.5%) ✅ | 1,169 → 1,333 (+13.9%) ❌ | 30 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **miss** |

Image Converter's React LCP spread stayed within 10% (4.9%), so its pooled median is the reference and the "Noisy React runs" exception for it was not needed.

### Each miss, run by run

Run medians of 5, runs a, b and c. The re-check for noise that budgets.md asks for (it is this run's own test, not a rule in budgets.md): a miss that is noise would come in under its limit in at least one run.

| Page | Metric | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Limit |
| --- | --- | --- | --- | --- | --- |
| home | FCP | 3,262 / 3,233 / 3,224 | 3,664 / 3,645 / 3,680 | +12.3% / +12.7% / +14.1% | +5% |
| home | LCP | 5,374 / 5,337 / 5,337 | 8,201 / 8,164 / 8,219 | +52.6% / +53.0% / +54.0% | +10% |
| home | Ready | 5,213 / 5,206 / 5,206 | 7,918 / 7,944 / 7,960 | +51.9% / +52.6% / +52.9% | +5% |
| home | Ready, repeat | 1,257 / 1,224 / 1,205 | 3,153 / 3,140 / 3,200 | +150.8% / +156.6% / +165.6% | +10% |
| hash-generator | Ready, repeat | 1,190 / 1,163 / 1,154 | 1,887 / 1,880 / 1,901 | +58.6% / +61.7% / +64.7% | +10% |
| escaped-json-stringifier | Ready | 5,040 / 5,033 / 5,045 | 5,662 / 5,642 / 5,691 | +12.3% / +12.1% / +12.8% | +5% |
| escaped-json-stringifier | Ready, repeat | 1,214 / 1,213 / 1,227 | 2,518 / 2,494 / 2,572 | +107.4% / +105.7% / +109.6% | +10% |
| image-converter | Ready, repeat | 1,174 / 1,157 / 1,141 | 1,892 / 1,886 / 1,906 | +61.2% / +63.0% / +67.1% | +10% |
| uuid-generator | Ready, repeat | 1,187 / 1,172 / 1,177 | 1,896 / 1,891 / 1,922 | +59.8% / +61.3% / +63.4% | +10% |
| json-diff-checker | Ready | 5,016 / 5,036 / 4,982 | 5,506 / 5,499 / 5,532 | +9.8% / +9.2% / +11.0% | +5% |
| json-diff-checker | Ready, repeat | 1,223 / 1,229 / 1,212 | 2,532 / 2,527 / 2,566 | +107.1% / +105.7% / +111.8% | +10% |
| number-base-converter | FCP | 3,019 / 3,002 / 3,003 | 3,398 / 3,376 / 3,391 | +12.5% / +12.5% / +12.9% | +5% |
| number-base-converter | Ready, repeat | 1,187 / 1,154 / 1,169 | 1,338 / 1,317 / 1,343 | +12.7% / +14.1% / +14.8% | +10% |

The smallest miss is Number Base Converter's repeat Ready: +12.7% in its best run and +13.9% pooled, against a limit of +10% and a baseline noise of 4.8%. The closest pass is JSON Diff's FCP, +2.9% against +5%.

## Does the session count?

budgets.md's three reasons to discard a session, checked:

- **CPU index.** The two builds' pooled mobile CPU index medians differ by 0.2% to 2.9% on every page (limit 5%): home 3,144 / 3,181, Hash Generator 3,118 / 3,199, Escaped JSON Stringifier 3,177 / 3,159, Image Converter 3,154 / 3,148, UUID Generator 3,198 / 3,109, JSON Diff 3,156 / 3,187, Number Base Converter 3,183 / 3,174 (React / Dioxus).
- **Noisy React runs.** React's three run medians spread by at most 2.0% on FCP (limit 3.8%), 4.9% on LCP (10%), 1.1% on Ready (1.8%) and 4.4% on repeat Ready (9.6%). Dioxus's three run medians spread by at most 1.9%, 1.5%, 1.3% and 3.1% on the same four.
- **Power or sleep.** The machine is a desktop CPU on mains power, and WSL2 cannot report a power source, so this is not recorded. The load sampler wrote a line every 30 s for the whole session with no gap over 32 s ([load.txt](runs/cutover/load.txt)), so the machine did not sleep.

### Other programs on the machine

The session was **not on an idle machine.** `develop`'s other agents run on it, and the owner's own programs too. The harness held `flock /tmp/claude-1000/heavy-build.lock` for each measuring run, which stops other agents' builds but not their other work. [load.txt](runs/cutover/load.txt) records the load average and the three busiest processes every 30 s:

- The median load average was 1.07 and the highest 8.17, on 12 CPUs.
- **17:27 to 18:36**: another program used 2 to 113% of a core (median about 30%, mostly 0.4 to 0.8). From **18:36 to 18:50**, in React's second run, a second program used up to 3.7 cores and the load average reached 8.2.
- **20:07 to 20:14**, in Dioxus's third run, a program used 1.3 to 2.8 cores; the load average reached 4.6.
- Two more load-average peaks, 4.2 at 18:24 and 5.8 at 19:41, are dominated by the harness's own Chromium, so they are not counted as other programs.
- 38 of 480 samples show another program at 100% of a core or more.

Measurements under CPU contention are not valid, so this is checked in the results, not assumed. The two contended runs agree with their quiet siblings: on any page, React's three runs differ by at most 2.0% on FCP, 4.9% on LCP, 1.1% on Ready and 4.4% on repeat Ready, and Dioxus's by at most 1.9%, 1.5%, 1.3% and 3.1%. The run-average CPU index fell lowest in exactly those runs (React b 3,067 against 3,121 and 3,211; Dioxus c 3,011 against 3,174 and 3,217), which is probably the contention showing, and it stays inside the 5% rule. Nothing at that size changes a miss: the smallest is 3.9 points over its limit, and the closest pass, 2.1 points under (JSON Diff FCP), is about the size of the largest run-to-run FCP spread.

**A re-run in a quiet hour is unlikely to change a verdict**, and would be the way to settle it. "Repeating the run" gives the commands.

## Why the misses, and what they are not

Leads for the issues, not fixes. Only the first is measured as a cause.

- **Repeat Ready, all seven pages.** No cache rule for `/assets/`. See the next section. [#993](https://github.com/boengai/csr-dev-tools/issues/993), which belongs with [#971](https://github.com/boengai/csr-dev-tools/issues/971).
- **Home.** First load is 907.5 kB of own bytes in 12 requests, 860.5 kB of it WebAssembly in 8 requests (the main module, the dashboard module and the six widgets' Tool modules), against React's 410.8 kB in 85 requests. [#994](https://github.com/boengai/csr-dev-tools/issues/994).
- **Escaped JSON Stringifier and JSON Diff.** Ready waits for CodeMirror's `.cm-content`. The editor bridge, 125.0 kB compressed, comes on top of the main module and the Tool's module, and only the main module is early-fetched; own bytes are 562.6 and 549.0 kB against 386.1 and 382.1 kB. LCP on both is 16.5 and 17.3% *better* than React, so it is Ready alone. [#995](https://github.com/boengai/csr-dev-tools/issues/995).
- **Number Base Converter FCP.** It is the only one of the seven whose Tool module is at most 128 KiB (118,215 bytes), so its page's `wasm-early-fetch` meta lists that module as well as the main one; the other five Tool pages list the main module alone. The module is 50.3 kB compressed, about 270 ms at 1,474.56 kbps, and its FCP is about 300 ms later than the other pages' (3,388 against 3,084 to 3,092). Its Ready and LCP are 32.5% and 26.6% better than React. [#996](https://github.com/boengai/csr-dev-tools/issues/996).

## Tracked only

### The cache rule (a diagnostic, not a budget)

A copy of the no-emoji Dioxus build with React's rule put in front of the CSP in its `_headers`:

```
/assets/*
  Cache-Control: public, max-age=31536000, immutable
```

Three rounds of all seven pages, in the same session straight after the budget runs ([dioxus-e1eeb95a-cache-diagnostic.json](runs/cutover/dioxus-e1eeb95a-cache-diagnostic.json)). Repeat Ready, ms:

| Page | React | Dioxus as built | Dioxus with the rule |
| --- | --: | --: | --: |
| home | 1,246 | 3,153 | 941 |
| hash-generator | 1,169 | 1,888 | 863 |
| escaped-json-stringifier | 1,214 | 2,525 | 922 |
| image-converter | 1,160 | 1,892 | 865 |
| uuid-generator | 1,177 | 1,896 | 865 |
| json-diff-checker | 1,223 | 2,539 | 968 |
| number-base-converter | 1,169 | 1,333 | 812 |

It does not change the cold-load numbers, as expected (Ready 7,957, 4,078, 5,704, 4,641, 4,190, 5,526 and 3,325 ms, within 1.3% of the budget runs). Nothing in `develop` changed.

### Each build as shipped, with its emoji images

Three rounds of each, React then Dioxus ([report-tracked.md](runs/cutover/report-tracked.md)). Medians of 3, React → Dioxus. These pull the emoji images from the live `fonts.gstatic.com`, which the budget runs avoid, so single loads reach 14 to 17 s in Dioxus's results (the ranges are in the report) and the medians are noisy. One Image Converter measurement in the Dioxus as-shipped run failed (`usable 3/3 image-converter: page.waitForLoadState: Timeout 30000ms exceeded`, waiting for the network to go quiet); the other two samples are reported, and the budget runs, which have no live image requests, had no failure in any of their 672 measurements.

| Page | FCP ms | LCP ms | Ready ms | Ready, repeat ms |
| --- | --- | --- | --- | --- |
| home | 3,289 → 3,692 (+12.2%) | 6,403 → 9,074 (+41.7%) | 5,944 → 8,766 (+47.5%) | 1,278 → 3,204 (+150.8%) |
| hash-generator | 3,044 → 3,127 (+2.7%) | 5,977 → 4,757 (-20.4%) | 5,787 → 4,346 (-24.9%) | 1,237 → 1,913 (+54.6%) |
| escaped-json-stringifier | 3,083 → 3,250 (+5.4%) | 6,341 → 5,368 (-15.3%) | 5,790 → 6,798 (+17.4%) | 1,261 → 2,541 (+101.5%) |
| image-converter | 3,055 → 3,127 (+2.3%) | 5,038 → 5,902 (+17.2%) | 4,682 → 5,011 (+7.0%) | 1,186 → 1,915 (+61.4%) |
| uuid-generator | 3,061 → 3,118 (+1.9%) | 7,272 → 5,020 (-31.0%) | 5,750 → 4,542 (-21.0%) | 1,202 → 1,922 (+59.9%) |
| json-diff-checker | 3,066 → 3,101 (+1.2%) | 6,301 → 5,075 (-19.5%) | 5,721 → 6,112 (+6.8%) | 1,251 → 2,564 (+104.9%) |
| number-base-converter | 3,054 → 3,426 (+12.2%) | 5,786 → 3,730 (-35.5%) | 5,619 → 3,358 (-40.2%) | 1,213 → 1,352 (+11.5%) |

### The rest

- **First result** (no-emoji, medians of 15, React → Dioxus, ms): home 5,392 → 9,342; Hash Generator 7,253 → 4,432; Escaped JSON Stringifier 5,482 → 6,086; Image Converter 4,831 → 4,826; UUID Generator 6,288 → 4,187; JSON Diff 8,268 → 6,001; Number Base Converter 6,492 → 3,693.
- **Own bytes and requests, third party, and every desktop number**: [report.md](runs/cutover/report.md). Own total, first load, kB compressed: home 410.8 → 907.5; Hash Generator 395.3 → 391.5; Escaped JSON Stringifier 386.1 → 562.6; Image Converter 255.0 → 502.7; UUID Generator 400.5 → 417.0; JSON Diff 382.1 → 549.0; Number Base Converter 378.7 → 379.4.
- **The main WebAssembly file**: 727,086 bytes uncompressed (the input to [Go or no-go?](https://github.com/boengai/csr-dev-tools/issues/19)).
- **Build time**, one build each, wall-clock, so not the median of three that README.md asks for: the Dioxus build 7 min 26 s from an empty `CARGO_TARGET_DIR` (Rust dependencies cached in the registry), and React's `pnpm build` 2 min, `wasm-pack` output included. Output: 110.3 MB in 229 files for Dioxus, 34.8 MB in 424 files for React (`dist/assets/ort-wasm-*.wasm` already removed).

## Known limits

- **The machine was not quiet** (above). The verdicts do not depend on it, and the raw files and the load log are committed so that they can be read again.
- **Power source** cannot be read under WSL2 and is recorded as a desktop on mains, not measured.
- **The machine is not the baseline's**, so no number here is comparable with [react-baseline.md](react-baseline.md). React's FCP is about 3.0 s against the baseline's 2.9 s and its repeat Ready about 1.2 s against 1.05 s, and its TBT is higher here (0 to 158 ms against 0 to 27 ms), because the CPU differs.
- **Emoji removal in the Dioxus build is a same-length swap of the URL prefix in the built `.wasm`**, not a build flag. Its image fails to decode, as React's does after its swap, and neither build requests anything for it.
- **Chromium only**, as the harness is. A real Safari or iPhone check of the early fetch is still owed by [wasm-early-fetch.md](wasm-early-fetch.md).
- **One build of each**, from one checkout; the 3 × 5 samples are repeat loads of the same files. A second build was not compared (README.md notes the `dist` hash only repeats on the same paths).
- **The page list is the seven baseline pages.** The other 78 tools' first loads are checked by the byte check, not by timing.

## Repeating the run

From a clean checkout of `develop`, with the tools CI uses, under the machine rules in [README.md](README.md):

Check the clock first, because every number below is in milliseconds of it. It has to run true for two minutes, and again if the session starts later:

```bash
python3 docs/perf/runs/check-clock.py   # CLOCK_MONOTONIC against CLOCK_MONOTONIC_RAW: expect 1.000, exit 0
```

It reads 1.000 on a machine whose clock is not being slewed. On WSL2 it did not before the second run: Windows had never synced, and two time sources fought over the WSL clock (rate 1.03 to 1.08, `NO_FCP` errors and 60 s timeouts in Lighthouse). A rate off by more than 0.03% in any window means stop: sync Windows' clock and check again. During the session, `check-clock.py --log clock.txt` logs it every 30 s, as [cutover-run-2.md](cutover-run-2.md) does.

```bash
# One checkout per build: the harness and Dioxus from `develop`, React from `main`.
git worktree add --detach ../react-main origin/main

# Dioxus (the preview's build), then the emoji images out of a copy
pnpm install --frozen-lockfile && pnpm run dioxus:assets && pnpm run dioxus:workers
DIOXUS_ASSETS_BUILT=1 crates/gates/scripts/build-dioxus.sh . dist-dioxus
node docs/perf/runs/cutover/strip-emoji-dioxus.mjs dist-dioxus dist-dioxus-noemoji

# React, built as react-baseline.md says in its own checkout, then its emoji prefix swapped
(cd ../react-main && pnpm install --frozen-lockfile && pnpm build && rm dist/assets/ort-wasm-*.wasm \
  && sed -i 's#https://fonts.gstatic.com/s/e/notoemoji/latest/#data:image/webp;base64,UklGRg\##g' dist/assets/NotoEmoji-*.js)

# Three runs of five rounds each, alternating, all in one session, from the `develop` checkout
for run in a b c; do
  node e2e/perf/measure.ts ../react-main/dist react-$run.json --site "React <commit>, no emoji" --runs 5
  node e2e/perf/measure.ts dist-dioxus-noemoji dioxus-$run.json --site "Dioxus <commit>, no emoji" --runs 5
done
node docs/perf/runs/cutover/budget-check.mjs react-{a,b,c}.json -- dioxus-{a,b,c}.json
```

`pnpm run dioxus:workers` stops with an error unless a wasm-bindgen CLI at the version in `Cargo.lock` (0.2.117 at the time) is on the `PATH`; `dx` keeps a copy in its tools folder (`~/.local/share/.dx/tools/wasm-bindgen-<version>/`).

Playwright's Chromium needs its system libraries on the path where they are not installed. `jq` is not needed when `dioxus:assets` and `dioxus:workers` are run first and `DIOXUS_ASSETS_BUILT=1` is set.

## Files

All in [runs/cutover/](runs/cutover/):

| File | What |
|------|------|
| `react-b23d97fd-{a,b,c}.json`, `dioxus-e1eeb95a-{a,b,c}.json` | the six budget runs, emoji removed |
| `report.md`, `budget-check.md` | the harness's tables over those six, and budgets.md applied to them |
| `react-b23d97fd-shipped.json`, `dioxus-e1eeb95a-shipped.json` | each build as shipped, three rounds |
| `dioxus-e1eeb95a-cache-diagnostic.json` | the build with the `/assets/*` rule, three rounds |
| `report-tracked.md` | the harness's tables over the last three |
| `load.txt` | load average and the busiest processes, every 30 s, for the whole session |
| `budget-check.mjs`, `strip-emoji-dioxus.mjs` | the two small programs this run added (`budget-check.mjs` refuses a run with a failed or missing measurement and says whether the session counts) |
