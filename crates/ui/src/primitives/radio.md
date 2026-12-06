# The radio group primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix radio group, `src/components/common/input/RadioGroupInput.tsx`,
as it behaves in Chromium. Its journey is `e2e/radio-focus.spec.ts`.

## What it is

- A `div` with `role="radiogroup"`, holding one `<label>` for each option. Each
  label wraps a native `<input type="radio">` with `appearance-none`, a 16 px
  circle, in a `span` of the same size that holds the drawn dot, and then the
  option's text. Radix draws a `button` with `role="radio"` and a wrapping
  label; the native input has the role, so no ARIA is written on an option.
  The group's `role` is written because no native element has it: a
  `fieldset` is a `group`, not a `radiogroup`, and the journey and the Tools
  find it by that role.
- An unpicked radio has a grey border and fill. The picked one has the primary
  border and an 8 px primary dot. The dot is a `span` after the input, shown by
  `peer-checked`, so it is a painted element and not a background image, and
  stays visible in forced-colours mode.
- The owner holds the state. `value` is the `value` of the picked option, also
  when the owner changes it from outside the group. `on_change` is called with
  the `value` of the option the visitor picked. A `value` that is no option's
  leaves every radio unpicked.
- A `RadioOption` is a `value`, a `label` and a `disabled` flag. The text is
  ours, not a slot the caller fills (ADR-0034 §5).
- The group wraps its options onto more lines when it is narrow
  (`flex-wrap`), with a 16 px gap, as on `main`.
- It takes an `id`, an `aria_label` and an `aria_labelledby`, as `main`'s does.

## One group per instance

- Native radios group by `name` across the whole page, so each group makes its
  own `name` (`radio-group-<n>`) and gives it to all its radios. Two groups on
  one page never swap their pick, and the arrow keys stay inside one.
- The caller cannot pass a `name`. On `main` it reaches no element outside a
  `<form>` (Radix draws a hidden input only in one), and no Tool has a form.

## What is announced

- The group's role is `radiogroup`, named by its `aria_label` or by the text
  whose id is `aria_labelledby`. A `<label for>` cannot name it.
- Each option's role is `radio` and its state is `checked`. It is named by the
  text of the label around it, and a click on that text picks it.

## Focus and keys

- **Tab** reaches one radio of the group: the picked one, and with none picked
  (the owner's `value` is no option's) the first in Chromium going forward and
  the last going back, which is the browser's. Radix always lands on the first.
  The next Tab leaves the group.
- **The arrow keys**, all four, move focus to the next or the previous enabled
  radio, pick it, and wrap round at the ends. `on_change` is called with each.
  Radix does the same.
- **Space** picks the focused radio when it is not picked. Focus stays on it.
- **Enter** does nothing, as on `main`, where Radix prevents it. A native radio
  has no Enter action outside a form, and no Tool puts one in a form.
- **Escape** does nothing to the group. It goes on to a dialog around it, which it closes, as the Tools' radios are in dialogs.
- **A click** on a radio or on its label's text picks it and, in Chromium,
  gives the radio focus.
- A focused radio draws nothing, as on `main`: the stylesheet removes the
  outline from `:focus`, and the group adds no ring. A ring would be a
  `ux-improvement` (`docs/ux/parity.md`).
- **A disabled option** is a `disabled` input: no click, no focus, the arrow
  keys skip it, and the radio and its dot are shown at half strength. The
  label's text stays at full strength, as on `main`.

## Deliberate differences from `main`

- **No `name`, `disabled` or `on_blur`** (see above). No Tool disables a whole
  group or passes `onBlur`; each comes with the first Tool that needs it.
  `disabled` stays on an option, which `main`'s options have.
- **The owner is to take every change.** React's controlled group goes back to
  `value` when the owner refuses a change. Dioxus writes `checked` only when
  its value changes, so a refused change leaves the browser's own pick on the
  radio the visitor chose. Every call site on `main` takes the change, so
  nothing needs the other behaviour.
- **`on_change` and `value` are required.** On `main` both are optional, and
  every call site passes both.
