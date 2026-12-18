# The dropdown menu primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). Its one user is DB
Diagram's toolbar ("Import" and "Export"). The journey is
`e2e/menu-focus.spec.ts`.

## What it is

- A button (the trigger) and, while open, a `role="menu"` of
  `role="menuitem"` divs. It follows the WAI-ARIA menu button pattern: focus
  moves into the menu.
- The owner gives `label` and `items`, each a `MenuItem` (a label, an
  `on_select`, and optionally `active` and a `test_id`). The primitive draws
  the trigger: a small default `Button` holding its label and a 12 px
  chevron. It wears the `Button`'s classes (`components::button::classes`), so
  it cannot drift from it, and `tabindex="0"` as `Button` has (`WebKit`).
- `active` shows an item in the primary colour (`data-state="active"`). It is
  not announced: no `aria-current` is set.
- No class and no style. `disabled` disables the trigger.
- Not built, because no Tool uses it: disabled items, checkbox and
  radio items, groups, labels and separators, submenus, `dir`, a controlled
  `open`.

## The trigger

- It says what it is: `aria-haspopup="menu"`, `aria-expanded`, and, while
  open, `aria-controls` with the menu's id. `data-state` is `open` or `closed`.
- **Enter, Space and the Down arrow** open the menu with focus on the first
  item. The key does nothing else. **The Up arrow does not open it.**
- **A click** opens it with focus on the menu itself and on no item (see
  "Focus").
- Other keys, and Ctrl, Alt or Meta with any, are the browser's.
- Its text is its name, and the menu's: the menu is `aria-labelledby` the
  trigger.

## The menu

- **Placement.** It is in the top layer (`popover="manual"`), so a `<dialog>`
  or an `overflow` does not clip it, and it works inside a modal. It opens
  under the trigger, centred on it, 4 px below, at least 160 px wide. It flips above
  when it does not fit below and there is more room above, and shifts to stay
  on screen.
- **Open.** It is mounted when it opens and removed when it closes. There is
  no animation.
- **Page scroll is locked** while it is open (`platform::scroll_lock`).
- Its `tabindex` is `-1`, it has `aria-orientation="vertical"`, and each item
  is `tabindex="-1"` and has `data-state` (`active` or `inactive`), the
  owner's `data-testid`, and `data-highlighted` while it has focus.

## Focus

- **Opened by a key,** focus goes to the first item.
- **Opened by a click,** focus goes to the menu itself and no item is
  highlighted. From there **the Down arrow, Page Up and Home** go to the first
  item, and **the Up arrow, Page Down and End** to the last.
- **Hovering an item with the mouse gives it focus,** and the keys go on from
  it. An item that takes focus any other way (a press on it) is the highlighted
  one too, so Enter picks it. Leaving it gives focus to the menu again, with no item highlighted.
- **The Up and Down arrows** move to the previous and the next item, and stop
  at the ends. **Home and Page Up** go to the first, **End and Page Down** to
  the last. With Shift held these keys are not the menu's.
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
- **The window losing focus** closes it (the user went to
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

## Other behaviour

- **Enter opens the menu,** as do Space and the Down arrow.
- **A click opens it, on release,** as the select does. The release must be on
  the item that was pressed for the click to pick it. A screen reader's click
  opens it.
- **No `aria-hidden` on the page behind the menu.** The layer takes the pointer
  instead, and the page stays readable. Focus is on the menu, and Tab cannot
  leave it.
- **A right press outside the menu** closes it and gives focus back to the
  trigger.
- **The hover is mouse events,** not pointer events; the compat mouse events of
  a tap highlight the item a moment before the click picks it.
- **Typing ignores the case of ASCII letters only,** as the select's does.
- **Where the menu is placed** is our own code (`platform::popup::place_under`),
  as a placement with the trigger's left edge and a CSS shift that centres it.
  It does not follow a trigger that moves while the menu is open: it is placed
  once, as the menu opens. The 4 px offset is not part of the choice between
  below and above, and the shift is not clamped: a trigger nearer the left edge
  of the viewport than half the difference between the menu's width and its own
  puts the menu's left edge past it.
- **No `available-height` limit:** a menu taller than the viewport is not
  scrolled.

## Known limits

- **`WebKit` and `Firefox` do not run the menu journey.**
  `e2e/menu-focus.spec.ts` runs in Chromium, on DB Diagram's toolbar, on the
  page and over an open dialog; the `webkit` project of `e2e/parity/` runs only
  the layout contract.
- **The menu is placed once.** A trigger that moves, or a window that is
  resized, while the menu is open leaves it where it was.
- **No clamping at the edges.** See "Other behaviour": a trigger
  nearer the left edge than half the difference between the menu's width and its
  own puts the menu's left edge off screen, and
  `platform::popup::place_under` clamps the box before the CSS centres it and
  adds the 4 px gap, so a trigger near the right or bottom edge may leave the
  menu partly off screen by the amount of that shift.
- **A pick always sends focus back to the trigger.** `on_select` is called,
  then the menu closes and the trigger is focused. An owner whose pick opens a
  dialog that should take focus must put it there after this.
- **The page behind is not `aria-hidden`.** Scroll is locked and the pointer
  is held by a layer, but assistive technology still reads the page.
- **Focus moved out by something else leaves the menu open.** The menu closes
  when the window loses focus, not when focus goes to another element of the
  page. The notification list's F8
  shortcut does that: the menu stays open, Escape no longer reaches it, and a
  press anywhere (the layer takes it) closes it. A close on any focus outside
  would also close it on a dialog's own Tab wrap, which the menu holds
  against instead, and the focus event Dioxus hands over was not used to tell
  the two apart.
- **No native test dispatches browser events.** The native tests cover what a
  key does and what the components render. That Escape closes the menu and not
  its dialog, and that focus returns to the trigger, is checked by the Chromium
  journey (`e2e/menu-focus.spec.ts`).
- **A `MenuItem` allocates its handler each time it is built.** `MenuItem::new`
  makes an `EventHandler`, which Dioxus keeps until the component that built it
  is dropped, so an owner that rebuilds its items on every render holds the
  handlers of the renders before until it unmounts. It is a few words a render
  for as long as the owner lives, and the same as any `EventHandler::new` in a
  render. An owner that re-renders often can build the items once.
- **A pick of a row whose item was replaced does nothing.** The menu keeps the
  labels it opened with, and a pick whose item at that place no longer has the
  same label only closes it (the close rule shuts the menu on the same change).
