// The expected strings are what React's own `DOMPurify.sanitize` calls
// returned in Chromium: in the markup pane (`TransformerOutputPane`) and in
// SVG Viewer. Each case separates one part of a config from another.
import { describe, expect, it } from 'vitest'

import { sanitizeMarkup, sanitizeSvg } from './dompurify.ts'

const FILTER =
  '<svg><defs><filter id="f"><feGaussianBlur stdDeviation="2"/></filter></defs><rect filter="url(#f)"/></svg>'

describe('the DOMPurify bridge', () => {
  describe('sanitizeMarkup, as the markup pane', () => {
    it('keeps HTML and drops its event handlers', () => {
      const dirty = '<div onclick="x()" onmouseover="y()" ONLOAD=z()>t</div><body onload="a()"><p>p</p></body>'

      expect(sanitizeMarkup(dirty)).toBe('<div>t</div><p>p</p>')
    })

    it('keeps SVG filter primitives', () => {
      expect(sanitizeMarkup(FILTER)).toBe(
        '<svg><defs><filter id="f"><feGaussianBlur stdDeviation="2"></feGaussianBlur></filter></defs><rect filter="url(#f)"></rect></svg>',
      )
    })

    // Mermaid's copy of DOMPurify keeps `target` through hooks; React's never does.
    it('drops a link target', () => {
      expect(sanitizeMarkup('<a href="https://example.com" target="_blank">out</a>')).toBe(
        '<a href="https://example.com">out</a>',
      )
    })
  })

  describe('sanitizeSvg, as SVG Viewer reads its source', () => {
    it('drops HTML tags and keeps their text', () => {
      expect(sanitizeSvg('<p>before</p><svg><rect/></svg><p>after</p>')).toBe('before<svg><rect></rect></svg>after')
    })

    it('drops SVG filter primitives, which the markup pane keeps', () => {
      expect(sanitizeSvg(FILTER)).toBe('<svg><defs><filter id="f"></filter></defs><rect filter="url(#f)"></rect></svg>')
    })

    // React shows and copies the pane's pass over this one, and downloads this one.
    it('keeps a leading style that a second, markup pass drops', () => {
      const once = sanitizeSvg('<div><style>.a{fill:red}</style><svg><rect class="a"/></svg></div>')

      expect(once).toBe('<style>.a{fill:red}</style><svg><rect class="a"></rect></svg>')
      expect(sanitizeMarkup(once)).toBe('<svg><rect class="a"></rect></svg>')
    })
  })
})
