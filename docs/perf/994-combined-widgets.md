# #994 option A: the six default widgets in one module

> **Status:** a measurement report, kept as history. The bundle it prototyped shipped and is current: `crates/bundles/home-widgets` (ADR-0035, amendment of 2026-12-10). The React build it compares against was removed after the cutover ([ADR-0041](../adr/0041-retire-the-react-app.md)), and `develop`, which it names, is frozen.

The prototype for [#994](https://github.com/boengai/csr-dev-tools/issues/994), measured 2026-12-10 on #1004's head (`7115a804`, which is `develop` at `931b414b` plus the home early fetch). The maintainer approved it, and it shipped in four PRs: the bundle layer and the narrow path rule ([#1010](https://github.com/boengai/csr-dev-tools/pull/1010)), the early-fetch skip rule and the 83 raised ceilings ([#1013](https://github.com/boengai/csr-dev-tools/pull/1013)), `Dashboard::open_tools` ([#1011](https://github.com/boengai/csr-dev-tools/pull/1011)) and the crate with the home page, the stamper and the new row ([#1016](https://github.com/boengai/csr-dev-tools/pull/1016)). The shipped code differs from the prototype in small ways (the bundle takes no `ui` dependency, and its widget is tested through a load seam); the numbers below are the prototype's, and the shipped build measures `wasm:HomeWidgetsEntry` 155,554 B, `wasm:main` +0.92% and `page:/` +0.84%.

## Answer

**Option A works, and it passes the home budgets by a wide margin.** Medians of 5 in each of two sessions, slow 4G, 4× CPU, the cutover harness, React alternating with both Dioxus builds:

| | FCP (+5%) | LCP (+10%) | Ready (+5%) |
|---|--:|--:|--:|
| #1004 alone, session 1 / 2 | -4.1% / -4.8% | **+21.9% / +20.1%** | **+21.2% / +19.9%** |
| Prototype, session 1 / 2 | -4.0% / -4.2% | **-9.0% / -9.7%** | **-12.4% / -13.1%** |

The prototype is faster than React on all three; the estimate in #994 was Ready about 5.0 s, and it measures 4.6 s. The home page downloads 546 kB of WebAssembly instead of 873 kB (-37%). Every parity journey I ran passes. Cost: a new crate layer (ADR-0035 amendment and a `layers.rs` change), `wasm:main` and every page row +0.8%, and 83 ceilings to raise and one to add. No row passes the 2% rule, so no new `bytes-jump-accepted`.

## What was built

- **`crates/bundles/home-widgets`** (package `bundle-home-widgets`): one `lazy_loader!`, `HomeWidgetsEntry(key: ToolKey) -> Element`, whose body matches the key and calls the six Tools' entries directly (`tool_json_formatter::JsonFormatterEntry(())…`). `HomeWidget { tool }` is the component that loads the module and suspends, as `LazyTool` does, so each widget's own `SuspenseBoundary` still shows its robot.
- **The six Tool crates** make their entry `pub fn`. One word each. They keep their own `tool_entry!` loader, so each Tool's page still loads its own module.
- **`crates/app/src/home.rs`**: `home_view(key)` gives a default widget's Tool from the shared module when the saved layout holds at least `SHARE_AT_LEAST` (3) of the six, and the Tool's own module otherwise (`tool_view`, as today). `ui::app::Dashboard::open_tools()` reads the layout.
- **The stamper** (`early-fetch.ts`): the home page's early fetch is the main module, then the dashboard's module and `HomeWidgetsEntry` (not the six). A new `data-skip-when-stored="feature_layout" data-skip="<the module>"` pair, read by `wasm-early-fetch.js`, makes the script leave the shared module alone when a layout is saved (a customised dashboard may not use it).
- **`crates/gates`**: a `bundle` layer in `workspace.rs` and `layers.rs`. See question 1.

## 1. Can it be built under today's crate layers?

**No. It needs an ADR amendment and a gate change.** Three rules stand in the way, and I tried the alternatives.

| Where the split point could live | Why not |
|---|---|
| A Tool crate | ADR-0035 §2 and §4: a Tool never depends on another Tool. `layers.rs` (`internal_allowed`) has no `(Tool, Tool)` edge. |
| `ui` | `ui` may depend only on `platform`, `bridges`, `registry`, `persist`: no Tool. It is where the dashboard's own split point lives, but it cannot name the six Tools. |
| `crates/app` | The only layer that may depend on Tools, but a loader declared there is empty (`wasm-split-cli 0.7.10` reads type-index relocations as symbols; `app`'s symbols are the low ones). **Measured, not assumed:** the same code in `crates/app`, one build: `HomeWidgetsEntry` is **484 B** (the six Tools' own modules are 479 to 485 B too) and `app_bg` grows from 737,051 to 1,146,579 raw bytes. Everything the module should hold is in main. |
| A new crate | Works (this prototype). Needs a layer: `app` → bundle → Tool, `ui`, `registry`. |

What the gates say about the new crate, from `cargo test -p gates --test real_tree`, before the layer exists:

```
[layers] app: may not depend on bundle-home-widgets (ADR-0035 §2)
[layers] bundle-home-widgets: crates/bundles/home-widgets is not in any layer of ADR-0035
```

With `Layer::Bundle { name }` (path `crates/bundles/<name>`, package `bundle-<name>`; `app` may depend on it; it may depend on Tool, `ui`, `registry`; no browser crates, as `app`, `ui` and Tools) all 35 `gates` test binaries pass. The only other check that looked at the change is the clippy `unnecessary_wraps` on the host build of the new loader, which one `#[cfg_attr(not(target_arch = "wasm32"), expect(..))]` answers.

Also in conflict, as wording: ADR-0035 §7, "Code shared between Tools is copied into each Tool's module. That is accepted." The amendment says that the six default widgets are the exception, and why.

## 2. The six Tools' own pages

They keep their own modules and do not get heavier. The six entries are reachable from two split points (their own loader and the bundle's), and wasm-split 0.7.10 copies such code into both modules: the bundle's copy is the only new code, and each Tool's module is what it was. `wasm:chunks` is unchanged (219 B).

Brotli q11, the byte check's method (`measure-bytes.mjs`, rows as `bytes.rs` counts them: `rows.mjs`), `develop` + #1004 against the prototype, one build each:

| Row | Before | After | |
|---|--:|--:|--:|
| `wasm:main` | 239,572 | 241,672 | +2,100 (+0.88%) |
| `page:/` | 279,849 | 282,059 | +2,210 (+0.79%) |
| `wasm:DashboardEntry` | 61,914 | 61,176 | -738 |
| **`wasm:HomeWidgetsEntry`** | none | **155,698** (458,720 raw) | new |
| `wasm:JsonFormatterEntry` | 72,554 | 72,288 | -266 |
| `wasm:UuidGeneratorEntry` | 76,720 | 76,690 | -30 |
| `wasm:Base64CodecEntry` | 71,229 | 71,112 | -117 |
| `wasm:JwtDecoderEntry` | 83,362 | 83,453 | +91 |
| `wasm:UnixTimestampEntry` | 54,779 | 54,928 | +149 |
| `wasm:RegexTesterEntry` | 79,546 | 79,653 | +107 |
| six modules together | 438,190 | 438,124 | -66 |
| `page:/tools/json-formatter` | 279,767 | 282,086 | +2,319 (+0.83%) |
| `page:/tools/uuid-generator` | 279,730 | 282,052 | +2,322 |
| `page:/tools/base64-codec` | 279,727 | 282,055 | +2,328 |
| `page:/tools/jwt-decoder` | 279,751 | 282,075 | +2,324 |
| `page:/tools/unix-timestamp` | 279,698 | 282,028 | +2,330 |
| `page:/tools/regex-tester` | 279,761 | 282,083 | +2,322 |

- **The six modules move by -266 to +149 B (at most 0.37%), as the 78 other Tool modules do between any two builds** (-456 to +289 B, at most 0.41%). No row is over 2% above its base.
- **Main and every page row grow by about 2.1 to 2.3 kB** (0.8%). The 2,100 B in main is the new loader, `HomeWidget` and `home_view` (which reads the layout from main); I did not itemise it. About 160 B of every page's +2.3 kB is the early-fetch script, which gained the skip-when-stored lines and is inline on every stamped page (the stamper's hash and the CSP follow it).
- **Home, first load, the six widgets' modules plus main and the dashboard** (brotli q11): 739,676 → 458,546 (-281,130, -38.0%). On the wire as the harness serves it (Pages' brotli, q4): WebAssembly 872.8 → 546.2 kB, own total 921.2 → 594.6 kB.
- **Rows over their ceiling in `docs/perf/byte-ceilings.json`:** `wasm:main` (241,672 against 240,640) and 82 page rows (the worst is 1,556 B over its 280,576), plus the new row, which has none. That is **83 ceilings to raise and one to add**. `page:/` has 727 B of room today and the change needs 2,210, so none of this is avoidable by trimming.

## 3. A saved layout that differs from the defaults

The app side loads only the modules a layout needs; what over-fetches is the early fetch, which cannot know. With the skip rule it does not. Requests until the six widgets show their headings, Chromium, a phone viewport, bytes as served (`docs/perf/runs/994/layouts/`, `layout-requests.ts`). All six headings show, with no console error, in every row.

| Saved layout | #1004 alone | Prototype, no skip rule | Prototype |
|---|--:|--:|--:|
| none (the defaults) | 872,766 (8 requests) | 546,241 (3) | **546,173 (3)** |
| the defaults, reordered | 872,766 | 546,241 | 546,173 |
| 5 defaults + 1 other | 936,380 (9) | 609,877 (4) | 609,782 (4) |
| 3 defaults + 3 others | 1,186,003 (11) | 859,382 (6) | 858,996 (6) |
| 2 defaults + 4 others | 1,312,152 (12) | 1,159,243 (9) | **972,789 (8)** |
| no defaults | 1,480,345 (14) | 1,152,745 (9) | **966,505 (8)** |

- **#1004 alone already downloads the six default modules for any layout** (the early fetch). A visitor with no default widget downloads about 515 kB for nothing.
- **The prototype, with 2 defaults or fewer, loads each widget's own module, as today.** Without the skip rule, the shared module is still fetched early: +186 kB for nothing (the "no skip rule" column). With it, a layout under three defaults gets exactly main, the dashboard and the modules it shows (8 requests for six different Tools: main, the dashboard and six).
- **With 3 or more defaults the shared module serves them**, late (after the dashboard module, not early) when a layout is saved.
- **Why 3.** The six individual modules are 65 to 97 kB on the wire each, the shared one 186 kB: two defaults cost about the same either way, three or more are cheaper shared. The number is a constant; it is not tuned further.
- A user who moves to a layout of three or more defaults pays 186 kB once and not six modules; one who customises away from the defaults pays nothing for the shared module.

## 4. Home timings

Chromium 156 (Playwright), Lighthouse 13.6.0, Node 24.5.0, the harness at this branch, which is `develop`'s plus the prototype. AMD Ryzen 7 7800X3D, 12 CPUs. **Emoji images removed from both**: React `main` at `b23d97fd` (`fonts.gstatic.com` prefix swapped for a `data:` URL, as `cutover-run.md` says, `ort-wasm-*.wasm` deleted), Dioxus by `strip-emoji-dioxus.mjs` (same-length swap). `dist/_headers` kept for both (the Dioxus one holds #993's immutable rule).

How it was alternated: `measure.ts --pages home --runs 1`, one build at a time, round by round: React, #1004, prototype; ×5 (session 1), and prototype, React, #1004; ×5 (session 2, the order reversed). So each number is the median of 5 for one build, not of 15 as in a three-run session (`session.sh`, `medians.mjs`; raw files in `s1/` and `s2/`). Session 1 ran 13:49 to 14:03 on an earlier build, `proto1`: the committed code before the skip rule (stamper and script) and before a host-only clippy attribute, so its wasm differs by line numbers (`wasm:main` 241,425 B against 241,672). Session 2 ran 14:20 to 14:35 on `proto2`, built from the committed `proto/994-combined-widgets`.

Session 1, medians of 5 (percent is against React):

| Metric | React | #1004 alone | Prototype |
|---|--:|--:|--:|
| FCP | 3,258 | 3,122 (-4.1%) | 3,128 (-4.0%) |
| LCP | 5,368 | 6,543 (+21.9%) | 4,884 (-9.0%) |
| Ready | 5,217 | 6,321 (+21.2%) | 4,572 (-12.4%) |
| First result | 5,429 | 7,735 (+42.5%) | 5,987 (+10.3%) |
| Ready, repeat | 1,253 | 932 (-25.6%) | 864 (-31.0%) |
| TBT | 48 | 10 | 0 |
| CPU index | 3,095 | 2,969 | 3,039 |

Session 2 (the confirmation), medians of 5:

| Metric | React | #1004 alone | Prototype |
|---|--:|--:|--:|
| FCP | 3,328 | 3,169 (-4.8%) | 3,188 (-4.2%) |
| LCP | 5,472 | 6,570 (+20.1%) | 4,941 (-9.7%) |
| Ready | 5,278 | 6,327 (+19.9%) | 4,589 (-13.1%) |
| First result | 5,489 | 7,760 (+41.4%) | 6,050 (+10.2%) |
| Ready, repeat | 1,315 | 943 (-28.3%) | 913 (-30.5%) |
| TBT | 64 | 19 | 0 |
| CPU index | 2,912 | 3,009 | 2,934 |

- **LCP (limit +10%): met**, -9.0% and -9.7%. **Ready (limit +5%): met**, -12.4% and -13.1%. FCP (+5%) stays met. TBT 0 and CLS 0.000. The #1004 column reproduces its own PR (+21.4% and +19.9% there).
- **First result is tracked, not budgeted**, and the prototype is +10% over React on it (the Format click opens a dialog whose CodeMirror bridge, 125 kB, is not early-fetched): #1004 alone is +42%.
- **CPU index** of the builds differs by at most 4.2% in a session (limit 5%).
- **Load.** The machine was not quiet in either session: the user's ComfyUI (`main.py`, port 8188) was running: about one core in session 1 and up to about 1.7 in session 2 (`ps`'s average since it started). The 1-minute load average was 1.2 to 2.7 in session 1 and 0.7 to 5.6 in session 2 (sampled every 30 s, `load.txt`, with the busiest processes). The rounds alternate, so the three builds were exposed alike. The two sessions agree within 0.7 points on the prototype's three percentages, and within 1.8 on #1004's.
- **Not done:** a third session for 15 samples a build, WebKit and a real phone.

## 5. Parity journeys

Chromium, the `journeys`, `phone-journeys`, `harness`, `downloads`, `persistence` and `csp` projects, on a copy of the committed build, `PARITY_TOOLS` limited to the six widgets, URL Parser and Hash Generator (the Tool the failure journey goes to).

- **Home, dashboard and loading: all pass.** A first run, `-g` on the home page, dashboard, navigation, palette, dialog and toast journeys, ran 49 tests: 47 passed and 2 failed (module failure, below). The 47: `Home Page` (4), `Navigation` (3), the dashboard dialog opening a Tool (`layout-journeys`), the saved dashboard layout (`persistence.spec.ts`), axe on the home page and on the dashboard dialogs, the layout contract inside the dashboard dialog, `loading the home page` (2), the home test of `wasm-downloads.spec.ts` (the main module before the loader; the dashboard's and the widgets' module after the main one; each module once), and the command palette, dialog and toast focus journeys that open from the dashboard.
- **The robot placeholder:** `loading the home page › shows the loading indicator first, then fills the root without a layout shift` passes. It records, per `[data-testid="dashboard-widget"]`, when the robot was visible and drawn and when the Tool's content showed, and fails if a slot shows content first. It holds because `HomeWidget` suspends under each widget's own `SuspenseBoundary`.
- **Module failure:** `tool-module-failure.spec.ts` (URL Parser) failed twice in that first run, and passes when `hash-generator` is in `PARITY_TOOLS`. The test expects a Tool outside `PARITY_TOOLS` to send the visitor home; the build ports Hash Generator. It was my narrowed list, not the prototype.
- **Full run of those projects over the eight keys:** see "Rest of the run" below.

## What it would take to ship

The plan as written before the work; it was done in the four PRs above, and the path rule it asks for is the `app(home)` rule of #1010.

1. **#1004 merges first** (its `page:/` jump, +615%, is approved; this change starts from its head).
2. **A `gates:` PR**, which only the maintainer reviews by hand:
   - ADR-0035 amendment: the `bundle` layer (§2 table, §3), and the exception to §7's "shared code is copied" for the six defaults, with the numbers above.
   - `crates/gates/src/workspace.rs`, `layers.rs` (the prototype's 16 lines), a planted-edge fixture for it (Tool → bundle and `ui` → bundle fail), and the root `Cargo.toml` members glob `crates/bundles/*`.
   - `crates/gates/src/ceiling_rows.rs` (an `app(…)` PR may add `wasm:HomeWidgetsEntry`) and its test; `docs/quality/gates.md` ("Byte ceilings" row keys, "Head-stamped pages").
   - The skip rule: `wasm-early-fetch.js`, the regex of `e2e/parity/wasm-downloads.spec.ts` that parses the meta (it ends at `data-later`), a probe test for it, the stamper's CSP hash (computed).
   - Raising 83 ceilings (`wasm:main` and 82 page rows; measure + 2%, next 1,024), after the module exists.
3. **An `app(home)` PR**: the bundle crate, `home.rs`, `Dashboard::open_tools`, the six one-word `pub` edits, the new `wasm:HomeWidgetsEntry` row, the stamper's `homeEarly`. **The path check allows no kind to change six Tool crates, a new crate, `ui` and `app` together**; this needs the maintainer's own exemption, or a path-check rule for it.
4. **Byte rows needing `bytes-jump-accepted`: none.** The largest jump is 0.88% (`wasm:main`). New row: `wasm:HomeWidgetsEntry` (155,698 B). Ceilings to raise: 83 as above.
5. **Tests the prototype lacks:** a native test for `holds` and `SHARE_AT_LEAST`; one that holds the three lists equal (`ui`'s `DEFAULTS`, the bundle's `WIDGETS`, the stamper's `HOME_WIDGETS`; today the stamper's is checked against `ui`'s only); one for `feature_layout` in the script against `StorageKey::FEATURE_LAYOUT`; a mutation-testing pass over the new crate.

Effort: about a day of work on top of this branch, three PRs, and three CI cycles of 40 to 50 minutes. The riskiest PR is the `gates` one.

### Risks

- **It rests on wasm-split 0.7.10's copying of code reachable from two split points.** A dx upgrade that builds shared chunks, or moves that code into main, changes every one of these rows. The byte rows would show it.
- **Three lists must agree** (above); a default added in `layout.rs` alone leaves the bundle one Tool short, and that Tool loads its own module.
- **The skip rule couples the inline script to the saved-layout key.** A change of that key silently brings back the wasted early fetch for customised layouts.
- **All six widgets wait for one 186 kB module**: a failed or slow download delays or crashes all six at once, as a failed Tool crashes the home page today.
- **First load of the shared module for a visitor with 3 or more defaults saved is not early.** It loads after the dashboard module.
- **Not run:** WebKit (`downloads-webkit`, its libraries are not installed here), a phone, a Tool page's FCP. The 2.2 kB on every page is about 12 ms at 1.47 Mbps by arithmetic; its closest pass today is JSON Diff's FCP at +2.9% against +5%.

## Recommendation

**Ship option A.** It is the only measured change that brings both over-budget numbers under their limits, it does so with 9 to 13 points of room, and it costs +0.8% on main and every page row, which is inside the 2% rule. No variant was measured: the first build met the limits, and the variants I considered either add nothing for the budgets (two modules share less code, so they download more) or give up the saved-layout case (merging the dashboard module into this one would put the six Tools' code in every home page's module, defaults or not; not measured).

## Rest of the run

The same projects, with no `-g`, on the committed build (`journeys`, `phone-journeys`, `harness`, `downloads`, `persistence`, `csp`; the filter does not narrow them to the eight keys, so this ran every ported Tool's journeys): **644 passed, 55 skipped, 4 failed** (7.0 min, two workers).

- **The four that failed are #1004's own, not this prototype's:** the `downloads` tests that build a fixture Tool page from the home page (`wasm-downloads.spec.ts` lines 155, 232, 243, 272). #1004 gives the home page an early fetch, so the fixture's page now holds two, and it counts every module twice. `gates/downloads-home` (`02448090`, "the download test's fixture page starts from a home page with no early fetch of its own (#994)") is the fix: with that commit applied on top, on the same build, those four tests pass (4 passed). It is not in this branch.
- The three `csp.spec.ts` lines that print ✘ are the fixture's must-fail checks (`@dioxus-only`); they are counted among the passes.
- The 84 Tool pages' own download test ("downloads each module once, the main one before the loader arrives") passes for every Tool, the six included.

## Files

All under `docs/perf/runs/994/`:

| File | What |
|---|---|
| `s1/`, `s2/` | the one-round result files of the two sessions, `progress.txt` (the load average after each round) and `load.txt` (every 30 s, with the busiest processes) |
| `medians.mjs`, `session.sh` | the table above, from those files; how a session was run (paths are this machine's) |
| `layout-requests.ts`, `layouts.sh`, `layouts/` | what the home page downloads for a saved layout, and the results for #1004 alone (`base`), the prototype's first build (`proto1`) and the committed one (`proto2`) |
| `rows.mjs`, `cmp.mjs`, `rows/` | the byte rows from `measure-bytes.mjs` output, and the comparison; the before and after rows |
