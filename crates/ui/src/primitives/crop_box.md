# The crop box primitive's behaviour list

Written before the primitive was built (ADR-0034 §1). The reference is
`react-image-crop` 11.1.2's `ReactCrop`, which `main`'s Image Cropper wraps
around an `<img>`, with ADR-0033's decision that it becomes a hand-built
component. Pointer capture is `platform::pointer` (ADR-0039 §3).

## What it is

- An image, with a crop drawn over it: the part outside the crop is dimmed, the
  crop has a dashed outline, and handles sit on its corners and sides.
- It is **controlled**. The owner holds the crop, in pixels of the image as it
  is shown (not the file's own pixels), and the box tells it each change.
- It sizes the image as `main` does: no wider than its container and no
  taller than 65% of the viewport. It tells the owner the size the image is
  shown at, each time that changes, so the owner can make a first crop once
  the image is there.
- The crop is held inside the image. For a fixed `aspect` it keeps that
  width over height. `min_width` and `min_height` are the smallest it may be
  made by a handle or by the keys.

## Pointer, touch and pen

- **A press on the image outside the crop** starts a new crop at that point, as
  `ReactCrop` does with no `keepSelection`. Moving draws it toward the pointer,
  from any corner to any corner.
- **A press on the crop** drags it, held inside the image.
- **A press on a handle or an edge bar** resizes from the opposite corner or
  side, which stays where it is. The pointer's offset from the handle's corner
  is kept, so the crop does not jump under it.
- **The pointer is captured** by the box from the press to the release, so the
  drag goes on outside the image and the window, and the release is seen.
- **The crop is told on every move** (`on_change`), and once more when the
  pointer is released or cancelled (`on_complete`), with the crop as it was
  last told. A press that moves nothing still ends with `on_complete`.
- **Only the pointer that pressed** moves it. Only a primary pointer grabs, so
  a second finger is ignored, and only the main button, so a right click opens
  the browser's menu and leaves the crop alone.
- **A quick click is a whole gesture.** The drag begins once the image's place
  is read, which can come after the release: the release is then remembered,
  the drag does not begin (the crop would follow the hovering mouse), and the
  gesture ends with `on_complete`. `gesture.rs` holds that order and is tested.
- The image and the crop take no touch scrolling (`touch-action: none`), so a
  drag is not taken by the page.
- On a coarse pointer the handles are 44 px (`main` sets
  `--rc-drag-handle-mobile-size` to 44 px) and the four side handles are not
  drawn, as `ReactCrop`'s media query hides them. The bars are not drawn
  either.
- With a fixed aspect only the four corner handles are drawn, and while a new
  crop is being drawn none are.

## Keys and focus

- **Tab** reaches the crop, then each handle that is drawn, clockwise from the
  top left, then the next field. Each is a real tab stop.
- **Arrow keys on the crop** move it by 1 px, 10 px with Shift, 100 px with
  Ctrl or Meta, held inside the image. `ReactCrop` takes Meta on a Mac and Ctrl
  elsewhere; here both are taken, since neither combination reaches a page for
  another use. Every press tells the owner (`on_change`, then `on_complete`).
  Other keys are left alone.
- **Arrow keys on a handle** move the side or corner it sits on by the same
  steps, and no other: on the east handle Right widens and Left narrows, and Up
  and Down do nothing. A corner handle moves both of its sides by the one arrow
  key, as `nudgeCrop` does (the north-west handle's Left and Up both grow the
  crop up and to the left). The result is held to the minimum size, to the
  aspect and to the image. The key press does not scroll the page.
- A press with the pointer does not move focus: `ReactCrop` cancels the press.

## What is announced

- The crop is a `group` named "Use the arrow keys to move the crop selection
  area".
- Each handle is a `button` named, as `ReactCrop` names them, "Use the arrow
  keys to move the north west drag handle to change the crop selection area"
  for a corner. The four sides say "Use the up and down arrow keys to move the
  east drag handle …" and so on, east and west too, though those two answer
  Left and Right: the text is `ReactCrop`'s and is kept.
- The image is named by `alt`. Nothing is announced beyond that: no live
  region. The owner says the size of the crop in its own status line.

## Differences from `react-image-crop`

Deliberate, and the only ones:

- **No circular crop, rule of thirds, locked or disabled box, `%` units or
  selection addon.** No Tool uses them.
- **The dim and the outline are not animated.** `ReactCrop` marches the
  outline's dashes; here it is the plain dashed outline of its `no-animate`
  variant, since an animation here would be a style written from a timer
  (ADR-0034 §6).
- **A drag reads the image's position when it starts.** `ReactCrop` reads it on
  every move, so a page that scrolls under a held pointer moves the crop
  there; here the crop stays where the pointer started from.
- **The image's size comes from the browser's resize observer** (Dioxus's
  `onresize`), not from reading the element on each event.
