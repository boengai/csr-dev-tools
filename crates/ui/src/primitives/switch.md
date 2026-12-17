# The switch primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix switch, `src/components/common/input/SwitchInput.tsx`, as it
behaves in Chromium. Its journey is `e2e/switch-focus.spec.ts`.

## What it is

- An `<input type="checkbox" role="switch">` with `appearance-none`, 44 px by
  24 px, in a `span` of the same size that holds the thumb. Radix draws a
  `button` with `role="switch"`.
- Off it has a grey border and fill, and the white 20 px thumb stands at the
  left. On it has the primary colour and the thumb stands at the right.
- The owner holds the state. `checked` is what the switch shows, also when the
  owner changes it from outside. `on_change` is called with the state asked
  for.

## What is announced

- Its role is `switch` and its state is `checked`. It is named by the text of
  the `label` whose `for` is its `id`, and a click on that text toggles it.

## Focus and keys

- It is one Tab stop, in reading order. Shift+Tab goes back.
- **Space** and **Enter** toggle it. Focus stays on it. A native checkbox
  toggles on Space alone, so the primitive adds Enter.
- **Escape** does nothing of its own: in a dialog, it closes the dialog.
- A click toggles it.
- A focused switch draws nothing, as on `main`: the stylesheet removes the
  outline from `:focus`, and the switch adds no ring.

## Deliberate differences from `main`

- **No `disabled`, `aria_label`, `name` or `on_blur`.** Nothing passes one on
  `main`. Each comes with the first call site that needs it.
- **The owner is to take every change.** React's controlled switch goes back
  to `checked` when the owner refuses a change. Dioxus writes `checked` only
  when its value changes, so a refused change leaves the switch as the visitor
  set it.
