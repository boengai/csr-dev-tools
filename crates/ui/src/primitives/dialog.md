# The dialog primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix dialog, `src/components/common/dialog/`.

## What it is

- A `<dialog>` opened with `showModal()`, with an explicit `role="dialog"` and
  `tabindex="-1"`. The rest of the page is inert while it is open.
- Closed, it is not in the DOM.
- A header holds the close dot, a button named "Close dialog" (tooltip
  "Close"), and the title, an `h2`. The body scrolls.
- The close dot has `tabindex="0"`, as on `main`. Without it, Tab in `WebKit`
  passes the dot over.

## What is announced

- The dialog's name is its title (`aria-labelledby`).
- Its description is the title again, in a hidden paragraph
  (`aria-describedby`), as on `main` when a Tool dialog opens.

## Focus

- On open, focus goes to the dialog itself, without scrolling, not to the
  close dot. With `autofocus_field`, it goes to the field in the dialog that
  has `autofocus`, as `main`'s app picker focuses its search field.
- After the exit, focus returns to the element that had it before the dialog
  opened, if it is still in the document. So it does when the frame is
  unmounted while open.

## Keys

- **Escape**, from the dialog or anything in it, closes it.
- **Enter** and **Space** on the close dot close it.
- **Tab** and **Shift+Tab** stay in the dialog and wrap at both ends: from the
  last Tab stop to the close dot, and from the close dot, or from the dialog
  itself, to the last Tab stop. A native modal `<dialog>` alone lets Tab leave
  it, so the frame uses `platform::focus::wrap_tab`, whose doc comment says
  what counts as a Tab stop and which stops it cannot see.
- A nested dialog wraps its own Tab. A code editor, or anything else in the
  dialog that uses Tab, keeps the key by preventing it in a native listener. A
  Dioxus `onkeydown` runs too late.

## Pointer

- The close dot closes it.
- A click on the backdrop closes it. The press must start there; as on
  `main`, a press that starts on the backdrop and is released in the dialog
  also closes it.

## Closing

- The exit plays first, then the dialog closes, leaves the DOM and gives focus
  back. Page scroll is locked from open until then.
- A close the user asked for (Escape, the close dot, the backdrop, or the
  browser closing the dialog itself) asks the owner to close, and reports
  "after close" once, after the exit.
- A close the owner makes itself reports nothing, and so does one it makes
  after declining a request: the owner answers in the same update, by `open`
  or by keeping it, and a request it left open does not make a later close the
  user's.
- Reopened during its exit, it stays open and reports nothing.

## Differences from Radix

- A child's `autofocus` keeps focus only under `autofocus_field`; `main` needs
  no such switch.
- No `trigger` prop: nothing on `main` uses it (ADR-0034 §10).
- Tab does not follow Radix's trap everywhere: `wrap_tab` skips inert
  elements and has a rule for radio groups (#306, item 4).
- When the focused element is removed, focus falls to `<body>`. Radix moves
  focus back to the dialog at once; the frame does it at the next Tab
  (`platform::focus::wrap_fallen_tab`), which then goes on from the dialog, or
  with Shift+Tab to the last Tab stop (#306, item 3).
- Escape with a toast showing closes the dialog, unless the toast has focus
  (ADR-0034 §9, difference 1). `main` closes the toast first.
- A toast showing in the dialog is not one of its Tab stops, as on `main`
  (`toast.md`).
