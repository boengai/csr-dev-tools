// The DOMPurify bridge (ADR-0033 §2): the markup pane's sanitiser, configured
// as React's. It carries its own copy of DOMPurify, so hooks that another
// library adds to its copy never reach it.
import DOMPurify from 'dompurify'

/** React's `TransformerOutputPane`: HTML and SVG, filter primitives included. */
export const sanitizeMarkup = (markup: string): string =>
  DOMPurify.sanitize(markup, { USE_PROFILES: { html: true, svg: true, svgFilters: true } })

/** React's SVG Viewer, on its own source: SVG only, so HTML tags go. */
export const sanitizeSvg = (source: string): string => DOMPurify.sanitize(source, { USE_PROFILES: { svg: true } })

/** React's `renderMermaid`, over Mermaid's own SVG: SVG and filter primitives, no HTML. */
export const sanitizeDiagram = (svg: string): string =>
  DOMPurify.sanitize(svg, { USE_PROFILES: { svg: true, svgFilters: true } })

// Typst's SVG draws each glyph as a `<use>` of a `<symbol>`, and DOMPurify
// keeps no `<use>` by default. The instance is its own, so the hook that goes
// with it stays out of the passes above.
const typst = DOMPurify(window)

// A `<use>` may point only at a fragment, never at another file. The preview
// writes each page into a shadow root of its own, where a fragment names only
// what is in that page.
typst.addHook('uponSanitizeAttribute', (node, data) => {
  const isReference = data.attrName === 'href' || data.attrName === 'xlink:href'
  if (isReference && node.nodeName.toLowerCase() === 'use' && !data.attrValue.startsWith('#')) {
    data.keepAttr = false
  }
})

/** One page of the Typst worker's SVG, for the PDF preview: SVG with its glyphs and links, and no style. */
export const sanitizeTypstPage = (svg: string): string =>
  typst.sanitize(svg, {
    ADD_TAGS: ['use'],
    FORBID_ATTR: ['style'],
    FORBID_TAGS: ['style'],
    USE_PROFILES: { svg: true },
  })
