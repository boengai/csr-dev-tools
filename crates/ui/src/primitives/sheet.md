# The navigation sheet's behaviour list

Written before the primitive was built (ADR-0034 §1).

## What it is

- A `<dialog>` opened with `showModal()`, with `role="dialog"`, on the left
  edge: 260 px wide, and the whole width of a phone (under the `tablet`
  breakpoint). The rest of the page is inert while it is open.
- In it, a `nav` landmark, and in that a button named "Close navigation" and
  the owner's links. The whole of it scrolls.
- Closed, it is not in the DOM.

## What is announced

- The dialog's name is the owner's label, from a heading only a screen reader
  gets. The `nav` has the same name. There is no description.

## Focus

- On open, focus goes to the first control, the close button.
- After the exit, focus returns to the element that had it before the sheet
  opened, if it is still in the document. So it does after a link in the sheet
  has navigated and the owner has closed it.

## Keys

- **Escape** closes it.
- **Enter** and **Space** on the close button close it.
- **Tab** and **Shift+Tab** stay in the sheet and wrap at both ends, as in the
  dialog (`dialog.md`).

## Pointer

- The close button and a click on the backdrop close it.

## Closing

- It slides out first, then leaves the DOM and gives focus back. Page scroll is
  locked from open until then.
- A close the user asked for asks the owner to close. The owner may also close
  it, as after a navigation.

## Motion and Tab

- The slide takes 0.3 s, eased by CSS.
- Tab is wrapped by the frame's `wrap_tab`, which skips inert elements and has
  a rule for radio groups (`dialog.md`).
