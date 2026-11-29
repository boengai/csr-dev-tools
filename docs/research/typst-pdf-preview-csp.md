# Typst PDF preview under the post-migration CSP

Research for [issue 76](https://github.com/boengai/csr-dev-tools/issues/76). Date: 2026-11-29.

## Question

html-to-pdf and markdown-to-pdf show a Typst SVG preview (`PdfSvgPreview`). Does that SVG carry `<style>` elements, inline `style` attributes, or anything else that the post-migration CSP would block? That includes `@font-face`, `data:` fonts or images, `<script>`, event handlers, and `xlink:href` to outside resources. If it does, what fix keeps the CSP exactly as it is?

The CSP tested is `docs/quality/post-migration-csp.txt` on `origin/develop`.

## Short answer

- **Styles: no.** The preview's SVG has no `<style>` element, no `style` attribute, no `@font-face`, no `<image>`, no `data:` font or image, no `<script>`, no `<foreignObject>` and no `on*` attribute.
  - Every glyph is an outline `<path>` in `<defs>`, drawn with `<use>`.
  - Colour and stroke are presentation attributes (`fill=`, `stroke=`, …).
  - So it does not need `'unsafe-inline'` in `style-src` at all. It passes even with `'unsafe-inline'` removed.
  - ADR-0034 §11's "the Typst preview, if its SVG carries a `<style>`" entry can be struck. Only the markup pane is left.
- **Links: one real violation.** A Markdown or HTML link becomes an SVG `<a href="…">` with the user's URL copied verbatim, so `[x](javascript:alert(1))` produces `<a href="javascript:alert(1)">`.
  - Clicking it is blocked by `script-src-elem` (no `'unsafe-inline'`), and that block is a `securitypolicyviolation` event.
  - The CSP fixture fails any test that sees one. It is not a live XSS: `main`'s shipped CSP (`public/_headers:43`) also has no `'unsafe-inline'` in `script-src`.
- **Fix, with the CSP unchanged:** keep rendering the SVG inline. Filter link schemes before Typst sees them: emit `#link` only for allow-listed schemes (`http`, `https`, `mailto`), and render any other link as plain text.
  - Do not switch to `<img src=blob:>`. Typst's SVG is not always well-formed XML, because attribute values are not `&`/`<`-escaped. In Chrome, an `<img>` of such a page fails to load.

## Findings

Each item is tagged **[read]** (from source or spec text) or **[verified]** (run here).

### 1. How the SVG reaches the DOM

- **[read]** `src/components/common/pdf/PdfSvgPreview.tsx:19-23` writes each page string into a `<div>` with `dangerouslySetInnerHTML`, which is `innerHTML`.
  - The SVG becomes live elements in the app's own document, so the page CSP applies to every attribute and element in it.
  - The HTML parser parses it, not the XML parser, so it tolerates ill-formed XML.
- **[read]** The strings come from `wasm/crates/pdf/src/compile.rs:86-90`. That is `typst_svg::svg` per page; it is not `svg_html_frame` or `svg_merged`.
- **[read]** The crate pins `typst-svg = "0.14.2"` (`wasm/crates/pdf/Cargo.toml`). `wasm/Cargo.lock:2988-2991` resolves it to 0.14.2, and `wasm/Cargo.lock:3451-3452` resolves its XML writer, `xmlwriter`, to 0.1.0.
- **[read]** The html-to-pdf path is `src/wasm/pdf.ts:34-43`: `htmlToMarkdown` runs, then the same `compileMarkdownToPdf`, so both tools emit the same kind of SVG.

### 2. What `typst-svg` 0.14.2 emits

The source is from the crates.io tarball, `typst-svg-0.14.2/src/`.

- **[read] `style` attributes: only two sites.**
  - **`lib.rs:70-77`:** `style="overflow: visible; width: …em; …"` on the root `<svg>`, only in `svg_html_frame`. The pdf crate does not call it.
  - **`image.rs:32-35`:** `style="image-rendering: …"` on an `<image>`, only when the document places an image with explicit `scaling`.
  - Nothing in the crate writes `<style>`, `@font-face`, `<script>`, `<foreignObject>`, `<text>` or an `on*` attribute.
  - Elements: `svg`, `g`, `path`, `use`, `symbol`, `defs`, `clipPath`, `image`, `a`, `rect`, `linearGradient`, `radialGradient`, `pattern`, `stop`.
- **[read] Glyphs.** `text.rs:45-62` tries four renderers in turn: COLR, SVG-in-font, bitmap, outline.
  - The first three emit `<image xlink:href="data:image/…;base64,…">` (`text.rs:259-268`).
  - The outline renderer emits a `<path d=…>` in `<defs id="glyph">` and a `<use xlink:href="#g…">` per glyph (`text.rs:181-219`, `240-258`).
- **[read] Images.** `image.rs:17-37` emits `<image xlink:href="data:image/{png,jpeg,gif,webp,svg+xml};base64,…">` (`image.rs:53-90`).
- **[read] Links.** `lib.rs:333-369` turns `Destination::Url` into `<a href=URL xlink:href=URL>` with a transparent `<rect>` (`lib.rs:353-356`).
- **[read] Escaping.** `xmlwriter` 0.1.0's `escape_attribute_value` (`xmlwriter-0.1.0/src/lib.rs:394-407`) escapes only the quote character.
  - `&` and `<` pass through raw.
  - So an attribute can't be broken out of, but the output is not well-formed XML when a URL holds `&` or `<`.

### 3. Which of those are reachable from this crate

These invariants are what make the conclusion hold. If one changes, re-check it.

- **[read] No images.**
  - `md_to_typst` drops Markdown images and raw HTML (`wasm/crates/pdf/src/markdown.rs:128-131`).
  - `InMemoryWorld::file` always returns `NotFound` (`compile.rs:58-60`).
  - User text can't reach Typst code mode (`markdown.rs:10-18`, `184-225`).
  - So neither `image.rs:34`'s `style=` nor any `data:` image is reachable.
- **[verified] No colour or bitmap glyphs.** The six bundled fonts (`wasm/crates/pdf/src/fonts.rs`) have no `SVG `, `COLR`, `CPAL`, `CBDT`, `CBLC`, `sbix` or `EBDT` table. Checked with a Node script that reads each font's table directory.
  - NewCM10 Regular, Bold and Italic are CFF.
  - JetBrains Mono Regular, Bold and Italic are glyf.
  - So every glyph takes the outline path, with no `data:` URI.
- **[read] Links are reachable.**
  - `markdown.rs:103-107` passes the Markdown `dest_url` verbatim, as a Typst string, into `#link(…)`.
  - On the html-to-pdf path, `wasm/crates/markdown/src/html_to_md.rs:81-88` copies `<a href>` verbatim into the Markdown. The `javascript:`/`data:` neutering in `markdown/src/emit.rs:186-190` is on the Markdown-to-HTML path, not this one.

### 4. Empirical output

- **[verified]** A scratch binary built the repo's `pdf` crate natively (release, against the repo's `Cargo.lock`, so `typst-svg` 0.14.2). It called `pdf::compile_markdown` on a kitchen-sink Markdown file, which produced four pages.
  - The file had every heading level, bold, italic, code, strikethrough, links (`https`, `javascript:`, `data:text/html,<script>…`), Greek, Cyrillic, CJK and emoji text, an image, a raw `<div style onclick><script>`, a blockquote, a rule, nested lists, task lists, a GFM table, fenced `rust` and `js` code with highlighting, indented code, a hard break, and about 60 filler paragraphs.
- **[verified]** In the DOM after `innerHTML`, across all four pages, these counts were all zero: `script`, `style`, `[style]`, `foreignObject`, `image`, and `on*` attribute names. No `data:` URI appeared except inside the user's `data:` link `href`.
  - Only these attributes appear: `class`, `d`, `fill`, `fill-rule`, `height`, `href`, `id`, `overflow`, `stroke`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-width`, `transform`, `viewBox`, `width`, `x`, `xlink:href`, `xmlns`, `xmlns:xlink`, `y`.
- **[verified]** Links come out as `<a href="javascript:alert(1)" xlink:href="javascript:alert(1)">`, `<a href="data:text/html,<script>alert(1)</script>" …>` (raw `<` inside the attribute) and `<a href="https://example.com/?a=1&b=2" …>` (raw `&`).

### 5. CSP behaviour

**[verified]** These ran in Chrome 158 through the Chrome DevTools MCP. A local Node server sent the CSP as a response header: the post-migration CSP verbatim, plus a "strict" control with `'unsafe-inline'` removed from `style-src`.

| Case | Post-migration CSP | Strict control (`style-src 'self'`) |
|---|---|---|
| Four Typst pages through `innerHTML` | 0 violations | 0 violations |
| Control SVG with `<style>` plus `style=`, through `innerHTML` | 0 violations | 2 violations: `style-src-elem`, `style-src-attr` |
| Click on the Typst `<a href="javascript:…">` | 1 violation: `script-src-elem`, blocked "inline" | (not run) |
| Control SVG with `<style>` or `style=`, as `<img src=blob:>` | (not run) | loads, styles apply (red and blue pixels), 0 violations |
| Typst page with an `https` link only, as `<img src=blob:>` | loads | loads |
| Typst page with a link holding `&` or `<`, as `<img src=blob:>` | **fails to load** (`onerror`) | (not run) |

The control rows prove the probe detects style violations. Without them, "0 violations" would mean nothing.

**[read] Spec basis (W3C CSP Level 3, https://www.w3.org/TR/CSP3/):**

- `<style>` is governed by `style-src-elem`, which "governs the behaviour of styles except for styles defined in inline attributes" (§6.1.14, `#directive-style-src-elem`).
- `style` attributes are governed by `style-src-attr` (§6.1.15, `#directive-style-src-attr`).
- Both fall back to `style-src`, then `default-src` (§6.8.3, `#directive-fallback-list`). So the CSP's single `style-src 'self' 'unsafe-inline'` covers both.
- The inline-check types map as follows (§6.8.2, "Get the effective directive for inline checks"):
  - "style" maps to `style-src-elem`;
  - "style attribute" maps to `style-src-attr`;
  - "navigation", which is a `javascript:` URL (§4.2.4, `#should-block-navigation-request`, step 4), maps to `script-src-elem`.
  - That `script-src-elem` falls back to `script-src`, which has no `'unsafe-inline'`, which is why the click is blocked.
- `'unsafe-inline'` is ignored when the same directive also has a nonce or hash source (§6.7.3.2, `#allow-all-inline`, step 2.1).
  - The build's early-fetch hash goes into `script-src`, not `style-src` (`docs/perf/wasm-early-fetch.md` on develop, lines 11 and 71).
  - So `style-src`'s `'unsafe-inline'` stays effective.
- An SVG loaded through `<img>` is processed in secure animated or secure static mode: no script and no outside references (SVG Integration §3.4 and §3.6, https://svgwg.org/specs/integration/#secure-static-mode).
  - The image request is checked against `img-src` (CSP3 §6.1.6, `#directive-img-src`), which allows `blob:` and `data:` here.
  - CSP3 §7.8 (`#security-inherit-csp`) covers inheritance for local-scheme *documents* (frames, windows). The spec text did not settle whether an image document's internal `<style>` is checked against the embedding page's policy.
  - The Chrome control above shows it is not checked, in Chrome.

## Recommendation

1. **Keep the inline `innerHTML`/Dioxus equivalent.** Record that the Typst preview needs no `style-src 'unsafe-inline'`.
   - In ADR-0034 §11, take the Typst preview out of "What still needs `'unsafe-inline'`".
   - That keeps §11 consistent whichever way the content is classed.
   - Typst output is generated by our own pinned Rust from escaped user text. It is closer to "our own code" than to the markup pane's arbitrary user SVG, and it happens to satisfy even the stricter rule.
2. **Filter link schemes in `md_to_typst`,** at `markdown.rs:103` and its `End(Link)`.
   - Emit `#link(…)[…]` only when the URL's scheme is `http`, `https` or `mailto` (case-insensitive, after trimming). Relative and fragment URLs can't go anywhere useful in a PDF, so plain text for them is fine too.
   - Otherwise emit the link text alone.
   - This removes the only CSP violation and also cleans up the downloaded PDF, which carries the same URI action.
   - It covers html-to-pdf as well, since that path goes through `md_to_typst`.
   - Add a unit test for `javascript:` and `data:` and a journey assertion. ADR-0033 §6's zero-violation journey is the gate.
3. **Optional hardening, also with the CSP unchanged:** add a post-filter on the SVG string that asserts or strips `<style`, `style=`, `<script`, `<foreignObject` and `on*=`. Put it in the worker, or as a test over the kitchen-sink fixture, so a future Typst bump or a new feature (images, emoji fonts) can't add them silently.
4. **A separate UX issue, not CSP:** an `https` link in the preview has no `target`, so clicking it navigates the app away. Consider making preview links inert, or setting `target="_blank" rel="noopener"` on the port side.

### Options considered

- **`<img src="blob:…">` per page.** Image-document isolation means scripts never run, and in Chrome styles were not subject to the page CSP. Against it:
  - it breaks on any link URL with `&` or `<`, because `xmlwriter` 0.1.0 leaves them raw and the image fails to load. A fix needs our own escaping pass first.
  - it loses clickable links, since images have no interactivity (SVG Integration §3.6).
  - it adds object-URL lifecycle work.
  - text selection is not lost, because the SVG has no `<text>` today. Sizing works (`naturalWidth` 816 × 1056 for US Letter).
- **Convert styles to presentation attributes.** There are none to convert.
- **Sanitise (for example with DOMPurify) before insertion.** This adds a dependency for content that has nothing to remove except the link scheme, which is cheaper to fix at the source.
- **Change the CSP.** This is out of scope, and not needed.

## Open questions

- **Only Chrome was tested.** WebKit and Firefox were not tested here.
  - ADR-0034's probe already showed the same `innerHTML` style blocking in WebKit, so the style verdict should carry over.
  - The `<img>`-isolation row is Chrome-only.
- **The build was native, not wasm.** It is the same crate and lockfile, so output should be byte-identical. That was not checked against the `pdf_bg.wasm` worker.
- **The html-to-pdf link path was read, not run.** The `markdown` crate's `html_to_md.rs:81-88` was not executed. It is expected to produce the same `javascript:` link, so the recommended filter in `md_to_typst` covers it either way.
- **These invariants hold today:** no images, no file access, no colour fonts, and the `svg` entry point rather than `svg_html_frame`. If a later version adds images (`image.rs:34` `style=`) or an emoji font (`data:image/svg+xml` glyph `<image>`), re-run this check.
  - `img-src` already allows `data:`, so such glyphs would still pass.
  - An image with explicit `scaling` would need `style-src-attr`, which `'unsafe-inline'` still allows today.
- **Is a fragment-only `#id` link ever emitted?** Only through `Destination::Location` with an introspector, which `typst_svg::svg` does not pass. Not reachable today.

## Reproduction

The scratch files are not committed.

- **Probe crate:** a binary that depends on `wasm/crates/pdf` by path, with `wasm/Cargo.lock` copied in. It writes `page_svg(i)` for stdin Markdown.
- **Probe server:** a Node `http` server that sends the post-migration CSP (comment lines dropped, directives joined) as a header.
  - It inserts each page with `innerHTML` and records `securitypolicyviolation` events.
  - It also loads pages as `<img src=blob:>`.
