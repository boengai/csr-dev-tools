# The tabs primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix tabs, `src/components/common/tabs/Tabs.tsx`, as it behaves in
Chromium. The journey is `e2e/tabs-focus.spec.ts`.

## What it is

- A `role="tablist"` of `role="tab"` buttons, and a `role="tabpanel"` for each
  tab. It follows the WAI-ARIA tabs pattern with automatic activation, as in
  Radix: the tab that has focus is the selected one.
- The tabs are horizontal (`aria-orientation="horizontal"`).
- The selection is the owner's with `value` and `on_change`, or the tabs' own,
  starting on `default_value` or the first tab. `on_change` is called only for
  a tab other than the selected one.
- A tab is a label (`TabItem::label`), not a slot the caller fills, so the
  button, its role and its look are ours (ADR-0034 §5). `TabItem::disabled`
  is the one thing a caller sets on it. No class and no style.
- The tablist takes an `aria_label` when a name helps. `main` gives it none.

## The tabs

- **Names and links.** Each tab has an `id` and `aria-controls` naming its
  panel; each panel has `aria-labelledby` naming its tab, so the panel's
  accessible name is the tab's label. The ids are unique per instance and
  are built from the position, so a label with spaces or symbols is safe.
- **`aria-selected`** is `true` on one tab and `false` on the others.
- **Roving `tabindex`.** One tab has `tabindex="0"`; the others have `-1`.
  It is the tab that has focus, and with focus outside the list, the selected
  tab (they differ only if the owner refuses an arrow's pick). Tab from before
  the tablist lands on the selected tab, and Tab from it leaves the tablist. When no tab is selected, or the selected one is
  disabled, the first tab that is not disabled is the stop.
- **The right and left arrows** move focus to the next and the previous tab
  that is not disabled, select it, and wrap round at the ends.
- **Home and End** go to the first and the last tab that is not disabled, and
  select it.
- The up and down arrows, Escape, Enter and Space do nothing to the tablist. The
  page's own meaning of up and down (scrolling) is left alone, and Escape
  goes on to a dialog around the tabs, which it closes. A key with Ctrl, Alt,
  Meta or Shift held is the browser's.
- **A click** on a tab selects it and, as the browser does for a button,
  gives it focus. A click on the selected tab does nothing.
- **A focus ring.** A tab shows a ring while it has keyboard focus
  (`focus-visible`), and so does a panel that is a stop. `main` shows none,
  since `src/index.css` removes the outline from everything.
- **A tab keeps its identity** when `items` change order: tabs are keyed by
  their value, and the arrow keys start from the tab that has focus.
- **A disabled tab** is a `disabled` button: no click, no focus, and the
  arrow keys skip it. It is shown at half strength.

## The panels

- **The selected tab's panel shows and holds its content.** Every other
  panel's element stays in the DOM, `hidden` and empty, so each tab's
  `aria-controls` names something. Content comes back fresh when its tab is
  selected again, as on `main`: a Tool that wants it kept holds it in its own
  state.
- **A panel is a tab stop** (`tabindex="0"`), as in Radix: Tab from the
  selected tab goes to the panel, then to what is inside it. This is
  more than the WAI-ARIA pattern asks, so it is kept (ADR-0034 §1).
- **A panel fades and rises in** over 300 ms when it shows (`starting:`), as
  on `main`. It has no exit, as on `main`: the exit there never runs.

## What is announced

- The tablist reads as a tab list, each tab as "tab, 1 of 2", with its label
  and "selected" for the one that is. The panel reads with the tab's label as
  its name.

## Differences from Radix

- **The indicator does not slide.** On `main` a box and a line under the
  tabs move to the selected tab on a spring, measured in JavaScript. Here the
  selected tab draws its own box, and the line under the others is
  made of the tabs and the ends of the tablist, so nothing is measured and the
  indicator appears in place (ADR-0034 §6 allows it on first paint; this is
  every selection). A slide needs a measuring call in `platform`, and a
  `platform` PR is separate.
- **A keyboard focus ring** on a tab and on a panel, which `main` does not
  draw (see "The tabs").
- **No `aria-orientation` choice, no right-to-left, no manual activation.**
  Radix offers them. Every call site on `main` uses the defaults, so none is
  built.
- **The tablist is not itself a tab stop.** Radix's tablist has `tabindex="0"`
  and hands focus to the selected tab; here the selected tab is the stop, as
  the WAI-ARIA pattern says. Tab lands on the same tab.
- **A click selects on release** (`click`). Radix selects on the press.
- **A tab does not select when it takes focus by other means.** Radix selects
  on every focus; here only the arrow keys, Home, End and a click select, and
  they are the only ways focus moves between tabs.
- **No trigger-less item.** `main`'s `Tabs` accepts an item with no trigger,
  which shows a panel and no tab. No call site does that.
- **An inactive panel's element stays** (hidden, empty), where Radix removes
  it. ADR-0034 §4 decided it, so `aria-controls` is never dangling.
