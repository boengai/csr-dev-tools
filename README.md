# CSR - Developer Tools

<div align="center">

**Free online tools for web developers. Speed up your development workflow.**

[![MIT License](https://img.shields.io/badge/License-MIT-green.svg)](https://choosealicense.com/licenses/mit/)
[![Rust](https://img.shields.io/badge/Rust-1.100.0-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Dioxus](https://img.shields.io/badge/Dioxus-0.7.10-0B7285)](https://dioxuslabs.com/)
[![Node.js](https://img.shields.io/badge/Node.js->=24.5.0-339933?logo=node.js&logoColor=white)](https://nodejs.org/)

[GitHub](https://github.com/boengai/csr-dev-tools) · [Report Bug](https://github.com/boengai/csr-dev-tools/issues) · [Request Feature](https://github.com/boengai/csr-dev-tools/issues)

</div>

## Table of Contents

- [Features](#features)
- [Quick Start](#quick-start)
- [Tech Stack](#tech-stack)
- [Project Structure](#project-structure)
- [Available Scripts](#available-scripts)
- [Design System](#design-system)
- [Key Features](#key-features)
- [Privacy & Security](#privacy--security)
- [Contributing](#contributing)
- [License](#license)
- [Credits](#credits)

## Features

CSR Developer Tools is a collection of **84 tools** across **12 categories** that run in your browser. There is no application server: your input is processed on your device.

The site is a Rust application built with [Dioxus](https://dioxuslabs.com/) and compiled to WebAssembly. The React sources in `src/` remain in the tree for now because the tool registry is generated from `src/constants/tool-routes.ts`, the stylesheet starts from `src/index.css`, and the React build is the rollback target until it is retired ([#972](https://github.com/boengai/csr-dev-tools/issues/972)).

### CSS

- **Border Radius Generator** — Visually configure CSS border-radius with per-corner control
- **Box Shadow Generator** — Visually create CSS box-shadow values with a live preview
- **CSS Animation Builder** — Visually create CSS keyframe animations with live preview and configurable timing
- **Flexbox Playground** — Visual CSS flexbox layout builder
- **Gradient Generator** — Create CSS gradients visually with a live preview
- **Grid Playground** — Visual CSS Grid layout builder

### Code

- **CSS Formatter** — Beautify or minify CSS stylesheets
- **GraphQL Schema Viewer** — Paste a GraphQL schema (SDL) and browse its types, fields, arguments, and relationships
- **HTML Formatter** — Format and beautify HTML with proper indentation, or minify for production
- **HTML to PDF** — Convert HTML to a typeset PDF with Typst compiled to WebAssembly
- **JavaScript Minifier** — Minify or beautify JavaScript code
- **JSON Schema Validator** — Validate JSON data against a JSON Schema (draft-07) and see detailed error paths
- **JSON to TypeScript** — Generate TypeScript interfaces or types from JSON
- **JSONPath Evaluator** — Evaluate JSONPath expressions against JSON data
- **Markdown Preview** — Live Markdown preview with HTML output
- **Markdown Table Generator** — Build Markdown tables visually with editable cells, configurable alignment, and instant output
- **Markdown to PDF** — Convert Markdown to a typeset PDF with Typst compiled to WebAssembly
- **Mermaid Renderer** — Write Mermaid diagram syntax and see a live SVG preview with SVG/PNG export
- **Protobuf Codec** — Encode JSON to protobuf binary (base64/hex/raw) and decode protobuf binary back to JSON using a .proto schema
- **Protobuf to JSON** — Paste .proto definitions and see corresponding JSON structures with default values
- **SQL Formatter** — Format SQL queries with proper indentation (PostgreSQL, MySQL, SQLite, and more)
- **TypeScript Playground** — Write TypeScript with real-time type checking and see the transpiled JavaScript, in Monaco Editor

### Color

- **Color Converter** — Convert colors between HEX, RGB, HSL, OKLCH, LAB, and LCH formats
- **Color Palette Generator** — Generate harmonious color palettes from a base color using color theory

### Data

- **Combine PDF** — Combine multiple PDFs into one, with drag-and-drop reordering
- **Data URI Generator** — Convert files to data URIs and decode data URIs back to files
- **DB Diagram** — Design entity-relationship diagrams with an interactive visual canvas
- **ENV File Converter** — Convert between .env, JSON, and YAML configuration formats
- **Escaped JSON Stringifier** — Escape JSON for embedding in strings and unescape back to formatted JSON
- **HTML ↔ Markdown** — Convert between HTML and Markdown
- **HTML Entity Converter** — Encode text to HTML entities and decode HTML entities back to text
- **HTTP Status Codes** — Search and browse HTTP status codes with descriptions and common use cases
- **JSON ↔ CSV** — Convert between JSON arrays and CSV spreadsheet format
- **JSON ↔ TOML** — Convert between JSON and TOML formats
- **JSON ↔ XML** — Convert between JSON and XML formats
- **JSON ↔ YAML** — Convert between JSON and YAML configuration formats
- **JSON Diff** — Compare two JSON objects side-by-side with sorted keys and highlighted differences
- **JSON Formatter** — Format and validate JSON with clean indentation
- **OG Preview** — Preview Open Graph social cards for Twitter, Facebook, and LinkedIn
- **YAML Formatter** — Format and validate YAML with configurable indentation and key sorting

### Encoding

- **Base64 Codec** — Encode and decode Base64 strings in the browser
- **JWT Decoder** — Decode JWT tokens to inspect header and payload
- **Number Base Converter** — Convert numbers between binary, octal, decimal, and hexadecimal
- **URL Encoder/Decoder** — Encode and decode URL strings in the browser
- **URL Parser** — Parse a URL into its components: protocol, host, port, path, query parameters, and fragment

### Generator

- **Password Generator** — Generate random passwords with configurable length and character types
- **QR Code Generator** — Generate QR codes from text or URLs with customizable size, colors, and error correction
- **UUID Generator** — Generate random UUID v4 identifiers, single or in bulk

### Image

- **Background Remover** — Remove image backgrounds using AI — fully in your browser
- **Base64 to Image** — Convert Base64 strings to downloadable images
- **Favicon Generator** — Upload an image and generate favicons in all standard sizes
- **Image Color Picker** — Upload an image and click to extract colors
- **Image Compressor** — Compress JPEG and WebP images with a quality slider and live size preview
- **Image Converter** — Convert one or many images between PNG, JPG, WebP, GIF, BMP, and AVIF formats
- **Image Cropper** — Crop images using freeform selection or common aspect ratio presets
- **Image Resizer** — Resize one or many images: fit within a max size, or set an exact size by cropping or stretching
- **Image to Base64** — Convert images to Base64 data URIs for embedding in HTML or CSS
- **Image to PDF** — Combine multiple PNG or JPEG images into a single PDF, one image per page
- **Placeholder Image Generator** — Generate placeholder images with custom dimensions, colors, and text
- **Splash Screen Generator** — Generate iOS splash screens, Android/PWA icons (standard + maskable), and configuration files from a single image
- **SVG Viewer** — View and optimize SVG code with a live preview

### Network

- **IP Subnet Calculator** — Calculate IPv4 subnet details from CIDR notation or IP and subnet mask

### Security

- **AES Encrypt/Decrypt** — Encrypt and decrypt text using AES-256-GCM with a password
- **Bcrypt Hasher** — Hash passwords with bcrypt and verify plaintext against bcrypt hashes
- **Certificate Decoder** — Paste a PEM-encoded X.509 certificate to view its subject, issuer, validity, extensions, and more
- **Chmod Calculator** — Convert between symbolic (rwxr-xr-x), octal (755), and visual chmod notations
- **Hash Generator** — Compute hash values from text using MD5, SHA-1, SHA-256, and SHA-512
- **HMAC Generator** — Generate HMAC signatures using SHA-256, SHA-384, or SHA-512
- **RSA Key Generator** — Generate RSA key pairs in your browser with the Web Crypto API
- **SSH Key Fingerprint** — Paste an SSH public key to view its SHA256 and MD5 fingerprints, key type, and bit size

### Text

- **Lorem Ipsum Generator** — Generate lorem ipsum placeholder text
- **Regex Tester** — Test regex patterns against sample text with live match highlighting
- **String Escape/Unescape** — Escape and unescape strings for HTML, JavaScript, JSON, URL, and XML
- **Text Case Converter** — Convert text between camelCase, PascalCase, snake_case, kebab-case, and more
- **Text Diff** — Compare two text blocks and see line-by-line differences highlighted
- **Text Sort & Dedupe** — Sort lines alphabetically, numerically, or by length
- **User Agent Parser** — Parse user agent strings into browser, OS, device type, and engine details
- **Word Counter** — Count words, characters, sentences, paragraphs, and reading time

### Time

- **Cron Parser** — Parse cron expressions into human-readable text and see the next scheduled run times
- **Crontab Generator** — Visually build cron expressions with field selectors, human-readable descriptions, and next run times
- **Timezone Converter** — Convert date and time between timezones with searchable timezone selection, several targets at once, and favorites
- **Unix Timestamp** — Convert between Unix timestamps and human-readable dates

### Unit

- **Aspect Ratio Calculator** — Calculate dimensions while preserving aspect ratios
- **PX to REM** — Convert between PX and REM units with configurable base font size

### Navigation & Discovery

- **Sidebar** — Categorized navigation for all tools
- **Command Palette** — Search any tool with `Cmd+K` / `Ctrl+K`
- **Dedicated URLs** — Each tool has its own route (`/tools/<key>`) for bookmarking and sharing
- **Dashboard** — Six slots on the home page: add the tools you use most, and close the ones you do not
- **Persistent layout** — The dashboard, and each tool's saved input, stay in your browser's local storage

## Quick Start

### Prerequisites

- **Rust** at the version `rust-toolchain.toml` pins (1.100.0, with the `wasm32-unknown-unknown` target and `clippy` and `rustfmt`): `rustup toolchain install` in the repository reads it
- **[dx](https://dioxuslabs.com/)**, the Dioxus CLI, at exactly **0.7.10** (`cargo install dioxus-cli --version 0.7.10 --locked`)
- **wasm-bindgen CLI** at the version of the `wasm-bindgen` crate in `Cargo.lock`; `crates/gates/scripts/wasm-bindgen-cli.sh version Cargo.lock` prints it
- **binaryen** release `version_129` (`wasm-opt` on your `PATH`): the worker build refuses another release, because it would write other bytes (`crates/gates/scripts/install-binaryen.sh` names it)
- **Node.js** >= 24.5.0
- **pnpm** 10.11.0
- **jq**, which `crates/gates/scripts/build-assets.sh` uses to read `package.json`

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/boengai/csr-dev-tools.git
   cd csr-dev-tools
   ```

2. **Install dependencies**
   ```bash
   pnpm install
   ```

3. **Start the development server**
   ```bash
   pnpm dioxus:serve
   ```
   This builds the files the app loads at run time (the JavaScript bridges and the workers), then runs `dx serve --platform web --package app`. `dx` prints the address it serves on.

### Building for Production

```bash
# Build the release app into dist-dioxus
pnpm dioxus:build
```

`pnpm dioxus:build` runs `crates/gates/scripts/build-dioxus.sh . dist-dioxus`: the bridges and workers, then `dx build --release --platform web --package app --wasm-split`, then the stamper that writes each tool's page head and the `_headers` file. Serve `dist-dioxus` from a static host that applies its `_headers` file (Cloudflare Pages does): the Content Security Policy and the cache rule for `/assets/*` live there, not in the pages.

Production is deployed by hand: the `Deploy to Cloudflare Pages Production` workflow (`.github/workflows/deploy-production.yml`) is started with `workflow_dispatch` on `main` and uploads `dist-dioxus`. A push to `develop` deploys a preview the same way. The checks behind both are in [docs/quality/gates.md](docs/quality/gates.md).

## Tech Stack

### Rust and WebAssembly

- **[Rust](https://www.rust-lang.org/)** — One Cargo workspace at the repository root, edition 2024, toolchain pinned in `rust-toolchain.toml`
- **[Dioxus](https://dioxuslabs.com/) 0.7.10** — UI framework, pinned exactly; built with `dx` and `--wasm-split`, so each tool is its own WebAssembly module that loads on demand
- **Layered crates** — `app`, one `tool-<key>` crate per tool, `ui`, `platform`, `bridges`, `persist`, `registry`, `logic-<name>` and `worker-<name>`, each allowed to depend only on the layers below it (ADR-0035); a test over `cargo metadata` enforces it
- **Pure logic in Rust** — Hashing, formatting, parsing, diffing, image resampling, QR codes and more live in `logic-*` crates with native tests

### UI & Styling

- **[Tailwind CSS v4](https://tailwindcss.com/)** — The standalone binary builds the committed stylesheet `crates/ui/assets/stylesheet.css`
- **Own primitives and shells** — Dialog, menu, combobox, sortable grid and the rest are written in `crates/ui` (ADR-0034); each tool is built from one of five layout shells (`transformer`, `codec`, `comparator`, `generator`, `file-processor`)
- **[Monaco Editor](https://microsoft.github.io/monaco-editor/)** and **[CodeMirror](https://codemirror.net/)** — Code editors, loaded through bridges (Monaco for the TypeScript Playground)

### Engines Behind Bridges

Some engines stay JavaScript and are loaded through the facades in `crates/bridges` (sources in `crates/bridges/js`):

- **[Mermaid](https://mermaid.js.org/)** — Diagram rendering from text
- **[DOMPurify](https://github.com/cure53/DOMPurify)** — HTML sanitizing for previews
- **[jsonpath-plus](https://github.com/JSONPath-Plus/JSONPath)** — JSONPath evaluation
- **[pdf-lib](https://pdf-lib.js.org/)** and **[PDF.js](https://mozilla.github.io/pdf.js/)** — PDF handling

### Workers

- **Rust workers** — `worker-bcrypt`, `worker-json-schema`, `worker-typst` (Typst compiles HTML and Markdown to PDF) and `worker-bg-removal` (MODNet on [tract](https://github.com/sonos/tract), see [Credits](#credits))
- **Regex worker** — The Regex Tester runs in a JavaScript worker

### State

- **`persist` crate** — Reads and writes saved inputs in `localStorage`; the stored shapes are the ones the earlier React site wrote, so a returning visitor keeps their data (ADR-0032)

### Development Tools

- **[Clippy](https://doc.rust-lang.org/clippy/)** and **rustfmt** — Lints at `-D warnings` on `wasm32-unknown-unknown` and the host, and formatting
- **cargo test**, **cargo-mutants**, **cargo-deny**, **cargo-shear**, **jscpd** — Tests and the mechanical gates described in [docs/quality/gates.md](docs/quality/gates.md)
- **[oxlint](https://oxc.rs/docs/guide/usage/linter)** and **[oxfmt](https://oxc.rs/docs/guide/usage/formatter)** — Lint and format for the TypeScript in `crates/bridges/js` and `scripts/dioxus`
- **[Playwright](https://playwright.dev/)** — Browser journeys against the built site under its Content Security Policy (`playwright.dioxus.config.ts`)
- **[GitHub Actions](https://github.com/features/actions)** — The `ci`, `dioxus` and `pr-body` checks, preview and production deploys to Cloudflare Pages

## Project Structure

```text
csr-dev-tools/
├── crates/
│   ├── app/                 # The Dioxus app: routes, home page, list of ported tools, Dioxus.toml
│   ├── tools/               # One crate per tool, tool-<key> (84), each holding a tool entry and glue
│   ├── ui/                  # Primitives, components, kits and the five layout shells; the stylesheet
│   ├── platform/            # The one crate that touches browser APIs (events, storage, files, crypto, workers)
│   ├── bridges/             # Rust facades over JavaScript engines; js/ holds their sources and build
│   ├── persist/             # Saved-input shapes, read and written as JSON
│   ├── registry/            # Tool metadata and storage keys (generated.rs is generated, do not edit)
│   ├── logic/               # Pure Rust logic, logic-<name>
│   ├── workers/             # Worker crates: bcrypt, json-schema, typst, bg-removal
│   ├── bundles/             # home-widgets: one module over the home page's default widgets
│   └── gates/               # Tests and scripts that gate pull requests, not shipped
├── scripts/dioxus/          # Registry generator, worker build, head stamper
├── docs/                    # ADRs (docs/adr), UX layouts (docs/ux), gates and budgets (docs/quality, docs/perf)
├── public/                  # Static files the build serves (icons, manifest, robots.txt, font notices)
├── e2e/                     # Playwright specs and the parity harness
├── src/                     # React sources, kept for now (see Features)
├── wasm/                    # The wasm-pack crates the React build uses, kept for now
├── Cargo.toml               # The workspace
├── rust-toolchain.toml
├── package.json             # pnpm scripts for the bridges, workers and the React build
├── CONTRIBUTING.md          # Contributor guide
└── ...                      # React and Vite configs (vite.config.ts, vitest.config.ts, ...)
```

## Available Scripts

### Dioxus build

| Command | Description |
|---------|-------------|
| `pnpm dioxus:serve` | Build the bridges and workers, then `dx serve` the app |
| `pnpm dioxus:assets` | Build the JavaScript bridges and the regex worker |
| `pnpm dioxus:workers` | Build the Rust workers and name each worker folder by a hash of its files |
| `pnpm dioxus:build` | Release build into `dist-dioxus` (dx, `--wasm-split`, then the stamper) |
| `cargo test -p <package>` | Run one crate's tests, for example `-p tool-hash-generator` or `-p logic-hash` |
| `cargo clippy -p <package> --all-targets -- -D warnings` | Lint one crate; CI also lints with `--target wasm32-unknown-unknown` |
| `cargo fmt -p <package>` | Format one crate |
| `node scripts/dioxus/generate-registry.ts` | Rewrite `crates/registry/src/generated.rs` from `src/constants/tool-routes.ts` |
| `pnpm exec playwright install chromium webkit`, then `pnpm exec playwright test -c playwright.dioxus.config.ts` | Browser journeys against `dist-dioxus` (build it first) |

Pass `-p` to every `cargo` command: the workspace has no `default-members`, and it also holds the React build's `wasm/crates`.

### React build (kept during the soak)

These also need `wasm-pack` (`cargo install wasm-pack --locked`), which `wasm/scripts/build.sh` calls.

| Command | Description |
|---------|-------------|
| `pnpm dev` | Start the React development server on port 5173 |
| `pnpm build` | Build the React app |
| `pnpm preview` | Preview the React build |
| `pnpm lint` / `pnpm lint:fix` | Run oxlint |
| `pnpm format` / `pnpm format:check` | Format `src/` with oxfmt, or check it |
| `pnpm typecheck` | Typecheck the React sources and the Playwright specs |
| `pnpm test` | Run unit tests (Vitest) |
| `pnpm wasm:build` / `pnpm wasm:build:dev` | Build the wasm-pack crates (release / dev) |
| `pnpm wasm:test` | Run the wasm crates' Rust tests |
| `pnpm test:e2e` | Run E2E tests (Playwright) |
| `pnpm test:parity` | Run the parity suite |

## Design System

### Component Architecture

- **One crate per tool** — A tool crate lists exactly what it may use, so it cannot reach into another tool or into the browser
- **Layout shells** — Every tool declares a layout (`transformer`, `codec`, `comparator`, `generator`, `file-processor`) and is built from that shell in `crates/ui/src/shells`; `docs/ux/` describes each
- **Own primitives** — Accessible primitives (dialog, menu, combobox, checkbox, radio and others) are written in `crates/ui`, with a spec beside each (ADR-0034)
- **Tailwind CSS v4** for styling, built to one committed stylesheet
- **Centralized Tool Registry** — Tool metadata and routes come from `src/constants/tool-routes.ts` through the generator into `crates/registry`

### Code Standards

- **Clippy pedantic lints at deny**, set once in the root `Cargo.toml` (`[workspace.lints]`)
- **One file per module**, no `mod.rs`
- **`unsafe` is forbidden**, and `unwrap`, `expect` and `panic!` are denied by lint, because the release profile aborts on a panic

### File Naming Conventions

- **snake_case** for Rust files and modules (`tool_status.rs`)
- **kebab-case** for crate directories (`crates/tools/hash-generator`) and tool keys
- **`tool-<key>`**, **`logic-<name>`** and **`worker-<name>`** for package names

## Key Features

### Runs in Your Browser

- **Client-side processing** — Tools compute in your browser; your input is not uploaded to a server. A Tool that shows something you point it at fetches it from there, as Markdown Preview does for an image URL in the Markdown
- **On-device AI** — Background removal runs locally in a WebAssembly worker, with the model served from this site's own origin

### Modern Development

- **Rust and WebAssembly** with Dioxus 0.7.10
- **Per-tool code splitting** — Each tool is its own WebAssembly module, loaded when you open it
- **Mechanical gates** — Formatting, lints, tests, mutation tests, dependency and layer checks, size ceilings per module, and a Content Security Policy run on every pull request ([docs/quality/gates.md](docs/quality/gates.md))
- **Browser journeys** with Playwright against the built site

### Accessible & Responsive

- **Keyboard behaviour and roles** — Written down for each primitive (`crates/ui/src/primitives/*.md`), with an accessibility baseline kept at `e2e/parity/a11y-baseline.json`

## Privacy & Security

- **No accounts** — There is nothing to sign in to
- **Client-side processing** — Tools compute in your browser, and the site's Content Security Policy (`docs/quality/post-migration-csp.txt`) has no `connect-src` entry for a third-party host that a tool sends data to; images may load from any HTTPS address, which is how Markdown Preview shows an image URL
- **Saved inputs stay on your device** — They are kept in your browser's local storage under the site's origin

## Contributing

Contributions are welcome! See **[CONTRIBUTING.md](CONTRIBUTING.md)** for the contributor guide, and [docs/quality/gates.md](docs/quality/gates.md) for the checks a pull request passes and the pull request kinds. Pull requests currently target `develop`; [#972](https://github.com/boengai/csr-dev-tools/issues/972) tracks the change of branch model at the cutover.

## Bug Reports

If you discover a bug, please [open an issue](https://github.com/boengai/csr-dev-tools/issues) with:

- A clear description of the bug
- Steps to reproduce the issue
- Expected vs actual behavior
- Browser and OS information
- Screenshots if applicable

## Feature Requests

Have an idea for a new tool? [Open an issue](https://github.com/boengai/csr-dev-tools/issues) with:

- A clear description of the feature
- Use case and benefits
- Any relevant examples or mockups

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## Credits

- **Background Remover** uses [MODNet](https://github.com/ZHKKKe/MODNet), "Trimap-Free Portrait Matting in Real Time" by Zhanghan Ke and others, through its ONNX export [Xenova/modnet](https://huggingface.co/Xenova/modnet) (the fp32 `onnx/model.onnx`, unchanged). Both are published under the [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0). The licence text, with the model's revision and sha256, is in [`crates/tools/background-remover/assets/LICENSES/modnet.LICENSE.txt`](crates/tools/background-remover/assets/LICENSES/modnet.LICENSE.txt), and the site serves it at `/licenses/modnet.LICENSE.txt`.

---

<div align="center">

**Made with love for the developer community**

[Star this repo](https://github.com/boengai/csr-dev-tools) if you find it useful!

</div>
