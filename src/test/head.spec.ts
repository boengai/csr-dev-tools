/**
 * The head and the public files it names (issue #324). Each check reads the
 * real files, so a declared type, size or path that drifts from the file it
 * names fails here rather than on a crawler's preview.
 */
import { existsSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

const ROOT = resolve(import.meta.dirname, '..', '..')
const SITE_ORIGIN = 'https://csr-dev-tools.pages.dev'
const html = readFileSync(resolve(ROOT, 'index.html'), 'utf-8')
const browserConfig = readFileSync(resolve(ROOT, 'public', 'browserconfig.xml'), 'utf-8')

const tags = (name: string): Array<string> => html.match(new RegExp(`<${name}\\b[^>]*>`, 'g')) ?? []

const attribute = (tag: string, name: string): string | undefined => tag.match(new RegExp(`\\b${name}="([^"]*)"`))?.[1]

const meta = (attr: 'name' | 'property', key: string): string | undefined => {
  const tag = tags('meta').find((candidate) => attribute(candidate, attr) === key)
  return tag && attribute(tag, 'content')
}

/** The public file a URL on the site's own origin names. */
const publicFile = (url: string): string =>
  resolve(ROOT, 'public', (url.startsWith(SITE_ORIGIN) ? url.slice(SITE_ORIGIN.length) : url).replace(/^\//, ''))

const pngSize = (file: string): { height: number; width: number } => {
  const bytes = readFileSync(file)
  expect(bytes.subarray(1, 4).toString('ascii'), `${file} is a PNG`).toBe('PNG')
  return { height: bytes.readUInt32BE(20), width: bytes.readUInt32BE(16) }
}

describe('the head and the files it names', () => {
  it('parses every JSON-LD block', () => {
    const blocks = html.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g) ?? []
    expect(blocks.length).toBeGreaterThan(0)
    for (const block of blocks) {
      const json = block.replace(/^<script[^>]*>|<\/script>$/g, '')
      expect(() => JSON.parse(json)).not.toThrow()
      expect(JSON.parse(json)).toMatchObject({ '@context': 'https://schema.org' })
    }
  })

  it('declares each icon link with the type its file has', () => {
    const types: Record<string, Array<string>> = {
      ico: ['image/x-icon', 'image/vnd.microsoft.icon'],
      png: ['image/png'],
      svg: ['image/svg+xml'],
    }
    const icons = tags('link').filter((tag) => attribute(tag, 'rel') === 'icon')
    expect(icons.length).toBeGreaterThan(0)
    for (const icon of icons) {
      const href = attribute(icon, 'href') ?? ''
      const file = publicFile(href)
      expect(existsSync(file), `${href} is in public/`).toBe(true)
      const extension = href.split('.').pop() ?? ''
      expect(types[extension], `${href} has a known extension`).toBeDefined()
      expect(types[extension], `${href}'s declared type`).toContain(attribute(icon, 'type'))
    }
  })

  it("declares the social image's real size, and a card its shape fits", () => {
    const url = meta('property', 'og:image') ?? ''
    const twitterImage = meta('name', 'twitter:image') ?? ''
    expect(url, 'og:image').not.toBe('')
    expect(existsSync(publicFile(url)), `${url} is in public/`).toBe(true)
    expect(existsSync(publicFile(twitterImage)), `${twitterImage} is in public/`).toBe(true)

    const size = pngSize(publicFile(url))
    expect(Number(meta('property', 'og:image:width'))).toBe(size.width)
    expect(Number(meta('property', 'og:image:height'))).toBe(size.height)
    // A large card crops to about 2:1; a square needs the summary card.
    const ratio = size.width / size.height
    expect(meta('name', 'twitter:card'), `${url} is ${size.width}x${size.height}`).toBe(
      ratio >= 1.9 && ratio <= 2.1 ? 'summary_large_image' : 'summary',
    )
  })

  it('names only public files that exist, in the head and browserconfig', () => {
    const quoted = [...html.matchAll(/"([^"]*)"/g), ...browserConfig.matchAll(/"([^"]*)"/g)].map(
      (match) => match[1] ?? '',
    )
    const named = quoted
      .map((value) => (value.startsWith(SITE_ORIGIN) ? value.slice(SITE_ORIGIN.length) : value))
      .filter((path) => path.startsWith('/') && path !== '/' && !path.startsWith('/src/'))
    expect(named).toContain('/browserconfig.xml')
    for (const path of new Set(named)) {
      expect(existsSync(publicFile(path)), `${path} is in public/`).toBe(true)
    }
  })
})
