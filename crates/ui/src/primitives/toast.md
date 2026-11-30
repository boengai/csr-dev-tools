# The toast primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix toast, `src/components/common/toast/ToastProvider.tsx`, as it
behaves in Chromium.

## What it is

- `success` and `error` show a toast. A toast is for the outcome of an
  action: copied, downloaded, a file that cannot be read. **Bad input never
  toasts.** It shows in the Tool's status slot (`docs/ux/README.md`). As on
  `main`, nothing here can tell the two apart: the shells keep the rule by
  giving their computation no way to toast.
- A `div` with role `region`, named "Notifications (F8)", with
  `tabindex="-1"`. In it, the list, an `ol` with `tabindex="-1"`. Each toast
  is an `li` with `tabindex="0"` on the page: an icon, then its text,
  capitalised by CSS. It has `-1` in a modal (see Keys and focus), and on
  its way out no `tabindex`, so nothing can focus a toast about to be
  removed: Safari sends no `focusout` when a focused node goes, and the
  region would hold every toast.
  The text is in that one node only.
- The list sits at the top centre of the viewport. The newest toast is on top.
- A success toast stays 1.5 s, and an error toast 3 s. Toasts stack, and
  each keeps its own time.
- The app renders `Toaster` once. It draws the list while no modal is open,
  and runs every toast's timers, wherever the list is drawn.

## The toast host

- While a modal is open, the list draws inside the topmost modal frame, and
  nowhere else, so it is above the backdrop and neither inert nor hidden. It
  stays there through the modal's exit.
- So a toast showing as a modal closes fades with it, for those 200 ms, and is
  then solid again on the page. On `main` it stays solid.
- It is at the same place on the screen as on the page. The dialog's
  transform makes it the list's containing block, so the list works out the
  viewport's top from the dialog's height, and the dialog does not clip.
- A toast that moves to another host does not play its entry again, and keeps
  its time. One on its way out does not move: it goes at once.

## What is announced

- Each toast is announced once, by its own live node: role `status`,
  `aria-live="assertive"`, holding "Notification " and the text, as on `main`.
  The prefix keeps an exact search for the text from matching it.
- The node is in the same host as the list. It is added empty, filled 100 ms
  later, and removed 1 s after it was added.
- A toast that moves before its node is filled is announced in the new host,
  by a new node with its own 100 ms and 1 s.
  One that moves after is not announced again.
- There is no `role="alert"` and no live region while no toast is new.

## Keys and focus

- **Tab** from the list goes to the newest toast, then to older ones.
- In a modal, no toast is a Tab stop, as on `main`, whose focus trap keeps
  focus out of the toasts.
- A focused toast draws nothing, as on `main`: the stylesheet removes the
  outline from `:focus`, and the toast adds no ring. A ring would be a
  `ux-improvement` (`docs/ux/parity.md`).
- While focus is in the region, no toast expires. When focus leaves, each
  starts its full time again (see the gaps).
  Focus that comes and goes with no render between, as when a script moves
  it twice in one task, keeps each toast's time running, as `main` keeps
  what was left.
- **Escape** on a toast that has focus removes it, and moves focus to the
  list. The key goes no further, so a modal around a toast that has focus
  anyway, from a screen reader, stays open.
- **Escape** anywhere else is not the toast's. In a modal, it closes the
  modal.

## Pointer

- On the page, toasts take no pointer: a click goes to what is under them.
- In a modal, a toast takes the click, so a click on one over the backdrop
  does not close the modal, as on `main`. It does not take focus.
- A toast leaving a modal keeps taking the click for the last 50 ms of its
  exit, when it can no longer be seen (`main`: 67 to 90 ms). With reduced
  motion it is out of sight as soon as it starts leaving, so it then takes
  none: the click goes to what is under it. `main`'s exit ignores reduced
  motion.
- No hover pause and no swipe (ADR-0034 §4).

## Motion

- A new toast fades in over 150 ms and slides down over 200 ms. It leaves the
  same way, and a 200 ms timer then removes it. No `transitionend` is waited
  for: Dioxus cannot say which property ended, and the fade ends first.
- The icon of a new toast turns and grows once, over 600 ms.
- All of it is CSS, so the reduced-motion reset in `src/index.css` covers it.

## Gaps

These need browser calls `platform` does not have yet (#340):

- **F8 does nothing,** though the region's name says it. It should move focus
  to the list.
- **The window losing focus does not pause** the timers.
- **A pause starts the time again** instead of keeping what was left, because
  there is no clock to measure it with.

## Differences from Radix

- **Escape in a modal:** Radix closes the toast first. Here the modal closes
  (ADR-0034 §9, difference 1), unless the toast has focus.
- **Escape on the page:** Radix removes the newest toast, wherever focus is.
  Here only a focused toast closes (ADR-0034 §4).
- **Focus in a modal:** Radix's focus trap keeps focus out of the toasts, F8
  included, and `main` hides the list from assistive technology while a dialog
  is open. Here the toasts are in the dialog and read with it. As on `main`,
  Tab does not reach them.
- **The list's order:** newest first in the DOM, in a plain column, so Tab
  meets the newest first without Radix's focus proxies. `main` renders oldest
  first in a reversed column. The proxies are not built.
- **Hover in a modal:** on `main`, a toast under a dialog's pointer lock takes
  the pointer, so hovering pauses it there, and only there. Hover pause is not
  built.
- No `data-state` or `data-swipe-direction`: nothing reads them.
- No `duration`: no call site on `main` passes one.
