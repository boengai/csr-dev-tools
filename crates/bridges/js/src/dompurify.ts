// The DOMPurify bridge (ADR-0033 §2): the markup pane's sanitiser, configured
// as React's. It carries its own copy of DOMPurify, so hooks that another
// library adds to its copy never reach it.
import DOMPurify from 'dompurify'

/** React's `TransformerOutputPane`: HTML and SVG, filter primitives included. */
export const sanitizeMarkup = (markup: string): string =>
  DOMPurify.sanitize(markup, { USE_PROFILES: { html: true, svg: true, svgFilters: true } })

/** React's SVG Viewer, on its own source: SVG only, so HTML tags go. */
export const sanitizeSvg = (source: string): string => DOMPurify.sanitize(source, { USE_PROFILES: { svg: true } })
