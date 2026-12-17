# Epic: 5 New Developer Tools — Requirements

The acceptance criteria of five tools added in one epic. Category, emoji and layout are read from `src/constants/tool-routes.ts` (descriptions are the epic's wording; the registry holds the current text). The criteria are functional and are kept as written, except one that no longer holds and is marked (Cron Expression Parser, 6-field input). They were spot-checked against `crates/tools/*` and `crates/logic/*`, not re-tested. The Architecture Pattern at the end describes where each Tool lives now.

## Tools

### 1. JSON to TypeScript (`json-to-typescript`)
- **Category:** Code
- **Layout:** `transformer`
- **Emoji:** 🏗️
- **Description:** Generate TypeScript interfaces or types from JSON. Paste JSON, get type-safe code.
- **Acceptance Criteria:**
  - Paste JSON → generates TS interfaces with proper nesting
  - Supports arrays of objects (infers union types)
  - Configurable: root name, `interface` vs `type`, optional properties toggle
  - Handles edge cases: empty objects, mixed arrays, null values
  - Copy output button
  - Presented as every Tool is: a dashboard tile opens it in a dialog, and its own route renders it inline (see "Presentation")

### 2. Cron Expression Parser (`cron-expression-parser`)
- **Category:** Time
- **Layout:** `transformer`
- **Emoji:** ⏰
- **Description:** Parse cron expressions into human-readable text and show the next scheduled run times.
- **Acceptance Criteria:**
  - Input cron expression: the 5-field standard form. The optional 6-field form with seconds in the original epic is not met: `logic-cron-parser` rejects anything but five fields ("Expected 5 fields"), and the Tool shows the next runs in UTC
  - Displays human-readable description
  - Shows next 5-10 scheduled run times
  - Preset examples (every minute, daily at midnight, weekdays 9am, etc.)
  - Validates input, shows error for invalid expressions
  - Presented as every Tool is (see "Presentation")

### 3. CSS Grid Playground (`css-grid-playground`)
- **Category:** CSS
- **Layout:** `custom` (ADR-0006)
- **Emoji:** 🔲
- **Description:** Visual CSS Grid layout builder. Define rows, columns, gaps, and placement — copy the CSS.
- **Acceptance Criteria:**
  - Configure grid-template-columns, grid-template-rows (text inputs)
  - Configure gap, justify-items, align-items
  - Visual grid with colored child items
  - Add/remove child items
  - Copy generated CSS
  - Presented as every Tool is (see "Presentation")

### 4. Color Picker from Image (`image-color-picker`)
- **Category:** Image
- **Layout:** `custom` (ADR-0027)
- **Emoji:** 🎯
- **Description:** Upload an image and click anywhere to extract colors. Get HEX, RGB, and HSL values.
- **Acceptance Criteria:**
  - Upload image (drag & drop or file picker)
  - Click on image to pick color at that pixel
  - Show picked color as swatch + HEX, RGB, HSL values
  - Maintain a palette of picked colors (up to 10)
  - Copy individual color values
  - Clear palette / reset
  - Presented as every Tool is (see "Presentation"); the image needs a large canvas area

### 5. Text Sort & Dedupe (`text-sort-dedupe`)
- **Category:** Text
- **Layout:** `transformer`
- **Emoji:** 🔀
- **Description:** Sort lines alphabetically, numerically, or by length. Remove duplicates and empty lines.
- **Acceptance Criteria:**
  - Textarea input with line-by-line processing
  - Sort options: A-Z, Z-A, by line length (asc/desc), numeric
  - Toggles: remove duplicates, remove empty lines, trim whitespace
  - Shows line count before/after
  - Copy result
  - Presented as every Tool is (see "Presentation")

## Presentation

The tile-or-route choice is not made per Tool. Every Tool is built from its layout's shell, and the same shell renders in two places: a dashboard tile opens it in a full-screen dialog, and its route (`/tools/<key>`) renders it inline in a page card (`docs/ux/README.md`, "Where a Tool appears"; ADR-0029).

## Architecture Pattern

Each tool follows the established pattern. All five exist in the tree today (`crates/tools/<key>`, a registry entry, a ported-Tool list line).

- **Logic:** a pure-Rust crate `crates/logic/<name>` with native tests, one test per case of the Tool's spec. The five use `logic-json-tools`, `logic-cron-parser`, `logic-css-grid`, `logic-color-picker` and `logic-text-sort`.
- **Tool crate:** `crates/tools/<key>` (package `tool-<key>`): one Tool entry, built from the shell of the layout named above, glue only. A Tool crate takes no browser crate and no other Tool (ADR-0035 §2).
- **Registry:** an entry in `TOOL_ROUTE_DEFINITIONS` in `src/constants/tool-routes.ts` (category, description, emoji, key, layout, name, SEO text). `node scripts/dioxus/generate-registry.ts` writes `crates/registry/src/generated.rs` from it, and CI fails if that file is stale.
- **Ported-Tool list:** the key in `crates/app/src/ported_tools.rs`, with the dependency in `crates/app/Cargo.toml`.
- **Journeys:** the Tool's Playwright specs in `e2e/`, selected for the Dioxus run by its line in `e2e/parity/dioxus-filter.ts`.
- **Retained React tree:** `src/utils/<name>.ts` with its `*.spec.ts`, and `src/components/feature/<category>/<Name>.tsx`, until the retire PRs delete `src/`.

How a Tool is added and what makes it done: [development-guide.md](development-guide.md) "Adding or changing a Tool", and `docs/quality/gates.md` "Definition of done for a ported Tool".
