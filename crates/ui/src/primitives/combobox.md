# The command palette combobox's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s command palette, `src/components/common/command-palette/`, with its
`useKeyboardListNav`. The journey is `e2e/command-palette-focus.spec.ts`.

The owner (`app`) holds whether it is open, gives it the items, opens it with
its Search button and Control+K or Meta+K, and goes where a pick says.

## What it is

- A modal on the [modal frame](dialog.md), a fifth of the way down the screen,
  at most 32 rem wide. Closed, it is not in the DOM.
- Its name is "Search tools" and its description "Search the catalog of
  developer tools. Use arrow keys to navigate, Enter to open.", both for
  assistive technology only.
- A search field: an `input` with `role="combobox"`, named "Search tools", with
  the placeholder "Search tools...", `aria-autocomplete="list"`,
  `aria-controls` naming the list, no autocomplete and no spelling marks. Beside
  it the shortcut, `⌘K` on an Apple platform and `Ctrl+K` elsewhere, hidden on
  a phone.
- A list: `role="listbox"`, named "Search results", of one `role="option"` for
  each item found: its emoji, its name and its category.
- A footer that names the keys: the arrows navigate, Enter selects, Escape
  closes.

## What is announced

- `aria-expanded` says whether the list has any option.
- `aria-activedescendant` names the highlighted option, and is left off when
  nothing is found. That option alone has `aria-selected="true"`; the others
  have `"false"`.
- Nothing found shows "No tools found" under the empty list.

## Searching

- A search that is blank, as JavaScript's `trim` reads it, finds every item.
- Otherwise it finds the items whose name or category holds the trimmed
  search, ignoring case, in the order the owner gave them.
- Each edit highlights the first item again.
- Each opening starts with an empty search and the first item highlighted.
- If the owner takes items away from under the highlight, it is on the last one
  left.

## Keys

Focus stays in the search field.

- **Arrow Down** and **Arrow Up** move the highlight and wrap at both ends.
  They never move the caret. The highlighted option is scrolled into the list.
- **Enter** picks the highlighted item. With nothing found it does nothing.
- **Escape** closes without a pick.
- **Home** and **End** are the field's: they move the caret, and the highlight
  stays.
- The arrows and Enter act with Shift, Control, Alt or Meta held too, as on
  `main`.
- **Tab** and **Shift+Tab** stay in the field, which is the only Tab stop.

## Pointer

- Moving onto an option highlights it; the keys go on from there.
- A click on an option picks it.
- A click on the backdrop closes without a pick.
- A press on the footer or the empty space takes focus to the modal itself, as
  on `main`: the arrows and Enter then do nothing until the field has focus
  again, and Escape still closes.

## Focus and closing

- On open, focus goes to the search field.
- A pick asks the owner to close and then tells it what was picked.
- Escape and the backdrop ask the owner to close.
- Once closed, focus returns to what had it before, if it is still in the
  document. A palette that is closing takes no further pick, and a key and a
  click that both arrive before the next draw pick once.

## Differences from `main`

- An Enter that repeats, because the key is held, picks nothing. On `main` an
  Enter held from the Search button opens the palette and then picks the first
  Tool.
- Focus returns after the exit, not on the next frame, and also after a close
  the owner makes itself, such as Control+K (`main` leaves focus on the page
  body there).
- Case is ignored for ASCII letters only: every name and category is ASCII, and
  Unicode's tables would be shipped for it.
- The page behind is inert, as with every modal here, not `aria-hidden`.
