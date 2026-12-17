# The slider primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s `RangeInput`, `src/components/common/input/RangeInput.tsx`, on Radix's
Slider, with `FieldForm`'s fieldset and label around it. The primitive is
built on the browser's own `<input type="range">` (ADR-0034 §2), so the keys
are the browser's.

## What it is

- A `fieldset` with the label, then one row: the range, then the number box.
  The label is a `label` whose `for` is the number box, as on `main`, so the
  number box is the one the label names, and clicking the label focuses it.
- The range is a `slider` named by the same label, through `aria-labelledby`,
  as on `main`. A native range adds a second `<input>` to the fieldset
  (ADR-0034 → Consequences), so a spec finds the number box by role
  `spinbutton` and the range by role `slider`, both with the label's text.
- It shows one value, held as text by its owner. The range shows it held
  between `min` and `max`, and text that is not a number as `min`. The number
  box shows the owner's text as it is, so an owner that keeps an empty box
  shows it empty.
- The range's thumb is on the step nearest to the value, counted from `min`,
  as any range does. Radix draws it at the value itself. The filled part is
  drawn behind the range, from the start of the track to the thumb, as
  Radix's `Range` is. A value off the step is one an owner may hold, such as a
  saved one.
- The owner passes `min`, `max` and `step`. `step` is 1 by default, and it is
  only the range's: the number box takes none, as on `main`.
- Each slider's ids are its own, so two on a page do not name each other.

## What is announced

- The range's name is the label, and its value, `min` and `max` are the
  browser's own `aria-valuenow`, `aria-valuemin` and `aria-valuemax` for a range
  input. The number box is a `spinbutton` with the same name.
- Nothing is announced beyond that: no live region.

## Keys and focus

- **Tab** reaches the range, then the number box, then the next field.
  **Shift+Tab** goes back the same way. The range has no `tabindex`; it is a
  native input.
- **Right** and **Up** raise the value by one `step`, **Left** and **Down**
  lower it. **Home** goes to `min`, **End** to `max`. Past an end nothing
  changes.
- **Page Up** and **Page Down** raise and lower it by a larger step. The size
  is the browser's, about a tenth of the range; Radix's is ten steps.
- Focus stays on the range through every one of these keys, and so does a
  click on the track: a click moves the value to where it fell and focuses the
  range. Dragging the thumb moves it the same way.
- Keyboard focus draws a ring on the thumb, as Radix's does: a box-shadow
  (`ring-2`) in the primary colour at 30%. `src/index.css` removes the outline
  from every `:focus`, so in forced-colors mode nothing shows, as on `main`.
  That is the whole site's, not the slider's, and a `ux-improvement`
  (`docs/ux/parity.md`).
- **Escape** does nothing. A slider has no popup, so it has no focus to return.
  Escape reaches whatever is around it, a Tool dialog for one.
- Typing in the number box changes the value as each key arrives, and focus
  stays in the box. The range follows the held value.
- When the number box loses focus showing text the owner does not hold, such
  as a fraction that was dropped, its value is written again with the owner's
  text, as React's controlled input does at once, and focus is not lost. The owner is told the value in either
  case.
- When the number box loses focus, the owner is given the value held between
  `min` and `max`, so the box is brought back to it. An emptied box ends at
  `min`.

## What the number box passes on

As on `main`:

- an empty box and a lone `-` pass as they are, so the owner decides what to
  show;
- any other text must be a number, and its fraction is dropped downwards:
  `2.9` passes `2`, and `-0.5` passes `-1`. Text that is not a number passes
  nothing;
- an unfinished number, such as `1e`, reads as an empty box to the browser, so
  it passes as one, and the owner's text replaces what was typed;
- so a Tool with a fractional `step` cannot take a fraction in the box, as on
  `main`. The range itself does. That is a defect kept for parity, to be
  filed as a `ux-improvement` after cutover (`docs/ux/parity.md`).

## Differences from Radix

Deliberate, and the only ones (ADR-0034 §2):

- **Shift with an arrow** moves ten steps in Radix. A range ignores Shift.
  WAI-ARIA's slider pattern does not ask for it.
- **Page Up and Page Down** move by the browser's larger step, not by ten steps.
- **The thumb and track** are drawn by the browser's range pseudo-elements,
  sized and coloured as Radix's thumb and track are. The thumb stays inside the
  track's ends, as Radix's does.
- **There is no `disabled` or `name`.** No Tool disables a slider, and `main`'s
  `name` reaches no element: Radix writes it to a hidden input only inside a
  `form`, and no Tool has one.
- **Vertical and right-to-left sliders** are not built. No Tool has one.
