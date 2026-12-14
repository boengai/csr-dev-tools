# The fourth cutover budget run

The seven-page budget run of [cutover-run.md](cutover-run.md), repeated after [#1107](https://github.com/boengai/csr-dev-tools/pull/1107), for [cutover: commit the seven-page performance budget run against React](https://github.com/boengai/csr-dev-tools/issues/970). [cutover-run-3.md](cutover-run-3.md) passed 48 of 49 cells and missed Image Converter's first paint by 2.4 ms. #1107 shortens the names the main wasm module imports by, to paint the pages sooner; its own check was five rounds. This run asks whether all 49 cells pass on the cutover's method, with 15. Measured 2026-12-15, 01:34 to 05:16 (+07). The method is [README.md](README.md)'s, [budgets.md](budgets.md)'s and run 3's, with the differences listed under "What differs from run 3". The earlier reports stay as they were.

## Answer

**The Dioxus build passes all 49 page-and-budget cells.** The session counts by budgets.md's rules. No measurement failed in any of the three budget runs or the as-shipped run of either build.

- **First paint (FCP) is no longer close to its limit.** The six Tool pages paint 0.5% to 1.7% later than React (run 3: 4.45% to 5.08%), against a limit of +5%. The smallest margin is 97 ms, on Number Base Converter (run 3: -2.4 ms, on Image Converter). Every Tool page is inside the limit in each of the three runs, and none of the 105 Dioxus first-paint samples is over its page's limit.
- **The other budgets are further inside.** LCP is at least 19.9 points inside its limit, Ready 16.0 and repeat Ready 35.5. TBT, CLS and the three Lighthouse scores pass on all seven pages.

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | Accessibility / best practices / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,192 → 2,996 (-6.1%) ✅ | 5,294 → 4,770 (-9.9%) ✅ | 5,193 → 4,461 (-14.1%) ✅ | 1,195 → 811 (-32.1%) ✅ | 28 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,973 → 3,004 (+1.1%) ✅ | 5,129 → 3,633 (-29.2%) ✅ | 5,030 → 3,332 (-33.8%) ✅ | 1,135 → 785 (-30.8%) ✅ | 25 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,965 → 3,000 (+1.2%) ✅ | 5,463 → 4,564 (-16.4%) ✅ | 5,019 → 4,361 (-13.1%) ✅ | 1,172 → 855 (-27.1%) ✅ | 82 → 37 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,972 → 3,006 (+1.2%) ✅ | 4,839 → 4,330 (-10.5%) ✅ | 4,524 → 4,025 (-11.0%) ✅ | 1,126 → 790 (-29.9%) ✅ | 0 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| uuid-generator | 2,986 → 3,002 (+0.5%) ✅ | 6,335 → 3,632 (-42.7%) ✅ | 4,985 → 3,467 (-30.5%) ✅ | 1,140 → 793 (-30.5%) ✅ | 22 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,971 → 3,007 (+1.2%) ✅ | 5,427 → 4,429 (-18.4%) ✅ | 4,956 → 4,301 (-13.2%) ✅ | 1,167 → 870 (-25.5%) ✅ | 106 → 51 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,961 → 3,012 (+1.7%) ✅ | 4,940 → 3,602 (-27.1%) ✅ | 4,852 → 3,249 (-33.0%) ✅ | 1,124 → 781 (-30.5%) ✅ | 17 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Medians of 15 on the mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser), React then Dioxus. This table is [budget-check.md](runs/cutover-4/budget-check.md), the output of the first run's unchanged [budget-check.mjs](runs/cutover/budget-check.mjs) over the six files, with the TBT and CLS detail dropped; the harness's own tables are in [report.md](runs/cutover-4/report.md). Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference and the "Noisy React runs" exception was not needed.

## First paint

Run medians of 5 (a, b, c), and the pooled median of 15 that the budget judges. The margin is the limit (React's pooled median plus 5%) minus Dioxus's pooled median.

| Page | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Pooled (limit +5%) | Margin to the limit |
| --- | --- | --- | --- | --- | --: |
| home | 3,192 / 3,195 / 3,192 | 3,005 / 2,988 / 2,996 | -5.86% / -6.48% / -6.11% | -6.14% ✅ | +355.6 ms |
| hash-generator | 2,975 / 2,973 / 2,972 | 3,011 / 2,995 / 3,004 | +1.21% / +0.75% / +1.09% | +1.07% ✅ | +116.9 ms |
| escaped-json-stringifier | 2,968 / 2,965 / 2,964 | 3,020 / 3,003 / 2,991 | +1.75% / +1.27% / +0.90% | +1.16% ✅ | +114.0 ms |
| image-converter | 2,980 / 2,965 / 2,972 | 3,021 / 3,010 / 3,004 | +1.37% / +1.54% / +1.10% | +1.15% ✅ | +114.4 ms |
| uuid-generator | 2,985 / 2,988 / 2,986 | 2,998 / 3,008 / 2,993 | +0.46% / +0.69% / +0.22% | +0.51% ✅ | +134.0 ms |
| json-diff-checker | 2,985 / 2,971 / 2,965 | 3,008 / 3,009 / 3,006 | +0.79% / +1.27% / +1.38% | +1.21% ✅ | +112.5 ms |
| number-base-converter | 2,967 / 2,961 / 2,958 | 3,029 / 3,012 / 3,005 | +2.09% / +1.72% / +1.60% | +1.72% ✅ | +97.1 ms |

The highest single Dioxus sample against its limit is Number Base Converter's 3,100 ms, 9 ms inside it.

## Comparison with run 3

React is the same commit in both runs. First paint, pooled medians of 15; [runs/cutover-4/compare-fcp.py](runs/cutover-4/compare-fcp.py) prints the same comparison with the per-run figures.

| Page | React ms, run 3 → 4 | Dioxus ms, run 3 → 4 | Dioxus over React, run 3 → 4 | Margin ms, run 3 → 4 |
| --- | --- | --- | --- | --- |
| home | 3,206 → 3,192 | 3,124 → 2,996 | -2.56% → -6.14% | +242.4 → +355.6 |
| hash-generator | 2,998 → 2,973 | 3,134 → 3,004 | +4.52% → +1.07% | +14.3 → +116.9 |
| escaped-json-stringifier | 2,989 → 2,965 | 3,137 → 3,000 | +4.96% → +1.16% | +1.3 → +114.0 |
| image-converter | 2,986 → 2,972 | 3,138 → 3,006 | +5.08% → +1.15% | **-2.4** → +114.4 |
| uuid-generator | 2,997 → 2,986 | 3,130 → 3,002 | +4.45% → +0.51% | +16.4 → +134.0 |
| json-diff-checker | 2,985 → 2,971 | 3,128 → 3,007 | +4.79% → +1.21% | +6.2 → +112.5 |
| number-base-converter | 2,992 → 2,961 | 3,134 → 3,012 | +4.72% → +1.72% | +8.3 → +97.1 |

The other three timing budgets, Dioxus over React:

| Page | LCP, run 3 → 4 | Ready, run 3 → 4 | Ready, repeat, run 3 → 4 |
| --- | --- | --- | --- |
| home | -8.0% → -9.9% | -11.9% → -14.1% | -30.6% → -32.1% |
| hash-generator | -27.7% → -29.2% | -31.5% → -33.8% | -29.3% → -30.8% |
| escaped-json-stringifier | -15.0% → -16.4% | -10.8% → -13.1% | -24.9% → -27.1% |
| image-converter | -8.8% → -10.5% | -8.4% → -11.0% | -28.8% → -29.9% |
| uuid-generator | -41.1% → -42.7% | -28.3% → -30.5% | -29.7% → -30.5% |
| json-diff-checker | -16.6% → -18.4% | -11.0% → -13.2% | -23.3% → -25.5% |
| number-base-converter | -25.3% → -27.1% | -30.7% → -33.0% | -30.2% → -30.5% |

- **The gap on the Tool pages** was 133 to 152 ms in run 3 and is 15 to 51 ms here, 90 to 118 ms less. #1107 put the cost of the long import names at about 100 ms.
- **The bytes moved as #1107 said.** Every Dioxus page loads 19.4 to 19.8 kB less of its own at first load than in run 3 (Hash Generator: 404.0 → 384.6 kB, of which wasm -11.1 and JavaScript -8.4). React's bytes are unchanged.
- **#1107 is the only change to what ships** between the two Dioxus commits; the other two commits between them are documents.
- **#1107's own check** put the Tool pages at +0.8% to +1.8% with 5 samples. With 15 they are at +0.5% to +1.7%.

## What was measured

- **React**: `main` at `cf2911b1`, the same commit as run 3, and the same `dist` size: 423 files with `ort-wasm` removed, 34,793,599 bytes.
- **Dioxus**: `develop` at `ca10e98d` (run 3: `287c1e8f`), built with `crates/gates/scripts/build-dioxus.sh` (dx 0.7.10 release with `--wasm-split`, wasm-bindgen CLI 0.2.117, then the head stamper). `dist` is 230 files, 109,274,137 bytes. The main wasm, `app_bg-dxh<hash>.wasm`, is 725,230 bytes uncompressed (run 3: 748,529), 231,862 compressed with brotli at quality 11 (run 3: 241,605). The loader, `app-dxh<hash>.js`, is 81,317 bytes, 13,615 compressed.
- **The renamed files are the ones in use.** The main module has 586 imports, each with a name of at most two characters. All seven pages name that module and that loader, and every Dioxus run's `requests` list holds those two and no other main module or loader.
- **Builds**: made just before the session, under the heavy-build lock, from a detached checkout of each commit and an empty `CARGO_TARGET_DIR`. Dioxus took 7 min 8 s and React 1 min 58 s, one build each. React's used wasm-pack 0.15.1 and wasm-opt 129.
- **Harness**: `e2e/perf` at `ca10e98d`, unchanged since run 3's `287c1e8f`. Chromium 156.0.8078.4, Lighthouse 13.6.0, Node 24.5.0, as run 3. Same machine: AMD Ryzen 7 7800X3D, 12 CPUs and 16 GB visible to WSL2.
- **Targets, without the emoji images, served as deployed**: as in runs 2 and 3. Every Noto emoji image removed from both (React: the URL prefix in `NotoEmoji-*.js`, 2 places; Dioxus: the same-length swap in `app_bg-*.wasm`, 1 place, by [strip-emoji-dioxus.mjs](runs/cutover/strip-emoji-dioxus.mjs)); `dist/assets/ort-wasm-*.wasm` deleted from React; each build keeps its own `_headers`. None of the six budget runs' `requests` lists has a request under `fonts.gstatic.com/s/e/notoemoji/`; the two as-shipped runs have 8 each.
- **Headers, checked before measuring** with real response headers from `pages-server.ts` over HTTP/2: for both builds a hashed `.wasm`, the main script and a Tool module under `/assets/` answer `cache-control: public, max-age=31536000, immutable`, and the home page and a Tool page answer `public, max-age=0, must-revalidate`.
- **Samples**: three runs of five rounds for each build, alternating React, Dioxus, React, Dioxus, React, Dioxus, so every number is the median of 15. Each pair ran as one step of [run-step.sh](runs/cutover-4/run-step.sh), holding the heavy-build lock. The raw results are in [runs/cutover-4/](runs/cutover-4/).
- **Smoke test**: one round on home and Hash Generator for each build ran before the session, with no failure and no emoji request. Its numbers were thrown away.

## Does the session count?

budgets.md's three reasons to discard a session, checked:

- **CPU index.** The two builds' pooled mobile CPU index medians differ by 0.0 to 1.2% on every page (limit 5%): home 3,380 / 3,366, Hash Generator 3,390 / 3,371, Escaped JSON Stringifier 3,388 / 3,367, Image Converter 3,391 / 3,392, UUID Generator 3,388 / 3,353, JSON Diff 3,390 / 3,350, Number Base Converter 3,390 / 3,376 (React / Dioxus). The run averages are 3,309 to 3,395.
- **Noisy React runs.** React's three run medians spread by at most 0.7% on FCP (limit 3.8%), 5.5% on LCP (10%; Image Converter, whose loads are known to fall in groups), 0.3% on Ready (1.8%) and 1.9% on repeat Ready (9.6%), on any page. Dioxus's spread by at most 1.0%, 0.5%, 0.4% and 3.6% on the same four.
- **Power or sleep.** A desktop CPU on mains power; WSL2 cannot report a power source, so this is not recorded. The load sampler and the clock logger each wrote a line every 30 s for the whole session with no gap over 31 s, so the machine did not sleep.

**The session counts.**

### Other programs on the machine

The machine was quiet. The 1-minute load average had a median of 0.69 and a peak of 1.81 on 12 CPUs (at 04:49, in React's as-shipped run). The 5-minute average started at 1.49, left over from the builds and the smoke test, and from 01:40 never passed 1.08. One sample of 446 shows a program outside the harness at 50% of a core or more (at 04:56, between the two as-shipped runs, with a load average of 0.37); that column is `ps`'s average over each process's life, so it names a young process and says little about how long it ran. The agent that ran the session waited by reading its log files, and computed the budget table during the as-shipped runs, after the six budget runs. Memory available stayed above 13,500 MB ([health.txt](runs/cutover-4/health.txt)).

## The clock

[check-clock.py](runs/check-clock.py) read 1.00000 in every window of a two-minute check before the session, then logged the whole session with `--log` ([clock.txt](runs/cutover-4/clock.txt)): 444 windows of 30 s, every one a rate of 1.00000 (to five decimals). The wall clock differed from the monotonic one by 0.0 ms in all but two windows, which read +0.1 and -0.1 ms. A two-minute check after the session also read 1.00000. No run is affected.

## Each build as shipped (tracked only)

Three rounds of each, React then Dioxus, emoji images loaded from the live `fonts.gstatic.com`, `ort-wasm` removed from React ([report-tracked.md](runs/cutover-4/report-tracked.md)). Medians of 3, React → Dioxus. No failure in either run.

| Page | FCP ms | LCP ms | Ready ms | Ready, repeat ms |
| --- | --- | --- | --- | --- |
| home | 3,188 → 3,000 (-5.9%) | 6,254 → 5,500 (-12.1%) | 5,891 → 5,156 (-12.5%) | 1,186 → 814 (-31.4%) |
| hash-generator | 2,964 → 2,996 (+1.1%) | 6,125 → 3,666 (-40.1%) | 5,721 → 3,325 (-41.9%) | 1,138 → 793 (-30.4%) |
| escaped-json-stringifier | 2,986 → 3,017 (+1.0%) | 6,166 → 4,893 (-20.6%) | 5,716 → 4,732 (-17.2%) | 1,179 → 858 (-27.2%) |
| image-converter | 2,983 → 2,998 (+0.5%) | 4,669 → 4,688 (+0.4%) | 4,631 → 4,384 (-5.3%) | 1,127 → 793 (-29.6%) |
| uuid-generator | 2,986 → 2,994 (+0.2%) | 7,109 → 3,684 (-48.2%) | 5,683 → 3,468 (-39.0%) | 1,141 → 799 (-29.9%) |
| json-diff-checker | 2,971 → 2,994 (+0.8%) | 6,123 → 4,744 (-22.5%) | 5,639 → 4,670 (-17.2%) | 1,179 → 868 (-26.4%) |
| number-base-converter | 2,981 → 2,987 (+0.2%) | 5,693 → 3,574 (-37.2%) | 5,548 → 3,252 (-41.4%) | 1,123 → 784 (-30.2%) |

The budgets do not apply to these.

Also tracked: the home page's first result, in the budget runs, is 5,360 → 5,836 ms (+8.9%; run 3: +10.8%). Own bytes and requests for every page are in [report.md](runs/cutover-4/report.md).

## An attempt that was lost

The run was first started on 2026-12-13, on builds of the same two commits, after a clock check and a smoke round. React's and Dioxus's first runs finished; React's second run was in progress when the machine restarted at 21:08. The restart cleared `/tmp`, which held the builds, the results and the logs. None of its timings had been read, and nothing from it is used or committed. The system log of that boot stops abruptly while Chromium processes were crashing, with no out-of-memory kill or kernel panic in it; the cause is not known. The machine was off until 2026-12-15, when the run was redone from the builds.

## Not measured, and what differs from run 3

**What differs from run 3:**

- **The Dioxus commit** ("Comparison with run 3").
- **The served copies, results and logs were kept outside `/tmp`**, so that a restart would not lose finished runs again. The checkouts and compiler output stayed in `/tmp`.
- **[run-step.sh](runs/cutover-4/run-step.sh) is run 3's, byte for byte**; its first comment still says "third". The four steps ran back to back from a small wrapper, as in run 3.
- **[compare-fcp.py](runs/cutover-4/compare-fcp.py)** is run 3's, pointed at runs 3 and 4.

**Not measured:** the other 78 tools' first loads (the byte check covers them), desktop numbers (tracked only, in [report.md](runs/cutover-4/report.md)), Safari or an iPhone, the deployed preview against production, the build time of three cold builds, and the cause of the 15 to 51 ms by which the Tool pages still paint later than React.

## Known limits

- **Runs 3 and 4 are separate sessions.** budgets.md compares builds inside one session only, so the verdict rests on this session's React and Dioxus. The comparison with run 3 says what moved, not by exactly how much.
- **Power source** cannot be read under WSL2 and is recorded as a desktop on mains, not measured.
- **The machine is not the baseline's**, so no number here compares with [react-baseline.md](react-baseline.md).
- **Emoji removal in the Dioxus build is a same-length swap in the built `.wasm`**, not a build flag.
- **Chromium only**, as the harness is. A real Safari or iPhone check of the early fetch is still owed by [wasm-early-fetch.md](wasm-early-fetch.md).
- **One build of each**; the 3 × 5 samples are repeat loads of the same files.
- **The page list is the seven baseline pages.**
- **`run-step.sh`** still has the faults run 2 lists under "Known limits"; none bore on these four steps.

## Repeating the run

The commands are those of [cutover-run.md](cutover-run.md) → "Repeating the run", with its clock check first. `run-step.sh` takes its paths and commits from the environment (its header lists them) and was run as `run-step.sh a`, `b`, `c` and `shipped`; then, from the `develop` checkout, `node e2e/perf/report.ts` and `node docs/perf/runs/cutover/budget-check.mjs` over the files.

## Files

All in [runs/cutover-4/](runs/cutover-4/) unless noted:

| File | What |
|------|------|
| `react-cf2911b1-{a,b,c}.json`, `dioxus-ca10e98d-{a,b,c}.json` | the six budget runs, emoji removed |
| `report.md`, `budget-check.md`, `report-react-{a,b,c}.md` | the harness's tables over those six, budgets.md applied to them, and each React run's own table for the spread rule |
| `react-cf2911b1-shipped.json`, `dioxus-ca10e98d-shipped.json`, `report-tracked.md` | each build as shipped, three rounds, and the tables over them |
| `load.txt`, `health.txt`, `clock.txt`, `progress.txt` | the load average and busiest processes, the memory, the clock rate and wall-clock steps, every 30 s for the session, and each run's start and end |
| `run-step.sh`, `compare-fcp.py` | what ran the session, and the run-3-against-run-4 FCP table |
| [check-clock.py](runs/check-clock.py) | the clock check and logger |
