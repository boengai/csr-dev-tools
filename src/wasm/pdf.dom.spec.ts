import { describe, expect, it, vi } from 'vitest'

import { compileHtmlToPdf, compileMarkdownToPdf, MAX_HTML_INPUT_BYTES, MAX_MD_INPUT_BYTES } from './pdf'

describe('compileMarkdownToPdf', () => {
  it('returns empty result for empty input', async () => {
    const result = await compileMarkdownToPdf('')
    expect(result.svgs).toEqual([])
    expect(result.pdf.byteLength).toBe(0)
  })

  it('returns empty result for whitespace-only input', async () => {
    const result = await compileMarkdownToPdf('   \n  ')
    expect(result.svgs).toEqual([])
    expect(result.pdf.byteLength).toBe(0)
  })

  it('compiles a heading to a PDF and at least one SVG page', async () => {
    const result = await compileMarkdownToPdf('# Hello')
    expect(result.svgs.length).toBeGreaterThan(0)
    expect(result.pdf.byteLength).toBeGreaterThan(100)
    expect(result.svgs[0]).toContain('<svg')
  })

  it('compiles a multi-section document', async () => {
    const md = `# Title

A paragraph.

- one
- two
`
    const result = await compileMarkdownToPdf(md)
    expect(result.svgs.length).toBeGreaterThan(0)
    expect(result.pdf.byteLength).toBeGreaterThan(500)
  })

  it('rejects input larger than MAX_MD_INPUT_BYTES', async () => {
    const huge = 'a'.repeat(MAX_MD_INPUT_BYTES + 1)
    await expect(compileMarkdownToPdf(huge)).rejects.toThrow(/too large/)
  })

  // #402: the limit is in bytes, and `String.length` counts UTF-16 units.
  it('counts UTF-8 bytes, not UTF-16 units, against MAX_MD_INPUT_BYTES', async () => {
    // 100,000 x U+0E01 is 300,000 UTF-8 bytes but only 100,000 code units.
    const thai = '\u0E01'.repeat(100_000)
    expect(thai.length).toBeLessThan(MAX_MD_INPUT_BYTES)
    await expect(compileMarkdownToPdf(thai)).rejects.toThrow('Input too large (300000 bytes). Maximum is 262144 bytes.')
  })

  it('counts a surrogate pair as its four UTF-8 bytes', async () => {
    const emoji = '\u{1F600}'.repeat(70_000) // 280,000 bytes, 140,000 units
    await expect(compileMarkdownToPdf(emoji)).rejects.toThrow(
      'Input too large (280000 bytes). Maximum is 262144 bytes.',
    )
  })

  it('rejects oversized input without allocating its UTF-8 copy', async () => {
    const encode = vi.spyOn(TextEncoder.prototype, 'encode')
    try {
      // Mixed widths, so the count has to walk the input: 1 + 2 + 3 + 4 bytes
      // per repeat, 10 bytes in 6 UTF-16 units.
      const mixed = 'a\u00e9\u0E01\u{1F600}'.repeat(40_000)
      await expect(compileMarkdownToPdf(mixed)).rejects.toThrow(
        'Input too large (400000 bytes). Maximum is 262144 bytes.',
      )
      await expect(compileHtmlToPdf(mixed)).rejects.toThrow(/Input too large \(400000 bytes\)/)
      expect(encode).not.toHaveBeenCalled()
    } finally {
      encode.mockRestore()
    }
  })

  it('counts a lone surrogate as the three bytes of U+FFFD', async () => {
    // TextEncoder writes U+FFFD (EF BF BD) for a lone surrogate.
    const lone = '\uD800'.repeat(100_000) // 300,000 bytes
    await expect(compileMarkdownToPdf(lone)).rejects.toThrow('Input too large (300000 bytes).')
    const doubled = '\uD800\uD800'.repeat(50_000) // a high surrogate before a high one is lone too
    await expect(compileMarkdownToPdf(doubled)).rejects.toThrow('Input too large (300000 bytes).')
  })

  it('accepts multibyte input that fits the byte limit', async () => {
    const result = await compileMarkdownToPdf(`# ${'\u0E01'.repeat(20)}`)
    expect(result.svgs.length).toBeGreaterThan(0)
  })
})

describe('compileHtmlToPdf size limit', () => {
  it('counts UTF-8 bytes, not UTF-16 units, against MAX_HTML_INPUT_BYTES', async () => {
    const thai = '\u0E01'.repeat(100_000)
    expect(thai.length).toBeLessThan(MAX_HTML_INPUT_BYTES)
    await expect(compileHtmlToPdf(`<p>${thai}</p>`)).rejects.toThrow(
      'Input too large (300007 bytes). Maximum is 262144 bytes.',
    )
  })
})

// #254: only http, https and mailto links reach the preview SVG (and the PDF).
const previewHrefs = (svgs: Array<string>) =>
  svgs.flatMap((svg) => [...svg.matchAll(/href="([^"]*)"/g)].map((m) => m[1] ?? ''))

// The PDF writes link annotations as readable `/URI (..)` strings.
const pdfText = (pdf: Uint8Array) => new TextDecoder('latin1').decode(pdf).toLowerCase()

describe('link schemes in the preview', () => {
  it('drops javascript: and data: links from Markdown and keeps https', async () => {
    const result = await compileMarkdownToPdf(
      '[js](javascript:alert(1)) [data](data:text/html,x) [mixed](JaVaScRiPt:alert(1)) [ok](https://example.com/ok)',
    )
    const hrefs = previewHrefs(result.svgs)
    expect(hrefs).toContain('https://example.com/ok')
    expect(hrefs.filter((h) => /^\s*(javascript|data):/i.test(h))).toEqual([])
    const pdf = pdfText(result.pdf)
    expect(pdf).toContain('example.com/ok')
    expect(pdf).not.toMatch(/javascript:|data:/)
  })

  it('drops javascript: and data: links from HTML and keeps https', async () => {
    const result = await compileHtmlToPdf(
      '<p><a href="javascript:alert(1)">js</a> <a href="data:text/html,x">data</a> <a href=" JavaScript:alert(1)">mixed</a> <a href="https://example.com/ok">ok</a></p>',
    )
    const hrefs = previewHrefs(result.svgs)
    expect(hrefs).toContain('https://example.com/ok')
    expect(hrefs.filter((h) => /^\s*(javascript|data):/i.test(h))).toEqual([])
    const pdf = pdfText(result.pdf)
    expect(pdf).toContain('example.com/ok')
    expect(pdf).not.toMatch(/javascript:|data:/)
  })
})

describe('link targets in the preview SVG', () => {
  // #350: `typst-svg` escapes only the quote, so `&` and `<` came out bare.
  it('escapes & and encodes < > in a link target', async () => {
    const result = await compileMarkdownToPdf('[a](http://x.com/?a=1&b=<2>)')
    expect(previewHrefs(result.svgs)).toContain('http://x.com/?a=1&amp;b=%3C2%3E')
    expect(result.svgs.join('')).not.toMatch(/href="[^"]*[<>]/)
  })
})

describe('markdown translation through the wasm', () => {
  it('compiles a js block with a trailing block comment (does not hang)', async () => {
    const result = await compileMarkdownToPdf('```js\nx = 1 /* c */\n```')
    expect(result.svgs.length).toBeGreaterThan(0)
  })

  it('compiles 2,000 nested quotes and lists instead of refusing them', async () => {
    for (const md of [`${'> '.repeat(2000)}deep`, `${'- '.repeat(2000)}deep`, `${'1. '.repeat(2000)}deep`]) {
      const result = await compileMarkdownToPdf(md)
      expect(result.svgs.length).toBeGreaterThan(0)
    }
  })
})
