# The sortable grid's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is what
`main`'s `useSortableItems`, `SortableCard` and `SortablePdfShell` get from
dnd-kit 6: a `PointerSensor` that picks a card up after 5 px, a
`KeyboardSensor` with `sortableKeyboardCoordinates`, `closestCenter` for the
place a dragged card is over, `rectSortingStrategy` for the cards that make
room, and its default accessibility text. ADR-0033 makes it a hand-built grid;
ADR-0034 §1 says to start from dnd-kit's defaults.

## What it is

- A wrapping row of cards (`flex flex-wrap gap-3`) that a person puts in order.
  Its users are Image to PDF and Combine PDF, through the sortable PDF kit.
- It is **controlled**. The owner holds the order. It gives the grid `items`
  (an `id` and a `label` each) in order, and the cards as children, in the same
  order. The grid tells it each move as `Move { from, to }` (indexes into
  `items`), which `Move::apply` does to a `Vec` as `arrayMove` does. Nothing is
  reordered until the owner does it.
- **A card** is `SortableCard { id, on_remove, remove_label }` with a
  `SortableHandle` among its children, which is what a person takes hold of: the
  item's picture. The rest of the card (name, page number, size, a rotate
  button) is the Tool's, as on `main`. The badge that removes the card is
  `main`'s: a 24 px circle at the top right, shown on hover and on focus within.
- **Cards that are not sortable** may be among the children, as Combine PDF's
  loading cards are. They are not in `items`, are not moved and cannot be taken.
- A card's `id` does not change while it is on the page: the owner keys it by
  it.

## Pointer, touch and pen

- A press on a handle with the **main button** (a finger, a pen tip) of a
  **primary pointer** begins a gesture. Nothing is picked up until the pointer
  has moved **more than 5 px**; a press that is released before is a click, and
  does nothing.
- The pointer is **captured** by the handle from the press to the release, so
  the drag goes on outside the handle and the window, and the release is seen.
- Once picked up the card follows the pointer, and is shown at 40% opacity. It
  is **over the card whose centre is nearest to its own centre** (the first,
  when two are as near), which may be its own place. Dropped far outside the
  grid it is over the nearest card.
- The cards from its old place to the one it is over each move one place the
  other way, to make room, with a 250 ms transition. The dragged card has none
  (a style that follows the pointer is input, not motion: ADR-0034 §6).
- **Releasing** drops it where it is over: the owner is told `Move { from, to }`
  unless that is where it was. **Escape** gives the drag up, wherever focus is in
  the grid (a Tab may have moved it to a remove badge), and the pointer
  that is still down moves nothing. A `pointercancel` gives it up too.
- A drag that began with a pointer is not taken by a second pointer, and its
  moves and release are the pressing pointer's only.
- A pointer that is moving with its button no longer down (a release the grid
  never saw) gives the drag up, so that a mouse that only hovers does not go on
  dragging.
- The handle takes no native drag of its picture (`dragstart` is cancelled),
  which would end the pointer's events.
- Where a finger is concerned the handle has no `touch-action`, as on `main`:
  the browser may take the gesture for a scroll and cancel the drag. A touch
  drag is not made reliable here.

## Keys and focus

- A handle is **one tab stop** (`tabindex=0`), and the card's remove badge
  another, after it. The grid keeps no roving focus, as dnd-kit keeps none.
- **Space or Enter** on a handle picks the card up. Nothing is picked up while
  a pointer is pressed.
- While it is held: **Arrow keys** move it to the card that lies that way. It
  is the card whose four corners are on average nearest to the held card's,
  among the cards further to the left, right, up or down (`closestCorners`).
  The arrows do not wrap to the next row: Right at the end of a row, and Down
  in the last row, do nothing. The card is shown in that place and the cards
  between make room. Arrow keys do not scroll the page.
- **Space or Enter** drops it there, and the owner is told the move. **Tab**
  drops it too, and focus stays on the handle. **Escape** gives it up: the card
  goes back and nothing is told, and Escape does not close the dialog around the
  grid, as the key is the drag's.
- After a move the **focus is on the moved card's handle** again: the browser
  drops focus from a node it moves.
- The keys are read by what they mean, so the keypad's Enter and arrows work as
  the main ones do (dnd-kit reads the physical key, and the keypad's Enter does
  nothing there).
- A Space, Enter or Tab that is held down and repeats does nothing after its
  first press: it is not taken for a drop, nor a drop for another pick up. A
  repeating arrow keeps moving the card.
- Other keys on a handle do what they do on any element.

## What is announced

- The handle is a `button` named by its content (the picture's `alt`), with
  `aria-roledescription="sortable"`, `aria-disabled="false"`, and
  `aria-pressed="true"` while it is held. It is described
  (`aria-describedby`) by hidden instructions, dnd-kit's words kept:
  "To pick up a draggable item, press the space bar. While dragging, use the
  arrow keys to move the item. Press space again to drop the item in its new
  position, or press escape to cancel."
- A `status` region (`aria-live="assertive"`, `aria-atomic`) says, in dnd-kit's
  words:
  - on a pick up, "Picked up draggable item X.";
  - when the card is over another, "Draggable item X was moved over droppable
    area Y.";
  - on a drop, "Draggable item X was dropped over droppable area Y";
  - on giving up, "Dragging was cancelled. Draggable item X was dropped."
- Nothing is said when an arrow key goes nowhere, nor while the pointer stays
  over the same card.

## Differences from dnd-kit

Deliberate, and the only ones:

- **The announcements name an item by its `label`** (the file name), where
  dnd-kit says its id. The ids on `main` are random UUIDs, which no one can use.
- **A pick up is read as "Picked up".** dnd-kit announces that and then, in the
  same tick, "moved over" the card's own place, so what its region holds, and
  what a screen reader is left with, is the second. Here the region holds the
  first.
- **Tab drops the card where it is,** and focus stays on the handle, as dnd-kit's
  key table says. On `main` the card is in fact left held, with the keys going
  on to the document, and focus moves on to the next element.
- **A held card is given up when its handle loses focus,** by a click
  elsewhere or by the window. dnd-kit leaves it held, with the keys going to
  whatever is focused.
- **A drag is given up when the owner changes its items meanwhile** (a file
  added, a card removed), where dnd-kit's indexes would name other cards. The
  cards then stay as they are.
- **A dropped card does not glide to its place.** dnd-kit animates it from
  where it was let go; here it is put in place at once. The cards that made room
  do the same. Only the drag itself is animated, by CSS.
- **The status region and the instructions are inside the grid,** not at the
  end of `<body>`, so they are inside a modal dialog's top layer, which the
  rest of the page is inert to.
- **Not made, as in dnd-kit:** a click (the `button` role's activation by a
  screen reader's virtual cursor) does not pick a card up; the keys do. A card
  that a pointer picks up by crossing another in its first move says "Picked up"
  and not the card it is over until the next one. A horizontal arrow compares
  left edges only, so beside a card of another size (a loading card) it may go
  to another row.
- **No auto scroll.** dnd-kit scrolls a container near its edge during a drag.
  The cards' places are read when the drag begins, so a page that scrolls
  under a held pointer moves the cards under it.
- **Only the pointer and keyboard sensors:** no touch, mouse or activation
  options, as `main` sets none but the 5 px.
