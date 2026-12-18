# CSR Dev Tools — Domain Language

The shared vocabulary the codebase is organized around. Add new terms here when
a refactor or design conversation surfaces a concept that needs a name; remove
or rename terms when the code stops carrying them.

## Tool

A discrete client-side dev utility — the unit the project ships. Each Tool
takes user input, runs a (usually async) transformation, and renders a result.
Tools are routed at `/tools/<key>`. Examples: Hash Generator
(`hash-generator`), JSON Diff Checker (`json-diff-checker`), Background
Remover (`background-remover`).

The React app was retired ([ADR-0041](docs/adr/0041-retire-the-react-app.md))
and its tree is at the tag `react-final`.

A Tool is a [[Tool crate]] (`crates/tools/<key>`) with one [[Tool entry]],
drawn by a layout shell or by `ToolFrame` and its logic in a [[Logic crate]].
Its metadata is a row of `registry::TOOLS`
(`crates/registry/src/generated.rs`; the type is `registry::Tool`, found
from a `registry::ToolKey`). `scripts/dioxus/generate-registry.ts` writes that
file from `scripts/dioxus/tool-routes.ts`, the single source of Tool
metadata. A Tool that saves input
takes a key from the [[Storage key table]].

## Layout type

The shape of a Tool's interaction, chosen from a closed set and declared as
the required `layout` field on every `ToolRouteDefinition`
(`scripts/dioxus/tool-routes.ts`). Each layout type maps 1:1 to a layout
shell; the shell is the UX spec, `docs/ux/` holds the drawing and journey for
each (ADR-0027). The shells are in `crates/ui/src/shells/` (`codec`,
`comparator`, `file_processor`, `generator`, `transformer`). In the registry
the layout is `registry::Layout` (`Codec`, `Comparator`, `Custom`,
`FileProcessor`, `Generator`, `Transformer`), and a `custom` Tool's
`layout_opt_out_adr` is the ADR it cites.

| Layout type | Shell | Interaction |
|---|---|---|
| **Transformer** | [[Transformer shell]] | source input → output, one direction, deterministic; output kind `text` / `image` / `fields` / `markup` |
| **Codec** | [[Codec shell]] | input → output in one of several directions (mode toggle) |
| **Generator** | [[Generator shell]] | options → output; `random` mode waits for Generate, `live` mode reruns on every option change |
| **File Processor** | [[File processor shell]] (single file or batch) | upload → process → download |
| **Comparator** | [[Comparator shell]] | two inputs → their difference |
| `custom` | — | opts out; `layoutOptOutAdr` must cite the ADR that says why. Custom Tools still show input errors in a `<ToolStatus>` |

Rules the shells enforce (so a Tool cannot choose differently):

- **Order, top to bottom:** header → mode row (Codec) → controls →
  [[Tool status slot]] → work area (input left, output right; stacked on
  mobile) → actions.
- **Run timing:** deterministic and fast runs as you type (300 ms debounce);
  random output waits for a Generate button (⌘/Ctrl+Enter); slow-on-purpose
  work shows a busy state on that button — spinner + elapsed time, no
  progress channel, ADR-0001.
- **Buttons:** Copy sits in the output's label. Generate / Process sit under
  the input, Download at the bottom of the output pane. ⌘/Ctrl+Enter
  triggers Generate / Process while enabled (`ModEnterAction`, which also
  shows the key hint).
- **Empty state:** the output's placeholder (required), phrased as an
  instruction ("Paste JSON to format it"), not a sample output; for File
  Processors the upload area fills the work area and the tile is a plain
  button.
- **Errors:** see [[Tool status slot]]. Input errors never toast.
- **Persistence and Reset:** text input persists per Tool (per mode for a
  Codec); files never persist. Reset — run by the dialog frame when the
  dialog closes, or by the tool page's close dot ([[Tool presentation]]);
  there is no Reset button — clears the input and keeps controls.

How a Tool is held to its layout: a Tool entry's [[Tool view]] carries the
marker of the shell that drew it, and `ui::tool_entry!` fails to compile when
that marker is not the layout the registry gives the Tool
(`crates/ui/src/entry.rs`, `entry/markers.rs`). Only `ToolFrame`'s view is a
`custom` Tool's. The status slot, the empty state and the bad-input path are
checked in a browser by the layout contract suite
(`e2e/parity/layout-contract.spec.ts`, fixtures in
`e2e/parity/layout-fixtures.ts`), which reads the DOM contract only
(`docs/ux/parity.md`).

Not to be confused with **category** (`Code`, `Data`, `Image`…), which is
how the dashboard groups Tools, not how they behave.

## Tool status slot

The one fixed spot — owned by the layout shell, between the controls and
the work area — that answers "why is there no output?" and "the output is
valid, but…". Implemented by `ToolStatus`
(`crates/ui/src/components/tool_status.rs`), marked
`data-slot="tool-status"`. It takes `error`, `notices` and `children` (the
error's action); a shell renders it, and a `custom` Tool places it itself.

Two kinds of message:

- **Error** — the input could not be processed. A shell shows a failed run's
  `Err` text in the slot (`role="alert"`) and clears the output, so a stale
  result never sits next to an error. The text is the Tool's own message for
  the input (e.g. from the [[Parse-error narrator]]).
- **Notice** — the output is valid and stays, with something worth
  knowing (`EnvFileConverter`'s skipped lines). A conversion or run hands them
  back with its result, and the shell shows them in the slot as
  `role="status"`. Hidden while there is an error.

An error may carry one **action** (the `children` of `ToolStatus`): a button
beside it that fixes the input — Mermaid's Auto-fix, which the Transformer
shell's diagram output offers through the Tool's `repair`. It is drawn only
while there is an error.

A Tool can add notices but can never take over the error display: input
errors appear in the slot, and nothing toasts.

## Tool computation pipeline

The debounced, stale-safe transformation from a Tool's input to its result.
There is no shared hook: each layout shell owns its pipeline. A run starts
300 ms after the last keystroke (`DEBOUNCE` in
`crates/ui/src/shells/codec/run.rs`, `transformer/run.rs` and
`comparator/run.rs`), and a blank source is the empty state and runs nothing.
Work that waits for the browser (AES's key derivation, a slow Generator run, a
file's processing) takes a ticket from `crates/ui/src/shells/runs.rs`
(`Runs`): asking for a run makes every earlier one stale, so a result that
arrives for one is dropped, and the task being awaited is cancelled, which
drops the work's future. A result that arrives after a mode switch, a reset or
the Tool closing is dropped too. A failed run shows in the [[Tool status slot]]
and never toasts.

This is **cancellation, not progress** — ADR-0001's "the pipeline does not
carry progress" still holds; nothing flows back out of a run but its result.

## Persisted tool input

The opt-in `localStorage` round-trip for a Tool's input: the `persist` crate's
`Saved<T>` (`crates/persist/src/saved.rs`). `Saved::read` lays what
`localStorage` holds over `T::default()` by the restore rule below
(`crates/persist/src/restore.rs`), `write` rebases the new value over what
storage held so that fields `T` does not name are kept, and `reset` saves the
default alone. `T` is the Tool's fields struct, and the key is a
`registry::StorageKey` from the [[Storage key table]]. Each shell that saves
opens its own `Saved`: the Codec and Generator shells write at once as the
value changes (a Generator option that is typed saves after a 300 ms pause),
and the Transformer and Comparator shells debounce. A `custom` Tool saves
through `use_saved_text` and `use_saved_value` (`crates/ui/src/saved_text.rs`),
which write 300 ms after typing stops. A debounced write still pending is
flushed when the page is left (`platform::events::on_page_hide`) and when the
Tool closes. A refused write leaves the value in memory in use (ADR-0032
decision 7). The shells' `LocalStore` (`crates/ui/src/shells/local_store.rs`)
is the `persist::Store` over `platform::storage`.

Reading a value never writes it (a migration and the layout's version bump are
the exceptions). `reset` saves the default, not the value restored from
storage. A blank source is saved as blank.

**The restore rule** (`lay_over`, `crates/persist/src/restore.rs`; ADR-0030,
narrowed by ADR-0032 decision 4). A stored value is laid over its default: a
value of the default's JSON type is kept, and anything missing or of another
type becomes the default. This goes field by field through objects and item by
item through lists:

- A field the default does not name is kept as stored and written back
  with the bag.
- A list item that is not of the type of the default's first item is
  dropped. A stored empty list stays empty. An empty default list takes text
  items only.
- Where the default is a number, text is kept too (`indent: 'tab'`).

On top of it the restore is strict by type: a part that does not decode into
the Tool's Rust type takes its default (or is dropped, where it is a list item
or an optional field), and the parts beside it stay. A lone surrogate in text
is replaced with U+FFFD (ADR-0032). A damaged part stays in storage until the
next write of that key.

The dashboard's `feature_layout` is `persist::Layout`
(`crates/persist/src/layout.rs`, version 2): a slot is kept when it is `null`
(a closed widget) or a Tool this build knows, and takes its default otherwise.
A layout saved at version 1 or older is migrated first: a key that still
exists is kept, a renamed key becomes its current name, and any other key
becomes `null`. `settings` is the `state` of a version-0 envelope
(`Saved::read_envelope`). The three Tool migrations are
`migrate_mermaid_draft`, `migrate_json_schema_bag` and `migrate_jsonpath_bag`
(`crates/persist/src/migrate.rs`). The shapes are tested against the
[[Stored-value contract]].

A [[Tool handoff]] waiting for a Tool (Mermaid Renderer's diagram output) wins
over its saved source, is read once, and is saved at once.

## Stored-value contract

The committed data that says what the site may store, and how a stored
value reads back (ADR-0032). It lives in `e2e/stored-values/` (`keys.json`,
`golden.json`; its `README.md` says how each file is made). It has two parts:

- **The key list:** every `localStorage` key and key pattern the site may
  write. A key that is not on it must not be written, which stops a Tool
  that saves nothing today from starting to save.
- **Golden values:** raw stored text, covering each key's current shape, its
  older shapes and damaged values, each with the value it should restore to.
  They were captured before the cutover and the capture script is gone, so
  `golden.json` is frozen data and a new entry is written by hand.

A fix that changes a stored shape updates the contract in the same change.
Distinct from [[Persisted tool input]], the mechanism that writes most of these
values (the dashboard layout, settings and DB Diagram write theirs by their
own code).

Who checks it. `crates/registry/tests/storage/` holds the [[Storage key table]]
to the key list, and `crates/persist/tests/golden_values/` holds `persist`'s
restore and write-back to the golden values (DB Diagram's own are in
`crates/logic/diagram/tests/storage/`); a Tool crate's own tests add its saved
shapes. `scripts/dioxus/stored-values.spec.ts` holds the key list and the
golden values to each other, and `e2e/persistence.spec.ts` drives the
saved-input journeys against a build. ADR-0032 keeps the migrations
indefinitely.

## Tool presentation

How a Tool is shown (ADR-0029). It is the `ToolPresentation` enum
(`crates/ui/src/frame/presentation.rs`), read through
`use_tool_presentation` and provided by `app`'s `PageCard`
(`crates/app/src/pages.rs`) on a Tool's own route; with no provider it is
`Dialog`.
- `Dialog` (the default): the dashboard tile opens the Tool in a dialog.
- `Page`: the Tool's own route (`/tools/<key>`) renders it inline in a
  full-width page card, with the Tool's name as the page heading.

Only `ToolFrame` reads it (the [[Tool dialog frame]]), so every shell and
frame-based Tool gets both presentations for free. On a page the frame
registers its reset (`on_reset`, `register_reset`) with the page. The page
card's close dot runs it and then goes home; leaving any other way keeps the
saved input. A Tool's own children see `Dialog` again, so a dialog a Tool opens
itself stays a real one. Protobuf Codec's entry returns `ToolView::tiled`, which
keeps its own tile and its real dialog on every route.

## Head-stamped page

A page whose static HTML carries that page's own title, description, Open
Graph text and URL, Twitter text, and canonical link, with an empty root
element. The client renders the whole body. The home page is one, and so is
every Tool's `/tools/<key>` page; a Tool page's images, keywords and structured
data are the home page's. Distinct from a [[Body-prerendered page]];
"prerendered page" on its own does not say which of the two is meant.

The stamper (`scripts/dioxus/stamp.ts`, which calls `stampBuild` in
`stamp-build.ts`; `crates/gates/scripts/build-dioxus.sh` runs it after dx, so
`pnpm dioxus:build` does) writes `tools/<key>/index.html` into `dist-dioxus`
for each directory under `crates/tools/` (the same set as the
[[Ported Tool list]]) and the home page's head over `index.html`. A Tool page's
tags are written by `renderRouteHtml`
(`scripts/dioxus/render-route-html.ts`), from `TOOL_ROUTES`, and the home
page's eight values are read from `crates/app/index.html`. After the client
navigates, `crates/app/src/head.rs` rewrites the title and the description and
Open Graph tags in place.

## Body-prerendered page

A page whose static HTML also contains the rendered body markup. The build has
none: the stamper leaves every root empty. Whether the client hydrates that
markup or replaces it is a separate choice. Distinct from a
[[Head-stamped page]].

## UX parity

The rules the browser checks hold every Tool to. They are in
`docs/ux/parity.md`. The Dioxus shells (`crates/ui/src/shells/`) are the spec
for how a Tool looks and behaves, and the Playwright specs under `e2e/` hold
that behaviour: if a change makes one fail, either the change is wrong, or the
spec's expectation is an intended change and the same pull request updates it
and says why. They run against the built site (`dist-dioxus`) under the
post-migration CSP, with no retries. "Parity" survives as a name: it is the
folder `e2e/parity/`, and nothing in it compares one build with another.

- **DOM contract:** what the specs find an element by: roles and accessible
  names, labels, `name` attributes and test ids, the `data-slot` values
  (`tool-surface`, `tool-status`, `tool-output`, `output-placeholder`,
  `empty-state`), `data-has-value` on an output, and `aria-live="polite"`
  regions. A Tailwind class is never a selector.
- **Parity harness:** the checks that run over every Tool with no per-Tool test
  work (`e2e/parity/`, described in its README): the layout contract, axe, the
  loading check, the CSP check and the screenshots. `playwright.dioxus.config.ts`
  runs them, and which journeys run for a Tool is its one line in
  `e2e/parity/dioxus-filter.ts`.
- **A11y baseline:** the committed list of axe failures a page already has
  (`e2e/parity/a11y-baseline.json`, a gate file). A page may not fail a rule
  that is not on its list, or fail it on more elements than listed. The list
  only shrinks, by hand.
- **`ux-improvement`:** any intended change in how a Tool looks or behaves, as
  opposed to a fix that restores the behaviour the specs hold. It is filed as
  an issue with that label and is its own pull request, never part of a `port`.
- **Foundation difference:** one of the changes listed in ADR-0034 §9 that come
  with the [[UI primitive]]s. It is allowed in port PRs and is not a
  `ux-improvement`. The list is closed.

## UI primitive

An interactive common component whose keyboard, focus and announcement
behaviour we own (ADR-0034). There are eleven: dialog, select, dropdown menu,
tabs, toast, checkbox, switch, radio group, slider, the command palette's
combobox, and the sortable grid. Each is written from scratch and built on the
browser's own element where one has the right role and keys. They are in
`crates/ui/src/primitives/`: `dialog`, `select`, `menu`, `tabs`, `toast`,
`checkbox`, `switch`, `radio`, `slider`, `combobox` and `sortable_grid`, each
with its behaviour list as `<name>.md` beside it. `sheet` (the Sidebar's
drawer) and `crop_box` (the Image Cropper's box) have behaviour lists there
too, but they are not among ADR-0034's eleven.

- **Behaviour list:** a primitive's written keys, focus moves and
  announcements, made before it is built. The bar (ADR-0034 §1) is never
  below the WAI-ARIA Authoring Practices pattern. A choice that goes beyond it
  or leaves something out is written in the list.
- A primitive is done when its keyboard and focus journey (`e2e/*-focus.spec.ts`,
  `docs/ux/parity.md`) passes.

_Avoid_: "primitive" for a `dioxus-primitives` part, which the Dioxus build
does not use (the `gates` crate bans `dioxus-primitives`).

## Modal frame

The one piece under Dialog, the Sidebar's drawer (`sheet`) and the
CommandPalette (ADR-0034). It mounts a `<dialog role="dialog">`, calls
`showModal()`, locks scroll and remembers focus. On close it plays the exit
through a [[Delayed unmount]], then calls `close()`, unmounts the children,
returns focus and fires `on_after_close`. A closed modal frame is not in the
DOM. It is `crates/ui/src/primitives/modal_frame.rs`, with its state machine in
`modal_frame/lifecycle.rs` and the browser work in `modal_frame/screen.rs`.
Distinct from the [[Tool dialog frame]], which decides whether a Tool
opens in a dialog at all; its dialog is a modal frame.

- **Toast host:** the slot inside the topmost open modal frame where the
  [[Toast channel]]'s toasts draw. Outside a modal they draw on the page.
  Without the host, a toast would be inert under the modal.

## Delayed unmount

How the Dioxus build plays an exit (ADR-0034): Rust sets an "exiting"
attribute, waits for `transitionend` or a timeout, then removes the node.
It is the only motion work Rust does; everything else that animates is CSS.
The modal frame sets `data-exiting` and waits for the exit's `transitionend`
or a 400 ms timeout (`EXIT_TIMEOUT`, `modal_frame/screen.rs`). The toast list
removes a leaving toast on a 200 ms timer and does not wait for
`transitionend` (`primitives/toast.md`, `Motion`).
A style that follows the pointer while dragging is input, not motion.

## Tool dialog frame

The page-level frame for a Tool: on the dashboard, a tile whose triggers open
the Tool in a dialog. On the Tool's own route ([[Tool presentation]] `page`),
it renders the Tool inline (`data-slot="tool-surface"`) with no tile.
Implemented by `ToolFrame` (`crates/ui/src/frame/tool_frame.rs`).

`ToolFrame` takes `title`, `description`, a `size`, `triggers` (the labels of
the tile's buttons, up to four), `on_trigger` (told which one was pressed, by
its place in `triggers`, before the body renders), `on_reset` (run once the
dialog has closed, or by the page) and the body. Its dialog is the `Dialog`
primitive on a [[Modal frame]]. A Tool crate cannot build a dialog of its own:
`ToolFrame` re-exports `DialogSize`, and the `gates` crate bans the path to
the primitive in a Tool crate. The layout shells draw `ToolFrame` themselves,
and only a `custom` Tool calls it through `ToolView::frame`
(`crates/ui/src/entry.rs`).

The [[Codec shell]] has one trigger, the active mode's label, and the user
switches mode inside the dialog. A `custom` Tool that opens in more than one
way passes one trigger for each (Protobuf Codec: Encode and Decode; Data URI
Generator), and `on_trigger` tells it which one opened the dialog.

## Tool handoff

A typed cross-tool channel: one Tool publishes a payload that another Tool
consumes on its next mount. It is `persist::publish` / `persist::consume` over
`persist::HandoffChannel` (`crates/persist/src/handoff.rs`). A Tool crate
publishes through `ui::handoff::publish` (`crates/ui/src/handoff.rs`), which
`db-diagram`'s export panel does; the Mermaid Renderer's shell consumes it as it
opens (`crates/ui/src/shells/transformer/markup/diagram/open.rs`).

Today's only channel: DB Diagram's "Open in Mermaid Renderer" button publishes
the generated Mermaid syntax on `HandoffChannel::MermaidRenderer`, then opens
the Mermaid Renderer's route in a new tab (`platform::tab`). When the Mermaid
Renderer opens it takes the payload, and a payload that is not empty is its
source, which wins over the saved source and is saved at once.

Carries two invariants:

1. **Channel keys are typed** (`HandoffChannel`, an enum). A typo at the
   producer or consumer fails to compile rather than silently dropping the
   handoff.
2. **`consume` is read-once** — it returns the payload AND clears it. A second
   call finds nothing. Stops a stale prefill from leaking into a later mount of
   the same Tool.

Transport is `localStorage`, under `csr-dev-tools-handoff-<channel>`, and the
payload is the raw text, not JSON. A publish replaces a payload still waiting
on the channel. A refused write is reported to the producer, which shows an
error (ADR-0032 decision 7); a payload that cannot be deleted is never handed
over, so the next mount tries again.

To add a channel: add a `HandoffChannel` variant, its `key` arm and its
entry in `HandoffChannel::ALL`, and a `handoff` row for its key in
`e2e/stored-values/keys.json` (`crates/persist/tests/handoff.rs` holds the two
together). The compiler will flag any producer or consumer that uses a name
that is not a variant.

## Codec shell

_Formerly "Bidirectional converter" / `<BidirectionalConverter>`; older ADRs
use that name._

The shell for the **Codec** [[Layout type]]: a Tool that converts between
formats with mode-swap support — JSON ↔ CSV, HTML ↔ Markdown, encode/decode,
etc. It is `ToolView::codec` and its variants
(`crates/ui/src/shells/codec.rs`).

A Codec Tool hands the shell `CodecProps` (`crates/ui/src/shells/codec/mode.rs`):
a `description`, the `mode_key` its open mode is saved under, and its `modes`,
a `&'static [Mode]`. Each `Mode` has its own labels, placeholders, `source_key`
and `convert` function (`Convert`, a `fn(&str) -> Result<String, String>`), so
no Tool matches on a mode. A Tool with extras uses a variant constructor:
`codec_select`, `codec_checkbox` and `codec_password` add a controls row between
the mode buttons and the [[Tool status slot]] (the first two are `ConvertWith`,
which is handed the control's value, and a change runs the Tool at once; the
password's conversion `ConvertAsync` waits for the browser, a change runs the
Tool once the user pauses, and the password is dropped when the Tool resets and
never saved), and `codec_noted` takes a `ConvertNoted` conversion, which returns
a `Noted`: the output and the notices that go with it.

A mode toggle is offered only when every direction takes the same kind of
input (text ↔ text). Image ↔ Base64 stays two Tools because one direction
takes a file. The tile has one trigger (the active mode); switching happens
in the dialog, and the shell shows the buttons only when the Tool has more
than one mode. `?mode=<key>` on the Tool route opens that mode for one
opening: it wins over the saved mode, is validated against `modes`, and is
saved only if the user switches to it.

The shell owns: the mode buttons, the dialog ([[Tool dialog frame]]), per-mode
source saving, mode switching, and the two-column source-input / result-output
layout. Each mode's source is saved at once, with no pause for more keystrokes,
under the mode's `source_key`, and read again whenever that mode opens; the
open mode is saved under `mode_key`. A link or a saved mode that is absent or
not one of the Tool's gives way to the next, and the first mode is last;
reading never writes. A source runs 300 ms after the last keystroke, a blank
source shows the empty state at once, and a mode switch runs at once. Reset,
run by the frame on close, clears the source and the output and keeps the mode.
The Tool's role narrows to its per-direction `convert` function plus
per-direction labels and placeholders.

An `Err` from `convert` shows in the status slot and clears the output; it
never toasts. A conversion that fails on source that does not parse names the
format first, as the [[Parse-error narrator]] describes. Non-fatal metadata
about a valid result is shown as [[Tool status slot]] notices, never beside an
error.

`modes` is a slice, not a pair, to admit Tools that swap between more than two
directions; Env File Converter is the four-mode adopter (`.env ↔ JSON`,
`.env ↔ YAML`).

Today's adopters are the 12 Tool crates whose registry layout is `codec`:
`base64-codec`, `url-encoder-decoder`, `json-to-yaml-converter`,
`json-to-xml-converter`, `json-to-toml-converter`, `json-to-csv-converter`,
`html-entity-converter` (a select), `html-to-markdown-converter`,
`escaped-json-stringifier` (a checkbox), `env-file-converter` (the only
`codec_noted` user, which warns of a `.env` line it cannot read),
`string-escape-unescape` (a format select) and `aes-encrypt-decrypt` (a
password).

`source_key: None` opts a mode out of source saving for sensitive input:
`aes-encrypt-decrypt` never writes plaintext or ciphertext to localStorage, and
saves only the open mode. Its password lives in the Tool's state, is dropped
when the shell resets (on close), and a blank password yields empty output, not
an error.

## Parse-error narrator

The convention that translates a failed conversion into a human-readable
`Invalid <FORMAT>: <reason>` message across the [[Codec shell]] family.

The Dioxus build has no shared seam for it. Each Tool crate that narrates keeps
a private `narrate` function that gives
`Invalid <format>: <reason>` when the source does not parse and the
conversion's own message when it does (`json-to-csv-converter`,
`json-to-yaml-converter`, `json-to-toml-converter`, `json-to-xml-converter` and
`env-file-converter`). The reason comes from the parse-error function of the
format's [[Logic crate]]: `get_json_parse_error` (`logic-json-tools`),
`get_yaml_parse_error`, `get_toml_parse_error` and `get_xml_parse_error`
(`logic-parsers`) and `validate_csv` (`logic-csv`).

The null-gate is load-bearing: the parse-error function returns `None` for a
source that parses, and then the Tool's own error flows through unchanged. That
lets a Tool report a bespoke shape or semantic error (for instance
`json-to-csv-converter`'s message for JSON that parses but is not an array of
objects) verbatim, without a sentinel API. The narration only fires when the
input is actually malformed for the format.

Tools that validate first outside the Codec shell ask the same function
inline: `json-formatter` (`Invalid JSON: <reason>` from `format_json`),
`json-to-typescript` (`get_json_parse_error` before converting) and
`yaml-formatter` (`get_yaml_parse_error`, asked only after the writer has
failed, then `Invalid YAML: <reason>`, else `Unable to format YAML`).

Use this when a Tool whose source is a known format runs a conversion that can
fail on malformed input — a Codec Tool or a standalone one.

## Transformer shell

_Formerly "Formatter shell" / `<FormatterShell>`; older ADRs use that name._

The shell for the **Transformer** [[Layout type]]: "paste source → pick
controls → see the deterministic result as you type." The shell is
`ToolView<Transformer>` (`crates/ui/src/shells/transformer.rs`, module
`ui::shells::transformer`); `docs/ux/transformer.md` is the spec.
A Tool's [[Tool entry]] returns its [[Tool view]] by calling one of that
type's constructors with a `TransformerProps<K>`; the shell draws it inside
`ToolFrame` ([[Tool dialog frame]]), with the source and the output in a
`SplitPanel` under a `ToolStatus` ([[Tool status slot]]). Each of the 27 Tools
whose registry layout is `transformer` has a [[Tool crate]] built this way.

- **Output kind** is the marker type `K: Kind` (`Text`, `Fields`, `Image`,
  `ImageWithText<F>`, `Markup`, `LightMarkup`, `Svg`), sealed, so the kind is a
  compile-time choice and `compute` is a plain
  `fn(&str) -> Result<_, String>` of the matching shape. An `Err` shows in the
  status slot and clears the output; it never toasts. The shell keeps every kind
  as rows of [[Field list]] `Field`s and reaches the drawing only through a
  function pointer, so a Tool's module holds only the source and output kinds it
  uses (each Tool's module has a byte ceiling). There is no free-form output
  slot.
- **What each kind draws:** `Text` is a code block with Copy in its label.
  `Fields` is label/value rows, each with its own Copy; a row can drop its Copy
  (`without_copy`, as Word Counter's counts do) or copy something other than what it
  shows (`copy_value`, as the JWT Decoder's payload shows readable dates and
  copies the raw JSON), and a value keeps its line breaks. `Markup`,
  `LightMarkup` (a white pane, for SVG drawn in dark ink) and `Svg` are
  sanitised markup with Copy taking exactly what is shown. `Image` is a preview
  with Download under it; `ImageWithText<F>` is an image that also has a text
  form (QR Code's SVG), with Copy and an icon Download both in the label.
- **Empty state:** a blank source (`trim` is empty) never computes, and a
  Tool with a second required input (HMAC's key, JSON Schema Validator's
  schema) shows the placeholder, not an error, while it is blank. The
  placeholder is phrased as an instruction. The output is cleared while the
  run has an error, whatever the kind. The output region is marked
  `data-slot="tool-output"`, with `data-has-value` while it holds a value, and a
  non-text empty output shows its placeholder as `data-slot="output-placeholder"`.
- **Source and saving** are picked by the constructor: `transformer` (one-line
  text), `transformer_textarea`, `transformer_code` (CodeMirror). The `_saved`
  forms take a `StorageKey` from the [[Storage key table]]; the source is read
  on mount, written 300 ms after typing stops and flushed on unmount
  or `pagehide` (`saved.rs`, ADR-0032). A Tool that saves more than its source names its
  fields as a `Stored` type. A Tool whose input is sensitive or a token or key
  names no key, so nothing is written: Hash Generator, HMAC Generator (its
  secret key is a field), JWT Decoder, Certificate Decoder, SSH Key
  Fingerprint and URL Parser.
- **Controls and extras** are a named props type and constructor each, not a
  render-prop: `Choice`, `Options`, `Selects`, `Pickers`, `Presets`, `Zones`,
  `KeyField` (HMAC's key), `SecondSource` (JSON Schema Validator's schema),
  `SourceButton` (Load sample, Use my UA), `Notices`, `Query` (JSONPath's
  expression and Copy all) and `Diagram` with `Repair` (Mermaid's file downloads
  and its one-click fix beside the error in the status slot). The full list is
  the `pub use` block of `transformer.rs`. Selects and toggles run the Tool at
  once; a text box among the controls is debounced like the source.
- **Notices** are non-fatal messages about a valid result, such as an expired
  certificate or JWT; they show in the status slot and are hidden while the run
  has an error.
- **Markup** is sanitised by the shell through the `DOMPurify` bridge
  ([[Sanitised markup]]); `compute` returns it as it is, so no Tool can render
  unsanitised markup by forgetting to.
- **Reset**, run by the frame on close, clears the source, HMAC's `KeyField`
  and the second input, saves the cleared source at once (for a Tool that
  saves) and keeps the other controls' choices.
- **Formatters and parsing:** the formatters and JSON → TypeScript put the
  reason a source does not parse in the status slot verbatim, as the
  [[Parse-error narrator]] describes. A failure on a source that does parse
  stays a Tool-specific message ("Unable to format YAML"). The status slot's
  wording is the Tool's own `Err`; ADR-0021's `renderBanner(error)` slot is
  superseded by the shell-owned slot (ADR-0027).

Shapes chosen for the less obvious Tools (ADR-0027 step 3):
- **JSON Schema Validator:** data is the source, the schema the second source.
  The check runs in a worker under a deadline (`Checked`); why there is no
  output shows in the status slot, and a valid result says "Valid — the JSON
  conforms to the schema" there.
- **Timezone Converter:** the source is the date and time as text
  (`YYYY-MM-DD HH:mm`); a Now button, the source zone and the target-zone
  chips (`Zones`) are controls; the output is a `fields` row per target zone.
- **Unix Timestamp:** one source — the timestamp. The date and time pickers
  (`Pickers`) and a Now button set the source, so "date → timestamp" is a second
  way to set the source, not a second output. It saves nothing.
- **QR Code:** deterministic, so a Transformer: the text is the source,
  size / error correction / colours are controls, and the output is
  `ImageWithText`.

## Generator shell

The shell for the **Generator** [[Layout type]]: options in, output out, no
source text. It is `ToolView<Generator>` (`crates/ui/src/shells/generator.rs`,
module `ui::shells::generator`); the drawing and journey are in
`docs/ux/generator.md`. A Tool's [[Tool entry]] picks the run and the output
kind by constructor, each taking the matching props type:

- `random`: `generator_random_list` (`GeneratorProps`) and
  `generator_random_files` (`FilesProps`, the `slow` run: `generate` returns a
  future, Generate is disabled and shows the elapsed seconds while it runs, and
  the previous output is hidden).
- `live`: `generator_live_text` and `generator_live_fields`, and, for a Tool
  with an option that is typed, `generator_live_typed_text`,
  `generator_live_typed_swatches` and `generator_live_typed_image`.

Two run modes:

- **`random`**: the output is random, so it runs when the dialog opens, on every
  option change, and on the shell-drawn Generate button (under the options) or
  ⌘/Ctrl+Enter (`use_mod_enter`, heard on the document while the dialog body is
  mounted). While a `slow` run is awaited the button shows a spinner and the
  time it has taken ("Generating… 1.2s"), a press or the key does nothing, and
  there is no progress channel.
- **`live`**: the same options always give the same output, so it runs when the
  dialog opens and on every option change; there is no button and no shortcut.

The shell owns the [[Tool dialog frame]] wiring, the [[Tool status slot]] (an
`Err` from `generate` is the message there, the output is cleared while it
shows, and it never toasts), the two panes (options left, output right from
tablet width, stacked below it), the Generate button and its key, and the
output. The Tool's role narrows to its options type, a function that draws the
options, `generate` (or its future, for `slow`) and an output spec.

The options bag is the Tool's own type, bound by the `Options` trait (`Clone`,
`Default`, `PartialEq`, `Serialize`, `DeserializeOwned`); its `Default` is the
`initial` options. The shell saves it under the props' `storage_key` as it
changes, and reading it on open writes nothing. A part of a saved value that is
absent or damaged takes its default, and a store that refuses a write changes
nothing: the Tool keeps working on the options in memory (ADR-0032). The output
is never saved.

`DrawOptions` draws the options. It gets the options now and a setter that takes
an `Edit` of them (`setOptions`): the edit is run on the options in use when the
shell gets it, not on the ones that were drawn, so two edits made before a
redraw both hold, and the shell saves the result and generates at once. An edit
that leaves the options as they are does nothing (a slider's number box sets
the value it already holds when it loses focus). A Tool with a typed option
draws with `DrawTypedOptions`, which gets a second setter
(`setOptionsDebounced`): what is typed is in the options at once, and the save
and the run wait for a 300 ms pause, so typing does not reroll per keystroke.
What was typed and not yet saved is saved when the dialog closes, when the page
is hidden and when the Tool is dropped.

The first run happens inside the dialog body (`Generates`), which exists only
while the dialog is open, so a tile on the dashboard never generates (no RSA key
for an unopened tile) and the shortcut only reaches the open Tool. Closing the
dialog (the frame's reset) drops the output and keeps the options; reopening
generates again. In the `slow` run a result that a newer run, or closing the
dialog, overtook is dropped when it arrives, and the run awaited is cancelled
(`Runs`, `crates/ui/src/shells/runs.rs`).

The output is one of six named kinds, with no free-form output slot:

- `text` (`TextOutput`): `generate` returns a `String`; Copy is in the label.
- `list` (`ListOutput`): a `Vec<String>`; the label with the count and a Copy for
  all of them, a Copy on each row named by `item_label` and the row's place, the
  rows numbered when there is more than one.
- `files` (`FilesOutput`, `GeneratorFile { filename, label, mime_type, value }`):
  one block per file with Copy in its label, a Download per file at the bottom of
  the pane, and Download all when there is more than one (spaced 100 ms apart,
  since browsers drop back-to-back downloads). A download toasts how it went.
- `fields` (`FieldsOutput`): `Rc<[Field]>`, a [[Field list]] with Copy per row
  (`copy` off drops it, `copy_value` copies something other than what is shown).
  For a Tool with one copyable result and read-only facts about it (Crontab:
  expression, description, next runs).
- `image` (`ImageOutput`, `Picture { alt, src, downloads }`): a preview drawn
  from the data URL the Tool gives, and one Download button per `PictureDownload`
  at the bottom of the pane, no Copy. A file is built only when its button is
  pressed (a PNG needs a canvas; the preview never waits for it), and a build or
  save that fails toasts a failure (Placeholder Image: PNG and SVG).
- `swatches` (`SwatchesOutput`, `Swatches`): colour swatches that copy their
  `value` when pressed (named by `item_label`, `details` shown on hover and
  focus), and Copy all in the label named by `copy_all_label` (Color Palette:
  hex per swatch, CSS custom properties for all).

The output region is marked `data-slot="tool-output"`, carries `data-output-kind`
(`text`, `list`, `files`, `fields`, `image` or `swatches`) and carries
`data-has-value` while it shows a value. The layout contract
(`e2e/parity/layout-contract.ts`) reads them: generators open with a value
rather than an empty state (`opensWith: 'output'`), and an `image` output is
exempt from the label-Copy check.

There are no "Generated N …" toasts: the new output is on screen, so a toast
would only repeat it. Toasts stay for action outcomes (copied, downloaded).
Rejections shown in the status slot are options the Tool cannot use, saved or
typed: a bad hex in Color Palette, a Placeholder Image dimension that is missing
or over 4096.

All eight Tools whose registry layout is `generator` have a [[Tool crate]] on
this shell. `random`: Password Generator and UUID Generator (`list`), RSA Key
Generator (`files`, `slow`). `live`: Lorem Ipsum Generator (`text`), Crontab
Generator (`fields`), Markdown Table Generator (typed `text`; the cell grid is
the options bag), Placeholder Image Generator (typed `image`) and Color Palette
Generator (typed `swatches`). All save their options. A Tool with rich options
keeps them in its options type and edits them through the setters: Placeholder
Image's `Options` has a method for each change (`set_preset`,
`type_background`, …), and Markdown Table's saved grid that is not a grid is
drawn as a new one, which the first edit replaces.

## Markup to PDF shell

A Tool whose interaction is "paste source markup → see compiled PDF preview +
download" through the Typst worker. It is a kit, not a shell component:
`ui::kits::markup_to_pdf` (`crates/ui/src/kits/markup_to_pdf.rs`). The kit is the
whole Tool: a Tool crate passes a `MarkupToPdfProps` (its `ToolKey`,
`storage_key`, the source field's label and name, `placeholder`, `filename_slug`
and `to_markdown`, how its source becomes Markdown) to `ToolView::markup_to_pdf`
and returns the result from its [[Tool entry]]. Its view is a `ToolView<Custom>`,
so `html-to-pdf` and `markdown-to-pdf` are `custom` in the registry with ADR-0027
as the opt-out. HTML to PDF turns its HTML into Markdown on the page
(`logic_markdown::html_to_markdown`), and Markdown to PDF passes its source on
as it is.

The source is saved per Tool as it is typed, and cleared when the dialog closes;
a source restored from before is compiled at once. It is compiled 300 ms after it
stops changing, in the Typst worker (`crates/workers/typst`, called through
`platform::worker::WorkerBridge`, a bridge of the Tool's own, 60 s limit). A blank
source, or one that becomes blank Markdown, has no PDF and starts no worker, and
a source or Markdown over 262,144 characters (not bytes: a Japanese document is
taken as far as an English one, #905) is refused without a call, with the count
and the limit in its message. Each page's SVG goes
through the `DOMPurify` bridge into a shadow root of its own (ADR-0034). The PDF
is shown as soon as the answer is read and each page as it is sanitised, in
order, so a long document's Download does not wait for its last page; a page the
last compile also made is not sanitised or written again.

Invariants:

1. **A blank source is the empty state at once** — the document (no pages, no PDF)
   and the error are cleared when the source becomes blank, and nothing is
   compiled.
2. **Download and preview share one compile** — `DownloadPdfButton` and
   `PdfSvgPreview` are views of one `Document` (`pdf` and `pages`). A future
   adopter cannot wire them to different sources.
3. **Stale output is suppressed on error** — when the compile fails, the kit
   hides both the Download and the preview and shows the message in the
   [[Tool status slot]]: the worker's or the size check's own words, a fixed
   sentence for the 60 s limit, "Failed to render PDF" for a failure with none.
   This prevents downloading bytes that no longer match the source. A page that
   cannot be sanitised hides the preview alone, since the PDF is the source's.
4. **Download never hands out the PDF of an earlier source** — while the source
   on screen is still to be compiled ("Compiling…"), `DownloadPdfButton` gets
   `out_of_date`: it stays on screen but hands out nothing, and is
   `aria-disabled` rather than `disabled` so that a focused button keeps focus.
   It is the same button, and the same rule, as [[Sortable PDF shell]]
   invariant 4.

**A source replaced while the worker loads (Dioxus,
[#929](https://github.com/boengai/csr-dev-tools/issues/929)).** The kit asks the
Typst worker to be ready (a blank request, answered with no compile) before it
chooses a source, so a source replaced while the worker loads is never sent to
it: the latest is the first the worker compiles. The worker is left to load, so
typing does not restart a download of megabytes, and a worker that was ended (a
compile stopped for a new source, a time-out, a failure) is loaded again the same
way (`crates/ui/src/kits/markup_to_pdf/pipeline.rs`). It was a known limit,
accepted on 2026-12-13, until the maintainer asked for it on 2026-12-18.

Does NOT fit: the bytes-PDF Tools (Image to PDF, Combine PDF). They preview with
`PdfBytesPreview` (pdf.js drawing arbitrary PDF bytes), not `PdfSvgPreview`
(sanitised SVG pages Typst emitted) — that family is the [[Sortable PDF shell]],
with the [[Sortable item bag]] as its items. Nor Tools whose source is not
markup.

## Sortable PDF shell

The bytes-PDF sibling of [[Markup to PDF shell]] — a Tool whose interaction is
"upload N files → re-order them → see compiled PDF preview + download." There is
no `SortablePdfShell` component: `ui::kits::sortable_pdf`
(`crates/ui/src/kits/sortable_pdf.rs`) holds its parts, and a Tool builds its own
`custom` view from them inside `ToolView::frame` (`combine-pdf` and
`image-to-pdf`, ADR-0027):

- `SortablePdfLayout`: the status slot over two panes, the upload button and the
  Tool's cards on the left, the Tool's controls, `DownloadPdfButton` and
  `PdfBytesPreview` on the right. The last two are views of the one `PdfBytes`
  the Tool compiled. The skipped file names (the bag's) and the ones the compile
  left out are one notice, which an error replaces.
- `use_pdf_compile`: the Tool's compile, which runs 150 ms after the last change
  to its input and makes a `Compiled { bytes, skipped }`.
- `SortableBag` / `use_sortable_bag` ([[Sortable item bag]]), `SortablePdfGrid`
  with `ThumbCard`, `LoadingFile` and `LoadingCard`, and, for Combine PDF,
  `use_pdf_pages` with `PageGrid` (each file opened in pdf.js, two at a time, each
  page a thumbnail).

Image to PDF builds its cards with `use_sortable_bag` and `ThumbCard`; Combine
PDF with `use_pdf_pages`. Invariants, which hold in the layout and the compile so
that no Tool can reassemble them wrongly:

1. **No input is the empty state at once** — nothing runs for an input that
   `is_empty`: the result and the error are cleared, and the empty `Compiled`
   (no bytes, no skipped names) is what no cards make.
2. **Download and preview share one result** — `DownloadPdfButton` and
   `PdfBytesPreview` are two views of one `PdfBytes`; the preview draws again
   only for another buffer.
3. **Stale output is suppressed on error** — when the compile fails, the layout
   hides the download, the preview and the controls, and shows the message in the
   [[Tool status slot]] (never a toast); a result for an input that has changed
   since is never shown, and the last good result is kept under the error. This
   prevents downloading bytes that do not match the cards.
4. **Download never hands out output from before an edit** — from the render of
   an edit (add, remove, reorder, update, a control change) until the compile of
   that edit, or of a newer one, lands, `CompiledPdf::out_of_date` is true and
   `DownloadPdfButton` hands out nothing. The preview stays on screen (no
   flicker) and the button is not hidden, so layout and focus hold; it is
   `aria-disabled`, not `disabled`, because a focused button that turns
   `disabled` loses keyboard focus. It does not read a flag the compile sets,
   which lags the edit by a frame and the 150 ms: each result is kept with the
   input it was made of, and `Compile::bytes` compares that with the input as it
   is in this render.

The Tool keeps what is its own: its `compute` (the cards and controls in, a
`Future<Output = Result<Compiled, String>>` out), its cards and their extra
rows, its controls, `filename_slug` (the download is
`csr-dev-tools_<slug>_<time>.pdf`, named by the button) and the picker's `accept`
and labels. A file the compile cannot use (a PDF that needs a password) is a
name in `Compiled::skipped`.

Does NOT fit: Tools whose source is markup rather than files (use
[[Markup to PDF shell]]); Tools whose result is multiple PDFs or non-PDF
artifacts (no current kit — would warrant a new one).

## Comparator shell

_Formerly "Diff checker shell"; older ADRs use that name._

The shell for the **Comparator** [[Layout type]]: a Tool that compares two
text-shaped inputs (`original`, `modified`) and renders the result as a
side-by-side row grid plus a copyable unified diff. It is `ToolView<Comparator>`
(`crates/ui/src/shells/comparator.rs`, module `ui::shells::comparator`); the
drawing and journey are in `docs/ux/comparator.md`. A Tool's [[Tool entry]] calls
`comparator_saved` with a `ComparatorShellProps` (title, description, trigger
label, a placeholder for each text and
`compute: fn(&str, &str) -> Result<Diff, String>`) and a `StorageKey`; the two
texts are saved under it as `{"original": ..., "modified": ...}`, read on mount,
written 300 ms after typing stops and flushed when the Tool closes or the page is
hidden.

The shell owns the [[Tool dialog frame]] wiring (`ToolFrame`), the two
`CodeField`s (side by side from tablet width), the diff as rows (`DiffRow`,
`DiffCell`, `DiffSpan`) under sticky Original / Modified column labels with a
`CopyButton` for the unified diff, and the [[Tool status slot]] (`ToolStatus`).
The diff runs 300 ms after the last keystroke, and only the last of a burst
runs; two texts that are both blank are the empty state at once and run nothing.
An `Err` from `compute` is the status-slot message and clears the diff (invalid
JSON is a rejection, not a result field); a `Diff`'s `notices` sit in the same
slot beside a valid diff. Closing the dialog clears both texts and writes the
empty value.

`Diff` is one type (`rows`, `unified`, `notices`); a Tool builds it from its own
logic's output with `Diff::assemble` (the `comparison!` macro, since `ui` has no
logic crate), which also marks changed words in the rows that fit a run budget
and says so in a notice. Both Tools whose registry layout is `comparator`
(`text-diff-checker`, `json-diff-checker`, which validates and normalizes JSON
before diffing) have a [[Tool crate]] on it.

## File processor shell

_Formerly "Image tool shell" and "Image batch shell"; older ADRs use those names.
ADR-0028 merged them. It also replaced the Upload dialog frame, a tile that was
itself the file picker._

The shell for the **File Processor** [[Layout type]]: upload a file, process it,
download the result. It is `ToolView<FileProcessor>`
(`crates/ui/src/shells/file_processor.rs`, module `ui::shells::file_processor`);
the drawing and journey are in `docs/ux/file-processor.md`. Each mode is a
constructor on it with its own props type: `file_processor_file` and
`file_processor_file_limited` (one file in, one file out, the `file` output:
`FileProps<C>`), `file_processor_assets` (one image in, many files out, the
`assets` output: `AssetsProps<C>`), `file_processor_text` (one image in, text
out, the `text` output: `FileProcessorProps`) and `file_processor_batch` (many
files in, a file out for each: `BatchProps<C>`). All share the entry, the layout
and the reset.

The upload area, the picker and the toast for a rejected file are the shell's;
`Picker` and `UploadArea` are public, and the `custom` Tools `data-uri-generator`,
`image-color-picker` and `protobuf-codec` use `Picker` (the first also
`UploadArea`) in a layout of their own. The shell saves nothing, and closing the
dialog drops the file or queue. `Source` holds the added file (name, size, type,
bytes, the image's size in pixels) and, where the mode decodes, the
`platform::image::Image`; its preview URL is a `platform::object_url::ObjectUrl`,
revoked when it is dropped (the [[ObjectUrl]] lifecycle). All eight Tools whose
registry layout is `file-processor` have a [[Tool crate]] on this shell: Background
Remover, Image Compressor and Image Cropper (`file`), Favicon Generator and Splash
Screen Generator (`assets`), Image to Base64 (`text`), Image Converter and Image
Resizer (batch).

**One way in.** The tile is a plain button ([[Tool dialog frame]]); the dialog
opens on an **upload area** that fills the work area until a file is added. The
area takes a pick or a drop. A drop bypasses the picker's `accept`, so every pick
and drop is held to the Tool's list again (`accept::matches`: MIME types,
`type/*`, `.ext`, compared without regard to case; an empty list takes anything).
Only the `assets` mode lets a Tool name a different list for what it holds a
pick or drop to (`validate`: Favicon Generator's picker offers four types and it
takes a drop of any image). A rejected file toasts `reject_label` (an action
outcome); in batch mode the valid files of the same pick are still taken, and the
single modes take the first file.

**Layout, after a file is added:** controls (where the mode has them) →
[[Tool status slot]] → work area. The work area's input pane (source, or the
queue) comes first — left from tablet width, above below it — with the button that
brings or creates output under it ("Choose another image", Process). The output
pane ends with Download. `noun` (e.g. `image`; batch: `Noun { one, other }`) names
files in the shell's copy and in the input names.

**Reset runs on close** (there is no Reset or "Start over" button): the shell
drops the file or queue and the controls bag returns to its initial value, so
reopening shows the upload area. Removing the last queued file also returns
there.

### Single mode (`file` output)

One file in, one `FileOutput { mime_type, bytes }` out, recomputed live. The Tool
passes `process: fn(Rc<Source>, C) -> Making<FileOutput>`, `initial` controls, and
the functions that draw `controls`, the `source` (input pane) and the `result`
(output pane, above Download; it also draws while a run is pending). The shell
**owns the controls bag** (`C`, held as `Controls`), the stale-safe run, the
result's object URL and Download. `DrawControls` gets the controls now and a
setter that takes an `Edit` of them; the edit is applied to the controls in use
when the shell gets it, so two edits before a redraw both hold, and runs the Tool
again. The source and result panes read and change the same controls with
`use_file_controls` (Image Cropper's crop box commits its region on release).
`debounce` waits for the controls to rest before a heavy `process` runs (Image
Compressor's quality slider); `None` runs at once. A run goes when a file is added
and a result for an input that a newer one overtook is dropped (`Runs`).

A `process` rejection shows in the status slot (`error_label` words it instead of
the Tool's reason), clears the result and hides Download; it never toasts. Download
appears once there is a result that no run is waiting to replace, saves it under
`download_name`, and toasts a failure. A new file — picked again in the dialog or
after a reset — always starts from `initial`. The file is taken even when the
browser cannot decode it: the `Source` then has no image, and the run says why it
fails. `file_processor_file_limited` refuses a file over a byte limit with a toast
and never reads it (Background Remover).

### Batch mode (`file_processor_batch`)

Many files in, one file out per file, with the same Tool-owned settings. Steps:
queue → processing → results. The input pane is the file list (a row across on a
phone, a column from tablet width) with "Add more images" and Process under it;
the output pane is an Original ┊ result comparison (a live preview in the queue)
with Download (one result) or Download ZIP (two or more) at its bottom. The
results list a per-file Download, and "Change settings" returns to the queue with
the same files.

The shell owns the queue (per-upload ids, so the same file picked twice is two
rows), reading each file's size and thumbnail one file at a time, the run loop with
progress ("2 of 5"), per-file results, ZIP, and the output names, which it makes
safe as a file and as a ZIP entry and unique within a run. The Tool passes the
`controls` it draws above the queue, `ready` (false disables Process and the
preview, e.g. the resizer before a size is entered), `process`
(`fn(Rc<Source>, C) -> Making<BatchOutput>`), `output_name`, `zip_prefix` and the
`zip` function.

Invariants:

1. **One failure is not fatal** — a file that cannot be read, is too large or that
   `process` refuses is marked failed alone (listed with its reason, left out of
   the ZIP); the rest of the batch still runs, and a status-slot notice counts the
   failures. Only when every file fails does the shell toast `failure_label` and
   return to the queue.
2. **Nothing auto-downloads** — the user picks a file or the ZIP.
3. **Stale-safe** — a reset or closing mid-run stops the run (`Runs`), and a result
   that a newer run overtook is dropped.

In the queue step the comparison is a **live preview** of one file (the clicked
row, else the first): `process` re-runs on it when the selection changes
(immediately) or the controls change (after 250 ms). A preview failure shows in the
status slot as "Preview failed: …", without a toast. The batch itself only runs on
Process (or ⌘/Ctrl+Enter, which lives in the queue step only, so it cannot start a
second run mid-run; it does nothing while `ready` is false).

### Derived outputs (`assets` and `text`)

One image in, a set of outputs derived from it. Same entry, layout, status slot and
reset as single mode; the constructor picks the form of the output pane:

- **`assets`** — many files from the one image (Favicon Generator, Splash Screen
  Generator). `process` is `fn(Rc<Source>, C, Progress) -> Making<AssetsOutput>`,
  and `AssetsOutput` is `groups` of `Asset`s and `texts`. Each asset is a card that
  downloads it (`name`); one group is a plain grid, several are tabs, and a group
  with no asset is left out. Download ZIP sits at the bottom of the output pane; an
  asset's `zip_path` (default `name`) places it in the ZIP, so folders like
  `ios-splash/` survive. `AssetText` is the one named slot for copyable text next to
  the assets (link tags, manifest JSON); a text with a `zip_path` is also written
  into the ZIP. A Tool hands the shell `logic-zip`'s `zip_store`.
- **`text`** — labelled, read-only text blocks with Copy in each label and no
  download (Image to Base64). `process` is `fn(&Source) -> Result<Vec<TextBlock>,
  String>`, and it runs when a file is added; there are no controls.

There is no free-form output slot. The source of an `assets` output is decoded
once when added, by the [[Batch asset pipeline]], and the Tool is only ever handed
an image that decoded; a file the browser cannot decode toasts `reject_label` (the
upload area stays), and a `process` rejection shows in the status slot and hides the
outputs, never a toast. The input pane is the Tool's `source` (the image, or a live
preview of the controls, e.g. Splash's safe-zone mock-ups); the controls are a
shell-owned bag as in single mode, optional for a Tool with none.

Run timing: by default `process` runs when a file is added and on every control
change. Slow work sets `action_label`: a Process button under the input runs it (so
does ⌘/Ctrl+Enter, except while it runs), a control change waits for the next
press, and while it runs the button shows `pending_label` with the progress
`report(current, total)` gives (Splash: "Generating 12/40"). "Choose another image"
keeps the controls and drops the old outputs; closing the dialog restores the
initial controls.

## Batch asset pipeline

The behavior under the [[File processor shell]]'s `assets` output: one uploaded
image in, a set of derived results out. There is no separate hook: the run is
`use_assets_run` (`crates/ui/src/shells/file_processor/assets/run.rs`), and the
shell owns the layout (asset cards, tabs, text blocks, Download ZIP). Today's
consumers: Favicon Generator and Splash Screen Generator.

The run owns:

- The source, read and decoded once when the file is added (`Decoding::Held` in
  `intake.rs`, through `platform::image::decode`). A file over 128 MiB is a toast
  and is never read, and one the browser cannot decode is a toast too; the Tool's
  `ProcessAssets` gets the decoded image as `Source::image`, so it can draw one
  source to many sizes. The source's preview URL is an `ObjectUrl`, revoked when it
  is dropped.
- The run: it starts when the file is added and on each control change, or only on
  the Process button (`action_label`). It takes a ticket from `Runs`
  (`crates/ui/src/shells/runs.rs`): a newer run, or closing the dialog, makes every
  earlier one stale, its result is dropped and the run awaited is cancelled. What is
  on show stays until the new result arrives. The run echoes the
  [[Tool computation pipeline]] without its debounce or its empty-state bypass:
  it fires on a file, a control change or a button, never on debounced input.
- Progress: `Progress::report(current, total)`, which a stale or finished run
  reports into nothing.
- Limits on a result: more than 128 files, 16 texts or 256 MiB is refused whole and
  says "Could not process this file" in the status slot (`assets/limits.rs`).
- Downloads: a card's own file (`save_one`) and the ZIP (`save_zip`), both in
  `assets/save.rs`; a file name and a ZIP path are made safe, and a taken path is
  numbered, before they are saved.
- Reset: back to the upload area with the initial controls; the file being read,
  and the run awaited, are dropped.

The Tool owns `process` (what to derive) and its controls; the shell owns rendering
and how a result is flattened for the ZIP (each asset's `zip_path`, plus texts that
name one).

Does NOT fit:

- Multi-source N-file Tools producing a single result — use the
  [[Sortable item bag]] (today: Image to PDF, Combine PDF). N-in / N-out Tools
  (Image Converter, Image Resizer) use the [[File processor shell]] in batch mode
  (ADR-0026, ADR-0028).
- Single-file-out Tools — use the [[File processor shell]]'s `file` output.

## Sortable item bag

The seam that owns a re-orderable list of items for "N files in, single result
out" Tools, and the names of the files it did not take: the inverse-shape
sibling of [[Batch asset pipeline]] (which is "1 file in, N results out").
`Combine PDF` and `Image to PDF` both use it, through the sortable PDF kit
(`ui::kits::sortable_pdf`).

It is `SortableBag<T: Entry>`, made by `use_sortable_bag`
(`crates/ui/src/kits/sortable_pdf/bag.rs`, re-exported from
`ui::kits::sortable_pdf`). `Entry` gives an item its `id` and a `label` that a
screen reader says. The bag holds an `items` signal and a `skipped` signal, and
owns three concerns:

1. **The items.** `add` puts items after the ones in the bag, `remove(id)` takes
   one out, `update(id, change)` changes one in place, `apply(Move)` does a move
   the grid told, and `reset` empties the bag. A Tool never rebuilds the list by
   hand to change one item.
2. **The skipped files.** `accept(files, extensions)` filters picked files by
   extension (no dot, any case), gives back the ones that pass and records the
   names of the others, which replace the list from the last pick. `reject(name)`
   adds a name the Tool could only refuse later, once, after the work that read the
   file ended. `skipped_notice` words the names for the [[Tool status slot]]:
   "Skipped N unsupported files: …". The bag owns the state; the Tool decides to
   show it.
3. **The grid's items.** `sortable()` hands the sortable grid [[UI primitive]]
   (`crates/ui/src/primitives/sortable_grid.rs`) its `SortableItem`s, and the
   grid's `on_move` hands back a `Move { from, to }`, which `apply` does. The
   per-card chrome is [[SortableCard]].

It does not own the result: each Tool computes its output from `items`
separately (for the PDF Tools, `use_pdf_compile`). It does not read a file either:
the Tool filters what it is given, expands each file into items (Combine PDF
opens each PDF and makes one item per page, `use_pdf_pages`) and adds them.

Pick this when a Tool's input shape is "N files in, re-orderable, single result
out". Pick the [[File processor shell]]'s `assets` output when it is the inverse
(one file in, N results out; it runs on the [[Batch asset pipeline]]). When the
inputs are a fixed set of fields (no re-ordering, no add/remove), the Tool holds
them itself.

## SortableCard

The component that wraps one item of a [[Sortable item bag]] in the sortable grid
[[UI primitive]]. It is `SortableCard { id, on_remove, remove_label }` and
`SortableHandle` (`crates/ui/src/primitives/sortable_grid/card.rs`), and they sit
inside a `SortableGrid` (`crates/ui/src/primitives/sortable_grid.rs`), which is
controlled: the owner holds the order and the grid reports each move as
`Move { from, to }`.

```rust
SortableCard { id: "{item.id}", on_remove, remove_label: "Remove {item.label}",
    SortableHandle {
        // the item's picture: what a person takes hold of
    }
    // the Tool's own rows: page number, file size, a rotate button, …
}
```

It owns:

- The outer chrome (`group relative flex w-32 flex-col gap-2 rounded-lg border
  border-gray-800 bg-gray-950 p-2`). The `relative` is the positioning context
  for any absolute badge the Tool adds.
- The card's motion while it is held or moved (a translate, and `opacity-40` while
  picked up), which the grid works out.
- `SortableHandle`: a focusable `button` that says it is `sortable`. Space or
  Enter picks it up and a pointer drags it, so the handle, not the whole card, is
  what is grabbed.
- The remove badge: a 24 px circle at the top right, shown on hover and on focus
  within, drawn only when `on_remove` is given. `remove_label` names it.

A card takes no class (ADR-0034 §5): a variance has to be a named prop. A Tool
adds its own badges (Image to PDF's rotate button) as siblings of the handle
inside the card's children. The behaviour list is
`crates/ui/src/primitives/sortable_grid.md`.

Its adopters are `image-to-pdf` and `combine-pdf`, through the sortable PDF kit
(`crates/ui/src/kits/sortable_pdf.rs`: `ThumbCard`, `PageCard`, `PageGrid`,
`SortablePdfGrid`, `use_sortable_bag`).

## ObjectUrl

The single seam that owns a `blob:` URL's lifecycle. `ObjectUrl`
(`crates/platform/src/object_url.rs`) holds one invariant by ownership: for every
`URL.createObjectURL`, exactly one `URL.revokeObjectURL` runs, when the value is
dropped. Forgetting to revoke leaks memory across a long session.

`ObjectUrl::new(bytes, mime_type)` makes a URL for some bytes, and
`ObjectUrl::of_file(&file)` makes one for a picked file at once, without reading
the file. `as_str()` gives the URL, for an `<img src>`. A failure is
`Error::Browser`, and on the host (no browser) it is `Error::Unsupported`. Keep
the value for as long as the page shows the URL: dropping it revokes the URL, so
a view that outlives its `ObjectUrl` shows a broken image.

Its users include the [[File processor shell]]'s single, batch and `assets`
outputs (`crates/ui/src/shells/file_processor/`), the sortable PDF kit's page
thumbnails (`crates/ui/src/kits/sortable_pdf/pages.rs`) and the `image-to-pdf`
and `image-color-picker` Tools.

## Worker bridge

The single seam that owns the message-correlated bridge to a Web Worker:
`WorkerBridge` (`crates/platform/src/worker.rs`; ADR-0033 §4, ADR-0040). It
serves every worker, whatever it is written in. The invariants it concentrates:

1. **`id` correlation.** Each call gets a unique id, and replies are matched by id,
   so calls in flight cannot swap results. There is one listener per worker.
2. **Envelopes.** `{ id, result }` ends the call with the result (text or bytes),
   `{ id, error }` ends it with `WorkerError::Handler`, and `{ id, progress }` is
   not an end and goes to that call's `on_progress`. A worker's error cannot be
   mistaken for an empty result.
3. **Worker failure.** A script that does not load, an uncaught throw or a message
   the bridge cannot read ends every call in flight with `WorkerError::Failed` and
   drops the worker; the next call spawns a new one. No call waits on a dead
   worker.
4. **Abort.** `cancel()` and a call's `timeout` terminate the worker, the only way
   to stop a runaway synchronous job, and end the calls in flight with
   `WorkerError::Cancelled` or `WorkerError::TimedOut`.
5. **Lazy construction.** The worker is spawned on the first call, and again after
   it was dropped, not when the bridge is made.

`WorkerBridge::new(package)` makes a bridge and `WorkerBridge::shared(package)`
gives the page's one, so two components calling the same worker share it.
`.call(payload, options)` takes a `Payload` (text or bytes) and
`CallOptions::new().timeout(..).on_progress(..)`, and `.has_pending()` says
whether a call is in flight. A call that does not return a `Payload` ends with a
`WorkerError` (`Unsupported`, `Cancelled`, `TimedOut`, `Handler`, `Failed`,
`Browser`).

Each worker is a `WorkerPackage` variant (`crates/platform/src/workers.rs`):
`Bcrypt`, `BgRemoval`, `JsonSchema` and `Typst` are Rust crates under
`crates/workers/`, and `Regex` is JavaScript
(`crates/bridges/js/src/worker-regex.ts`). The bridge spawns the `entry.js` in the
package's folder, whose name carries a hash that the build writes into
`crates/platform/src/workers/folders.rs` (ADR-0040).

## Engine

A library or browser built-in that does a Tool's real work: an editor, a
renderer, a parser, a model runtime, a codec. UI-framework glue (the Dioxus
runtime, the router, the stylesheet) is not an Engine. Each Engine is replaced by
Rust, kept behind an [[Engine bridge]], or reached as a [[Platform API]]
(ADR-0033).
_Avoid_: library, dependency (when the split matters)

## Engine bridge

The only form a kept JavaScript [[Engine]] may take: one module per library
(`crates/bridges/js/src/<name>.ts`), which no Tool code calls except through its
[[Bridge facade]]. Which Engines have one is recorded in ADR-0033; the bridges
built are CodeMirror, DOMPurify, JSONPath, Mermaid, Monaco, pdf-lib and pdf.js,
and the regex worker is built the same way.
_Avoid_: JS island, interop module, wrapper

## Bridge facade

The typed Rust API over one [[Engine bridge]], shaped around the Tool's
outputs rather than the library's objects, so that replacing the Engine
leaves Tool code unchanged. They are the modules of the `bridges` crate
(`crates/bridges/src/`: `codemirror`, `dompurify`, `jsonpath`, `mermaid`,
`monaco`, `pdf_lib`, `pdfjs`).

## Platform API

A browser built-in that a Tool's Rust code reaches without a JavaScript
file of ours: image codecs, canvas, WebCrypto, `Intl`, locale-aware
comparison and local time.
_Avoid_: web API wrapper, shim

## Platform layer

The Rust code that wraps [[Platform API]]s and sits beside the
[[Bridge facade]]s. It is the only code of the page that touches the browser;
Tool logic stays browser-free. It is the `platform` crate. It and the `bridges`
crate are the only crates of the page that depend on browser crates (`app`, `ui`,
the Tool crates and the logic crates may not; a worker crate awaits the browser
itself), and its public API hands out opaque types (`FileRef`, `BlobRef`,
`ObjectUrl`, `ElementRef`), never raw `web-sys` ones (ADR-0035).
_Avoid_: boundary layer, web layer

## Engine trial

A time-boxed comparison of a Rust candidate against the JavaScript
[[Engine]] it would replace, judged on a corpus and a pass bar written
before it starts. A failed trial keeps the Engine behind its
[[Engine bridge]].
_Avoid_: spike (the spike was issue 18), experiment

## Sanitised markup

HTML or SVG that has passed through a sanitising [[Bridge facade]], and the
only markup a Tool may render as raw HTML. It is the `SanitizedMarkup` type
(`crates/bridges/src/sanitized.rs`), which only the `bridges` crate can make.
The facades are `sanitize_markup`, `sanitize_svg`, `sanitize_diagram` and
`sanitize_typst_page` (`crates/bridges/src/dompurify.rs`). Markup passes once,
and so does a PDF preview page (`sanitize_typst_page`). SVG Viewer and Mermaid
Renderer pass twice: first as SVG (`sanitize_svg`, `sanitize_diagram`), which
Download saves, then as markup (`sanitize_markup`) over that result, which the
preview and Copy use. The second pass drops a leading `<style>` that the first
leaves, which the HTML parser moves out of the body (ADR-0033, amendment of
2026-12-12).
_Avoid_: safe HTML, clean HTML

## Crate layer

One of the ten kinds of crate in the Dioxus workspace: app, [[Tool crate]],
ui, platform ([[Platform layer]]), bridges ([[Bridge facade]]s), persist,
registry, [[Logic crate]], worker and bundle. ADR-0035 §2 named nine; its
amendment of 2026-12-10 added the bundle (`crates/bundles/<name>`, package
`bundle-<name>`), which holds one split point over several Tools' entries and
today is `bundle-home-widgets`. Each layer may depend only on the layers
ADR-0035 lists for it, and the `gates` crate checks it over `cargo metadata`
(`crates/gates/src/layers.rs`).
_Avoid_: module, package (when the layer is meant)

## Tool crate

The crate that holds one Tool's UI: `crates/tools/<key>`, package
`tool-<key>`. It holds glue only (its logic lives in a [[Logic crate]]),
declares one [[Tool entry]], and never depends on another Tool crate
(ADR-0035).

## Tool entry

A Tool's lazily loaded root: one hand-written loader per [[Tool crate]],
declared with `ui::tool_entry!`, whose module is the snake_case Tool key. The
Tool route and the home page's dashboard render it through `ui::LazyTool`
(the command palette only opens the route), and it returns a [[Tool view]]
(ADR-0035).
_Avoid_: route chunk, lazy component

## Tool view

The sealed value a [[Tool entry]] returns (`ui::entry::ToolView`), which only a
layout shell or `ToolView::frame` (the `ToolFrame`'s view, for a `custom` Tool)
can build. It makes "every Tool renders inside the frame" a compile-time rule
(ADR-0035).

## Ported Tool list

The list in the `app` crate of the Tools that have a [[Tool crate]]: the
`ported_tools![…]` call in `crates/app/src/ported_tools.rs`. It emits the match
from a Tool key to its [[Tool entry]]'s view, and a listed key needs an arm in
the `entry_view` macro beside it. Only these Tools get head-stamped pages
(ADR-0035). All 84 Tools are on it.

## Logic crate

A pure-Rust crate, `crates/logic/<name>` (package `logic-<name>`), that
holds a domain's Tool logic with a typed Rust API and native tests. It
depends on no Dioxus and no browser crate, though it may depend on another
logic crate. A worker crate takes the logic it needs from here (ADR-0035).
_Avoid_: core crate, engine crate

## Storage key table

The hand-written list in the registry crate (`crates/registry/src/storage.rs`,
`StorageKey` and `STORAGE_KEYS`) of every `localStorage` key and key pattern the
app may write, spelled as the previous release spelled them, so that a returning
visitor's saved inputs still load. A shell's `storage_key` takes a value from it,
so an unlisted key does not compile (ADR-0035, ADR-0032).

## Gate

A mechanical check that a pull request must pass before it can merge, to keep
out slop: code that passes the compiler but nobody chose deliberately
(ADR-0036). The required checks on `main` are `ci` (`ci.yml`: the repository's
TypeScript, its lint, format, typecheck and unit specs), `tool-freeze` (fails a
pull request that changes the set of Tool keys), `dioxus`
(`.github/workflows/dioxus.yml`: the Rust gates, the build and the browser tests)
and `pr-body` (`.github/workflows/pr-body.yml`: the title, the body and the path
check by [[PR kind]]). `crates/gates` holds the code and must-fail fixtures of
`dioxus` and `pr-body`. `dioxus` and `pr-body` run on pull requests into `main`,
the only branch. The lists are in `docs/quality/gates.md`.
_Avoid_: guard (except for the layout guard), lint (when the whole check is
meant)

## Gate file

A file that decides what a [[Gate]] accepts, such as lint levels, a byte
ceiling, an allowlist, a baseline or a workflow (ADR-0036). The list is "Gate
files" in `docs/quality/gates.md`. Changing one is a `gates` PR, apart from the
rows a `port` or `shell` PR adds to the ceiling file for its own Tool.

## PR kind

What a pull request is, told by its title prefix: `port(<key>)`,
`shell(<layout>)`, a foundation kind named for the layer it changes
(`ui(…)`, `platform(…)`, `bridge(…)`, `persist(…)`, `registry(…)`, `worker(…)`,
`app(…)` or `logic(…)`), `gates:` or `docs:`. Each kind has its own set of files
it may change (ADR-0036), which `pr-body` checks against the title
(`crates/gates/src/pr_kind.rs`; the table is "PR kinds" in
`docs/quality/gates.md`). A `gates` PR may change gate files, `docs/quality/**`,
the ADR that records the change and anything under `e2e/`. A `docs` PR may change
`docs/**` except `docs/quality/**`, plus `README.md`, `CONTEXT.md`,
`CONTRIBUTING.md`, `CLAUDE.md`, `.claude/**` and the READMEs in folders under
`e2e/`.

## Port PR

The pull request, `port(<key>): …`, that adds or changes exactly one Tool's
[[Tool crate]]: the logic it adds, and that Tool's own rows (the byte ceiling file,
`storage.rs`, the Ported Tool list line), but nothing another ported Tool already
uses (ADR-0036). It is done by the [[Definition of done]]. All 84 Tools are
ported, and the kind stays in use for a later change to one Tool's own crate, such
as `port(regex-tester): …` (#1036).
_Avoid_: migration PR

## Definition of done

The written list of what must hold on `main` before a Tool counts as ported,
kept in `docs/quality/gates.md` as "Definition of done for a ported Tool"
(ADR-0036). It asks for the Tool's crate with one [[Tool entry]]; its logic in
[[Logic crate]]s with a Rust test for each case the Tool must get right (a bridge
Tool's cases may be held by the bridge's own JS spec); the [[Gate]]s passing; the
browser checks (its journeys on the Dioxus build with no retries, the layout
contract and axe adding no failure beyond the a11y baseline, the CSP fixture
seeing no violation); its saved-input keys in the [[Storage key table]]; its byte
rows; its head-stamped page; the recorded review, with the maintainer's hand check
(`docs/ux/parity.md`) before merging; and one squash-merged `port(<key>)` PR.

## Proof Tool

The one Tool a `shell(<layout>)` PR ports alongside its shell, to show the shell
works on a real Tool, such as `url-parser` for the [[Transformer shell]]
(ADR-0038 lists one per layout). The shell builds only the kinds its Proof Tool
needs, and the PR may change that Tool's own files as a [[Port PR]] does
(ADR-0036, ADR-0038).
_Avoid_: pilot tool, sample tool

## Toast channel

The ephemeral notification channel for events that happen *to* a user
action — not events that are part of the result the user is reading.
`toast::success(message)` and `toast::error(message)`
(`crates/ui/src/primitives/toast.rs`) are its two methods, and the app renders
`Toaster` once, outside the router (`crates/app/src/main.rs`). The behaviour
list is `crates/ui/src/primitives/toast.md`.

Carries two invariants:

1. **Ephemeral** — toasts dismiss on their own (a success toast stays 1.5 s, an
   error toast 3 s); consumers never read the toast state back.
   Fire-and-forget. No "click to acknowledge," no "blocking until dismissed,"
   no "with action" semantics.
2. **Out-of-band** — a toast does not replace the result. The user sees the
   result panel as it is (empty, if the run failed) plus the toast, not a
   result panel replaced by an error message.

**Bad input never toasts.** A typed value the Tool cannot use is an input
error and belongs in the [[Tool status slot]] (`ToolStatus`,
`crates/ui/src/components/tool_status.rs`); the layout shells give their
computation no way to toast (ADR-0027), and `custom`-layout Tools follow the
same rule by placing their own `ToolStatus`. Toasts are for the *outcome of an
action*:

- **Copy** — `CopyButton` says `Copied to clipboard`, or
  `Failed to copy to clipboard` (`crates/ui/src/components/copy_button.rs`).
- **Download** — the code that saves a file fires the `Downloaded <name>` toast
  itself after `platform::download::save_bytes` (for example
  `crates/ui/src/shells/generator/downloads.rs`,
  `crates/ui/src/kits/sortable_pdf/download.rs`), or `Failed to download
  <name>`. A shell or kit that offers a download owns its toast; no caller
  fires one after the fact.
- **A file that cannot be read** — a rejected or unreadable *file* (wrong type,
  `Failed to read file`) is the outcome of the upload action, so it is a toast.
- **A background run that failed outside a shell's status slot** — for example
  the Bcrypt Hasher's worker failure (`crates/tools/bcrypt-hasher/src/hash_tab.rs`).
- **A notice about what a Tool did on its own**, such as the Protobuf Codec's
  `Auto-detected format: hex` after an upload
  (`crates/tools/protobuf-codec/src/files.rs`).

Does NOT fit: **errors that are part of the result the user is reading**. When
the compute fails in a way the user must inspect alongside their input (a
parse error with a line number next to the two text panes), the error belongs
inline — not in a toast that disappears. Every layout shell's
[[Tool status slot]] exists exactly for this case. A toast would lose the
context (which input was malformed) and dismiss before the user could act on
it.

The surface is intentionally minimal — two methods, two colors. No `info`, no
`warning`, no dismissable / persistent / with-action options. Anything that
needs richer semantics belongs in an inline banner or a result-panel state,
not stretched onto this channel.

## SplitPanel

The responsive two-pane layout primitive used wherever a Tool puts a source and
a result side-by-side: `SplitPanel { input, output }`
(`crates/ui/src/components/split_panel.rs`, `pub(crate)` to `ui`).

Owns: the outer responsive flex (a column below the `tablet:` breakpoint, a
row from it), the dashed divider that flips from a top border to a left border
at the same breakpoint, and the per-pane envelope. The load-bearing invariant
is `min-h-0 min-w-0` on both panes — without it, a nested code field or field
list breaks overflow inside `min-h-0` ancestor flex containers. The output pane
also carries `aria-live="polite"`, so a changed result is announced.

The panes are the component's two props; there is no knob for gap, alignment
or scrolling. Adopters are the [[Transformer shell]], the [[Codec shell]], the
[[Generator shell]]'s frame, and the Markup to PDF and Sortable PDF kits
(`crates/ui/src/kits/`).

[[Comparator shell]] does NOT fit `SplitPanel`: its layout is "two inputs
side-by-side (no divider between them) + horizontal divider + single
full-width diff output", so it hand-rolls its row of inputs
(`crates/ui/src/shells/comparator.rs`).

Per the common-component rule, a future variance must be a named prop, not a
`class` override.

## Disclosure panel

The single seam for the recurring "▶ Label → animated reveal of an inline
reference/help panel" shape: `DisclosurePanel { label, children }`
(`crates/ui/src/components/disclosure_panel.rs`).

Owns: the open/close state, the trigger button (the gray-400-to-200 hover, the
focus-visible ring, the invisible-padding hover target), the rotating `▶`
chevron, the open/close animation by `grid-template-rows` (ADR-0034 §6, 200 ms),
the panel chrome (`rounded border border-gray-800 bg-gray-950`), and the
`aria-expanded` / `aria-controls` wiring against a generated panel id. It
starts closed and removes its contents once they have closed (it sets them
`inert` while they close).

The caller's role is a `label` and the panel `children`. There is no padding
knob: the panel is the `padding="none"` form, so the children bring their own
padding.

The adopter is the [[Transformer shell]]'s query controls, for the JSONPath
cheatsheet (`crates/ui/src/shells/transformer/query/controls.rs`).

Does NOT fit:

- Modal-style overlays — those are [[Tool dialog frame]] territory;
  disclosures are inline.
- Banners that toggle on data rather than on the user's click.
- Persistent "show/hide" preferences across sessions — there is no
  default-open option; add one when a real adopter needs it.

## Field list

`FieldList` and `Field { label, value, copy, copy_value }`
(`crates/ui/src/components/field_list.rs`): the label/value rows behind the
`fields` output kind of both the [[Transformer shell]]
(`crates/ui/src/shells/transformer/output.rs`) and the [[Generator shell]]
(`crates/ui/src/shells/generator/fields.rs`). Each row is a `<dt>` with the
label and a Copy button named by it (`Copy <label> to clipboard`), and a `<dd>`
with the value, line breaks kept. `Field::new` makes a row with a Copy button;
`.copying(value)` sets what Copy takes instead of the shown value;
`.without_copy()` drops the button. Labels may repeat (several SANs, several
JSONPath matches, two query parameters of one name).

It renders only the rows, as one scrolling `dl`. The pane label, the
empty-state placeholder and the output region stay with each shell. Both shells
render rows identically, so a label/value row looks the same in every Tool.

## DiagramEditor

The single seam the DB Diagram Tool owns: a pure module that holds the document
state, runs structural ops, manages the DBML round-trip, and absorbs autosave +
named-diagram persistence behind a `DiagramStorage` adapter. It is in the
`logic-diagram` crate (`crates/logic/diagram/src/editor.rs`; the operations are
in `editor/edit.rs` and `editor/lifecycle.rs`).

Callers see a single object — no separate load/save/id-generation calls, no
timer wiring, no `set_dbml_text(to_dbml())` chains. A listener observes the
document with `subscribe` and the saved-diagrams list with `subscribe_to_index`.

Carries these invariants:

1. **Autosave is debounced and coalesced** — the editor has no timer of its
   own. `autosave_pending()` says a save is due; the Tool restarts an
   `AUTOSAVE_MS` (3000) timer on each change, so rapid edits collapse into one
   write, and calls `flush()` when it fires and on leaving. `dispose()` ends the
   editor: no save is due and no listener is called again. A save that failed
   stays due and is tried again by the next change, `flush()` or successful
   write.
2. **First save mints an id** — an unsaved diagram with no id and no tables
   does not save. The first save past that threshold takes an id from
   `DiagramStorage::generate_id` and writes an index entry with
   `created_at = updated_at = clock()`; subsequent saves preserve `created_at`
   and bump `updated_at`.
3. **Lifecycle ops are not edits** — `bootstrap`, `load_diagram`, `new_diagram`,
   `delete_diagram`, `rename_diagram` and `replace_document` replace or announce
   the document without marking it changed and without regenerating DBML.
   Those that replace the open document save what was unsaved of the old one
   first.
4. **DBML source-latch is internal** — `set_dbml_text` makes the typed text the
   user's draft, so structural ops stop overwriting it;
   `sync_dbml_from_diagram()` re-renders the generated DBML in a single call.
5. **JSON imports are always new** — `load_from_exported_json(parsed, name)`
   validates the schema, opens it as an unsaved diagram with no id (saving what
   was unsaved of the open one first), and lets autosave mint a fresh id.
   Imported files never overwrite a matching stored diagram.
6. **All structural mutations route through `commit_structural`** — a private
   channel that threads the [[Entity ID minters]] into the operation, skips when
   the operation changed nothing, regenerates the DBML unless the user is editing
   it, and commits. Mutations sort into exactly three named channels, each
   owning a distinct invariant set:

   - `commit_structural(op)` — structural mutations (`add_table`,
     `delete_column`, `add_relation`, `apply_dbml_now`, `import_from_sql`,
     `import_from_json_schema`, …). Autosave ON. DBML regeneration ON (unless
     the user is editing the DBML). Minters threaded.
   - `commit(next)` — non-structural content mutations (`set_diagram_name`,
     `set_dbml_text`, `sync_dbml_from_diagram`, `load_from_exported_json`).
     Autosave ON. DBML regeneration OFF (it would overwrite a typed draft).
     `load_from_exported_json` belongs here, not in lifecycle, because opening
     the diagram with no id and then autosaving is what mints a fresh id per
     invariant 5.
   - `apply_lifecycle(next)` — navigation between diagrams. Autosave OFF.
     DBML regeneration OFF. These represent the user moving between documents,
     not editing one — they must not bump `updated_at` or rewrite generated
     DBML. The third channel is what prevents a contributor from accidentally
     autosaving on a load.

`DiagramStorage` is a trait (`crates/logic/diagram/src/storage.rs`):
`load_index`, `save_index`, `load_diagram`, `save_diagram`,
`save_diagram_with_index`, `delete_diagram` and `generate_id`. `StoredDiagrams`
over a `TextStore` is the production adapter (the Tool's `TextStore` is
`localStorage` through `platform`, `crates/tools/db-diagram/src/adapters.rs`),
and `MemoryStorage` is the test double. Reads salvage item by item
(`crates/logic/diagram/src/restore.rs`, ADR-0032); saving one diagram leaves
the others as found, and an unreadable store is copied once to `BACKUP_KEY`
before the first write replaces it.

## Diagram export panel

The internal shell for the DB Diagram Tool's "derive text from the live diagram
and display it with copy + optional action" shape: `ExportPanel`
(`crates/tools/db-diagram/src/panels/export.rs`). Its consumers are
`SqlExport`, `MermaidExport` and `TypescriptExport`. Sibling of
[[Diagram import panel]].

The panel takes the derived `value`, a `title`, a `format` that names the Copy
button, an `empty` placeholder shown when the value is empty, and optional
`controls` (a header slot; only `SqlExport` uses it, for the dialect picker)
and `action` (a secondary footer action, such as a download or the Mermaid
export's "Open in Mermaid Renderer"). It owns the `<pre>` display block
(`font-mono break-all whitespace-pre-wrap`), the placeholder-when-empty rule,
the Copy button in the footer, and the `SidePanel` framing (title row, optional
controls row, scrolling body, footer).

Carries one load-bearing invariant: the reactive coupling between the derived
value and the diagram's live state. `DiagramEditor` is an external mutable
object, so the caller derives the value with `generated(session, generate)`,
which reads the session's document signal before it calls `generate` on the
editor; the panel redraws when the diagram changes. Callers use `generated`
rather than reading the editor directly.

## Diagram import panel

The internal shell for the DB Diagram Tool's "paste source text, optionally
merge, press Import, see errors" shape: `ImportPanel`
(`crates/tools/db-diagram/src/panels/import.rs`). Its consumers are `SqlImport`
and `JsonSchemaImport`.

The panel owns the text, the merge checkbox (`Merge with existing (otherwise
replaces)`) and the errors state, the code box body, the error list (each
`DbmlError`'s message), and the `Import` button, which is disabled for a blank
text. Its `import` callback takes `(text, merge)` and returns the `DbmlError`s;
a blank text never reaches it (`submitted`).

The caller's role narrows to: `import` (calls `editor.import_from_sql(...)` or
`import_from_json_schema(...)` through the session and returns `result.errors`;
`SqlImport` closes over its dialect signal), `title`, `test_id`, `placeholder`,
`sql` (whether the code box highlights SQL) and optional `controls` (the
dialect picker, only on `SqlImport`).

Sibling of [[Diagram export panel]]. Both panels follow the same `SidePanel`
framing: optional `controls` header, body, footer with the primary action.

## Entity ID minters

The single injectable seam through which document-internal entity ids (tables,
columns, relations) are minted in the diagram domain: the `IdMinters` trait
(`crates/logic/diagram/src/minters.rs`) with three methods, `table`, `column`
and `relation`.

`TimestampMinters` is the Tool's adapter
(`crates/tools/db-diagram/src/adapters.rs`). It emits the
`<prefix>_<base36Time>_<base36Counter>` shape per entity type with independent
counters: `t_lz3k_1`, `c_lz3k_1`, `r_lz3k_1`; the time is read from the caller
on each id, since the crate has no clock. `SequentialMinters` emits
deterministic `t_1, c_1, r_1, …` for tests, so they can assert exact ids.

Every entity id in any document — whether minted interactively via
`add_table` / `add_column` / `add_relation` or via DBML / SQL / JSON-Schema
import — takes the same prefixed base36 shape, end to end. Operations and
codecs take the minters as a parameter (ADR-0015); the [[DiagramEditor]] owns
the bag (`EditorParts::minters`), so specs build an editor with
`SequentialMinters` for exact-id assertions, as they do with the `clock` part
and the `MemoryStorage` test adapter.

Distinct from `DiagramStorage::generate_id`, which mints diagram-level
persistence keys (the key under which a saved diagram lives, `<time>-<six
base-36 characters>`). Document-internal entity ids and persistence keys are
different concerns; the seams are separate.

## Grid layout positions

The single seam that owns the initial-position grid used wherever a batch of
diagram tables is laid out without a user-chosen position:
`grid_positions(count)` (`crates/logic/diagram/src/layout.rs`), returning
`count` positions on a three-column grid, 600 apart across and 550 down. The
function is pure and deterministic: no minter, no clock, no adapter slot. Tests
assert against literal coordinates.

Carries three invariants:

1. **Length matches count**.
2. **Positions are distinct** within the returned array.
3. **Index 0 is the origin** — `(0, 0)`, so a "first table" lands at the canvas
   origin without special-casing.

Every batch positioning of tables goes through this one function: the DBML, SQL
and JSON-Schema import codecs (`crates/logic/diagram/src/codecs/`) and the
toolbar's Rearrange button (`crates/tools/db-diagram/src/toolbar.rs`).

Distinct from `operations/tables.rs`'s interactive default position, which
positions *one* new table relative to existing ones — a different concern
(single insertion vs bulk layout), kept separate.

## Async action

Button-fired (or one-shot) async work with stale-safety and unmount-safety. The
Dioxus build has no shared hook of this name; the concept has two forms.

The shells hold it as `Runs` (`crates/ui/src/shells/runs.rs`, private to `ui`):
a counter of runs, so that a result for an earlier run is dropped, and the task
being awaited, which is cancelled as soon as its run is stale. The result is
awaited in a task spawned from the shell's own scope, so it ends, and its work
with it, when the Tool closes. The Codec shell's conversions, the Generator
shell's slow run and the File processor shell's runs use it.

The Bcrypt Hasher holds it as `use_job` (`crates/tools/bcrypt-hasher/src/job.rs`),
for the two button-fired worker calls of its tabs: `pending`, the last `result`,
the latest run wins, and a run left behind is dropped with the tab whose scope
it is spawned in. A cancelled run says nothing; a failed one is told to the
caller's `on_failure` (a toast).

Per-call-site concerns — input state, validation early-returns, success
messaging — stay at the call site. It is for button-fired (or one-shot
mount-fired) work, not debounced input-driven compute, which each shell owns as
its [[Tool computation pipeline]].

## Keyboard list navigation

The shared keyboard navigation behavior for any "searchable list of items the
user navigates before picking one". The Dioxus build has no shared hook; each
component handles the keys itself. The concerns are the same:

1. **Highlight tracking** — the highlighted item, reset on a query change or
   when the list closes.
2. **ArrowDown/ArrowUp/Enter handling** — either wrapping at both ends (Cmd-K
   palette style) or stopping at them.
3. **Auto-scroll** — the highlighted item is scrolled into view
   (`platform::scroll::into_view_nearest`).
4. **`aria-activedescendant`** — the field names the highlighted option, so
   screen readers announce it during arrow navigation in a combobox.

The two adopters are separate components. The command palette is the combobox
primitive (`CommandPalette`, `crates/ui/src/primitives/combobox.rs`), whose
arrow keys wrap at both ends and which highlights the first item again after
each edit (`crates/ui/src/primitives/combobox.md`). The timezone picker is
`SearchPicker` (`crates/ui/src/components/search_picker.rs`, used by the
[[Transformer shell]]'s zones): its field is the combobox, the arrow keys stop
at the ends, and ArrowDown from no highlight lands on the first row.

The select and the menu share a key list of their own
(`crates/ui/src/primitives/list_keys.rs`).

Per-call-site concerns stay at the call site: the query state and filtering,
Escape key behavior, click-outside dismissal, modal vs inline shell, and item
rendering.

## N-mirror broadcast

A recurring shape, not a separate seam — a usage pattern with a name so future
architecture passes recognize it. Tools that display multiple representations
of one underlying value, where editing any representation rebroadcasts the
others, follow this layout:

- **The input** is discriminated: which field changed (`source`), the current
  fields, and any UI memory (non-display state the solver needs).
- **The output** is the full record of displayed fields.
- **The pure constraint solver** lives in a logic crate under
  `crates/logic/<name>` (ADR-0004, ADR-0035), with test coverage of every
  `source × uiMemory × validity` branch.
- **The Tool** holds the typed fields in its own state and writes the solver's
  output back into them. A typed box shows what was typed at once, so typing
  feels instant, and is solved after a 300 ms pause since the last keystroke;
  typing again, or clearing the box, replaces or cancels the pending solve. (The
  colour converter solves a picked colour at once.)

Today's adopters:

| Tool | Source | UI memory | Tool crate | Solver crate |
|---|---|---|---|---|
| Color Converter | `Format` (6 options) | — | `crates/tools/color-converter` | `logic-color-converter` |
| PX to REM | `Source` (`Px`, `Rem`, `Base`) | `last_edited` | `crates/tools/px-to-rem` | `logic-px-to-rem` |
| Aspect Ratio Calculator | `Source` (`Width`, `Height`, `Ratio`) | `locked`, `last_edited` | `crates/tools/aspect-ratio-calculator` | `logic-aspect-ratio` |

The 300 ms pause is in `crates/tools/color-converter/src/converter.rs`,
`crates/tools/px-to-rem/src/pause.rs` and
`crates/tools/aspect-ratio-calculator/src/lib.rs`. No dedicated hook: the glue
per adopter is small, and the input shapes vary across the three adopters (the
colour converter sends the touched `(format, value)` pair; the other two send
the whole bag plus UI memory), so a shared wrapper would either grow knobs or
lose depth. Recorded as a declined extraction in ADR-0019, which names the two
adopter-shape triggers that would revisit the decision.

Pick this when adding a Tool with ≥2 representations of one value that must
sync. Don't pick it when the Tool has independent fields that don't constrain
each other.
