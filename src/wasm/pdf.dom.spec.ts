import { describe, expect, it } from 'vitest'

import { compileHtmlToPdf, compileMarkdownToPdf, MAX_MD_INPUT_BYTES } from './pdf'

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
