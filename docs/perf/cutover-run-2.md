# The second cutover budget run

The seven-page budget run of [cutover-run.md](cutover-run.md), repeated after the fixes for [#993](https://github.com/boengai/csr-dev-tools/issues/993), [#994](https://github.com/boengai/csr-dev-tools/issues/994), [#995](https://github.com/boengai/csr-dev-tools/issues/995) and [#996](https://github.com/boengai/csr-dev-tools/issues/996), for [cutover: commit the seven-page performance budget run against React](https://github.com/boengai/csr-dev-tools/issues/970). Measured 2026-12-11, 01:01 to 04:44 (+07). The method is [README.md](README.md)'s, [budgets.md](budgets.md)'s and the first run's, with the differences listed under "What differs from the first run". The first run's report stays as it was, as history.

## Answer

**The Dioxus build passes all 49 page-and-budget cells, and the session counts** by budgets.md's rules (the CPU index, the noisy React runs, power and sleep: "Does the session count?"). No measurement failed in the three runs of either build, nor in the two as-shipped runs. The 13 cells the first run missed all pass in the pooled median of 15, and in each of the three runs but one: Number Base Converter's FCP is +5.48% in run b ("First paint", "The first run's 13 missed cells").

Two things in that verdict are less comfortable than the table:

1. **First paint on the six Tool pages only just passes**: +4.15% to +4.96% against a limit of +5%. Image Converter passes by 0.04 points (1.1 ms: 3,111 against a limit of 3,112 ms), Number Base Converter by 0.18 points (5.3 ms), and **four of the six pages were over 5% in at least one of the three runs** ("First paint"). Nothing is a miss by the rule, which judges the median of 15, but the margin is smaller than the clock's disturbance in the later runs, so treat Image Converter's FCP as a tie with its limit, not as a comfortable pass.
2. **The machine's clock misbehaved before and during the session** ("The clock"). Two earlier attempts at this session were discarded for it. This one started when the clock ran true, and stayed within 0.03% of true until about 03:10; from then it swung by up to 0.8% in alternating directions, mostly during Dioxus's third run. The first run's clock was never checked.

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | Accessibility / best practices / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,191 → 3,099 (-2.9%) ✅ | 5,285 → 4,865 (-8.0%) ✅ | 5,186 → 4,565 (-12.0%) ✅ | 1,181 → 805 (-31.8%) ✅ | 28 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,963 → 3,104 (+4.8%) ✅ | 5,128 → 3,736 (-27.1%) ✅ | 5,013 → 3,434 (-31.5%) ✅ | 1,126 → 780 (-30.7%) ✅ | 28 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,962 → 3,097 (+4.6%) ✅ | 5,469 → 4,665 (-14.7%) ✅ | 5,008 → 4,477 (-10.6%) ✅ | 1,159 → 850 (-26.6%) ✅ | 86 → 38 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,964 → 3,111 (+4.96%) ✅ | 4,843 → 4,445 (-8.2%) ✅ | 4,512 → 4,134 (-8.4%) ✅ | 1,120 → 785 (-29.9%) ✅ | 0 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| uuid-generator | 2,971 → 3,107 (+4.6%) ✅ | 6,326 → 3,739 (-40.9%) ✅ | 4,976 → 3,578 (-28.1%) ✅ | 1,135 → 788 (-30.6%) ✅ | 22 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,969 → 3,092 (+4.1%) ✅ | 5,426 → 4,509 (-16.9%) ✅ | 4,938 → 4,406 (-10.8%) ✅ | 1,162 → 863 (-25.7%) ✅ | 115 → 50 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,956 → 3,098 (+4.8%) ✅ | 4,923 → 3,699 (-24.8%) ✅ | 4,839 → 3,364 (-30.5%) ✅ | 1,118 → 776 (-30.6%) ✅ | 18 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Medians of 15 on the mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser), React then Dioxus. This table is [budget-check.md](runs/cutover-2/budget-check.md), the output of the first run's unchanged [budget-check.mjs](runs/cutover/budget-check.mjs) over the six files, with the TBT and CLS detail dropped and Image Converter's FCP shown to two decimals; the harness's own tables are in [report.md](runs/cutover-2/report.md). The three Lighthouse scores are equal on every page. Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference and the "Noisy React runs" exception was not needed.

## What was measured

- **React**: `main` at `71b08346`.
- **Dioxus**: `develop` at `cbc539c6`, built with `crates/gates/scripts/build-dioxus.sh` (dx 0.7.10 release with `--wasm-split`, wasm-bindgen CLI 0.2.117, then the head stamper). `dist` is 229 files, 109,067,707 bytes; the main wasm, `app_bg-dxh<hash>.wasm`, is 746,917 bytes uncompressed (727,086 in the first run, +2.7%), 241,555 compressed with brotli at quality 11.
- **Harness**: `e2e/perf` at `cbc539c6`, unchanged since the first run's `e1eeb95a`. Chromium 156.0.8078.4, Lighthouse 13.6.0 (`lighthouse@13.6.0` through `pnpm dlx`), Node 24.5.0; React's build used wasm-pack 0.15.1 and wasm-opt 129 (the first run's wasm-pack version was not recorded). Same machine as the first run: AMD Ryzen 7 7800X3D, 12 CPUs and 20 GB visible to WSL2.
- **After the builds**, `develop` moved on by five commits (two syncs from `main`, their merge and two test commits) and `main` by one. Together they change only `e2e/toast-focus.spec.ts`, a Playwright spec that no build ships. Nothing the builds contain changed, so neither was rebuilt.
- **Targets, without the emoji images, served as deployed**: as in the first run. Local production builds of both, served by the harness's `pages-server.ts`; every Noto emoji image removed from both (React: the URL prefix in `NotoEmoji-*.js`, 2 places; Dioxus: the same-length swap in `app_bg-*.wasm`, 1 place, by [strip-emoji-dioxus.mjs](runs/cutover/strip-emoji-dioxus.mjs), which still finds its target in today's names); `dist/assets/ort-wasm-*.wasm` deleted from React; each build keeps its own `_headers`. The unchanged `dist` of each was kept. None of the six budget runs' `requests` lists has a request under `fonts.gstatic.com/s/e/notoemoji/`; the two as-shipped runs have 8 each.
- **Headers, checked before measuring** with real response headers from `pages-server.ts` over HTTP/2: the Dioxus `_headers` now starts with `/assets/*` and `Cache-Control: public, max-age=31536000, immutable` (#1001, with every file under `/assets/` carrying a content hash, #1000 and #1003) and then the CSP for `/*`. A hashed `.wasm`, the main script and a Tool module under `/assets/` answer `cache-control: public, max-age=31536000, immutable`; the home page and a Tool page answer `public, max-age=0, must-revalidate`. React's hashed `.wasm` and pages answer the same two.
- **Samples**: three runs of five rounds for each build, alternating React, Dioxus, React, Dioxus, React, Dioxus, so every number is the median of 15. Each pair ran as one step of [run-step.sh](runs/cutover-2/run-step.sh), seconds after the one before, holding the machine's heavy-build lock. The load, the clock and the memory were logged every 30 s. The raw results are in [runs/cutover-2/](runs/cutover-2/).
- **Smoke test**: one round on home and Hash Generator for each build ran before the session, with no failure and no emoji request. Its numbers were thrown away.

## First paint

The per-run table, because the margins are small. Run medians of 5 (a, b, c), and the pooled median of 15 that the budget judges.

| Page | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Pooled (limit +5%) | Margin to the limit |
| --- | --- | --- | --- | --- | --: |
| home | 3,197 / 3,182 / 3,191 | 3,099 / 3,097 / 3,101 | -3.08% / -2.66% / -2.82% | -2.88% ✅ | 251.5 ms |
| hash-generator | 2,972 / 2,961 / 2,948 | 3,110 / 3,104 / 3,091 | +4.65% / +4.80% / +4.83% | +4.75% ✅ | 7.3 ms |
| escaped-json-stringifier | 2,968 / 2,955 / 2,962 | 3,092 / 3,101 / 3,111 | +4.18% / +4.96% / +5.01% (over: c) | +4.56% ✅ | 13.2 ms |
| image-converter | 2,970 / 2,964 / 2,957 | 3,119 / 3,103 / 3,111 | +5.04% / +4.69% / +5.23% (over: a c) | +4.96% ✅ | 1.1 ms |
| uuid-generator | 2,955 / 2,974 / 2,974 | 3,115 / 3,104 / 3,101 | +5.39% / +4.38% / +4.27% (over: a) | +4.59% ✅ | 12.1 ms |
| json-diff-checker | 2,971 / 2,956 / 2,969 | 3,100 / 3,098 / 3,088 | +4.33% / +4.78% / +4.02% | +4.15% ✅ | 25.3 ms |
| number-base-converter | 2,956 / 2,948 / 2,967 | 3,097 / 3,109 / 3,094 | +4.78% / +5.48% / +4.30% (over: b) | +4.82% ✅ | 5.3 ms |

Run by run, Dioxus is over +5% in a, b or c for Escaped JSON Stringifier (c, by 0.01 points), Image Converter (a and c), UUID Generator (a) and Number Base Converter (b). Each is inside it in the other runs and in the pooled median, which is what budgets.md judges. Home is 2.9% *better* than React.

**Why it is tighter than the first run.** On the five Tool pages that passed FCP in the first run (all but Number Base Converter), Dioxus's medians moved by 2 to 21 ms (3,084 to 3,104, 3,092 to 3,097, 3,090 to 3,111, 3,091 to 3,107 and 3,090 to 3,092), and React's are **35 to 52 ms lower** (3,007 to 2,963, 3,010 to 2,962, 3,016 to 2,964, 3,022 to 2,971 and 3,004 to 2,969). The cause is not known, and this report does not claim one. It was not investigated here, and the first run's clock was never checked. [runs/cutover-2/compare-fcp.py](runs/cutover-2/compare-fcp.py) prints the two runs side by side. Number Base Converter's FCP, the first run's miss, moved from 3,388 to 3,098 ms in Dioxus ([#996](https://github.com/boengai/csr-dev-tools/issues/996)) and from 3,008 to 2,956 in React.

## The first run's 13 missed cells

Pooled medians of 15, then and now; the last column is this run's three run medians.

| Page | Metric | First run, React → Dioxus | First run | This run, React → Dioxus | This run | This run, per run a / b / c | Limit |
| --- | --- | --- | --: | --- | --: | --- | --: |
| home | FCP | 3,250 → 3,664 | +12.7% ❌ | 3,191 → 3,099 | -2.9% ✅ | -3.1% / -2.7% / -2.8% | +5% |
| home | LCP | 5,359 → 8,184 | +52.7% ❌ | 5,285 → 4,865 | -8.0% ✅ | -8.2% / -7.9% / -8.0% | +10% |
| home | Ready | 5,207 → 7,944 | +52.6% ❌ | 5,186 → 4,565 | -12.0% ✅ | -12.0% / -11.9% / -12.1% | +5% |
| home | Ready, repeat | 1,246 → 3,153 | +153.1% ❌ | 1,181 → 805 | -31.8% ✅ | -31.9% / -31.5% / -31.8% | +10% |
| hash-generator | Ready, repeat | 1,169 → 1,888 | +61.6% ❌ | 1,126 → 780 | -30.7% ✅ | -31.0% / -30.7% / -30.3% | +10% |
| escaped-json-stringifier | Ready | 5,036 → 5,656 | +12.3% ❌ | 5,008 → 4,477 | -10.6% ✅ | -10.8% / -10.5% / -10.5% | +5% |
| escaped-json-stringifier | Ready, repeat | 1,214 → 2,525 | +108.0% ❌ | 1,159 → 850 | -26.6% ✅ | -27.3% / -26.1% / -26.6% | +10% |
| image-converter | Ready, repeat | 1,160 → 1,892 | +63.2% ❌ | 1,120 → 785 | -29.9% ✅ | -30.6% / -30.1% / -29.8% | +10% |
| uuid-generator | Ready, repeat | 1,177 → 1,896 | +61.1% ❌ | 1,135 → 788 | -30.6% ✅ | -30.6% / -31.1% / -30.4% | +10% |
| json-diff-checker | Ready | 5,006 → 5,506 | +10.0% ❌ | 4,938 → 4,406 | -10.8% ✅ | -10.9% / -10.7% / -10.7% | +5% |
| json-diff-checker | Ready, repeat | 1,223 → 2,539 | +107.7% ❌ | 1,162 → 863 | -25.7% ✅ | -27.3% / -25.4% / -24.6% | +10% |
| number-base-converter | FCP | 3,008 → 3,388 | +12.7% ❌ | 2,956 → 3,098 | +4.8% ✅ | +4.8% / +5.5% / +4.3% | +5% |
| number-base-converter | Ready, repeat | 1,169 → 1,333 | +13.9% ❌ | 1,118 → 776 | -30.6% ✅ | -31.1% / -30.6% / -30.5% | +10% |

Run medians of 5 (a, b, c) behind the last column:

| Page | Metric | React a / b / c | Dioxus a / b / c |
| --- | --- | --- | --- |
| home | FCP | 3,197 / 3,182 / 3,191 | 3,099 / 3,097 / 3,101 |
| home | LCP | 5,289 / 5,283 / 5,285 | 4,854 / 4,867 / 4,865 |
| home | Ready | 5,186 / 5,183 / 5,192 | 4,565 / 4,566 / 4,564 |
| home | Ready, repeat | 1,183 / 1,175 / 1,181 | 805 / 805 / 805 |
| hash-generator | Ready, repeat | 1,130 / 1,125 / 1,122 | 780 / 780 / 783 |
| escaped-json-stringifier | Ready | 5,021 / 5,002 / 5,001 | 4,477 / 4,477 / 4,475 |
| escaped-json-stringifier | Ready, repeat | 1,169 / 1,154 / 1,159 | 850 / 853 / 850 |
| image-converter | Ready, repeat | 1,133 / 1,120 / 1,119 | 786 / 783 / 785 |
| uuid-generator | Ready, repeat | 1,140 / 1,141 / 1,132 | 791 / 786 / 788 |
| json-diff-checker | Ready | 4,946 / 4,934 / 4,938 | 4,405 / 4,407 / 4,407 |
| json-diff-checker | Ready, repeat | 1,177 / 1,157 / 1,159 | 856 / 862 / 873 |
| number-base-converter | FCP | 2,956 / 2,948 / 2,967 | 3,097 / 3,109 / 3,094 |
| number-base-converter | Ready, repeat | 1,120 / 1,118 / 1,115 | 772 / 776 / 775 |

**Number Base Converter's repeat Ready**, the smallest miss of the first run (+13.9%): now 1,118 → 776 ms, 30.6% under React, and 30.5 to 31.1% under in each run. Dioxus's repeat Ready is 776 to 863 ms on every page, 25.7 to 31.8% under React's, which is where the first run's diagnostic copy with the cache rule had put it (812 to 968 ms against React's 1,160 to 1,246). The rule that closes [#993](https://github.com/boengai/csr-dev-tools/issues/993) is the one in the Dioxus `_headers`; the rest of the headers work stays in [#971](https://github.com/boengai/csr-dev-tools/issues/971).

**Home** ([#994](https://github.com/boengai/csr-dev-tools/issues/994)) went from 12 requests and 907.5 kB of own bytes at first load to 7 requests and 594.6 kB (546.0 kB of it in three WebAssembly requests), against React's 410.7 kB in 85. Its first result is tracked only and is **5,351 (React) → 5,936 ms (Dioxus), +10.9%**: the Dioxus home is ready 621 ms sooner than React and its Format result comes about 0.6 s later (the first run: 5,392 → 9,342).

**Escaped JSON Stringifier and JSON Diff** ([#995](https://github.com/boengai/csr-dev-tools/issues/995)): Ready is 10.6 and 10.8% *better* than React (first run: +12.3 and +10.0%).

## Does the session count?

budgets.md's three reasons to discard a session, checked:

- **CPU index.** The two builds' pooled mobile CPU index medians differ by 0.0 to 0.5% on every page (limit 5%): home 3,387 / 3,370, Hash Generator 3,375 / 3,394, Escaped JSON Stringifier 3,384 / 3,382, Image Converter 3,377 / 3,387, UUID Generator 3,382 / 3,381, JSON Diff 3,399 / 3,388, Number Base Converter 3,387 / 3,387 (React / Dioxus). The run averages stay within 3,366 to 3,390.
- **Noisy React runs.** React's three run medians spread by at most 0.8% on FCP (limit 3.8%), 1.4% on LCP (10%), 0.4% on Ready (1.8%) and 1.8% on repeat Ready (9.6%), on any page. Dioxus's spread by at most 0.6%, 0.6%, 0.1% and 2.0% on the same four. This session is far quieter than the first run's, whose spreads were up to 2.0, 4.9, 1.1 and 4.4%.
- **Power or sleep.** A desktop CPU on mains power; WSL2 cannot report a power source, so this is not recorded. The load sampler wrote a line every 30 s with no gap over 33 s ([load.txt](runs/cutover-2/load.txt)), and so did the clock logger, apart from the three seconds-long gaps between steps (the longest 48 s), so the machine did not sleep.

**The session counts.** The clock is the open question, below. It is not one of budgets.md's reasons, and no number in the session looks affected by it, but it is the reason Image Converter's FCP is called a tie.

### Other programs on the machine

The machine was quiet. The 1-minute load average had a median of 0.70 and a peak of 1.91 on 12 CPUs (at 01:31, with the harness's own Chromium the busiest process); the 5-minute average never passed 1.13. No program other than the harness showed more than 1% of a core, but that column is `ps`'s average over each process's life, not an instant, so a short burst would not show in it; the load average, which would, did not rise either. The builds were made the evening before, not in the session. Each step held the heavy-build lock, so no other agent built during it. Memory available stayed above 13.6 GB ([health.txt](runs/cutover-2/health.txt)).

## The clock

**Before this session.** Windows had never synced its clock and was 1.8 s ahead of internet time. Ubuntu's `systemd-timesyncd` stepped the WSL clock back about every 32 s, and it was sped up again in between: the kernel's tick was 10833, and `CLOCK_MONOTONIC` ran at 1.03 to 1.08 times `CLOCK_MONOTONIC_RAW`, which matched Windows. The likely second party is WSL's own chrony; that is inferred from the rate and was not observed. Two attempts at this session ran in that state and were discarded:

- **The first attempt** (2026-12-10, 20:57 to 21:49) was cut off with its agent's connection at 21:49, with React's first run finished and Dioxus's first run half done. React's first run had 37 failed measurements (25 Lighthouse `NO_FCP`, 9 timeouts of 30 or 60 s, 3 closed-browser errors); Dioxus's had 8 when it was killed (4 page-load timeouts of 30 s, then closed-browser errors).
- **The second attempt** (23:00 to 00:23) finished React's and Dioxus's first runs without a failure, then React's second run hit three failed measurements (two Lighthouse `NO_FCP`, one 60 s timeout waiting for Ready), and the step script stopped it.

Across both, 27 measurements failed with `NO_FCP` and 6 with a 60 s timeout, all of them React's. The link to the clock is likely, not proven. No timing from either attempt is quoted here, and their raw files are not committed.

Windows was then synced. `CLOCK_MONOTONIC` against `CLOCK_MONOTONIC_RAW` read 1.000 for over four minutes, and this session started at 01:01.

**During this session** ([clock.txt](runs/cutover-2/clock.txt), one line per 30 s: the rate of `CLOCK_MONOTONIC` against `CLOCK_MONOTONIC_RAW` over the window, and how far the wall clock stepped against `CLOCK_MONOTONIC`). Window deviation is the rate minus 1.

| Run | Windows | Worst window, below / above 1.000 | Windows off by more than 0.03% | Wall-clock steps over 50 ms |
| --- | --: | --- | --: | --: |
| React a | 63 | -0.004% / +0.006% | 0 | 0 |
| Dioxus a | 58 | 0.000% / 0.000% | 0 | 0 |
| React b | 62 | -0.007% / +0.007% | 0 | 0 |
| Dioxus b | 59 | -0.022% / +0.027% | 0 | 0 |
| React c | 62 | -0.112% / +0.113% | 4 | 0 |
| **Dioxus c** | 59 | **-0.711% / +0.789%** | **33** | 0 |
| React as shipped (tracked) | 42 | -0.687% / +0.786% | 37 | 0 |
| Dioxus as shipped (tracked) | 40 | -0.152% / **+2.078%** | 31 | **5** (-402 to -491 ms, from 04:36) |

The clock was within 0.03% of true for the first two hours and ten minutes; the first window outside it is at 03:10:57. Over the six budget runs, 37 windows are outside it, 33 of them in Dioxus's third run, and they swing both ways (that run's mean rate is 1.00003), so a window's error is not a steady bias. The wall clock was stepped by more than 50 ms only in the last run, from 04:36: the tracked numbers below were taken with the clock in the worst state of the session.

**What it means for the verdict.** A swing of 0.8% in the clock is 25 ms on a 3.1 s first paint, which is more than Image Converter's 1.1 ms margin, so that cell is a tie with its limit, not a pass with room. It does not show in the numbers: the three Dioxus run medians spread by at most 0.6% on FCP, 0.6% on LCP and 0.1% on Ready on any page (Dioxus's run c FCP is the highest of the three on two pages only: Escaped JSON Stringifier, 3,111 ms against 3,092 and 3,101, and home, 3,101 against 3,099 and 3,097), and a median of 15 is the harness's protection against a bad sample. It cannot be excluded for any single sample either, and a rerun on a clock that stays true is the way to settle Image Converter's FCP. The first-run misses are far beyond anything a 0.8% swing can explain: every cell that is not an FCP cell is now at least 13.4 points inside its limit (Image Converter's Ready, the smallest).

**The first run's clock was not checked,** so it may have been affected too. Its large misses (+13.9% to +153.1%) were far beyond what this could explain, and the cache-rule diagnostic that explained the repeat-load ones is consistent with this run's.

**After this session**, at 04:48, a two-minute check of the clock read 1.0146 for every window ([check-clock.py](runs/check-clock.py)); the clock had gone bad again within minutes of the last run ending. So the check below matters before every session, not once.

## Each build as shipped (tracked only)

Three rounds of each, React then Dioxus, emoji images loaded from the live `fonts.gstatic.com`, `ort-wasm` removed from React ([report-tracked.md](runs/cutover-2/report-tracked.md)). Medians of 3, React → Dioxus. No failure in either run (the first run had one). Taken after the budget runs, with the clock in the state the last two rows of "The clock" show.

| Page | FCP ms | LCP ms | Ready ms | Ready, repeat ms |
| --- | --- | --- | --- | --- |
| home | 3,202 → 3,105 (-3.0%) | 6,275 → 5,602 (-10.7%) | 5,879 → 5,211 (-11.4%) | 1,194 → 806 (-32.5%) |
| hash-generator | 2,975 → 3,106 (+4.4%) | 5,815 → 3,769 (-35.2%) | 5,706 → 3,435 (-39.8%) | 1,129 → 781 (-30.8%) |
| escaped-json-stringifier | 2,966 → 3,109 (+4.8%) | 6,164 → 4,986 (-19.1%) | 5,700 → 4,804 (-15.7%) | 1,163 → 860 (-26.1%) |
| image-converter | 2,968 → 3,105 (+4.6%) | 4,963 → 4,803 (-3.2%) | 4,591 → 4,287 (-6.6%) | 1,123 → 790 (-29.6%) |
| uuid-generator | 2,956 → 3,107 (+5.1%) | 7,092 → 3,793 (-46.5%) | 5,665 → 3,579 (-36.8%) | 1,134 → 794 (-30.0%) |
| json-diff-checker | 2,954 → 3,123 (+5.7%) | 6,102 → 4,876 (-20.1%) | 5,636 → 4,705 (-16.5%) | 1,179 → 878 (-25.5%) |
| number-base-converter | 2,962 → 3,115 (+5.2%) | 5,642 → 3,715 (-34.1%) | 5,560 → 3,366 (-39.5%) | 1,120 → 778 (-30.5%) |

The budgets do not apply to these. FCP would be over +5% on three of the seven pages here (UUID Generator +5.1%, JSON Diff +5.7%, Number Base Converter +5.2%), where the no-emoji runs have them at +4.6%, +4.1% and +4.8%; with a median of 3 and the clock state above, that is a reason to look, not a result. The emoji image costs the Tool pages' LCP and Ready on both builds, as the first run found.

## Not measured, and what differs from the first run

**What differs from the first run's method:**

- **Steps, not one loop.** The session ran as four steps of [run-step.sh](runs/cutover-2/run-step.sh) (a, b, c, shipped; one React run then one Dioxus run each, a finished run kept, three failed measurements stopping the step) in place of one loop, so an interrupted run could be redone without redoing the session. The lock was held for each step, so no other agent built during it.
- **The clock and the memory were logged** ([clock-log.py](runs/cutover-2/clock-log.py), [health.txt](runs/cutover-2/health.txt)); the first run logged only the load.
- **Two attempts discarded** for the clock (above); the first run had no discarded session.
- **The cache-rule diagnostic was not repeated**: the Dioxus `_headers` has the rule now.
- **React's output has 423 files** with `ort-wasm` removed, against the first run's 424, and Dioxus's 229 in both. The one-file difference was not traced.
- **A quiet machine**: the first run's load average reached 8.2; this one's 1.9.
- **Build time**: the Dioxus build took about 22 minutes on a busy machine with a warm Cargo cache, React's about 2 minutes. The first run's 7 min 26 s and 2 min are not comparable; the 22 minutes is the machine's load at the time, not a measure of the build.
- **The recipe's gap**: `pnpm run dioxus:workers` stops unless a wasm-bindgen CLI at `Cargo.lock`'s version (0.2.117) is on the `PATH`; `dx` holds a copy in its tools folder. "Repeating the run" in cutover-run.md says so now.

**Not measured:**

- The other 78 tools' first loads (the byte check covers them), desktop numbers (tracked only, in [report.md](runs/cutover-2/report.md)), Safari or an iPhone, and the deployed preview against production (the first run compared its headers to the local serve; this one checked the local serve's).
- The build time of three cold builds, which README.md asks for.
- The cause of the FCP shift on the Tool pages (above).

## Known limits

- **The clock**, above: within 0.03% for 2 h 10 min, then up to 0.8% off in Dioxus's third run; the as-shipped runs worse. The verdict does not depend on it except for Image Converter's FCP, which is a tie with its limit. The raw clock log is committed.
- **Power source** cannot be read under WSL2 and is recorded as a desktop on mains, not measured.
- **The machine is not the baseline's**, so no number here compares with [react-baseline.md](react-baseline.md), and the first run's numbers are compared only by their ratios.
- **Emoji removal in the Dioxus build is a same-length swap in the built `.wasm`**, not a build flag. Its image fails to decode, as React's does after its swap, and neither build requests anything for it.
- **Chromium only**, as the harness is. A real Safari or iPhone check of the early fetch is still owed by [wasm-early-fetch.md](wasm-early-fetch.md).
- **One build of each**, from one checkout; the 3 × 5 samples are repeat loads of the same files.
- **The page list is the seven baseline pages.**
- **The load log's "other program" column is a lifetime average** (see "Other programs on the machine").
- **`run-step.sh` is committed as it ran**, not tidied. It does not stop if `flock` itself fails (it was run with the lock free), it finds `clock-log.py` from `$0` after a `cd` (so it needs an absolute path, as it was run), and an unknown step name runs nothing and still ends with code 0. Each is harmless for the four steps it was used for and would be worth fixing before another session reuses it.

## Repeating the run

The commands are those of [cutover-run.md](cutover-run.md) → "Repeating the run", with its clock check first. `run-step.sh` takes its paths from the environment (its header lists them) and was run as `run-step.sh a`, `b`, `c` and `shipped`; then, from the `develop` checkout, `node e2e/perf/report.ts` and `node docs/perf/runs/cutover/budget-check.mjs` over the files, as the first run.

## Files

All in [runs/cutover-2/](runs/cutover-2/) unless noted:

| File | What |
|------|------|
| `react-71b08346-{a,b,c}.json`, `dioxus-cbc539c6-{a,b,c}.json` | the six budget runs, emoji removed |
| `report.md`, `budget-check.md`, `report-react-{a,b,c}.md` | the harness's tables over those six, budgets.md applied to them, and each React run's own table for the spread rule |
| `react-71b08346-shipped.json`, `dioxus-cbc539c6-shipped.json`, `report-tracked.md` | each build as shipped, three rounds, and the tables over them |
| `load.txt`, `health.txt`, `clock.txt`, `progress.txt` | the load average and busiest processes, the memory, the clock rate and wall-clock steps, every 30 s for the session, and each run's start and end |
| `run-step.sh`, `clock-log.py`, `compare-fcp.py` | what ran the session, what logged the clock, and the first-run-against-second FCP table |
| [check-clock.py](runs/check-clock.py) | the two-minute clock check to run before a session |
