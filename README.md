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

- [What it is](#what-it-is)
- [Run it locally](#run-it-locally)
- [Build it](#build-it)
- [Test it](#test-it)
- [How the repository is laid out](#how-the-repository-is-laid-out)
- [Documentation](#documentation)
- [The tools](#the-tools)
- [Tech stack](#tech-stack)
- [Privacy & security](#privacy--security)
- [Contributing](#contributing)
- [License](#license)
- [Credits](#credits)

## What it is

CSR Developer Tools is a collection of **84 tools** in **12 categories** that run in your browser: formatters, converters, encoders, generators, image and PDF tools and more. There is no application server. Your input is processed on your device and the site is a folder of static files.

**Live site: <https://csr-dev-tools.pages.dev>**

The site is a Rust application built with [Dioxus](https://dioxuslabs.com/) and compiled to WebAssembly. Each tool is its own WebAssembly module, loaded when you open it. It replaced an earlier React app, which was removed after the cutover ([ADR-0041](docs/adr/0041-retire-the-react-app.md); the tag `react-final` holds its last tree).

## Run it locally

You need:

- **Rust** at the version `rust-toolchain.toml` pins (1.100.0, with the `wasm32-unknown-unknown` target, `clippy` and `rustfmt`): `rustup toolchain install` in the repository reads it
- **[dx](https://dioxuslabs.com/)**, the Dioxus CLI, at exactly **0.7.10** (`cargo install dioxus-cli --version 0.7.10 --locked`)
- **wasm-bindgen CLI** at the version of the `wasm-bindgen` crate in `Cargo.lock`; `crates/gates/scripts/wasm-bindgen-cli.sh version Cargo.lock` prints it
- **binaryen** release `version_129`, with `wasm-opt` on your `PATH`: the worker build refuses another release, because it would write other bytes (`crates/gates/scripts/install-binaryen.sh` names it)
- **Node.js** >= 24.5.0 and **pnpm** 10.11.0
- **jq**, which `crates/gates/scripts/build-assets.sh` uses to read `package.json`

Then:

```bash
git clone https://github.com/boengai/csr-dev-tools.git
cd csr-dev-tools
pnpm install
pnpm dioxus:serve
```

`pnpm dioxus:serve` builds the files the app loads at run time (the JavaScript bridges and the workers), then runs `dx serve --platform web --package app` in `crates/app`. `dx` prints the address it serves on; open `/tools/<key>` for a tool. The dev server does not stamp the pages' heads and does not apply the Content Security Policy.

`dx serve` compiles the app crate, which depends on all 84 tool crates, so the first build is slow and heavy. Do not run it on a small or shared machine beside another build. [docs/development-guide.md](docs/development-guide.md) has the details.

## Build it

```bash
pnpm dioxus:build   # writes dist-dioxus
```

`pnpm dioxus:build` runs `crates/gates/scripts/build-dioxus.sh . dist-dioxus`: the bridges and workers, then `dx build --release --platform web --package app --wasm-split --debug-symbols false`, then the stamper that writes each tool's page head and the `_headers` file. It is a fat-LTO release build, about 60 to 90 minutes with a cold cache on CI.

Serve `dist-dioxus` from a static host that applies its `_headers` file (Cloudflare Pages does): the Content Security Policy and the cache rule for `/assets/*` live there, not in the pages. To look at a build by hand under the production policy:

```bash
node crates/gates/scripts/serve-dioxus.mjs dist-dioxus 4174 docs/quality/post-migration-csp.txt
```

Production is deployed by hand. The `Deploy to Cloudflare Pages Production` workflow (`.github/workflows/deploy-production.yml`) is started with `workflow_dispatch` on `main` by the maintainer and uploads `dist-dioxus`. The checks behind it are in [docs/quality/gates.md](docs/quality/gates.md).

## Test it

| Command | What it runs |
|---------|--------------|
| `cargo test -p logic-<name>` | One logic crate's native tests, for example `-p logic-hash`. These need no browser and no build step |
| `cargo test -p tool-<key>` | One tool crate's tests, for example `-p tool-hash-generator` |
| `cargo clippy -p <package> --all-targets -- -D warnings` | Lint one crate; CI also lints with `--target wasm32-unknown-unknown` |
| `cargo fmt -p <package>` | Format one crate (`dx fmt` formats `rsx!`) |
| `pnpm lint`, `pnpm format:check`, `pnpm typecheck`, `pnpm test` | The TypeScript checks the `ci` job runs: oxlint, oxfmt, `tsc` over `scripts/dioxus` and the Playwright specs, and the Vitest specs |
| `pnpm dioxus:build`, then `pnpm exec playwright install chromium webkit`, then `pnpm test:e2e` | The browser journeys against `dist-dioxus`, under the production CSP, with no retries (`playwright.dioxus.config.ts`) |

Pass `-p` to every `cargo` command: the workspace has no `default-members`. Cargo does not compile `platform`, and so `ui`, the tool crates and `app`, until `pnpm dioxus:assets` and `pnpm dioxus:workers` have run once, because `platform` names files those scripts build. The full checks a pull request passes (the `dioxus`, `ci`, `pr-body` and `tool-freeze` checks) are described in [docs/quality/gates.md](docs/quality/gates.md).

Other scripts:

| Command | Description |
|---------|-------------|
| `pnpm dioxus:assets` | Build the JavaScript bridges and the regex worker |
| `pnpm dioxus:workers` | Build the Rust workers and name each worker folder by a hash of its files |
| `pnpm lint:fix`, `pnpm format` | Fix lint findings; format the TypeScript with oxfmt |
| `pnpm test:e2e:ui`, `pnpm test:e2e:headed` | The Playwright run in UI mode, or with a visible browser |
| `node scripts/dioxus/generate-registry.ts` | Rewrite `crates/registry/src/generated.rs` from `scripts/dioxus/tool-routes.ts` |

## How the repository is laid out

One Cargo workspace at the root, in layers that each depend only on the layers below them (ADR-0035); a test over `cargo metadata` enforces it.

```text
csr-dev-tools/
├── crates/
│   ├── app/         # The Dioxus app: routes, home page, list of ported tools, Dioxus.toml
│   ├── tools/       # One crate per tool, tool-<key> (84): a tool entry and glue only
│   ├── ui/          # Primitives, components, kits and the five layout shells; the stylesheet
│   ├── platform/    # The one crate that touches browser APIs (events, storage, files, crypto, workers)
│   ├── bridges/     # Rust facades over JavaScript engines; js/ holds their sources and build
│   ├── persist/     # Saved-input shapes, read and written as JSON
│   ├── registry/    # Tool metadata and storage keys (generated.rs is generated, do not edit)
│   ├── logic/       # Pure Rust logic, logic-<name> (76), with native tests
│   ├── workers/     # Worker crates: bcrypt, json-schema, typst, bg-removal
│   ├── bundles/     # home-widgets: one module over the home page's default widgets
│   └── gates/       # Tests and scripts that gate pull requests; not shipped
├── scripts/dioxus/  # The tool table, registry generator, worker build, head stamper (TypeScript, run by Node)
├── e2e/             # Playwright specs: journeys, layout contract, axe, CSP, perf harness
├── docs/            # ADRs, UX layouts, gates, performance budgets
├── public/          # Static files the build serves (icons, manifest, robots.txt, font notices)
├── wasm/vendor/     # Patched third-party crates (the root Cargo.toml's [patch])
└── Cargo.toml, rust-toolchain.toml, package.json, ...
```

## Documentation

Start at [docs/index.md](docs/index.md). The pages most readers want:

- [Development guide](docs/development-guide.md): setup, every command and which are heavy, testing, adding or changing a tool
- [Architecture](docs/architecture.md): the crate layers, the registry, bridges and workers, the build and the deploy
- [Source tree analysis](docs/source-tree-analysis.md) and [component inventory](docs/component-inventory.md)
- [Anti-slop gates](docs/quality/gates.md): the required checks, the pull request kinds, byte ceilings, the CSP
- [UX layouts](docs/ux/README.md): one page per layout shell
- [Performance](docs/perf/README.md) and [budgets](docs/perf/budgets.md)
- [Architecture decision records](docs/adr/): one file per decision, kept as history; start with [ADR-0031](docs/adr/0031-migrate-to-dioxus.md), [ADR-0035](docs/adr/0035-dioxus-workspace-and-crate-layers.md) and [ADR-0041](docs/adr/0041-retire-the-react-app.md)
- [CONTRIBUTING.md](CONTRIBUTING.md) and [CONTEXT.md](CONTEXT.md): how to contribute, and the shared vocabulary of the codebase

## The tools

The tools are grouped in 12 categories, and the app adds navigation around them.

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

## Tech stack

- **[Rust](https://www.rust-lang.org/) and [Dioxus](https://dioxuslabs.com/) 0.7.10** (pinned exactly), built with `dx` and `--wasm-split`
- **Pure logic in Rust** for hashing, formatting, parsing, diffing, image resampling, QR codes and more: `logic-*` crates with native tests
- **[Tailwind CSS v4](https://tailwindcss.com/)**: the standalone binary builds the committed stylesheet `crates/ui/assets/stylesheet.css`
- **Own primitives and shells**: dialog, menu, combobox, sortable grid and the rest are written in `crates/ui` (ADR-0034); each tool is built from one of five layout shells (`transformer`, `codec`, `comparator`, `generator`, `file-processor`) or opts out with an ADR
- **JavaScript engines behind bridges** (`crates/bridges`, sources in `crates/bridges/js`): [CodeMirror](https://codemirror.net/), [Monaco](https://microsoft.github.io/monaco-editor/), [Mermaid](https://mermaid.js.org/), [DOMPurify](https://github.com/cure53/DOMPurify), [jsonpath-plus](https://github.com/JSONPath-Plus/JSONPath), [pdf-lib](https://pdf-lib.js.org/) and [PDF.js](https://mozilla.github.io/pdf.js/)
- **Workers**: Rust workers `worker-bcrypt`, `worker-json-schema`, `worker-typst` (Typst compiles HTML and Markdown to PDF) and `worker-bg-removal` (MODNet on [tract](https://github.com/sonos/tract), see [Credits](#credits)); the Regex Tester runs in a JavaScript worker
- **Saved inputs** live in your browser's `localStorage`, in the shapes the earlier React site wrote, so a returning visitor keeps their data (ADR-0032)
- **Checks**: Clippy (pedantic, at deny), rustfmt, cargo-deny, cargo-shear, cargo-mutants, jscpd, oxlint and oxfmt for the TypeScript, and [Playwright](https://playwright.dev/) journeys under the production CSP, run by [GitHub Actions](https://github.com/features/actions) on every pull request

## Privacy & Security

- **No accounts**: there is nothing to sign in to
- **Client-side processing**: tools compute in your browser, and the site's Content Security Policy (`docs/quality/post-migration-csp.txt`) has `connect-src 'self'`, so a tool cannot send your input to a third-party host; images may load from any HTTPS address, which is how Markdown Preview shows an image URL
- **On-device AI**: background removal runs in a WebAssembly worker, with the model served from this site's own origin
- **Saved inputs stay on your device**: they are kept in your browser's local storage under the site's origin

## Contributing

Contributions are welcome. See **[CONTRIBUTING.md](CONTRIBUTING.md)** for the contributor guide and [docs/quality/gates.md](docs/quality/gates.md) for the checks a pull request passes and the pull request kinds. Pull requests target `main`; `develop` is frozen. Adding a new tool is frozen too: it needs the maintainer's decision first.

To report a bug or ask for a tool, [open an issue](https://github.com/boengai/csr-dev-tools/issues) with a clear description, the steps to reproduce it (or the use case), what you expected, your browser and OS, and a screenshot if it helps.

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## Credits

- **Background Remover** uses [MODNet](https://github.com/ZHKKKe/MODNet), "Trimap-Free Portrait Matting in Real Time" by Zhanghan Ke and others, through its ONNX export [Xenova/modnet](https://huggingface.co/Xenova/modnet) (the fp32 `onnx/model.onnx`, unchanged). Both are published under the [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0). The licence text, with the model's revision and sha256, is in [`crates/tools/background-remover/assets/LICENSES/modnet.LICENSE.txt`](crates/tools/background-remover/assets/LICENSES/modnet.LICENSE.txt), and the site serves it at `/licenses/modnet.LICENSE.txt`.

---

<div align="center">

**Made with love for the developer community**

[Star this repo](https://github.com/boengai/csr-dev-tools) if you find it useful!

</div>
