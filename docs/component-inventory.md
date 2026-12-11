# CSR Developer Tools - Component Inventory

**Updated:** 2026-12-11 | **Describes:** `crates/ui` once the cutover merge (#972) has landed and been deployed

The Dioxus UI lives in one crate, `crates/ui` (package `ui`), and every Tool crate draws with it (ADR-0035 §9, ADR-0034). This page lists what it exports. Names were read from `crates/ui/src`; to recount, grep for `#[component]` and `pub fn`/`pub enum` there. Types and functions that are `pub(crate)` are private to `ui` and are not listed.

## Summary

| Group | Where | What it holds |
|---|---|---|
| Primitives | `crates/ui/src/primitives/` | Interactive controls written from scratch on the browser's own elements: 13 public modules |
| Common components | `crates/ui/src/components/` | Buttons, fields, cards, outputs: 16 public modules |
| Shells | `crates/ui/src/shells/` | One per layout type: transformer, codec, comparator, generator, file-processor |
| Kits | `crates/ui/src/kits/` | Family parts shared by several Tools: markup-to-PDF, sortable PDF |
| Frame and entry | `crates/ui/src/frame/`, `entry/` | `ToolFrame`, `ToolPresentation`, `ToolView<L>`, `tool_entry!`, `LazyTool` |
| App parts | `crates/ui/src/app/` | Dashboard, sidebar, command palette, settings, stars: loaded late, behind the `app-*` features |
| Tool crates | `crates/tools/<key>` | 84, one per Tool; each holds one entry and glue only |

## The common component API rule

Common components (`Button`, `CopyButton`, `ToggleButton`, `Card`, ...) **do not accept `class` or `style`** (ADR-0034 §5). A layout tweak goes on a wrapper element or a parent grid or flex container. A true visual variant is a named prop whose type is an enum (`ButtonVariant`, `ButtonSize`, `CardVariant`, ...), and each enum method returns whole class literals. Nothing is assembled from fragments, because Tailwind reads the Rust source text.

## Primitives (`crates/ui/src/primitives/`)

Each primitive has a behaviour list beside it (`<name>.md`: keys, focus moves, announcements) and is done when its keyboard and focus journey passes. They sit on `<dialog>`, native inputs or `popover`, and every browser call goes through `platform`.

| Component | File | Description | React counterpart |
|---|---|---|---|
| `Dialog` (`DialogSize`: `Fit`, `Small`, `Screen`) | `dialog.rs` | Modal dialog on the one modal frame (mount, `showModal()`, scroll lock, exit transition, focus return) | `Dialog` (Radix) |
| `NavSheet` | `sheet.rs` | The navigation drawer's modal frame | Sidebar sheet |
| `CommandPalette` (`PaletteItem`) | `combobox.rs` | Combobox over the Tool list | `CommandPalette` |
| `Select` (`SelectOption`, `SelectSize`, `SelectWidth`) | `select.rs` | Select-only combobox and listbox in the top layer | `SelectInput` |
| `DropdownMenu` (`MenuItem`) | `menu.rs` | Menu button and menu | `DropdownMenu` |
| `Tabs` (`TabItem`) | `tabs.rs` | `tablist` / `tab` / `tabpanel`, automatic activation | `Tabs` |
| `Toaster`, `toast::success`, `toast::error` | `toast.rs` | Toast region ("Notifications (F8)") and the calls that raise a toast | `ToastProvider`, `useToast` |
| `Checkbox` | `checkbox.rs` | Native `<input type=checkbox>` | `CheckboxInput` |
| `Switch` | `switch.rs` | Native checkbox with `role=switch` | `SwitchInput` |
| `RadioGroup` (`RadioOption`) | `radio.rs` | Native radios, group name unique per instance | `RadioGroupInput` |
| `Slider` | `slider.rs` | Native `<input type=range>` beside the number input | `RangeInput` |
| `SortableGrid` (`SortableItem`, `Move`, `SortableCard`, `SortableHandle`) | `sortable_grid.rs` | Keyboard and pointer reordering | dnd-kit |
| `CropBox` (`Crop`, `Size`) | `crop_box.rs` | Image crop box | `react-image-crop` |

Private to the crate: `ModalFrame`, the popup placement and the list-keys code shared by select and menu.

## Common components (`crates/ui/src/components/`)

### Layout and display

| Component | File | Description |
|---|---|---|
| `Card` (`CardVariant`: `Page`, `Tile`) | `card.rs` | A Tool's page, or its tile on the dashboard |
| `ProgressBar` | `progress_bar.rs` | How far a run of known length has got |
| `NotoEmoji` (`Emoji`) | `noto_emoji.rs` | Animated Noto emoji from the same CDN as the React site |
| `DisclosurePanel` | `disclosure_panel.rs` | A labelled button that shows and hides what follows |
| `FieldList` (`Field`) | `field_list.rs` | The `fields` output: label and value rows, copyable |
| `SchemaBrowser`, `KindBadge` (`BadgeTone`, `Entry`, `Badge`) | `schema_browser.rs` | The two-pane schema browser GraphQL Schema Viewer uses |
| `ToolStatus` | `tool_status.rs` | The Tool status slot (errors never toast) |

Crate-private: `SplitPanel` (input and output side by side from tablet width), `CloseDot`, the icons (`CopyIcon`, `CheckIcon`, `ChevronIcon`, `UploadIcon`, `DownloadIcon`, `XIcon`, `ArrowIcon`, `ImageIcon`, `SearchIcon`).

### Form and input

| Component | File | Description |
|---|---|---|
| `Button` (`ButtonVariant`, `ButtonSize`) | `button.rs` | Variants `Default`, `Error`, `Info`, `Primary`, `Secondary`, `Success`, `Text`, `Warning`; sizes `Default`, `Large`, `Small` |
| `CopyButton` | `copy_button.rs` | Icon-only copy to clipboard |
| `ToggleButton` (`ToggleVariant`, `ToggleSize`) | `toggle_button.rs` | Variants `Default`, `Subtle`; sizes `Default`, `Compact` |
| `TextField` (`FieldType`) | `text_field.rs` | One-line field under its label; types `Text`, `Date`, `Time`, `Password`, `Number` |
| `TextareaField` | `textarea_field.rs` | Multi-line field that takes its pane's height |
| `CodeField` | `code_field.rs` | A field edited in CodeMirror, through the CodeMirror bridge |
| `ColorInput` (`ColorInputSize`) | `color_input.rs` | The browser's colour picker as a swatch (`Swatch`, `Full`) |
| `SearchPicker` (`PickerItem`, `PickerItems`, `Matches`) | `search_picker.rs` | A one-line field that searches a long list (Timezone Converter) |
| `CssOutputCell` (`CssOutputSize`) | `css_output_cell.rs` | The CSS a generator Tool made, with a copy button |

### React to Dioxus, where the name changed

| React (`src/components/common/`) | Dioxus (`crates/ui`) |
|---|---|
| `TextInput`, `TextAreaInput` | `TextField`, `TextareaField` |
| `CodeInput`, `CodeOutput` | `CodeField`; the shells' text output block |
| `SelectInput` | `Select` |
| `UploadInput` | `UploadArea`, `Picker` (file-processor shell) |
| `Sidebar` | `ui::app` sidebar (`LazySidebar`) |
| `SettingsDialog` | `ui::app` settings dialog (`LazySettings`) |
| `TwinkleStarsAnimate` | `ui::app` stars (`LazyStars`) |
| `ToolErrorBoundary` | `Crash` in `crates/app/src/crash.rs` |
| `Dialog`, `DropdownMenu`, `Tabs`, `Button`, `CopyButton`, `Card`, `ProgressBar`, `NotoEmoji` | same names |

## Frame, entry and context

| Item | Where | Description |
|---|---|---|
| `ToolFrame`, `ToolFrameProps` | `frame/tool_frame.rs` | The frame every Tool renders in: a tile whose triggers open a `Dialog` on the dashboard, an inline page `Card` on `/tools/<key>` |
| `ToolPresentation` (`Dialog`, `Page`), `use_tool_presentation` | `frame/presentation.rs` | How the Tool is shown; `app` provides `Page` on a Tool's own route |
| `ToolView<L>` | `entry.rs` | Sealed view a Tool entry returns; only a shell or `ToolView::frame` / `ToolView::tiled` (custom Tools) can build one |
| Layout markers `Custom`, `Codec`, `Comparator`, `FileProcessor`, `Generator`, `Transformer` | `entry/markers.rs` | Checked at compile time against the registry's layout for that key |
| `tool_entry!`, `ToolEntry<L>` | `entry.rs`, `entry/loader.rs` | Declares a Tool's lazy loader and checks module, entry and package names |
| `LazyTool` | `entry/lazy.rs` | The one shared wrapper that renders a Tool's entry once its module has loaded |
| `use_saved_text`, `use_saved_value` (`SavedValue<T>`) | `saved_text.rs` | Saved input for a `custom` Tool that has no shell to save it |
| `publish` (`HandoffChannel`) | `handoff.rs` | The producing end of a Tool handoff |

## Shells (`crates/ui/src/shells/`)

The shell owns the layout order, the status slot (input errors never toast), the copy and download placement and the empty state. Read `docs/ux/README.md` and `docs/ux/<layout>.md` before building a Tool. A Tool gives its shell a props struct and calls a constructor on `ToolView`; the constructors in each file are the supported variants.

| Layout | File | Props and some constructors |
|---|---|---|
| Transformer | `transformer.rs` and `transformer/` | `TransformerProps<K>` over a `Kind` (`Fields`, `Text`, `Markup`, `LightMarkup`, `Svg`, `Image`); `transformer`, `transformer_saved`, `transformer_textarea`, `transformer_code`, `transformer_code_saved`, plus variants with pickers, selects, presets, a second source, queries, a formatter, image adjust and zones |
| Codec | `codec.rs` and `codec/` | `CodecProps`, `Mode` and its aliases (`CodecMode`, `NotedMode`, `ChosenMode`, `AsyncMode`); `codec`, `codec_noted`, `codec_select`, `codec_checkbox`, `codec_password` |
| Comparator | `comparator.rs` and `comparator/` | `ComparatorShellProps`, `Diff` types; `comparator_saved` |
| Generator | `generator.rs` and `generator/` | `GeneratorProps<O>`, `LiveProps`; `generator_random_list`, `generator_random_files`, `generator_live_text`, `generator_live_fields`, `generator_live_typed_text`, `generator_live_typed_swatches`, `generator_live_typed_image` |
| File processor | `file_processor.rs` and `file_processor/` | `FileProcessorProps`, `FileProps<C>`, `BatchProps<C>`, `AssetsProps<C>`, `Source`; `file_processor_text`, `file_processor_file`, `file_processor_file_limited`, `file_processor_batch`, `file_processor_assets` |

Saving a Tool's input is a `StorageKey` handed to the shell's `_saved` constructor (keys come from `crates/registry/src/storage.rs`).

## Kits (`crates/ui/src/kits/`)

| Kit | Description |
|---|---|
| `markup_to_pdf` (`MarkupToPdfProps`, `markup_to_pdf`) | Paste markup, see the PDF Typst makes from it, download it (HTML to PDF, Markdown to PDF) |
| `sortable_pdf` (`SortablePdfLayout`, `SortablePdfGrid`, `PageGrid`, `use_sortable_bag`, `use_pdf_pages`, `use_pdf_compile`, `DownloadPdfButton`, `PdfBytesPreview`, ...) | Upload files, put them in order, see and download the PDF (Combine PDF, Image to PDF) |

## App parts (`crates/ui/src/app/`)

Present only with `ui`'s `app-home`, `app-palette` and `app-settings` features, which `app` turns on. Each late part is its own wasm module, so a visitor who never opens it never fetches it.

| Part | Description |
|---|---|
| `Dashboard`, `LazyDashboard`, `DEFAULTS`, `DashboardLoading` | The saved dashboard layout and the home page's widgets (the six defaults share one bundle module) |
| `LazySidebar` | The navigation drawer: home, then every Tool under its category |
| `LazyPalette`, `SearchButton` | The command palette over every Tool, and the header's button for it |
| `LazySettings`, `Settings` | The saved settings and the Settings dialog |
| `LazyStars` | The stars behind the page |
| Tool picker | The dialog that picks the Tool of an empty widget |

## Tool crates

84 crates under `crates/tools/<key>`, named `tool-<key>`; list them with `ls crates/tools`. Each Tool's category, layout, emoji, name and description are in `crates/registry/src/generated.rs`, which is generated from `src/constants/tool-routes.ts` until the retire PRs (see [`architecture.md`](architecture.md) → "The registry"). Layout counts on 2026-12-11: 27 transformer, 27 custom, 12 codec, 8 generator, 8 file-processor, 2 comparator.

## Retained React inventory

The old inventory of `src/components/common/` and `src/components/feature/` (a March 2026 scan of 80 tools) is not kept here. It no longer matched the tree, and the Dioxus crates above are what ships. While `src/` is retained it is still browsable there, and the table above names each common component's Dioxus counterpart. The retire PRs delete `src/`.

## Component Patterns

- **Components are `#[component]` functions** with explicit props; a shell or `ToolFrame` is the only way to build a Tool's view.
- **Named exports become explicit `pub` items.** No glob re-exports; one component per file in `ui`.
- **Variants are enums** whose methods return whole class literals. No class merging, no freeform `class` or `style` props.
- **Browser calls go through `platform`.** `ui` and Tool crates never import `web_sys`, `js_sys` or `wasm_bindgen`; markup reaches the page only through a shadow root (`shadow_markup`).
- **Shared state is context** defined in `ui` (toast channel, Tool presentation, settings, dashboard layout) and provided by `app`.
- **Tool registry drives routing.** `crates/app/src/ported_tools.rs` maps each `ToolKey` to its `tool_<key>::ENTRY`; the registry supplies the sidebar, palette and home order.
