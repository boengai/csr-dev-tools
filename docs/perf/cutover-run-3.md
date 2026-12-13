# The third cutover budget run

The seven-page budget run of [cutover-run.md](cutover-run.md), repeated on later trees than [cutover-run-2.md](cutover-run-2.md)'s, for [cutover: commit the seven-page performance budget run against React](https://github.com/boengai/csr-dev-tools/issues/970). Run 2 passed with first paint on the six Tool pages only 1 to 25 ms inside its limit, on a machine whose clock was misbehaving. This run asks whether that still holds, with the clock fixed and after 94 more commits on `develop`. Measured 2026-12-13, 11:38 to 15:24 (+07). The method is [README.md](README.md)'s, [budgets.md](budgets.md)'s and run 2's, with the differences listed under "What differs from run 2". The earlier reports stay as they were.

## Answer

**The Dioxus build passes 48 of the 49 page-and-budget cells and misses one: Image Converter's first paint (FCP) is 2,986 → 3,138 ms, +5.08% against a limit of +5%, over by 2.4 ms.** The session counts by budgets.md's rules, so this is a result and not a session to discard. No measurement failed in any of the three budget runs or the as-shipped run of either build.

What the miss is, and is not:

- **It is a miss by the rule**, which judges the median of 15.
- **It is far smaller than the difference between runs.** The page is over in run b only (+4.65% / +5.93% / +4.73%). React's three run medians for it span 33 ms and Dioxus's 21 ms. Run 2 passed the same cell by 1.1 ms. The cell sits on its limit, and another session could come out either way. It was not measured again to get another answer.
- **It is not special to Image Converter.** All six Tool pages paint 133 to 152 ms later than React, +4.45% to +5.08%. Escaped JSON Stringifier passes by 1.3 ms, JSON Diff by 6.2 ms and Number Base Converter by 8.3 ms. Home is 2.6% better than React.
- **Nothing else is close.** LCP is at least 18 points inside its limit, Ready 13.4 and repeat Ready 33.3. TBT, CLS and the three Lighthouse scores pass on all seven pages.

budgets.md says that before cutover a miss blocks it until fixed on `develop` ("What a miss means"). Whether this repeat blocks it is the maintainer's decision.

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | Accessibility / best practices / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,206 → 3,124 (-2.6%) ✅ | 5,326 → 4,899 (-8.0%) ✅ | 5,204 → 4,584 (-11.9%) ✅ | 1,226 → 851 (-30.6%) ✅ | 39 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,998 → 3,134 (+4.5%) ✅ | 5,216 → 3,769 (-27.7%) ✅ | 5,042 → 3,455 (-31.5%) ✅ | 1,165 → 824 (-29.3%) ✅ | 36 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,989 → 3,137 (+4.96%) ✅ | 5,527 → 4,697 (-15.0%) ✅ | 5,043 → 4,497 (-10.8%) ✅ | 1,207 → 907 (-24.9%) ✅ | 118 → 55 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,986 → 3,138 (**+5.08%**) ❌ | 4,875 → 4,445 (-8.8%) ✅ | 4,527 → 4,146 (-8.4%) ✅ | 1,153 → 821 (-28.8%) ✅ | 0 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **miss** |
| uuid-generator | 2,997 → 3,130 (+4.5%) ✅ | 6,392 → 3,764 (-41.1%) ✅ | 5,007 → 3,590 (-28.3%) ✅ | 1,169 → 822 (-29.7%) ✅ | 32 → 0 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,985 → 3,128 (+4.8%) ✅ | 5,464 → 4,560 (-16.6%) ✅ | 4,978 → 4,432 (-11.0%) ✅ | 1,199 → 920 (-23.3%) ✅ | 134 → 70 ✅ | 0.000 ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,992 → 3,134 (+4.7%) ✅ | 4,984 → 3,721 (-25.3%) ✅ | 4,869 → 3,377 (-30.7%) ✅ | 1,155 → 807 (-30.2%) ✅ | 25 → 0 ✅ | 0.000 ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Medians of 15 on the mobile profile (slow 4G, 4x CPU slowdown, throttle applied in the browser), React then Dioxus. This table is [budget-check.md](runs/cutover-3/budget-check.md), the output of the first run's unchanged [budget-check.mjs](runs/cutover/budget-check.mjs) over the six files, with the TBT and CLS detail dropped and two FCP percentages shown to two decimals; the harness's own tables are in [report.md](runs/cutover-3/report.md). Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference and the "Noisy React runs" exception was not needed.

## First paint

Run medians of 5 (a, b, c), and the pooled median of 15 that the budget judges. The margin is the limit (React's pooled median plus 5%) minus Dioxus's pooled median; a negative one is over.

| Page | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Pooled (limit +5%) | Margin to the limit |
| --- | --- | --- | --- | --- | --: |
| home | 3,201 / 3,194 / 3,216 | 3,134 / 3,121 / 3,115 | -2.09% / -2.28% / -3.12% | -2.56% ✅ | +242.4 ms |
| hash-generator | 2,998 / 2,998 / 3,005 | 3,141 / 3,129 / 3,126 | +4.76% / +4.37% / +4.02% | +4.52% ✅ | +14.3 ms |
| escaped-json-stringifier | 2,976 / 2,978 / 3,016 | 3,162 / 3,123 / 3,136 | +6.24% / +4.84% / +3.96% (over: a) | +4.96% ✅ | +1.3 ms |
| image-converter | 2,985 / 2,969 / 3,002 | 3,124 / 3,145 / 3,144 | +4.65% / +5.93% / +4.73% (over: b) | **+5.08%** ❌ | **-2.4 ms** |
| uuid-generator | 2,991 / 2,997 / 3,013 | 3,112 / 3,141 / 3,125 | +4.04% / +4.82% / +3.71% | +4.45% ✅ | +16.4 ms |
| json-diff-checker | 2,985 / 2,969 / 2,998 | 3,136 / 3,120 / 3,142 | +5.07% / +5.11% / +4.82% (over: a b) | +4.79% ✅ | +6.2 ms |
| number-base-converter | 2,983 / 2,992 / 2,999 | 3,144 / 3,121 / 3,132 | +5.39% / +4.31% / +4.42% (over: a) | +4.72% ✅ | +8.3 ms |

The 15 samples of the missed cell, sorted, in ms (the median is the eighth):

- React: 2,955, 2,957, 2,963, 2,969, 2,981, 2,982, 2,985, **2,986**, 2,992, 2,994, 3,002, 3,003, 3,004, 3,006, 3,030
- Dioxus: 3,111, 3,113, 3,116, 3,120, 3,124, 3,126, 3,130, **3,138**, 3,144, 3,145, 3,145, 3,147, 3,148, 3,150, 3,150

## Comparison with run 2

First paint, pooled medians of 15. [runs/cutover-3/compare-fcp.py](runs/cutover-3/compare-fcp.py) prints the same comparison with the per-run figures.

| Page | React ms, run 2 → 3 | Dioxus ms, run 2 → 3 | Dioxus over React, run 2 → 3 | Margin ms, run 2 → 3 |
| --- | --- | --- | --- | --- |
| home | 3,191 → 3,206 | 3,099 → 3,124 | -2.88% → -2.56% | +251.5 → +242.4 |
| hash-generator | 2,963 → 2,998 | 3,104 → 3,134 | +4.75% → +4.52% | +7.3 → +14.3 |
| escaped-json-stringifier | 2,962 → 2,989 | 3,097 → 3,137 | +4.56% → +4.96% | +13.2 → +1.3 |
| image-converter | 2,964 → 2,986 | 3,111 → 3,138 | +4.96% → +5.08% | +1.1 → **-2.4** |
| uuid-generator | 2,971 → 2,997 | 3,107 → 3,130 | +4.59% → +4.45% | +12.1 → +16.4 |
| json-diff-checker | 2,969 → 2,985 | 3,092 → 3,128 | +4.15% → +4.79% | +25.3 → +6.2 |
| number-base-converter | 2,956 → 2,992 | 3,098 → 3,134 | +4.82% → +4.72% | +5.3 → +8.3 |

The other three timing budgets, Dioxus over React:

| Page | LCP, run 2 → 3 | Ready, run 2 → 3 | Ready, repeat, run 2 → 3 |
| --- | --- | --- | --- |
| home | -8.0% → -8.0% | -12.0% → -11.9% | -31.8% → -30.6% |
| hash-generator | -27.1% → -27.7% | -31.5% → -31.5% | -30.7% → -29.3% |
| escaped-json-stringifier | -14.7% → -15.0% | -10.6% → -10.8% | -26.6% → -24.9% |
| image-converter | -8.2% → -8.8% | -8.4% → -8.4% | -29.9% → -28.8% |
| uuid-generator | -40.9% → -41.1% | -28.1% → -28.3% | -30.6% → -29.7% |
| json-diff-checker | -16.9% → -16.6% | -10.8% → -11.0% | -25.7% → -23.3% |
| number-base-converter | -24.8% → -25.3% | -30.5% → -30.7% | -30.6% → -30.2% |

- **Both builds are slower here in absolute terms**: React's FCP by 15 to 36 ms and Dioxus's by 23 to 40 ms. This session's CPU index is also lower and less steady ("Does the session count?"). Both builds changed between the two runs, so this run cannot say how much of a difference is the build and how much the machine. That is why budgets.md compares inside one session only.
- **The gap between the builds on the Tool pages** was 123 to 147 ms in run 2 and is 133 to 152 ms here. The cause of the gap was not investigated.
- **Run 2's clock doubt does not arise here** (it was up to 0.8% off in Dioxus's third run), and first paint on the Tool pages is as tight as it was then: every one is within 0.55 points of the limit, on one side or the other.

## What was measured

- **React**: `main` at `cf2911b1` (run 2: `71b08346`).
- **Dioxus**: `develop` at `287c1e8f` (run 2: `cbc539c6`), built with `crates/gates/scripts/build-dioxus.sh` (dx 0.7.10 release with `--wasm-split`, wasm-bindgen CLI 0.2.117, then the head stamper). `dist` is 230 files, 109,320,673 bytes; the main wasm, `app_bg-dxh<hash>.wasm`, is 748,529 bytes uncompressed (run 2: 746,917), 241,605 compressed with brotli at quality 11 (run 2: 241,555). The one file more than run 2 is `assets/404.html`.
- **Builds**: made just before the session, under the heavy-build lock, from a detached checkout of each commit and an empty `CARGO_TARGET_DIR`. Dioxus took 7 min 12 s and React about 2 min, one build each. React's used wasm-pack 0.15.1 and wasm-opt 129; its `dist` is 423 files with `ort-wasm` removed, 34,793,599 bytes.
- **Harness**: `e2e/perf` at `287c1e8f`. Since run 2 only `pages-server.ts` changed: a missing file under `/assets/` now gets `assets/404.html` with a 404. Chromium 156.0.8078.4, Lighthouse 13.6.0, Node 24.5.0, as run 2. Same machine: AMD Ryzen 7 7800X3D, 12 CPUs and 16 GB visible to WSL2 (run 2's report says 20 GB).
- **Targets, without the emoji images, served as deployed**: as in run 2. Every Noto emoji image removed from both (React: the URL prefix in `NotoEmoji-*.js`, 2 places; Dioxus: the same-length swap in `app_bg-*.wasm`, 1 place, by [strip-emoji-dioxus.mjs](runs/cutover/strip-emoji-dioxus.mjs)); `dist/assets/ort-wasm-*.wasm` deleted from React; each build keeps its own `_headers`. None of the six budget runs' `requests` lists has a request under `fonts.gstatic.com/s/e/notoemoji/`; the two as-shipped runs have 8 each.
- **Headers, checked before measuring** with real response headers from `pages-server.ts` over HTTP/2: for both builds a hashed `.wasm`, the main script and a Tool module under `/assets/` answer `cache-control: public, max-age=31536000, immutable`, and the home page and a Tool page answer `public, max-age=0, must-revalidate`.
- **Samples**: three runs of five rounds for each build, alternating React, Dioxus, React, Dioxus, React, Dioxus, so every number is the median of 15. Each pair ran as one step of [run-step.sh](runs/cutover-3/run-step.sh), holding the heavy-build lock. The raw results are in [runs/cutover-3/](runs/cutover-3/).
- **Smoke test**: one round on home and Hash Generator for each build ran before the session, with no failure and no emoji request. Its numbers were thrown away.

## Does the session count?

budgets.md's three reasons to discard a session, checked:

- **CPU index.** The two builds' pooled mobile CPU index medians differ by 0.2 to 4.2% on every page (limit 5%): home 3,297 / 3,257, Hash Generator 3,286 / 3,244, Escaped JSON Stringifier 3,242 / 3,211, Image Converter 3,282 / 3,241, UUID Generator 3,280 / 3,274, JSON Diff 3,281 / 3,149, Number Base Converter 3,273 / 3,251 (React / Dioxus). JSON Diff's 4.2% is the closest to the limit; run 2's largest was 0.5%. The run averages are 3,144 to 3,314, against 3,366 to 3,390 in run 2. The cause is not known: the load stayed low and the clock true.
- **Noisy React runs.** React's three run medians spread by at most 1.3% on FCP (limit 3.8%), 7.2% on LCP (10%; Image Converter, whose loads are known to fall in groups), 0.7% on Ready (1.8%) and 3.6% on repeat Ready (9.6%), on any page. Dioxus's spread by at most 1.3%, 0.8%, 0.2% and 2.0% on the same four.
- **Power or sleep.** A desktop CPU on mains power; WSL2 cannot report a power source, so this is not recorded. The load sampler and the clock logger each wrote a line every 30 s for the whole session with no gap over 31 s, so the machine did not sleep.

**The session counts.**

### Other programs on the machine

The machine was quiet. The 1-minute load average had a median of 0.72 and a peak of 1.82 on 12 CPUs (at 11:46, in React's first run), and the 5-minute average never passed 1.08 in the budget or as-shipped runs. Four samples of 454 show a program outside the harness at 50% of a core or more (the first one, and at 12:32, 12:36 and 14:11), each with the load average under 1; that column is `ps`'s average over each process's life, so it names a young process and says little about how long it ran. No other agent was working on the machine. The agent that ran the session waited by reading its log files, and computed the budget table during the as-shipped runs, after the six budget runs. Memory available stayed above 13,300 MB ([health.txt](runs/cutover-3/health.txt)).

## The clock

After run 2, `systemd-timesyncd` was disabled on this machine, and the clock has run true since. [check-clock.py](runs/check-clock.py) read 1.00000 in every window of a two-minute check before the session, then logged the whole session with `--log` ([clock.txt](runs/cutover-3/clock.txt)): 452 windows of 30 s, every one a rate of 1.00000 (to five decimals) and no wall-clock step (0.0 ms in every window). A two-minute check after the session also read 1.00000. No run is affected.

## Each build as shipped (tracked only)

Three rounds of each, React then Dioxus, emoji images loaded from the live `fonts.gstatic.com`, `ort-wasm` removed from React ([report-tracked.md](runs/cutover-3/report-tracked.md)). Medians of 3, React → Dioxus. No failure in either run.

| Page | FCP ms | LCP ms | Ready ms | Ready, repeat ms |
| --- | --- | --- | --- | --- |
| home | 3,254 → 3,107 (-4.5%) | 6,056 → 5,625 (-7.1%) | 5,937 → 5,229 (-11.9%) | 1,247 → 849 (-31.9%) |
| hash-generator | 3,022 → 3,147 (+4.1%) | 5,916 → 3,812 (-35.6%) | 5,745 → 3,456 (-39.9%) | 1,181 → 843 (-28.6%) |
| escaped-json-stringifier | 3,006 → 3,147 (+4.7%) | 6,236 → 4,976 (-20.2%) | 5,733 → 4,797 (-16.3%) | 1,214 → 909 (-25.1%) |
| image-converter | 3,008 → 3,129 (+4.0%) | 4,991 → 4,816 (-3.5%) | 4,632 → 4,387 (-5.3%) | 1,169 → 826 (-29.3%) |
| uuid-generator | 3,020 → 3,119 (+3.3%) | 7,172 → 3,803 (-47.0%) | 5,714 → 3,591 (-37.2%) | 1,186 → 832 (-29.8%) |
| json-diff-checker | 2,998 → 3,128 (+4.4%) | 6,187 → 4,885 (-21.0%) | 5,678 → 4,756 (-16.2%) | 1,205 → 933 (-22.6%) |
| number-base-converter | 3,008 → 3,112 (+3.4%) | 5,982 → 3,700 (-38.1%) | 5,573 → 3,377 (-39.4%) | 1,178 → 813 (-30.9%) |

The budgets do not apply to these. No page's FCP is over +5% here, where run 2 had three over; with a median of 3, neither is a result.

Also tracked: the home page's first result, in the budget runs, is 5,392 → 5,977 ms (+10.8%; run 2: 5,351 → 5,936, +10.9%). Own bytes and requests for every page are in [report.md](runs/cutover-3/report.md).

## Not measured, and what differs from run 2

**What differs from run 2:**

- **The clock log** is `check-clock.py --log`, started once for the whole session, in place of `clock-log.py` started by each step. [run-step.sh](runs/cutover-3/run-step.sh) is run 2's with that line removed and the two commits read from the environment.
- **The four steps ran back to back** from a small wrapper (a, b, c, shipped, stopping if a step failed), so there are no gaps between them.
- **[compare-fcp.py](runs/cutover-3/compare-fcp.py)** is run 2's, pointed at runs 2 and 3.
- **The harness's server** answers a missing file under `/assets/` differently ("What was measured").
- **No attempt was discarded.** This report is the first and only session.
- **`docs/perf/runs/` has no README**; the method read for this run is [README.md](README.md).

**Not measured:** the other 78 tools' first loads (the byte check covers them), desktop numbers (tracked only, in [report.md](runs/cutover-3/report.md)), Safari or an iPhone, the deployed preview against production, the build time of three cold builds, and the cause of the FCP gap on the Tool pages.

## Known limits

- **One cell is over and another is within 1.3 ms**, both by less than the run-to-run spread. The verdict on either could differ in another session; the gap of 133 to 152 ms under them is consistent.
- **The CPU index** was lower and less steady than in run 2, inside the rule.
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

All in [runs/cutover-3/](runs/cutover-3/) unless noted:

| File | What |
|------|------|
| `react-cf2911b1-{a,b,c}.json`, `dioxus-287c1e8f-{a,b,c}.json` | the six budget runs, emoji removed |
| `report.md`, `budget-check.md`, `report-react-{a,b,c}.md` | the harness's tables over those six, budgets.md applied to them, and each React run's own table for the spread rule |
| `react-cf2911b1-shipped.json`, `dioxus-287c1e8f-shipped.json`, `report-tracked.md` | each build as shipped, three rounds, and the tables over them |
| `load.txt`, `health.txt`, `clock.txt`, `progress.txt` | the load average and busiest processes, the memory, the clock rate and wall-clock steps, every 30 s for the session, and each run's start and end |
| `run-step.sh`, `compare-fcp.py` | what ran the session, and the run-2-against-run-3 FCP table |
| [check-clock.py](runs/check-clock.py) | the clock check and logger |
