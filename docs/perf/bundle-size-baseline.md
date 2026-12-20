# Bundle size baseline

Where the bytes of `app_bg.wasm` and the Typst worker are, and what the host sends ([#1182](https://github.com/boengai/csr-dev-tools/issues/1182), [#1183](https://github.com/boengai/csr-dev-tools/issues/1183), tracked in [#1186](https://github.com/boengai/csr-dev-tools/issues/1186)). Nothing was changed. Measured on 2026-12-21 (the host's clock read 2026-12-20 UTC):

| What | Commit |
|------|--------|
| Main and the Typst worker | `f7051514`, `main` |
| The host, csr-dev-tools.pages.dev | `76f919da`, older than `main`. The page does not name its commit: this is the head of the last successful "Deploy Production" run, 2026-12-18 |

Sizes are in bytes. **br** is brotli quality 11, window 22, computed locally. A **br cost** is what br drops by when that part's bytes are cut out of the module and the rest is compressed again. It estimates what removing the part would save, not what a real change will save, and costs do not add up, because the parts share matches.

## Main: `app_bg.wasm`

726,887 raw, 232,779 br.

| Section | Raw |
|---------|----:|
| Code | 538,534 |
| Data | 141,873 |
| Element (the function table) | 26,362 |
| Import | 10,466 |
| Export, function, type and the rest | 9,652 |

The names come from a build with `--debug-symbols true`. Its code and data sections have the same sizes as the stripped build's (538,534 and 141,873), and the code section is the same byte for byte, so keeping names did not change what `wasm-opt` did. The data differs in the build paths written into it and in the order of the records that hold them. Outside the name section the two files differ only in the import section (33,790 with names, 10,466 without).

### Code, by crate

A function counts for the first crate in its name that is not `core`, `alloc`, `std` or `subsecond`, so a generic instance counts for the type it was made for, and a component's body (which `subsecond` wraps) for the component's crate.

| Crate | Raw | Share of code | br cost |
|-------|----:|--------------:|--------:|
| `dioxus_core` | 116,000 | 21.5% | 37,290 |
| `core`, `alloc`, `std`, `hashbrown`, `dlmalloc`, `compiler_builtins` | 88,721 | 16.5% | 27,390 |
| `app` | 57,028 | 10.6% | 14,850 |
| `dioxus_web` | 42,561 | 7.9% | 13,597 |
| `ui` | 37,215 | 6.9% | 10,507 |
| `dioxus_signals`, `dioxus_hooks`, `generational_box` | 27,323 | 5.1% | 6,738 |
| `serde_json` | 22,057 | 4.1% | 8,095 |
| `wasm_bindgen`, `web_sys`, `js_sys`, `serde_wasm_bindgen` | 19,767 | 3.7% | 5,561 |
| `dioxus_router`, `dioxus_history` | 19,709 | 3.7% | 6,113 |
| `rustc_demangle` | 18,728 | 3.5% | (in the backtrace row below) |
| `tracing*`, `sharded_slab` | 15,478 | 2.9% | 6,017 |
| `keyboard_types` | 10,543 | 2.0% | 2,402 |
| `platform`, `persist`, `registry`, `bundle_home_widgets` | 9,828 | 1.8% | 2,924 |
| `anyhow` | 8,177 | 1.5% | 2,911 |
| Everything else | 45,393 | 8.4% | |

All code costs 171,173 br and all data 47,732.

### Suspects and other clusters

| Part | Raw | br cost | Note |
|------|----:|--------:|------|
| Registry strings (from `crates/registry/src/generated.rs`) | 23,024 | 6,106 | Of them, the SEO descriptions that differ from the card's description: 9,793 raw, 2,072 br. SEO titles: 2,805, 445 |
| `to_lowercase` Unicode tables | 0 | 0 | No `to_lowercase` or `to_uppercase` in main |
| `Debug` implementations (`core::fmt::Debug>::fmt`) | 11,011 | 3,074 | Spread over 131 functions |
| Float formatting and parsing (`flt2dec`, `serde_json`'s `lexical`) | 21,033 | 8,174 | In use: numbers are shown and JSON is read |
| Panic location paths and `Location` structs | 29,323 | 5,069 | The absolute prefixes (`~/.cargo/registry/src/…`, `/rustc/<hash>/`) alone: 11,367 raw, only 263 br |
| Backtrace printer (`rustc_demangle` and `std`'s backtrace code) | 21,269 | 7,159 | With `anyhow`'s `Debug`: 26,936 raw, 9,385 br |
| Log subscriber (`tracing_subscriber`, `tracing_wasm`, `sharded_slab`, `dioxus_logger`) | 12,795 | 4,960 | Dioxus's `logger` feature |
| Function table (element section) | 26,358 | 8,604 | Indirect calls and wasm-split |
| `tool_view`, the match over every Tool | 12,461 | 1,963 | |
| Tailwind class strings | 2,744 | 950 | Lower bound: whole literals of 12 characters or more only |

- **The backtrace printer is there for `anyhow`.** `dioxus-core` carries errors as `anyhow::Error`, and `anyhow`'s `Debug` formatting prints a `std::backtrace::Backtrace`. In the call graph, that formatting is the caller of the demangler and of the frame printer. `wasm32-unknown-unknown` captures no backtrace, so the printer never has one to print.
- **The log subscriber prints what `warn!` says.** `app` and `ui` log through `dioxus::logger::tracing`.
- **`dx`'s asset records are in the module,** with the build machine's absolute source paths: 4,026 raw, 475 br.
- **A second `wasm-opt -Oz` pass** over the built module makes it 11,735 raw smaller and br 454 **larger**.

### The 20 largest functions and data segments

From `twiggy top`, with hashes and the `subsecond` wrappers cut.

| Raw | Item |
|----:|------|
| 21,583 | Data: the registry's strings |
| 17,917 | `elem[0]`, the function table |
| 12,462 | `app::ported_tools::tool_view` |
| 10,440 | `keyboard_types::Key::from_str` |
| 8,440 | `elem[1]` |
| 6,364 | `dioxus_core` `VNode::diff_node` |
| 6,002 | `app::frame::Frame` |
| 5,917 | `app::home::Home` |
| 5,668 | `anyhow::error::ErrorImpl::debug` |
| 5,638 | Data: Dioxus's runtime error messages and locations |
| 5,458 | Data: `serde_json` `lexical` tables |
| 5,230 | `dioxus_web` `KeyboardEvent` `code` |
| 4,853 | `dioxus_web::launch::launch_virtual_dom` |
| 4,819 | `dlmalloc` `malloc` |
| 4,473 | `app::main` |
| 4,353 | Data: `js-sys` paths and key names |
| 4,275 | `dioxus_core` `VirtualDom::run_and_diff_scope` |
| 3,885 | `ui` toast `Region` |
| 3,570 | `dioxus_core` `VNode::create` |
| 3,473 | `app::App` |

`twiggy dominators` adds little here: almost every function is reached through the function table, so `table[0]` dominates.

## The Typst worker: `typst_bg.wasm`

22,768,898 raw, 7,068,192 br. Code 10,954,595, data 11,727,018. Names come from the `wasm-bindgen` output of the same cargo build, run through `wasm-opt -Oz -g`: its code and data sections have the shipped module's sizes.

### Code

| Group | Raw | br cost |
|-------|----:|--------:|
| `typst_library` | 1,980,092 | 482,968 |
| Image and SVG input (`hayro*`, `usvg`, `resvg`, `tiny_skia*`, `zune_jpeg`, `image*`, `png`, `gif`, `qcms`, `moxcms`, `roxmltree`, `krilla_svg`) | 2,029,074 | 551,133 |
| Fonts and PDF writing (`skrifa`, `read_fonts`, `write_fonts`, `ttf_parser`, `rustybuzz`, `krilla`, `subsetter`, `pdf_writer`) | 1,638,879 | 411,908 |
| Bibliography (`hayagriva`, `citationberg`, `biblatex`, `ciborium`, `quick_xml`) | 1,056,478 | 207,684 |
| Plugin runtime (`wasmi*`, `wasmparser`) | 812,575 | 152,204 |
| Other Typst crates (`layout`, `pdf`, `syntax`, `eval`, `utils`, `html` and the rest) | 783,560 | 265,711 |
| Highlighting (`syntect`, `two_face`, `yaml_rust`, `plist`, `fancy_regex`, `regex*`, `aho_corasick`) | 669,733 | 199,874 |
| `core`, `alloc`, `std` and containers | 545,991 | 125,290 |
| Data loading (`toml*`, `serde_yaml`, `unsafe_libyaml`, `csv`, `serde_json`) | 347,775 | 96,204 |
| `typst_svg` | 45,104 | 17,444 |
| Everything else | 1,045,326 | 301,057 |
| All code | 10,954,587 | 2,832,766 |

The largest single crates: `typst_library` 2.0 MB, `skrifa` 457 kB, `wasmi` 398 kB, `read_fonts` 397 kB, `typst_layout` 339 kB, `quick_xml` 314 kB, `wasmparser` 282 kB, `hayro_interpret` 273 kB.

### Data

Each file a dependency embeds was looked for in the module's memory image.

| Embedded | Raw | br cost |
|----------|----:|--------:|
| The 6 fonts (`crates/logic/pdf/src/fonts.rs`) | 2,830,100 | 1,146,068 |
| `hayagriva`'s citation styles and locales | 2,651,189 | 135,086 |
| `hypher`'s hyphenation tables, all languages | 1,162,979 | 782,898 |
| of them, every language but English | 1,136,032 | 763,732 |
| `two-face`'s syntax set | 919,580 | 795,479 |
| `typst-assets`: ICU data | 382,174 | 692 |
| `typst-assets`: PDF standard fonts and profiles | 273,118 | 215,686 |
| `lipsum`'s text | 49,068 | 19,774 |
| Not matched to a file (strings, tables, vtables) | 3,356,117 | 777,820 |
| All data segments | 11,624,325 | 4,171,791 |

### What the Tools can use

HTML to PDF and Markdown to PDF both hand the worker Markdown (HTML is turned into Markdown first). `crates/logic/pdf/src/markdown.rs` escapes all text, drops raw HTML, images and math, and writes only headings, lists, quotes, tables, links, rules and `#raw` blocks, under the fixed preamble in `preamble.rs`. So:

- **`typst-svg` cannot be dropped.** It draws the preview's pages (`compile.rs`). It costs only 17 kB br.
- **Highlighting cannot be dropped** without a visible loss: a fenced block's language goes into `#raw(…, lang:)`, and `typst-library` colours it with `syntect` and `two-face`'s syntax set. The set could be **narrowed** to fewer languages, and the dropped ones would then print uncoloured.
- **Only English hyphenation is reachable.** The preamble sets no `lang`, a document cannot set one, and Typst's default is `en`.
- **Bibliography, plugins, `#lorem` and image input cannot be reached** by any document these Tools write. They are in the module because `typst-library` registers its whole standard library.

## What the host sends

`curl`, without `--compressed`, so bytes are counted as sent. The User-Agent was `bundle-measure/1.0`. Each decoded body matched the identity download. **Model** is `e2e/perf/pages-server.ts`'s setting, brotli quality 4, window 18.

| File | Raw | Sent to `br, gzip` | Sent to `gzip` | br | Model |
|------|----:|-------------------:|---------------:|---:|------:|
| HTML of `/` | 8,345 | 2,869 (br) | 2,899 | 2,329 | 2,826 |
| HTML of `/tools/json-formatter/` | 7,875 | 2,879 (br) | 2,915 | 2,343 | 2,837 |
| `app_bg.wasm` | 724,070 | 280,292 (br) | 293,284 | 231,946 | 279,393 |
| `app.js` | 81,317 | 15,971 (br) | 16,071 | 13,648 | 16,007 |
| Stylesheet | 113,441 | 16,841 (br) | 16,619 | 13,622 | 16,742 |
| JSON Formatter's module | 209,213 | 86,907 (br) | 88,026 | 73,603 | 86,724 |
| `typst_bg.wasm` | 22,768,004 | 9,541,391 (br) | 9,866,657 | 7,066,608 | 9,650,514 |
| `modnet-*.onnx` | 25,888,640 | 25,888,640 (none) | none | 23,655,501 | 23,902,115 |

- **Pages compresses at about brotli 4.** The model is within 1.5% of every compressed file, so the harness's timings stand.
- **The first load of `/`** (HTML, main, `app.js`, stylesheet; not the modules fetched later) is 315,973 on the wire against 261,545 at br: **54 kB, 21% more**. CI's byte ceilings are br sizes, so they are below what a visitor downloads.
- **The Typst worker** is 2.47 MB (35%) more than br.
- **The ONNX model is sent uncompressed.** The model compresses it, so it is 2 MB (8%) short there. No budgeted page loads the file.
- `gzip` alone costs little more than what Pages sends as `br`, and for the stylesheet a little less.

## Levers

Ranked by br saved against risk. Savings are the br costs above, so each is an estimate until a build shows it. Nothing here is implemented.

| # | Cut | Saves (br) | Risk and price |
|---|-----|-----------:|----------------|
| 1 | Build `hypher` with English alone: its default features turn on every language, so this takes a patched copy under `wasm/vendor/` | Typst: about 764 kB (11%) | Low. Nothing a Tool can write uses another language. One more vendored crate to keep |
| 2 | Serve files compressed at brotli 11 (a host change, not yet designed) | First load: about 54 kB (17%). Typst: about 2.5 MB | A host decision: Pages chose the level here, and a way around it was not checked |
| 3 | Narrow `two-face`'s syntax set | Typst: up to about 795 kB, less the languages kept | Medium. Code in a dropped language loses its colours. A patched crate. The maintainer picks the languages |
| 4 | Stub what a document cannot reach in `typst-library` | Typst: bibliography about 340 kB, plugins about 152 kB, PDF standard fonts about 216 kB, image and SVG input up to 551 kB (some is used by PDF and SVG output) | High. A patched `typst-library` to carry across upgrades. Needs a spike first |
| 5 | Keep `anyhow` from printing backtraces on wasm (a patched copy) | Main: about 7 kB | Medium. One more vendored crate, for a small cut |
| 6 | Replace Dioxus's log subscriber with a small console one | Main: up to 5 kB, less the replacement | Low to medium. `warn!` must still reach the console |
| 7 | Leave SEO descriptions out of main | Main: about 2 kB | A client-side visit would no longer update the description. Not worth it now |

Not worth doing: a second `wasm-opt` pass (br grows), remapping build paths (263 B), dropping `typst-svg` (the preview needs it).

## How it was measured

Rust 1.100.0, dioxus-cli 0.7.10, `wasm-bindgen` 0.2.117, `wasm-opt` 129, twiggy 0.8.0, Node's `zlib`.

```bash
pnpm install --frozen-lockfile && pnpm run build:assets && pnpm run build:workers
pnpm build                                   # the stripped build, dist/
(cd crates/app && dx build --release --platform web --package app --wasm-split --debug-symbols true)

wasm-bindgen --target web --no-typescript --out-dir <dir> --out-name typst \
  target/wasm32-unknown-unknown/wasm-release/worker_typst.wasm
wasm-opt -Oz -g <dir>/typst_bg.wasm -o typst-names.wasm

twiggy top -n 60 <names-kept app_bg.wasm>    # and typst-names.wasm
twiggy dominators <names-kept app_bg.wasm>

curl -s -o body -D headers -w '%{size_download}' -H 'Accept-Encoding: br, gzip' <url>
```

The roll-ups, the data search and the br costs came from short scripts over the wasm sections (function sizes and names from the code and `name` sections, demangled with `c++filt`). They are not in the tree.
