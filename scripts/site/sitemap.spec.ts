import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { appHomeHead } from './app-home-head.ts'
import { DX_MAKE_LOAD } from './dx-make-load.fixture.ts'
import { SITE_ORIGIN } from './site.ts'
import { checkSitemap, renderSitemap, sitemapUrls } from './sitemap.ts'
import { portedKeys, stampBuild } from './stamp-build.ts'
import { TOOL_ROUTES } from './tool-routes.ts'

let dist: string

const read = (name: string): string => readFileSync(join(dist, name), 'utf8')
const entry = (url: string): string => `  <url>\n    <loc>${url}</loc>\n  </url>\n`

// A stand-in for what dx writes, with the robots.txt of public/ beside it.
beforeEach(() => {
  dist = mkdtempSync(join(tmpdir(), 'sitemap-'))
  mkdirSync(join(dist, 'assets'))
  writeFileSync(
    join(dist, 'index.html'),
    '<!DOCTYPE html><html><head><title>CSR Dev Tools</title><meta charset="UTF-8">' +
      '<link rel="preload" as="script" href="/./assets/app-dxh2.js" crossorigin></head>' +
      '<body><div id="root"></div><script type="module" async src="/./assets/app-dxh2.js"></script></body></html>',
  )
  writeFileSync(join(dist, 'assets', 'app_bg-dxhaaaa.wasm'), 'x'.repeat(8))
  writeFileSync(join(dist, 'assets', 'chunk_0_split-dxhbbbb.wasm'), 'x'.repeat(8))
  writeFileSync(join(dist, 'assets', 'app-dxh2.js'), DX_MAKE_LOAD)
  writeFileSync(join(dist, 'robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${SITE_ORIGIN}/sitemap.xml\n`)
})

afterEach(() => rmSync(dist, { force: true, recursive: true }))

const stampAll = (): void =>
  stampBuild(
    dist,
    TOOL_ROUTES.map((route) => route.key),
  )

describe('renderSitemap', () => {
  it('writes one <url> with a <loc> for each URL, escaped, and no dates', () => {
    expect(renderSitemap(['https://a.test/', 'https://a.test/t?a=1&b=2'])).toBe(
      '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' +
        entry('https://a.test/') +
        entry('https://a.test/t?a=1&amp;b=2') +
        '</urlset>\n',
    )
  })
})

describe('the sitemap of a stamped build', () => {
  it('lists the home page and every Tool page, once, as their pages declare them', () => {
    stampAll()

    const listed = [...read('sitemap.xml').matchAll(/<loc>([^<]*)<\/loc>/g)].map((match) => match[1])
    expect(listed).toHaveLength(TOOL_ROUTES.length + 1)
    expect(new Set(listed).size).toBe(listed.length)
    expect(listed[0]).toBe(`${SITE_ORIGIN}/`)
    for (const route of TOOL_ROUTES) {
      const canonical = /<link rel="canonical" href="([^"]*)"/.exec(read(`${route.routePath.slice(1)}/index.html`))?.[1]
      expect(canonical).toBe(`${SITE_ORIGIN}${route.canonicalPath}`)
      expect(listed).toContain(canonical)
    }
    expect(checkSitemap(dist)).toEqual([])
  })

  it('is the home page alone when no Tool is stamped', () => {
    stampBuild(dist, [])

    expect(sitemapUrls([])).toEqual([appHomeHead().canonical])
    expect(read('sitemap.xml')).toContain(entry(appHomeHead().canonical))
  })

  it('has one Tool page for each Tool directory of the checkout', () => {
    const root = join(import.meta.dirname, '../..')
    expect(portedKeys(root)).toEqual(TOOL_ROUTES.map((route) => route.key).sort())
  })
})

describe('checkSitemap', () => {
  it('names a Tool the sitemap lacks', () => {
    stampAll()
    const url = `${SITE_ORIGIN}/tools/hash-generator/`
    writeFileSync(join(dist, 'sitemap.xml'), read('sitemap.xml').replace(entry(url), ''))

    expect(checkSitemap(dist)).toEqual([
      `${url} is a page canonical, but not in sitemap.xml`,
      `${url} is a registry route, but not in sitemap.xml`,
    ])
  })

  it('names a URL that is the canonical of no page', () => {
    stampAll()
    // The URL Pages redirects to the canonical one: a canonical must be the final URL.
    const stray = `${SITE_ORIGIN}/tools/hash-generator`
    writeFileSync(join(dist, 'sitemap.xml'), read('sitemap.xml').replace('</urlset>', `${entry(stray)}</urlset>`))

    expect(checkSitemap(dist)).toEqual([
      `${stray} is in sitemap.xml, but not the canonical of a page`,
      `${stray} is in sitemap.xml, but not a registry route`,
    ])
  })

  it('names a URL listed twice', () => {
    stampAll()
    writeFileSync(
      join(dist, 'sitemap.xml'),
      read('sitemap.xml').replace(entry(`${SITE_ORIGIN}/`), entry(`${SITE_ORIGIN}/`).repeat(2)),
    )

    expect(checkSitemap(dist)).toEqual([`${SITE_ORIGIN}/ is listed twice`])
  })

  it('names a page whose canonical is not the one the sitemap lists', () => {
    stampAll()
    const page = join(dist, 'tools/hash-generator/index.html')
    writeFileSync(
      page,
      read('tools/hash-generator/index.html').replace(/(<link rel="canonical" href="[^"]*)\/"/, '$1"'),
    )

    expect(checkSitemap(dist)).toEqual([
      `${SITE_ORIGIN}/tools/hash-generator is a page canonical, but not in sitemap.xml`,
      `${SITE_ORIGIN}/tools/hash-generator/ is in sitemap.xml, but not the canonical of a page`,
    ])
  })

  it('names a robots.txt that does not point at the sitemap, and a build without one', () => {
    stampAll()
    writeFileSync(join(dist, 'robots.txt'), 'User-agent: *\nAllow: /\n')
    expect(checkSitemap(dist)).toEqual([`robots.txt has no "Sitemap: ${SITE_ORIGIN}/sitemap.xml" line`])

    rmSync(join(dist, 'sitemap.xml'))
    expect(checkSitemap(dist)).toEqual([`${join(dist, 'sitemap.xml')} does not exist`])
  })
})
