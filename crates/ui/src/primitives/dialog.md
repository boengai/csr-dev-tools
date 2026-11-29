# The dialog primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix dialog, `src/components/common/dialog/`.

## What it is

- A `<dialog>` opened with `showModal()`, with an explicit `role="dialog"` and
  `tabindex="-1"`. The rest of the page is inert while it is open.
- Closed, it is not in the DOM.
- A header holds the close dot, a button named "Close dialog" (tooltip
  "Close"), and the title, an `h2`. The body scrolls.

## What is announced

- The dialog's name is its title (`aria-labelledby`).
- Its description is the title again, in a hidden paragraph
  (`aria-describedby`), as on `main` when a Tool dialog opens.

## Focus

- On open, focus goes to the dialog itself, without scrolling, not to the
  close dot.
- After the exit, focus returns to the element that had it before the dialog
  opened, if it is still in the document. So it does when the frame is
  unmounted while open.

## Keys

- **Escape**, from the dialog or anything in it, closes it.
- **Enter** and **Space** on the close dot close it.
- **Tab** and **Shift+Tab** stay in the dialog and wrap at both ends: from the
  last Tab stop to the close dot, and from the close dot, or from the dialog
  itself, to the last Tab stop. **Not met yet (#299):** `platform` has no call
  that finds the Tab stops, and a native modal `<dialog>` lets Tab leave it
  for the browser's own controls.

## Pointer

- The close dot closes it.
- A click on the backdrop closes it. The press and the release must both be
  there.

## Closing

- The exit plays first, then the dialog closes, leaves the DOM and gives focus
  back. Page scroll is locked from open until then.
- A close the user asked for (Escape, the close dot, the backdrop, or the
  browser closing the dialog itself) asks the owner to close, and reports
  "after close" once, after the exit.
- A close the owner makes itself reports nothing.
- Reopened during its exit, it stays open and reports nothing.

## Differences from Radix

- A press that starts on the backdrop and ends in the dialog does not close
  it. `main` closes it (Chromium, `react-dialog` 1.2.0, which passes
  `deferPointerDownOutside`). The other cases match: both close on release,
  not on press, and neither closes on a press that starts in the dialog and
  ends on the backdrop.
- Focus always goes to the dialog on open. `main` lets a child with
  `autoFocus` keep it; no dialog on `main` has one.
- No `trigger` prop: nothing on `main` uses it (ADR-0034 §10).
- ADR-0034 §9's first difference (Escape with a toast showing closes the
  dialog) arrives with the toast (#86).
