# ADR 0039 — db-diagram's canvas is hand-built to a written contract, judged by a frame-time bar

- **Status:** Accepted
- **Date:** 2026-11-29

## Context

ADR-0033 replaces `@xyflow/react` with "a hand-built graph canvas for
db-diagram, with no trial, as its own build issue", and keeps
`@xyflow/system` as the fallback "only if a written bar for pan and zoom
feel fails". [Issue 75](https://github.com/boengai/csr-dev-tools/issues/75)
asks what that bar is, how the canvas is split across crates, and how
the port is sliced. ADR-0038 §7 made it the decision ticket that blocks
the db-diagram port (#220). It was decided in conversation on
2026-11-29.

What `develop` holds today, from a read of the code and a run of the
React app on 2026-11-29:

- **Size.** About 1,507 lines of UI in
  `src/components/feature/data/db-diagram/`. Of those, about 490 are the
  canvas (`TableNode`, `DiagramCanvas`, `RelationshipEdge`); the rest are
  the toolbar and panels. Behind them sit about 2,571 lines of pure
  TypeScript in `src/diagram/` (the editor, operations, layout and
  codecs) and about 4,185 lines of specs for it. ADR-0033's "about 2,000
  lines" and #75's "about 1,526" count only the UI. Most of the work is
  porting the logic.
- **What xyflow 12.12.0 is asked for.**
  - **Nodes and edges:**
    - one node type, a table, with a 10 px target handle on the left and
      a source handle on the right of every column row;
    - one edge type, a smoothstep path with a 20 px hit area and a
      dashed stroke that goes solid on hover. Its label is a button that
      opens a menu: 1:1, 1:N, N:M, Delete.
  - **Interaction:** connecting handle to handle (`addRelation`, 1:N),
    and node drag that saves only when the drag ends.
  - **Chrome:**
    - `<MiniMap pannable zoomable>`;
    - the default `<Controls />`;
    - a dot background with a 16 px gap;
    - fit view on mount (xyflow's default padding, 0.1) and from the
      toolbar (padding 0.2).
- **What it gets by default without asking** (`@xyflow/react` and
  `@xyflow/system` 0.0.83 sources):
  - **Zoom and pan:**
    - zoom limits 0.5–2, and ×1.2 steps on the Controls buttons;
    - wheel and pinch zoom, drag to pan, and Space to pan;
    - double-click zoom on the background: ×2, or ×0.5 with Shift, around
      the point, animated over d3-zoom's default 250 ms.
  - **Selection and keyboard:**
    - Shift+drag selection box, and multi-select;
    - arrow-key moves of a focused node (5 px, 20 px with Shift);
    - Backspace delete.
  - **Drag and connect:**
    - a 1 px drag threshold and a 20 px connection radius;
    - click-to-connect (`connectOnClick`): click a source handle, then a
      target handle;
    - auto-pan while dragging or connecting within 40 px of the canvas
      edge, at speed 15. It runs from an animation-frame loop, so it
      keeps panning while the pointer rests.
  - **Controls:** the Controls interactivity lock.
  - **Almost no animation.** Nothing in our code passes a duration, so
    fit view, the Controls buttons and the MiniMap all apply at once.
    Only double-click zoom animates, through d3-zoom's own default.
- **Backspace delete is broken.** It removes the table from xyflow's
  local copy only. The store keeps it, and the next edit or a reload
  brings it back. Every table also has a working Delete control, which
  journey 5 covers.
- **Nothing tests the canvas.** None of the 18 tests in
  `e2e/db-diagram.spec.ts` drags, pans, zooms, connects or opens the
  edge menu. Every `beforeEach` waits for `.react-flow`. The parity
  harness skips the shell contract for `custom` Tools, and its
  screenshots are evidence, not a gate (`docs/ux/parity.md`).
- **Saved inputs need nothing new.** ADR-0032 decisions 4 and 7 already
  cover the item-by-item restore, the corrupt-backup key and the storage
  status.
- **Dioxus 0.7.10:**
  - Wheel events carry the delta and modifiers.
  - Listeners sit on the mount root without `passive`, so
    `prevent_default()` on wheel works.
  - `MountedData::get_client_rect()` measures an element without
    `web-sys`.
  - There is no pointer-capture API.
- **The rules this must fit:**
  - **ADR-0034 §6.** No style is written from a timer or an
    animation-frame loop. A style that follows the pointer is input, and
    is allowed. There are no `style: "…"` strings.
  - **ADR-0035.** Logic lives in `logic-*` crates. Tool code gets no raw
    web events.
  - **ADR-0036.** A foundation PR never touches a Tool crate. A `ui`,
    `platform`, `bridges` or `persist` change lands in its own PR before
    the port.

## Decision

### 1. The behaviour contract

The Dioxus canvas does what React's does today, with today's values.
Where React's behaviour comes from an xyflow 12.12.0 default that this
list does not name and the drop list below does not drop, the port
matches React, and xyflow's source is the reference.

- **Moving and connecting:**
  - dragging a table moves it (1 px threshold), and the position is
    saved when the drag ends;
  - auto-pan while dragging or connecting within 40 px of the edge.
    The step per axis is xyflow's `calcAutoPan`: 15 × depth / 40, with
    the depth into the band clamped to 1–40, so 0.375 px at the band's
    inner side and 15 px at the edge. It is advanced from pointer moves
    (see the difference below);
  - dragging from a column's handle to another column's handle of the
    other kind creates a 1:N relation, with a 20 px connection radius.
    Either end can start, and the relation always runs from the source
    handle to the target handle;
  - so does clicking one handle, then a handle of the other kind, in
    either order.
- **Viewing:**
  - dragging the background pans;
  - while Space is held, the wheel pans instead of zooming. A trackpad
    pinch (a wheel event with Ctrl) still zooms, and dragging a table
    still moves it;
  - wheel zoom and trackpad pinch zoom around the cursor, held to
    0.5–2. Ctrl+wheel never zooms the browser page;
  - double-click on the background zooms ×2 around the point (×0.5 with
    Shift), held to 0.5–2. A CSS transition of 250 ms on the viewport,
    on only for this gesture, animates it. Rust writes the end value
    once (ADR-0034 §6).
- **Edges:** the smoothstep edge, with its hover state and its label
  menu (1:1, 1:N, N:M, Delete).
- **Chrome:**
  - the MiniMap, with dragging and wheeling on it;
  - Controls with zoom in, zoom out (×1.2) and fit view;
  - the dot background (16 px);
  - fit view on mount (padding 0.1) and from the toolbar (padding 0.2),
    applied at once.
- **Small screens:** the larger-screen notice below 48rem stays.

**Dropped on purpose,** each an intended difference rather than a
regression:

- the Shift+drag selection box and multi-select;
- arrow-key moves of a focused table;
- the Controls interactivity lock;
- auto-pan while the pointer rests. React's runs from an animation-frame
  loop, which ADR-0034 §6 forbids. The Dioxus canvas pans by the same
  step on each pointer move inside the edge band, so a resting pointer
  stops it;
- Backspace delete. React's version is the bug above. The Delete control
  in each table stays, and React's bug is not fixed on `main`, since the
  code is being replaced.

### 2. The feel bar

The bar has three parts, with different jobs.

- **Journeys gate correctness.** #243 writes them on `main` against
  React first, one per kept behaviour in §1. A failing journey is a bug
  to fix. It is never a reason to fall back.
- **Intended differences get no shared journey,** because a journey
  must pass on React first, and React behaves the old way. Each is
  pinned elsewhere:
  - **The dropped behaviours** are simply absent; nothing needs to fail.
  - **Auto-pan stopping at rest** is pinned twice. #244's native tests
    check that `geometry`'s auto-pan step is a pure function of one
    pointer position (`calcAutoPan`'s values: 0.375 px just inside the
    40 px band, 15 px at the edge, 0 outside), with no timer anywhere
    in the crate. The port PR's hand check then rests
    the pointer in the band mid-drag and sees the view stop.
- **A measured number** is the first half of the feel bar.
  - **Scenario.** A fixture of 50 tables and 49 relations, and three
    scripted gestures of about 2 s each: drag a table, pan the
    background, wheel-zoom.
  - **Measure.** The p95 frame time of each gesture, from a Chrome
    performance trace. Event Timing leaves out continuous events, so it
    can't be used.
  - **Conditions.** GPU Chrome (`channel: 'chrome'`, not bundled
    Chromium), the maintainer's Mac on mains power with sleep blocked,
    median of 3 runs.
  - **Pass.** For each gesture, Dioxus p95 ≤ max(React p95 × 1.25,
    16.7 ms).
  - **Where it lives.** The scenario sits under `e2e/perf/` and is
    added in #243. React's numbers are posted on #243, and the port PR
    reports Dioxus's against them.
- **A side-by-side check by the maintainer** is the second half: the
  same gestures with a trackpad in Chrome, Firefox and Safari. The
  maintainer judges it, and the port PR body quotes the verdict.

**The fallback.** If the number or the hand check still fails after one
round of fixes, the port PR stops and a decision ticket opens for
`@xyflow/system` behind a bridge.

### 3. How the canvas is drawn

- **HTML table nodes and an SVG edge layer,** under one viewport element
  that carries the pan and zoom transform. Nodes hold real inputs (table
  name, columns) that journeys find by role. `<canvas>` would lose
  both those inputs and accessibility.
- **Styles come from custom properties.** The transform and node
  positions are CSS custom properties written from pointer and wheel
  handlers, which ADR-0034 §6 counts as input, not motion.
  Nothing is written over time. The one animation, double-click zoom,
  is a CSS transition.
- **The canvas is a labelled region,** "Diagram canvas". Journeys wait
  on it in place of `.react-flow` (#243 changes the selector on `main`
  first), so no xyflow name survives into Dioxus.
- **Browser access:**
  - Wheel deltas, modifiers, `prevent_default` and element rects come
    from Dioxus's own events.
  - Pointer capture is the one new browser call. It is a `platform`
    helper (#246), shared with the sortable grid (#207) and the image
    cropper (#166).

### 4. Where the code lives

- **`tool-db-diagram`** holds the components:
  - the canvas, TableNode, RelationshipEdge, the MiniMap and Controls;
  - the toolbar and panels;
  - the glue.

  There is no generic graph primitive in `ui`, because only db-diagram
  needs one.
- **`logic-diagram`** (`crates/logic/diagram`) holds everything pure:
  - **The domain:** the schema types (our own, no longer xyflow's
    `Node` and `Edge`), the editor, the operations, layout, projections,
    and the persistence and restore codecs.
  - **The codecs:** SQL, DBML, JSON Schema, TypeScript and Mermaid.
  - **A `geometry` module:**
    - the viewport transform;
    - zoom around a point, the clamp and the ×1.2 step;
    - fit-view bounds;
    - the smoothstep path;
    - handle positions from measured rects;
    - MiniMap mapping.

  Today's specs come across as native `cargo test`s. Geometry gets a
  crate of its own only if a second Tool needs it.

### 5. Slicing

#220 stays the one `port(db-diagram)` PR. It waits on seven issues, all
open at once except where a link says otherwise:

| Issue | PR | Blocked by |
|---|---|---|
| #243 | `main`: the canvas journeys, the selector change and the feel scenario | — |
| #244 | `logic(diagram)`: the domain, the persistence codecs and `geometry` | — |
| #245 | `logic(diagram)`: the import and export codecs | #244 |
| #246 | `platform(pointer)`: pointer capture | #238 |
| #247 | `bridge(codemirror-lang)`: CodeMirror's JSON and SQL bundle | #109 |
| #248 | `persist(handoff)`: the typed, read-once Tool handoff | #88 |
| #249 | `platform(open-tab)`: open an app route in a new tab | #238 |

- **The port stays one PR.** With the logic moved out it is mostly UI,
  about the size of React's 1,507 lines, and a canvas without the Tool
  behind it can pass no journey.
- **The CodeMirror bundle is its own PR** so that #109, which about
  45 Tools wait on, stays small.
- **The handoff is split by PR kind.** A foundation PR cannot touch a
  Tool crate, so `persist(handoff)` holds only the channel. Mermaid
  Renderer (#135) consumes it, as its handoff key row already makes part
  of its port, so #248 also blocks #135. db-diagram publishes. No build
  issue covered the handoff before this ADR.
- **Placement in the waves:** #248 is in wave #226 before #135, #246 in
  wave #229 before #166, and the rest in wave #231 before #220.

## Considered options

- **`<canvas>` 2D.** Fewer DOM nodes, but every table field would need a
  hand-built text input and its own accessibility.
- **A generic graph primitive in `ui`.** There is one user. It would fix
  an API before a second user exists.
- **`@xyflow/system` from the start.** It gives only pan, zoom and drag
  maths. Every node, edge, handle, MiniMap and control would still be
  ours (ADR-0033), and it would add a bridge and its CSP and licence
  checks.
- **Journeys alone as the bar.** They prove behaviour, not feel. Nothing
  would catch a canvas that works but stutters.
- **A hand check alone as the bar.** It can't be repeated, and the port
  PR could not report anything against a baseline.
- **Keeping the `.react-flow` class on the Dioxus canvas.** It keeps
  journeys unchanged at the cost of an xyflow name that means nothing in
  Dioxus.
- **Fixing React's Backspace delete on `main`.** It spends a PR on code
  that is about to be replaced, for a key the Dioxus canvas drops.
- **The port as several PRs, canvas first.** A Tool crate that isn't
  ported can't pass any journey, and the logic PRs already take out most
  of the size.
- **Logic inside the port PR,** which the `port` kind allows. It would
  make one PR of about 4,000 lines of production code.

## Consequences

- **The canvas gets journeys for the first time,** on both builds.
- **Four behaviours disappear:** the selection box, multi-select,
  arrow-key moves and the interactivity lock, plus a broken one
  (Backspace delete). Nothing in the journeys used them. Auto-pan
  changes: it stops when the pointer rests.
- **#220 waits on seven more issues.** #243 and #244 can start now; the
  rest wait on #244, #238, #109 or #88. #246 and #248 also gate #207,
  #166 and #135.
- **The feel bar needs the maintainer's machine and time** for the
  side-by-side check, once, on the port PR.
- **ADR-0033's `@xyflow/react` row now points here.**

## Not verified

- That a hand-built canvas meets the bar. That is the port's job, and
  the fallback is named.
- The 16.7 ms floor assumes a 60 Hz display. On a 120 Hz panel both
  builds are held to the same rule.
- Whether Safari delivers trackpad pinch as Ctrl+wheel the way Chrome
  and Firefox do. The hand check covers it.

## Revisit when

- The port PR misses the bar after one round of fixes. That opens the
  `@xyflow/system` decision ticket.
- A second Tool needs a graph canvas. That moves `geometry` to its own
  crate, and perhaps the canvas to `ui`.
