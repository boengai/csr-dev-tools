# The sortable grid's behaviour list

Written before the primitive was built (ADR-0034 §1). ADR-0033 makes it a
hand-built grid.

## What it is

- A wrapping row of cards (`flex flex-wrap gap-3`) that a person puts in order.
  Its users are Image to PDF and Combine PDF, through the sortable PDF kit.
- It is **controlled**. The owner holds the order. It gives the grid `items`
  (an `id` and a `label` each) in order, and the cards as children, in the same
  order. The grid tells it each move as `Move { from, to }` (indexes into
  `items`), which `Move::apply` does to a `Vec`. Nothing is reordered until the
  owner does it.
- **A card** is `SortableCard { id, on_remove, remove_label }` with a
  `SortableHandle` among its children, which is what a person takes hold of: the
  item's picture. The rest of the card (name, page number, size, a rotate
  button) is the Tool's. The badge that removes the card is a 24 px circle at
  the top right, shown on hover and on focus within.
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
- Where a finger is concerned the handle has no `touch-action`: the browser
  may take the gesture for a scroll and cancel the drag. A touch drag is not
  made reliable here.

## Keys and focus

- A handle is **one tab stop** (`tabindex=0`), and the card's remove badge
  another, after it. The grid keeps no roving focus.
- **Space or Enter** on a handle picks the card up. Nothing is picked up while
  a pointer is pressed.
- While it is held: **Arrow keys** move it to the card that lies that way. It
  is the card whose four corners are on average nearest to the held card's,
  among the cards further to the left, right, up or down.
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
  the main ones do.
- A Space, Enter or Tab that is held down and repeats does nothing after its
  first press: it is not taken for a drop, nor a drop for another pick up. A
  repeating arrow keeps moving the card.
- Other keys on a handle do what they do on any element.

## What is announced

- The handle has `role="button"`, named by its content (the picture's `alt`),
  with `aria-roledescription="sortable"`, `aria-disabled="false"`, and
  `aria-pressed="true"` while it is held. It is described
  (`aria-describedby`) by hidden instructions:
  "To pick up a draggable item, press the space bar. While dragging, use the
  arrow keys to move the item. Press space again to drop the item in its new
  position, or press escape to cancel."
- A `status` region (`aria-live="assertive"`, `aria-atomic`) says:
  - on a pick up, "Picked up draggable item X.";
  - when the card is over another, "Draggable item X was moved over droppable
    area Y.";
  - on a drop, "Draggable item X was dropped over droppable area Y";
  - on giving up, "Dragging was cancelled. Draggable item X was dropped."
- Nothing is said when an arrow key goes nowhere, nor while the pointer stays
  over the same card.

## Choices

Deliberate, and the only ones:

- **The announcements name an item by its `label`** (the file name), not by
  its `id`.
- **A pick up is announced as "Picked up".** The region does not go on to say
  the card is "moved over" its own place.
- **Tab drops the card where it is,** and focus stays on the handle.
- **A held card is given up when its handle loses focus,** by a click
  elsewhere or by the window.
- **A drag is given up when the owner changes its items meanwhile** (a file
  added, a card removed), since its indexes would name other cards. The
  cards then stay as they are.
- **A dropped card does not glide to its place.** It is put in place at once.
  The cards that made room do the same. Only the drag itself is animated, by
  CSS.
- **The status region and the instructions are inside the grid,** not at the
  end of `<body>`, so they are inside a modal dialog's top layer, which the
  rest of the page is inert to.
- **Not made:** a click (the `button` role's activation by a screen reader's
  virtual cursor) does not pick a card up; the keys do. A card that a pointer
  picks up by crossing another in its first move says "Picked up" and not the
  card it is over until the next one. A horizontal arrow compares left edges
  only, so beside a card of another size (a loading card) it may go to another
  row.
- **No auto scroll.** The cards' places are read when the drag begins, so a
  page that scrolls under a held pointer moves the cards under it.
- **Only a pointer and a keyboard start a drag:** no touch, mouse or activation
  options, only the 5 px.
