# The select primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix select, `src/components/common/input/SelectInput.tsx`, as it
behaves in Chromium. The journey is `e2e/select-focus.spec.ts`.

## What it is

- A `button` with role `combobox` (the trigger), and, while open, a
  `role="listbox"` of `role="option"` divs. It follows the WAI-ARIA
  select-only combobox pattern, with Radix's focus model: focus moves into
  the list, onto an option.
- It is always controlled. The owner holds `value` and changes it in
  `on_change`, which is called only when the pick differs from `value`.
  `None` and `""` show the placeholder.
- The trigger keeps the `id` it is given, so a `<label for>` names it. It
  takes an `aria_label` or a `labelled_by` for a name that is not a label.
  The list carries the same name. Given only an `id`, it points at
  `{id}-label`, the id `FieldForm`'s label has on `main`.
- Variants are enums: `SelectSize` (`Default`, `Compact`) and `SelectWidth`
  (`Fill`, `Fit`). No class and no style.

## The trigger

- It says what it is: `aria-expanded`, `aria-haspopup="listbox"`,
  `aria-autocomplete="none"`, and, while open, `aria-controls` with the
  list's id. `data-state` is `open` or `closed`, and `data-placeholder` is
  set while the placeholder shows, as on `main`.
- **Enter, Space, and the Up and Down arrows** open the list. The key does
  nothing else.
- A click opens it.
- **A letter** picks the first option that starts with it, from the
  selected one on, and does not open the list. A search is the letters typed
  within one second of each other. The same letter typed again steps round the
  options that start with it. A space typed while a search runs is part of it, and never presses the button, even when it finds nothing new.
  Disabled options are never found.
- Ctrl, Alt and Meta with a key leave it to the browser.
- `on_blur` fires when focus leaves the trigger, which it does when the list
  opens, as on `main`.

## The list

- **Placement.** It is in the top layer (`popover="manual"`), so a `<dialog>`
  or an `overflow` does not clip it, and it works inside a modal. It opens
  under the trigger, on its left edge, as wide as the trigger. It flips above
  when it does not fit below and there is more room above, and shifts to stay
  on screen. It is at most 30% of the viewport high and scrolls.
- **Open.** The list is mounted when it opens and removed when it closes.
  There is no exit animation, as on `main`. It enters with a spring: its
  opacity over 200 ms, and its scale and offset over 450 ms, which overshoots
  by 3.7% (a `linear()` curve from `main`'s stiffness 300 and damping 25).
- **Focus.** On open, focus goes to the selected option, or to the first
  option that is not disabled (also when the selected one is disabled). Focus is on an option from then on, and moves
  with the arrow keys. Hovering an option moves focus to it, as on `main`.
- **The Up and Down arrows** move to the next and the previous option that is
  not disabled, and stop at the ends. **Home and Page Up** go to the first,
  **End and Page Down** to the last.
- **Enter, Space or a click** on an option picks it and closes the list. The
  selected option takes no click, as on `main`. Picking the option already
  selected closes the list and calls nothing.
- **A letter** moves focus to the match, by the search rules above. With no
  match, focus stays.
- **Escape** closes the list without a pick. It is the list's: inside a modal
  the key goes no further, so the modal stays open and a second Escape closes it.
- **Tab and Shift+Tab** do nothing while the list is open. Focus stays on the
  option and the list stays open.
- **A press outside the list** closes it, with no pick, and goes no further:
  what is under it is not clicked. The list sits on a transparent layer the
  size of the page, so the press lands on the layer.
- **A pointer that moves over an option** highlights and focuses it. A list
  that opens, or scrolls, under a still pointer changes nothing, so the keys
  keep the option they are on.
- **The wheel over the open list stays there.** It does not reach the select's
  ancestors, so one that zooms on the wheel leaves the list to scroll. Presses
  and clicks do bubble: an ancestor that must not see them stops them itself.
- **Closing, by any of these,** puts focus back on the trigger. An outside press
  does too, as on `main`.
- A disabled option cannot be picked or highlighted, and is `aria-disabled`. A
  press on one takes no focus from the option that has it.
- **The list closes** when `options` change under it, or when the select is
  disabled, since its rows and highlight are positions in the options it opened
  with. Radix updates the list in place. Nothing on `main` changes options while
  the list is open.
- The list has no option when `options` is empty, and opens on nothing: Escape
  and Tab still work from the trigger.

## What is announced

- The trigger reads as a combobox with its name and value, and "expanded" or
  "collapsed".
- Each option is an `option` with `aria-selected`, true for the picked one.
  The pick also shows a check, hidden from the accessibility tree by being
  an icon with no text.

## Differences from Radix

- **No `aria-hidden` on the page behind the list.** Radix hides it from
  assistive technology and removes its pointer events. Here the layer takes the
  pointer instead, and the page stays readable. Focus is on the list, and
  Tab cannot leave it.
- **No hidden native `<select>`.** Radix adds one only inside a `<form>`, and
  no Tool on `main` uses a form.
- **No `name`.** It lands on nothing in the DOM on `main` outside a form.
- **Scroll buttons and the arrow.** Radix's `Arrow` draws nothing in the
  popper position, and its scroll buttons are not rendered by `main`.
- **A pointer press selects on release on `main`;** here a click picks.
- **Typing ignores the case of ASCII letters only.** Radix folds every
  letter's case. Folding all of Unicode costs about 4 kB of the page's
  wasm (with the mouse events below), and no option on `main` is spelled with
  one.
- **The outside press and the hover are mouse events, not pointer events,**
  for the same bytes. A touch press still sends the browser's mouse events.
- **Where the list is placed** is our own code, not Floating UI. It matches
  Radix's side and alignment, and does not follow a trigger that moves while
  the list is open: it is placed once, as the list opens.
