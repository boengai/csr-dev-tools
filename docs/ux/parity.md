# UX parity

The rules the browser checks hold every Tool to, decided in [How is UX parity proven?](https://github.com/boengai/csr-dev-tools/issues/24). The migration's bar was "no regression against the React site". The React app was removed after the cutover ([ADR-0041](../adr/0041-retire-the-react-app.md); its tree is at the tag `react-final`), so the bar is now the behaviour these checks hold. A check never has a second build to run against. Improvements are welcome, but they are their own pull requests (see "Improvements").

"Parity" survives as a name: the checks live in `e2e/parity/` (the harness, described in [its README](../../e2e/parity/README.md)), and the journeys that held both builds still hold the one that is left.

## The reference

- **The Dioxus shells are the spec** ([README.md](README.md)), in `crates/ui/src/shells/`. The specs under `e2e/` hold the behaviour: if a change makes a spec fail, either the change is wrong, or the spec's expectation is an intended change and the same pull request updates it and says why.
- **Every Noto emoji image stays** (each `NotoEmoji`, `crates/ui/src/components/noto_emoji.rs`): the flying-saucer loading indicator, the robot on the home page and in the processing steps, and the thinking face and bomb in the image and colour Tools. They keep their places. Their source was `fonts.gstatic.com` (512 px, 340 to 622 kB); since [#1204](https://github.com/boengai/csr-dev-tools/issues/1204) they are files of the site, scaled to twice the size they are shown at (`crates/ui/assets/emoji/`), with the notice CC BY 4.0 asks for (`public/licenses/emoji/NOTICE.txt`). Performance budget runs still remove them from every build they compare ([budgets.md](../perf/budgets.md)). Dropping them or replacing the loading indicator is an improvement.

## The Playwright specs

The spec files in `e2e/` (journeys per Tool or per category, `layout-journeys.spec.ts`, and `platform/`) are the main proof. They run against `dist` under the post-migration CSP (`playwright.config.ts`).

- **Which journeys run for a Tool** is its one line in `e2e/parity/dioxus-filter.ts` (`testMatch` for its spec files, `grep` for its tests in them). All 84 Tools have a line; the gates fail a Tool without one ([gates.md](../quality/gates.md) "The Dioxus spec filter").
- **Saved inputs are part of it.** The persistence journeys (`e2e/persistence.spec.ts`, ADR-0032) follow these rules too, and keep to the same DOM contract.
- **There are no retries.** A flaky journey is a finding, not noise.
- **The specs read the DOM contract.** That includes:
  - roles and accessible names, the labels and the `name` attributes (`dialog-source`, `cidr-input` and others), and the test ids,
  - the `data-slot` values (`tool-surface`, `tool-status`, `tool-output`, `output-placeholder`, `empty-state`),
  - `data-has-value` on the output `<pre>` and on `[data-slot="tool-output"]`,
  - `aria-live="polite"` regions, and toast texts such as "Copied to clipboard".
- **Library and class selectors are the exception.** The code editors are the real CodeMirror and Monaco behind the bridges, so some specs name `.cm-editor`, `.cm-content`, `.monaco-editor` and `.view-lines`. Everything else is found through the contract above: a Tailwind class is not a selector.
- **Changing a spec** is a deliberate act, made when behaviour is meant to change, with the reason in the pull request. A `port` or `shell` pull request may change only its Tool's line in the filter and its entry in `e2e/parity/layout-fixtures.ts`, and no kind in [gates.md](../quality/gates.md) "PR kinds" lists the journey specs themselves, so how a spec change lands is the maintainer's decision.

## The parity harness

`e2e/parity/` holds the checks that run over every Tool, with no per-Tool test work: a Tool joins them when it is in the registry. Its projects, devices and environment variables are in [e2e/parity/README.md](../../e2e/parity/README.md).

### Layout contract suite

A Playwright suite (`layout-contract.spec.ts`, `layout-contract.ts`) that runs every Tool with a layout through the checks of its shell.

- **What it covers:**
  - It reads the Tool list and each Tool's layout from `scripts/site/tool-routes.ts`, so a new Tool joins it with no per-Tool test work.
  - The bad-input fixtures (`LayoutErrorFixture`: `storage`, `steps` or `never`) are in `e2e/parity/layout-fixtures.ts`, one entry per Tool.
  - It runs on the Tool route for every Tool, and in the dashboard dialog for one Tool per layout.
- **What it checks:**
  - The status slot sits above the work area.
  - The output's placeholder is the empty state, or, for a Generator, a value shows on open.
  - The action that takes the output away sits with the output.
  - No alert shows on open.
  - Bad input appears in the status slot and clears the output.

The layout guard's rules (a Tool renders its shell, builds no dialog of its own, and an opt-out names an ADR) are compile-time and source rules in Rust: `tool_entry!` and the `gates` crate ([gates.md](../quality/gates.md) "The layout guard" and "Source rules").

### Browsers and devices

| Project | Runs |
|---------|------|
| Desktop Chromium | The whole suite |
| Emulated phone (Pixel 7: touch, mobile viewport, `isMobile`) | The contract suite, and the journeys' mobile tests |
| Desktop WebKit | The contract suite, and the two-engine download test |

WebKit is included because [Safari downloads preloaded WebAssembly twice](https://github.com/boengai/csr-dev-tools/issues/35) found a WebKit-only difference.

### Waiting and loading

- **There is no app-level "ready" signal.** Tests wait on the DOM, as a visitor does.
- **There is one loading check per page type** (home and Tool route), under the performance harness's slow-4G throttle. It checks that:
  - the loading indicator shows before the app,
  - the root fills in without a layout shift (the CLS budget caps this too),
  - keys pressed and clicks made while it loads cause no console error, and the first field takes focus normally once it appears. The root is empty until the app starts, so there is nothing to type into before the app is ready.

### Accessibility

- **axe** (`@axe-core/playwright`, tags `wcag2a`, `wcag2aa`, `wcag21a` and `wcag21aa`) runs on every Tool route twice: on open, and in the bad-input state from the contract suite's fixture. It also runs on the home page and in the dashboard dialog.
- **The a11y baseline** (`e2e/parity/a11y-baseline.json`, a gate file) lists the failures the React build had when it was retired. A page may not fail a rule that is not on its list, or fail it on more elements than listed. The list only shrinks, by hand: no entry is added, and removing one is an improvement.
- **A keyboard and focus journey for each primitive**: dialog, select, dropdown menu, tabs, slider, switch, checkbox, radio group, toast, sortable grid and the command palette (`e2e/*-focus.spec.ts`).
  - Each journey opens, moves, picks and presses Escape, and checks that focus returns to the trigger.
  - Each journey is part of that primitive's definition of done in [What is the UI foundation?](https://github.com/boengai/csr-dev-tools/issues/22). The behaviour of each primitive is written down beside it, in `crates/ui/src/primitives/<name>.md`.
- **Accessible names have no separate check.** The specs find elements by role and label, so a missing name fails them.

### Screenshots

On a pull request, CI uploads a desktop and a phone screenshot of each Tool the pull request changes (`e2e/parity/screenshots.spec.ts`, `touched-tools.ts`). They are evidence for the reviewer, not a gate: a pixel diff would fail on noise.

## The reviewer's hand check

This is the UX part of a pull request that changes how a Tool looks or behaves. It covers only what automation can't judge.

- **Look at it in GPU Chrome,** not only in Playwright's bundled Chromium, which hides canvas and image aliasing. Build the pull request (`pnpm build`, then `node crates/gates/scripts/serve-site.mjs dist 4174 docs/quality/post-migration-csp.txt`), and open the Tool next to the live site, <https://csr-dev-tools.pages.dev>, which serves the previous release. Check desktop width and phone width.
- **Golden path and one error case,** driven by hand.
- **Feel:** motion, focus rings, hover and pressed states, and the debounce.

What else a pull request must contain, the PR templates and the merge gates are in [gates.md](../quality/gates.md) (ADR-0036). The `port` and `shell` templates in `docs/quality/pr/` copy this checklist.

## Improvements

A `ux-improvement` is an intended change in how a Tool looks or behaves, as opposed to a fix that restores the behaviour above.

- It is filed as an issue labelled `ux-improvement`, and it is its own pull request.
- It updates the spec or the page in this folder that it changes, and, when it fixes an a11y baseline entry, removes that entry.
- A check an improvement adds that the React build could not pass is tagged `@dioxus-only` (`DIOXUS_ONLY` in `e2e/parity/tags.ts`). The tag dates from when both builds ran these specs; a new check needs none.

Five improvements landed before the React app was removed, each in the Dioxus build alone, so they are known differences from what React did and not regressions:

- a visible keyboard focus ring on `Button` ([#321](https://github.com/boengai/csr-dev-tools/issues/321)),
- toasts kept clear of display cutouts by the safe-area insets ([#354](https://github.com/boengai/csr-dev-tools/issues/354)),
- a "Licences" link to the font licence notice in the Settings dialog ([#1007](https://github.com/boengai/csr-dev-tools/issues/1007)),
- the page kept clear of display cutouts in landscape, by padding the header, the Tool page, the home page's widgets, the drawer and the full-width overlays by the left and right safe-area insets ([#1121](https://github.com/boengai/csr-dev-tools/issues/1121)),
- the header given its 3rem plus the top safe-area inset, so that in the app installed to an iPhone's home screen its buttons no longer sit under the status bar ([#1128](https://github.com/boengai/csr-dev-tools/issues/1128)).

The foundation differences in [ADR-0034](../adr/0034-ui-foundation-on-the-platform.md#9-foundation-differences) came with the UI primitives. They are not `ux-improvement`s.
