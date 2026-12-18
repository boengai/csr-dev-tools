# The toast primitive's behaviour list

Written before the primitive was built (ADR-0034 §1).

## What it is

- `success` and `error` show a toast. A toast is for the outcome of an
  action: copied, downloaded, a file that cannot be read. **Bad input never
  toasts.** It shows in the Tool's status slot (`docs/ux/README.md`). Nothing
  here can tell the two apart: the shells keep the rule by giving their
  computation no way to toast.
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
- A toast stays solid and still while the modal opens and closes (#348). A
  dialog fades, scales and shifts as it enters and leaves, and a descendant
  goes with it, so the list in a modal is a `popover="manual"` in
  the top layer, which is drawn as a child of the root: the modal's opacity and
  transform do not reach it. It is still the modal's descendant, so it is
  neither inert nor hidden, and a press on a toast is still not one on the
  backdrop.
- It is at the same place on the screen as on the page: the top layer is placed
  from the viewport. In a browser with no `popover` the list stays in the dialog,
  and moves with it as before; its place is then worked out from the dialog's
  height, since the dialog's transform makes it the list's containing block.
- A toast that moves to another host does not play its entry again, and keeps
  its time. One on its way out does not move: it goes at once.

## What is announced

- Each toast is announced once, by its own live node: role `status`,
  `aria-live="assertive"`, holding "Notification " and the text.
  The prefix keeps an exact search for the text from matching it.
- The node is in the same host as the list. It is added empty, filled 100 ms
  later, and removed 1 s after it was added.
- A toast that moves before its node is filled is announced in the new host,
  by a new node with its own 100 ms and 1 s.
  One that moves after is not announced again.
- There is no `role="alert"` and no live region while no toast is new.

## Keys and focus

- **Tab** from the list goes to the newest toast, then to older ones.
- In a modal, no toast is a Tab stop.
- A focused toast draws nothing: the stylesheet removes the outline from
  `:focus`, and the toast adds no ring. A ring would be a `ux-improvement`.
- **F8**, with Shift or without, moves focus to the list, wherever focus is,
  `<body>` included, and with no toast showing. What the key does by default
  still happens. In a modal it does nothing.
- While focus is in the region, no toast expires. When focus leaves, each
  goes on with the time it had left. A toast shown meanwhile starts its whole
  time then.
- **Escape** on a toast that has focus removes it, and moves focus to the
  list. The key goes no further, so a modal around a toast that has focus
  anyway, from a screen reader, stays open.
- **Escape** anywhere else is not the toast's. In a modal, it closes the
  modal.

## The window's focus

- When the window loses focus, no toast expires. When it gets focus back, each
  goes on with the time it had left: a 3 s toast with the window blurred from
  0.5 s to 3.5 s has 2.5 s left when the window gets focus back, and goes at
  6 s. A second blur does nothing.
- The window, the region's focus and a pointer over the list share one
  pause. So **the window getting focus back resumes the
  toasts even while one has focus**, and a focus leaving the region resumes
  them while the window has none. This is deliberate (#356); keeping
  a focused toast paused would be a `ux-improvement`. The journey sends only
  the window's events, from a script (headless Chromium never moves window
  focus), so it sees the restart.
- With no toast showing, nothing pauses: a toast shown after the window lost
  focus, or while F8 holds focus on the empty list, runs its time. The
  window getting focus back resumes the timers also with no toast showing, so
  a pause from a blur during the last toast's exit does not hold the next
  toast.
- A move to another host resumes the toasts, as focus leaving the region
  does, since the old host's nodes go and with them the focus they held. It
  does so even while the window has no focus, which needs a script or a timer
  to open or close a modal.
- Time is measured with `performance.now()` (`platform::clock`). In some
  browsers it stands still while the computer sleeps, so a toast running then
  keeps that time.

## Pointer

- On the page, toasts take no pointer: a click goes to what is under them,
  and no pointer can hover one.
- In a modal, a toast takes the pointer, so a click on one over the
  backdrop does not close the modal. It does not take focus.
- **A pointer over a toast pauses every toast**, and moving it away
  resumes each with the time it had left. It shares the one pause with
  focus and the window (see above). What pauses (#352) is a pointer that
  moves over a toast: a mouse or a pen hovering, a finger held down and
  dragged (a toast has `touch-action: none`, so the browser
  does not take the drag for a pan and cancel the pointer). A pointer that rests where a toast appears, a press with no move,
  and a tap do not. Only a pointer in a modal can reach a toast at all,
  because the list takes none on the page. It is written into
  ADR-0034's amendment of 2026-12-05.
- A pointer leaving resumes the toasts unless focus is in the region, where a
  toast being read keeps every toast held.
- **A drag to the right dismisses a toast** (#394). Only a toast in a modal can
  be dragged, since on the page the list takes no pointer. The numbers and
  rules are:
  - the length is how far right of where the pointer went down it is, never
    less than nothing. It starts past 2 px for a mouse or a pen, and past
    10 px for a finger. A press that goes left, up or down by more than that
    before it has gone right is no swipe, however it moves after;
  - the toast holds the pointer from the press (`platform::pointer`), so the
    drag goes on over the rest of the dialog, outside the toast and outside the
    window, and the release is always heard;
  - when the pointer goes up, a length of **more than 50 px** dismisses the
    toast: it leaves as it does when its time is up. A shorter one, or a drag
    taken back before the release, leaves it. A leftward drag does nothing.
  - nothing follows the finger. So there is no snap back to draw, and nothing
    for reduced motion to switch off: the leave is the toast's usual exit,
    which the stylesheet's reduced-motion reset already covers.
  - the toast has `touch-action: none` (above), so a finger on it scrolls
    nothing. The page keeps scrolling anywhere else.
  - a press that goes the wrong way first is let go of at once (the toast held
    the pointer from the press), so the pointer leaving the list resumes the
    toasts while the button is still down;
  - a swipe keeps the pointer until it goes up;
  - a pointer that is not the main button or the first finger takes no part, a
    pointer going down while a swipe has started does not take it, and a
    cancelled pointer (`pointercancel`) ends the drag.
  - the timers are held while the pointer is over the list, as above, so a
    dismissed toast leaves while the others stay held until the pointer leaves.
  - the gesture adds no key and no role: Escape on a focused toast still removes
    it, and a screen reader's way to close a toast has not changed. Nothing in
    the markup changes, so the live nodes are the same.
  - the toast holds the pointer from the press, so the release is heard, and a
    move with no button down, and a cancel, end the gesture.
  - the next click after a swipe is not stopped from reaching what is in the
    toast. A toast holds nothing to click.
- A toast leaving a modal keeps taking the click for the last 50 ms of its
  exit, when it can no longer be seen. With reduced motion it is out of sight
  as soon as it starts leaving, so it then takes none: the click goes to what
  is under it.

## Motion

- A new toast fades in over 150 ms and slides down over 200 ms. It leaves the
  same way, and a 200 ms timer then removes it. No `transitionend` is waited
  for: Dioxus cannot say which property ended, and the fade ends first.
- The icon of a new toast turns and grows once, over 600 ms.
- All of it is CSS, so the stylesheet's reduced-motion reset covers it.

## Choices

- **Escape in a modal:** the modal closes (ADR-0034 §9, difference 1), unless
  the toast has focus.
- **Escape on the page:** only a focused toast closes (ADR-0034 §4).
- **Focus in a modal:** the toasts are in the dialog and read with it. Neither
  Tab nor F8 reaches them.
- **The list's order:** newest first in the DOM, in a plain column, so Tab
  meets the newest first.
- No `data-state` or `data-swipe-direction`: nothing reads them.
- No `duration`: the time on screen follows the kind of toast.
- **Window focus with no toast showing:** the window focus resumes the timers,
  so a pause from a blur during the last toast's exit does not hold the next
  toast.
- **No time left:** a toast paused just as its time ran out has none left, and
  goes at once.
