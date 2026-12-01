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
/** Markup with its comments removed, so a commented-out tag can't satisfy a check. */
const uncommented = (text: string): string => text.replace(/<!--[\s\S]*?-->/g, '')
const html = uncommented(readFileSync(resolve(ROOT, 'index.html'), 'utf-8'))
const browserConfig = uncommented(readFileSync(resolve(ROOT, 'public', 'browserconfig.xml'), 'utf-8'))

const tags = (name: string): Array<string> => html.match(new RegExp(`<${name}\\b[^>]*>`, 'g')) ?? []

const attribute = (tag: string, name: string): string | undefined => tag.match(new RegExp(`\\b${name}="([^"]*)"`))?.[1]

const meta = (attr: 'name' | 'property', key: string): string | undefined => {
  const tag = tags('meta').find((candidate) => attribute(candidate, attr) === key)
  return tag && attribute(tag, 'content')
}

/**
 * The public file a URL on the site's own origin names. An empty or relative
 * URL fails here, so a missing tag can't resolve to `public/` itself.
 */
const publicFile = (url: string): string => {
  const path = url.startsWith(SITE_ORIGIN) ? url.slice(SITE_ORIGIN.length) : url
  expect(path, `${JSON.stringify(url)} names a file on the site`).toMatch(/^\/[^/]/)
  return resolve(ROOT, 'public', path.slice(1))
}

/** The format a file's bytes have, whatever its name says. */
const fileFormat = (file: string): 'ico' | 'png' | 'svg' | 'unknown' => {
  const bytes = readFileSync(file)
  if (bytes.subarray(0, 4).equals(Buffer.from([0x00, 0x00, 0x01, 0x00]))) return 'ico'
  if (bytes.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))) return 'png'
  if (/<svg\b/.test(bytes.toString('utf-8'))) return 'svg'
  return 'unknown'
}

const pngSize = (file: string): { height: number; width: number } => {
  expect(fileFormat(file), `${file} is a PNG`).toBe('png')
  const bytes = readFileSync(file)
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
      const format = fileFormat(file)
      expect(format, `${href}'s bytes match its extension`).toBe(extension)
      expect(types[format], `${href} has a known format`).toBeDefined()
      expect(types[format], `${href}'s declared type`).toContain(attribute(icon, 'type'))
    }
  })

  it("declares the social image's real size, and a card its shape and size fit", () => {
    const url = meta('property', 'og:image') ?? ''
    const twitterImage = meta('name', 'twitter:image') ?? ''
    expect(existsSync(publicFile(url)), `${url} is in public/`).toBe(true)
    expect(existsSync(publicFile(twitterImage)), `${twitterImage} is in public/`).toBe(true)

    const size = pngSize(publicFile(url))
    expect(Number(meta('property', 'og:image:width'))).toBe(size.width)
    expect(Number(meta('property', 'og:image:height'))).toBe(size.height)
    // Facebook drops an og:image under 200x200.
    expect(Math.min(size.width, size.height), `${url} is ${size.width}x${size.height}`).toBeGreaterThanOrEqual(200)
    // The card shows twitter:image, so its own shape picks the card. A large
    // card crops to about 2:1; a square needs the summary card.
    const card = pngSize(publicFile(twitterImage))
    const ratio = card.width / card.height
    const kind = ratio >= 1.9 && ratio <= 2.1 ? 'summary_large_image' : 'summary'
    expect(meta('name', 'twitter:card'), `${twitterImage} is ${card.width}x${card.height}`).toBe(kind)
    // X's minimums: 144x144 for a summary card, 300x157 for a large one.
    const [minWidth, minHeight] = kind === 'summary' ? [144, 144] : [300, 157]
    expect(card.width, `${twitterImage}'s width`).toBeGreaterThanOrEqual(minWidth)
    expect(card.height, `${twitterImage}'s height`).toBeGreaterThanOrEqual(minHeight)
  })

  it("names a Windows tile logo that browserconfig's tile can show", () => {
    const logo = browserConfig.match(/<square150x150logo\b[^>]*>/)?.[0]
    expect(logo, 'browserconfig.xml has a square150x150logo').toBeDefined()
    const src = attribute(logo ?? '', 'src') ?? ''
    const size = pngSize(publicFile(src))
    expect(size.width, `${src} is at least 150 wide`).toBeGreaterThanOrEqual(150)
    expect(size.height, `${src} is square`).toBe(size.width)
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
