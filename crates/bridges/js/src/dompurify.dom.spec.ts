// The expected strings are what React's own `DOMPurify.sanitize` calls
// returned in Chromium: in the markup pane (`TransformerOutputPane`), in SVG
// Viewer and in `renderMermaid`. Each case separates one part of a config from another.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

import { sanitizeDiagram, sanitizeMarkup, sanitizeSvg, sanitizeTypstPage } from './dompurify.ts'

// A page as `logic-pdf` compiles it, which its own tests hold to the compiler.
const TYPST_PAGE = readFileSync(resolve(process.cwd(), 'crates/logic/pdf/tests/golden/document.svg'), 'utf8')

/**
 * Every element of `markup` as the page would parse it, with its attributes but the namespace declarations. A value is
 * compared trimmed, as DOMPurify writes it: Typst ends path data with a space.
 */
const drawn = (markup: string): Array<string> => {
  const host = document.createElement('div')
  host.innerHTML = markup
  return [...host.querySelectorAll('*')].map((element) => {
    const attributes = [...element.attributes]
      .filter((attribute) => !attribute.name.startsWith('xmlns'))
      .map((attribute) => `${attribute.name}=${attribute.value.trim()}`)
    return [element.localName, ...attributes.sort()].join(' ')
  })
}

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

  describe('sanitizeDiagram, as renderMermaid reads Mermaid’s SVG', () => {
    it('keeps SVG filter primitives, which SVG Viewer’s pass drops', () => {
      expect(sanitizeDiagram(FILTER)).toBe(
        '<svg><defs><filter id="f"><feGaussianBlur stdDeviation="2"></feGaussianBlur></filter></defs><rect filter="url(#f)"></rect></svg>',
      )
    })

    it('drops HTML tags and keeps their text, which the markup pane keeps', () => {
      expect(sanitizeDiagram('<p>before</p><svg><rect/></svg><p>after</p>')).toBe('before<svg><rect></rect></svg>after')
    })

    // The id its rules are scoped to, and the count of the math labels left out.
    it('keeps a diagram’s style, id and data attributes, and drops what runs', () => {
      const drawnSvg =
        '<svg id="mermaid-render-1" data-hidden-math-labels="1" viewBox="0 0 8 4">' +
        '<style>#mermaid-render-1 .a{fill:red}</style><rect class="a" onclick="x()"/><script>x()</script>' +
        '<foreignObject><div>html</div></foreignObject><a href="javascript:x()"><text>t</text></a></svg>'

      expect(sanitizeDiagram(drawnSvg)).toBe(
        '<svg id="mermaid-render-1" data-hidden-math-labels="1" viewBox="0 0 8 4">' +
          '<style>#mermaid-render-1 .a{fill:red}</style><rect class="a"></rect><a><text>t</text></a></svg>',
      )
    })
  })

  describe('sanitizeTypstPage, over the Typst worker’s SVG', () => {
    it('keeps every element and attribute of a compiled page', () => {
      expect(drawn(TYPST_PAGE).filter((element) => element.startsWith('use '))).not.toHaveLength(0)
      expect(drawn(sanitizeTypstPage(TYPST_PAGE))).toEqual(drawn(TYPST_PAGE))
    })

    // The passes above drop `<use>`, which would leave a page with no text.
    it('keeps the glyph references the other passes drop', () => {
      const glyph = '<svg><use xlink:href="#g1" x="2"></use></svg>'

      expect(sanitizeTypstPage(glyph)).toBe(glyph)
      expect(sanitizeSvg(glyph)).toBe('<svg></svg>')
      expect(sanitizeDiagram(glyph)).toBe('<svg></svg>')
      expect(sanitizeMarkup(glyph)).toBe('<svg></svg>')
    })

    it('drops a glyph reference to anything outside the page', () => {
      for (const href of ['https://example.com/x.svg#a', 'data:image/svg+xml,<svg/>', '/x.svg#a', 'javascript:x()']) {
        expect(sanitizeTypstPage(`<svg><use href="${href}"></use><use xlink:href="${href}"></use></svg>`)).toBe(
          '<svg><use></use><use></use></svg>',
        )
      }
    })

    it('keeps a web link and drops a script link', () => {
      expect(sanitizeTypstPage('<svg><a href="https://example.com/?a=1&amp;b=2"><rect></rect></a></svg>')).toBe(
        '<svg><a href="https://example.com/?a=1&amp;b=2"><rect></rect></a></svg>',
      )
      expect(
        sanitizeTypstPage('<svg><a href="javascript:x()" xlink:href=" JaVa\tScript:x()"><rect></rect></a></svg>'),
      ).toBe('<svg><a><rect></rect></a></svg>')
    })

    it('drops scripts, handlers, styles and foreign content', () => {
      const dirty =
        '<svg onload="x()"><style>*{}</style><script>x()</script><rect style="fill:red" onclick="x()"></rect>' +
        '<foreignObject><iframe src="https://example.com"></iframe></foreignObject></svg>'

      expect(sanitizeTypstPage(dirty)).toBe('<svg><rect></rect></svg>')
    })
  })
})
