# UX parity harness

The Dioxus app's Playwright suite ([issue 41](https://github.com/boengai/csr-dev-tools/issues/41)): the Tools' journeys, the layout contract, axe, the loading check, the CSP fixture and the download test. It runs over `dist`. The rules are in `docs/ux/parity.md`; the term is in `CONTEXT.md` → UX parity.

## Running it

```bash
pnpm build   # the harness runs against a built site
pnpm test:e2e       # playwright.config.ts: every project, no retries
```

- `PARITY_TOOLS=json-formatter,base64-codec` limits the harness to those Tools. A key that names no Tool fails the run.
- `pnpm test:e2e --project=harness parity/layout-contract.spec.ts` runs one project and one file.

CI runs it in the `dioxus` job.

## What runs where

| Project | Device | Runs |
|---|---|---|
| `journeys` | Desktop Chrome | the journeys: `e2e/*.spec.ts` and `e2e/platform/` |
| `persistence` | Desktop Chrome | the stored-value contract's journeys (`persistence.spec.ts`), filtered by `tools` rather than by `journeys.grep` |
| `harness` | Desktop Chrome | `layout-contract.spec.ts`, `a11y.spec.ts`, `loading.spec.ts` |
| `phone-contract` | Pixel 7 (touch, `isMobile`) | `layout-contract.spec.ts` |
| `phone-journeys` | Pixel 7 | the journeys' mobile tests (titles with "mobile viewport"; the DB Diagram's 375px test starts from its desktop canvas, so it runs in `journeys`) |
| `webkit` | Desktop Safari | `layout-contract.spec.ts` |
| `screenshots` | Desktop Chrome and Pixel 7 | `screenshots.spec.ts`, for the Tools in `SCREENSHOT_TOOLS` |

No project retries: a flaky check is a finding, not noise.

## The parts

- **Layout contract** (`layout-contract.spec.ts`, `layout-contract.ts`). Reads every Tool and its layout from `scripts/site/tool-routes.ts`. For each Tool with a layout, on its route: the status slot sits above the work area (before the output, and before the source field; for a Comparator or Generator before every field and option, since only Codec and Transformer options sit above it), the output shows its placeholder (a Generator shows a value, marked `data-has-value`), the action that takes the output away sits with the output (Copy, or Download for a Generator's image), no alert shows, and the bad input shows in the status slot and clears the output. One Tool per layout runs again in the dashboard dialog, and each File Processor's dashboard tile is checked to be one plain button that opens the dialog. The error path starts from bad input; that it clears an output that held a value is covered by `layout-journeys.spec.ts`, one Tool per layout.
- **Bad-input fixtures** (`layout-fixtures.ts`). The `LayoutErrorFixture` data (`storage`, `steps`, `never`), read by this harness. A Tool whose input cannot be invalid has `never` and a reason, and its error-path test is skipped with that reason in the title.
- **Loading check** (`loading.spec.ts`). The home page and a Tool route (the first of Hash Generator, Escaped JSON Stringifier, JSON Diff and Number Base Converter the run has: the performance budget's Tool pages that open on a field; a run with none of them shows a skipped test saying so), on a Pixel 7 under the perf harness's slow-4G throttle (`e2e/perf/throttle.ts`), applied through CDP, so Chromium only. The Noto emoji loading indicator is visible, and its image drawn, before the content it stands in for (both confirmed in an animation frame, so an indicator replaced before it is painted does not count): in each dashboard widget its own robot before that widget's Tool, and on a Tool route the flying saucer before the Tool. The check answers the Noto emoji files (the site's own `/assets/<name>-dxh<hash>.WEBP`, or Google's URLs on `fonts.gstatic.com` for a build from before [#1204](https://github.com/boengai/csr-dev-tools/issues/1204)) with a local stub, so the gate judges that the indicator is drawn, not how fast the animation downloads. An indicator that points anywhere else is still never drawn. The page fills in with a layout shift of at most 0.01, the CLS budget. Keys and taps while it loads cause no console error, and afterwards the first field takes focus.
- **axe** (`a11y.spec.ts`). Runs with tags `wcag2a`, `wcag2aa`, `wcag21a` and `wcag21aa` on every Tool route when it opens, and again in the bad-input state from the contract's fixture. It also runs on the home page and in the dashboard dialog, once per layout, on the Tool the contract suite opens there (`DIALOG_TOOL`, or on a build without it the first Tool of that layout). The recording covers the dialog of every Tool with a layout, so that fallback has its own baseline entry. It waits for the loading indicator and the cards' fade-in to finish first, because axe reads colour through opacity.
- **Screenshots** (`screenshots.spec.ts`, `touched-tools.ts`). On a pull request, CI saves a desktop and a phone screenshot of each Tool whose own module the PR changes, and uploads them as the `parity-screenshots` artifact. They are evidence for the reviewer, not a gate. A change to a shared shell names no Tool. To take screenshots by hand, run `SCREENSHOT_TOOLS=<keys> pnpm test:e2e --project=screenshots`.

## The a11y baseline

`a11y-baseline.json` lists the axe failures accepted until they are fixed. Each entry is a page (`home`, `dashboard-dialog`, `<tool>:open`, `<tool>:bad-input`) with the rule ids it fails and on how many elements. A page that is not listed fails nothing. A run fails when a page fails a rule that is not on its list, or fails it on more elements than listed. A rule that fails on fewer elements than listed is noted on the test as an annotation, not a failure.

Entries count elements rather than naming them by selector, so the list holds when markup changes, while a new failing element still fails the run.

It only shrinks, by hand: no entry is added, and removing one is an improvement (`docs/ux/parity.md` → Improvements). It is a gate file.

## The `@dioxus-only` tag

`DIOXUS_ONLY` in `tags.ts` is a tag in a test's title. The `csp` project (`playwright.config.ts`) runs the tests of `parity/csp.spec.ts` that carry it. A new check needs no tag.

## The config

`defineParityConfig` (`config.ts`) builds the projects; `playwright.config.ts` calls it with its server and the ported Tools. The stored-value contract's journeys (`persistence.spec.ts`) run in their own `persistence` project. `journeys.grep` does not filter them: each one skips unless its Tools are in `tools`, and the dashboard layout and settings journeys run whenever `home` is on.

`home: false` says a build has no home page or dashboard, and the tests that open `/` then skip. It defaults to `true`.
