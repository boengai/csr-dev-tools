# The dropdown menu primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`main`'s Radix dropdown menu (`@radix-ui/react-dropdown-menu` 2.1.25 over
`react-menu` 2.1.25), `src/components/common/dropdown-menu/DropdownMenu.tsx`,
as it behaves in Chromium. Its one user on `main` is DB Diagram's toolbar
(`DiagramToolbar.tsx`: "Import" and "Export"). The journey is
`e2e/menu-focus.spec.ts`.

## What it is

- A button (the trigger) and, while open, a `role="menu"` of
  `role="menuitem"` divs. It follows the WAI-ARIA menu button pattern, with
  Radix's focus model: focus moves into the menu.
- The owner gives `label` and `items`, each a `MenuItem` (a label, an
  `on_select`, and optionally `active` and a `test_id`). Radix takes a trigger
  element and `asChild`; here the primitive draws the trigger, which is what
  the one user passes: a small default `Button` holding its label and a 12 px
  chevron. It wears the `Button`'s classes (`components::button::classes`), so
  it cannot drift from it, and `tabindex="0"` as `Button` has (`WebKit`).
- `active` shows an item in the primary colour, as `data-state="active"` does
  on `main`. It is not announced: `main` sets no `aria-current`.
- No class and no style. `disabled` disables the trigger.
- Not built, because nothing on `main` uses it: disabled items, checkbox and
  radio items, groups, labels and separators, submenus, `dir`, a controlled
  `open`.

## The trigger

- It says what it is: `aria-haspopup="menu"`, `aria-expanded`, and, while
  open, `aria-controls` with the menu's id. `data-state` is `open` or `closed`.
- **Enter, Space and the Down arrow** open the menu with focus on the first
  item. The key does nothing else. **The Up arrow does not open it**, as on
  `main`.
- **A click** opens it with focus on the menu itself and on no item (see
  "Focus").
- Other keys, and Ctrl, Alt or Meta with any, are the browser's.
- Its text is its name, and the menu's: the menu is `aria-labelledby` the
  trigger.

## The menu

- **Placement.** It is in the top layer (`popover="manual"`), so a `<dialog>`
  or an `overflow` does not clip it, and it works inside a modal. It opens
  under the trigger, centred on it, 4 px below (Radix's `side="bottom"`,
  `align="center"`, `sideOffset={4}`), at least 160 px wide. It flips above
  when it does not fit below and there is more room above, and shifts to stay
  on screen.
- **Open.** It is mounted when it opens and removed when it closes. There is
  no animation: `main` writes `animate-in fade-in-0 zoom-in-95`, and `main`
  has no plugin that defines them.
- **Page scroll is locked** while it is open (`platform::scroll_lock`), as
  Radix's modal menu does.
- Its `tabindex` is `-1`, it has `aria-orientation="vertical"`, and each item
  is `tabindex="-1"` and has `data-state` (`active` or `inactive`), the
  owner's `data-testid`, and `data-highlighted` while it has focus.

## Focus

- **Opened by a key,** focus goes to the first item.
- **Opened by a click,** focus goes to the menu itself and no item is
  highlighted. From there **the Down arrow, Page Up and Home** go to the first
  item, and **the Up arrow, Page Down and End** to the last, as in Radix.
- **Hovering an item with the mouse gives it focus,** and the keys go on from
  it. An item that takes focus any other way (a press on it) is the highlighted
  one too, so Enter picks it. Leaving it gives focus to the menu again, with no item highlighted.
- **The Up and Down arrows** move to the previous and the next item, and stop
  at the ends. **Home and Page Up** go to the first, **End and Page Down** to
  the last. With Shift held these keys are not the menu's, as in Radix.
- **A letter** moves focus to the next item that starts with it, counting from
  the item that has focus (from the first, when focus is on the menu). Letters
  typed within one second of each other are one search; a space typed while a
  search runs is part of it and never picks an item. The same letter typed
  again steps round the items that start with it. With no match, focus
  stays.
- **Enter or Space** on an item picks it: `on_select` is called, the menu
  closes, and focus goes back to the trigger. **A click** on an item does the
  same. With focus on the menu itself they pick nothing.
- **Escape** closes the menu without a pick. It is the menu's: inside a modal
  the key goes no further, so the modal stays open and a second Escape closes
  it.
- **A held Enter or Space** picks nothing: the press that opened the menu may
  still be down, and its auto-repeat is not a second press. For the same
  reason, a repeat that reaches the trigger after a pick (focus is back on it)
  does not open the menu again.
- **Tab and Shift+Tab** do nothing while the menu is open. Focus stays on the
  item and the menu stays open. A dialog around the menu moves focus on Tab
  before the menu sees the key, so the menu puts focus back where it was.
- **A press outside the menu** closes it, with no pick, and goes no further:
  what is under it is not clicked. The menu sits on a transparent layer the
  size of the page, so the press lands on the layer.
- **The window losing focus** closes it, as in Radix (the user went to
  another window or tab).
- **Closing, by any of these,** puts focus back on the trigger.
- **The menu closes** when the items' labels change under it, or when it is
  disabled, since its rows and highlight are positions in the items it opened
  with. A change of `active` or of an `on_select` does not close it: the
  owner's handlers change on every render.
- A menu with no items opens on nothing: Escape and Tab still work.

## What is announced

- The trigger reads as a button with its text, "has popup menu", and
  "expanded" or "collapsed".
- The menu reads as a menu with the trigger's text for its name, and each
  item as a menu item with its label.

## Differences from Radix

- **Enter opens the menu.** On `main` it does nothing: `motion`'s `whileTap` on
  the `Button` that Radix's trigger wraps fires a `pointerdown` of its own on
  Enter, which toggles the menu a second time and shuts it (Space and the Down
  arrow open it). A menu button that Enter opens is the pattern, so this is
  not copied; the journey leaves Enter out so both builds can run it.
- **A click opens it, on release,** as the select does. Radix opens on
  `pointerdown`, so a press that moves onto an item and is released there
  picks it; here the release must be on the item that was pressed. A
  screen reader's click opens it.
- **The trigger is the primitive's own button,** not the owner's element
  (`asChild`).
- **No `aria-hidden` on the page behind the menu.** Radix hides it from
  assistive technology and removes its pointer events. Here the layer takes
  the pointer instead, and the page stays readable. Focus is on the menu, and
  Tab cannot leave it.
- **A right press outside the menu** gives focus back to the trigger. Radix
  leaves focus where the press put it for a right or Ctrl-left press.
- **The hover is mouse events,** not pointer events, for the same bytes as the
  select's. Radix highlights only for a mouse pointer; the compat mouse events
  of a tap highlight the item a moment before the click picks it.
- **Typing ignores the case of ASCII letters only,** as the select's does.
- **Where the menu is placed** is our own code, not Floating UI. It matches
  Radix's side, alignment and offset in the common case, as a placement with
  the trigger's left edge and a CSS shift that centres it. It does not follow a
  trigger that moves while the menu is open: it is placed once, as the menu
  opens. The 4 px offset is not part of the choice between below and above, and
  the shift is not clamped: a trigger nearer the left edge of the viewport
  than half the difference between the menu's width and its own (31 px for
  "Import", whose menu is 160 px wide) puts the menu's left edge past it,
  where Radix would shift it back.
- **No `available-height` limit.** `main` sets none either: a menu taller
  than the viewport is not scrolled.

## Known limits

- **`WebKit` and `Firefox` are not run here.** The Chromium journey passes on
  this primitive on a throwaway page (DB Diagram's toolbar, with and without a
  dialog around it). `main`'s journey runs on `WebKit` as well, and a `WebKit`
  machine cannot be had locally, so the first `WebKit` run is the CI parity
  suite after the page is ported (#220).
- **The menu is placed once.** A trigger that moves, or a window that is
  resized, while the menu is open leaves it where it was. `main`'s Floating UI
  follows both.
- **No clamping at the edges.** See "Differences from Radix": a trigger
  within 31 px of the left edge puts the menu's left edge off screen, and
  `platform::popup::place_under` clamps the box before the CSS centres it and
  adds the 4 px gap, so a trigger near the right or bottom edge may leave the
  menu partly off screen by the amount of that shift.
- **A pick always sends focus back to the trigger.** `on_select` is called,
  then the menu closes and the trigger is focused. An owner whose pick opens a
  dialog that should take focus must put it there after this, as `main` does
  with Radix's own close auto-focus.
- **Radix's modal behaviour is only partly copied.** Scroll is locked and
  the pointer is held by a layer, but the page behind is not `aria-hidden`.
- **Focus moved out by something else leaves the menu open.** Radix closes on
  a focus outside; here the menu closes when the window loses focus, not when
  focus goes to another element of the page. The notification list's F8
  shortcut does that: the menu stays open, Escape no longer reaches it, and a
  press anywhere (the layer takes it) closes it. A close on any focus outside
  would also close it on a dialog's own Tab wrap, which the menu holds
  against instead, and the focus event Dioxus hands over was not used to tell
  the two apart.
- **No test dispatches browser events.** The native tests cover what a key does
  and what the components render. That Escape closes the menu and not its
  dialog, and that focus returns to the trigger, is shown by the Chromium run
  above and by the journey (#828) once DB Diagram is ported (#220); no browser
  test is checked in with this primitive.
- **A `MenuItem` allocates its handler each time it is built.** `MenuItem::new`
  makes an `EventHandler`, which Dioxus keeps until the component that built it
  is dropped, so an owner that rebuilds its items on every render holds the
  handlers of the renders before until it unmounts. It is a few words a render
  for as long as the owner lives, and the same as any `EventHandler::new` in a
  render. An owner that re-renders often can build the items once.
- **A pick of a row whose item was replaced does nothing.** The menu keeps the
  labels it opened with, and a pick whose item at that place no longer has the
  same label only closes it (the close rule shuts the menu on the same change).
