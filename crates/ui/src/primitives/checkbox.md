# The checkbox primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix checkbox, `src/components/common/input/CheckboxInput.tsx`, as it
behaves in Chromium. Its journey is `e2e/checkbox-focus.spec.ts`.

## What it is

- An `<input type="checkbox">` with `appearance-none`, 16 px square, in a
  `span` of the same size that holds the drawn tick. Radix draws a `button`
  with `role="checkbox"`; the native input has the role, so no ARIA is
  written.
- Unchecked it has a grey border and fill. Checked it has the primary colour,
  and a white tick (the same 10 px path as `main`) shows. The tick is an
  `svg` after the input, shown by `peer-checked`, so it is drawn in
  `currentColor` and stays visible in forced-colours mode, which a background
  image would not.
- The owner holds the state. `checked` is what the box shows, also when the
  owner changes it from outside the box (chmod's presets and octal box).
  `on_change` is called with the state the input has after a click or Space.
- It takes an `id` and an `aria_label`, as `main`'s does.

## What is announced

- Its role is `checkbox` and its state is `checked`. It is named by its
  `aria_label`, or by the text of the `label` around it. A `label` that wraps
  it names it, and a click on that label's text checks it.

## Focus and keys

- It is one Tab stop, in reading order. Shift+Tab goes back.
- **Space** checks or unchecks it. Focus stays on it.
- **Enter** does nothing, as on `main`, where Radix prevents it. A native
  checkbox has no Enter action outside a form, and no Tool puts one in a form.
- **Escape** does nothing and leaves focus on it.
- A click checks or unchecks it, and focuses it in Chromium.
- A focused box draws nothing, as on `main`: the stylesheet removes the outline
  from `:focus`, and the box adds no ring. A ring would be a `ux-improvement`
  (`docs/ux/parity.md`).

## Deliberate differences from `main`

- **No `disabled`, `name` or `on_blur`.** No Tool passes `disabled` or
  `onBlur`. `name` reaches no element on `main` outside a form, and no Tool
  has a form. Each comes with the first Tool that needs it.
- **The owner is to take every change.** React's controlled checkbox goes
  back to `checked` when the owner refuses a change. Dioxus writes `checked`
  only when its value changes, so a refused change leaves the box as the
  visitor set it. Every call site on `main` takes the change (toggles, or sets
  the state to the one it is given), so nothing needs the other behaviour.
