import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { DX_MAKE_LOAD } from './dx-make-load.fixture.ts'
import { readHomeHead } from './home-head.ts'
import { reportFailedLoads } from './split-loader.ts'
import { portedKeys, stampBuild } from './stamp-build.ts'

// The page dx 0.7.10 writes for crates/app today, byte for byte but for the file hashes.
const DX_PAGE = `<!DOCTYPE html>
<html>
    <head>
        <title>CSR Dev Tools</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
    <link rel="stylesheet" href="/./assets/stylesheet-dxh1.css" type="text/css"><link rel="preload" as="script" href="/./assets/app-dxh2.js" crossorigin></head>
    <body>
        <div id="root"></div>
    <script type="module" async src="/./assets/app-dxh2.js"></script>
            </body>
</html>
`

let dist: string

const asset = (name: string, bytes = 8): void => writeFileSync(join(dist, 'assets', name), 'x'.repeat(bytes))
const page = (path: string): string => readFileSync(join(dist, path), 'utf8')

beforeEach(() => {
  dist = mkdtempSync(join(tmpdir(), 'stamp-'))
  mkdirSync(join(dist, 'assets'))
  writeFileSync(join(dist, 'index.html'), DX_PAGE)
  asset('app_bg-dxhaaaa.wasm')
  asset('chunk_0_split-dxhbbbb.wasm')
  // The script the page loads, which holds the split loader the stamper patches.
  writeFileSync(join(dist, 'assets', 'app-dxh2.js'), DX_MAKE_LOAD)
})

afterEach(() => rmSync(dist, { force: true, recursive: true }))

describe('a Tool page', () => {
  it("holds React's eight head tags for its Tool, and an empty root", () => {
    stampBuild(dist, ['base64-codec'])

    const html = page('tools/base64-codec/index.html')
    const description =
      'Encode and decode Base64 strings online. Convert text to Base64 and back instantly in your browser.'
    const url = 'https://csr-dev-tools.pages.dev/tools/base64-codec'
    for (const tag of [
      '<title>Base64 Codec - CSR Dev Tools</title>',
      `<meta name="description" content="${description}">`,
      '<meta property="og:title" content="Base64 Codec - CSR Dev Tools">',
      `<meta property="og:description" content="${description}">`,
      `<meta property="og:url" content="${url}">`,
      '<meta name="twitter:title" content="Base64 Codec - CSR Dev Tools">',
      `<meta name="twitter:description" content="${description}">`,
      `<link rel="canonical" href="${url}">`,
    ]) {
      expect(html.split(tag)).toHaveLength(2)
    }
    expect(html).toContain('<div id="root"></div>')
    expect(html).not.toContain('<title>CSR Dev Tools</title>')
  })

  it('is written for each key given, and for no other Tool', () => {
    stampBuild(dist, ['base64-codec', 'url-parser'])

    expect(page('tools/url-parser/index.html')).toContain('<title>URL Parser - CSR Dev Tools</title>')
    expect(() => page('tools/hash-generator/index.html')).toThrow('ENOENT')
  })

  it('refuses a key that tool-routes.ts does not know', () => {
    expect(() => stampBuild(dist, ['no-such-tool'])).toThrow('no-such-tool is not a Tool in tool-routes.ts')
    // Nothing is written, the split loader included, so the build is as dx left it.
    expect(page('assets/app-dxh2.js')).toBe(DX_MAKE_LOAD)
    expect(page('index.html')).toBe(DX_PAGE)
  })

  it('patches the split loader it shipped, so a module that fails reports it', () => {
    stampBuild(dist, ['base64-codec'])

    expect(page('assets/app-dxh2.js')).toBe(reportFailedLoads(DX_MAKE_LOAD))
  })
})

describe('the home page', () => {
  it("holds the eight tags of React's index.html, each with its own value, and an empty root", () => {
    stampBuild(dist, ['base64-codec'])

    const html = page('index.html')
    const react = readFileSync(new URL('../../index.html', import.meta.url), 'utf8')
    expect(readHomeHead(html)).toEqual(readHomeHead(react))
    expect(html).toContain(
      '<title>CSR - Free Web Developer Tools Collection | Color Converter, Base64 Codec, Image Tools</title>',
    )
    expect(html).toContain('<meta property="og:title" content="CSR - Free Web Developer Tools Collection">')
    // Unlike a Tool page's, React's home canonical keeps its trailing slash.
    expect(html).toContain('<link rel="canonical" href="https://csr-dev-tools.pages.dev/">')
    expect(html).toContain('<div id="root"></div>')
  })

  it('replaces the tags the page already holds instead of adding a second set', () => {
    const tags = [
      '<meta name="description" content="old">',
      '<meta property="og:title" content="old">',
      '<link rel="canonical" href="old">',
    ].join('')
    writeFileSync(join(dist, 'index.html'), DX_PAGE.replace('</head>', `${tags}</head>`))

    stampBuild(dist, ['base64-codec'])

    for (const path of ['index.html', 'tools/base64-codec/index.html']) {
      expect(page(path)).not.toContain('"old"')
      expect(page(path).match(/name="description"/g)).toHaveLength(1)
      expect(page(path).match(/rel="canonical"/g)).toHaveLength(1)
    }
  })

  it.each([
    ['with its attributes reordered', '<meta content="old" name="description">'],
    ['single-quoted', "<meta name='description' content='old'>"],
    ['unquoted', '<meta name=description content=old>'],
  ])('refuses a tag spelled so that a second one would be added beside it: %s', (_, spelled) => {
    writeFileSync(join(dist, 'index.html'), DX_PAGE.replace('</head>', `${spelled}</head>`))

    expect(() => stampBuild(dist, [])).toThrow('two description tags')
  })

  // A browser reads tag names in any case, and shows the first of two titles.
  it.each([
    ['<title>', '<title>CSR Dev Tools</title>', '<TITLE>CSR Dev Tools</TITLE>'],
    ['<title>', '<title>CSR Dev Tools</title>', '<title>CSR Dev Tools</Title>'],
    ['description', '</head>', '<META NAME="description" CONTENT="old"></head>'],
    ['canonical', '</head>', '<LINK REL="canonical" HREF="old"></head>'],
  ])('refuses a %s tag that is not lowercase, instead of adding a second: %#', (label, from, to) => {
    writeFileSync(join(dist, 'index.html'), DX_PAGE.replace(from, to))

    expect(() => stampBuild(dist, ['base64-codec'])).toThrow(`two ${label} tags`)
  })
})

describe('the early fetch', () => {
  const script = readFileSync(new URL('./wasm-early-fetch.js', import.meta.url), 'utf8').trim()
  const early = (html: string): string | undefined =>
    html.match(/<meta name="wasm-early-fetch" content="([^"]*)">/)?.[1]
  const toolPage = (): string => {
    stampBuild(dist, ['base64-codec'])
    return page('tools/base64-codec/index.html')
  }

  it('is a meta and the committed script, straight after the charset and ahead of the stylesheet', () => {
    asset('module_3_Base64CodecEntry-dxhcccc.wasm')
    const meta =
      '<meta name="wasm-early-fetch" content="/assets/app_bg-dxhaaaa.wasm /assets/module_3_Base64CodecEntry-dxhcccc.wasm">'

    const html = toolPage()

    expect(html).toContain(`<meta charset="UTF-8">${meta}<script>${script}</script>`)
    expect(html.indexOf(meta)).toBeLessThan(html.indexOf('rel="stylesheet"'))
    expect(html).not.toMatch(/<link rel="preload"[^>]*\.wasm/)
  })

  it.each([
    ['at 128 KiB', 128 * 1024, '/assets/app_bg-dxhaaaa.wasm /assets/module_0_Base64CodecEntry-dxhcccc.wasm'],
    ['one byte over 128 KiB', 128 * 1024 + 1, '/assets/app_bg-dxhaaaa.wasm'],
  ])('names the route module only up to 128 KiB: %s', (_, bytes, named) => {
    asset('module_0_Base64CodecEntry-dxhcccc.wasm', bytes)

    expect(early(toolPage())).toBe(named)
  })

  it("names the main module alone when the build holds no module for the Tool's entry", () => {
    // Another Tool's module, and one whose name only ends the same way.
    asset('module_0_UrlParserEntry-dxhcccc.wasm')
    asset('module_1_XBase64CodecEntry-dxhdddd.wasm')

    expect(early(toolPage())).toBe('/assets/app_bg-dxhaaaa.wasm')
  })

  it('is not on the home page', () => {
    stampBuild(dist, ['base64-codec'])

    expect(page('index.html')).not.toContain('wasm-early-fetch')
    expect(page('index.html')).not.toContain('<script>')
  })

  it.each([
    ['no main module', () => rmSync(join(dist, 'assets/app_bg-dxhaaaa.wasm')), '0 main modules'],
    ['two main modules', () => asset('app_bg-dxheeee.wasm'), '2 main modules'],
    [
      'two modules for one entry',
      () => {
        asset('module_0_Base64CodecEntry-dxhcccc.wasm')
        asset('module_1_Base64CodecEntry-dxhdddd.wasm')
      },
      '2 modules for Base64CodecEntry',
    ],
  ])('refuses a build with %s', (_, arrange, message) => {
    arrange()

    expect(toolPage).toThrow(message)
  })

  it.each([
    ['no <meta charset>', '<meta charset="UTF-8">', '', '<meta charset>'],
    [
      'a stylesheet ahead of the charset',
      '<title>',
      '<link rel="stylesheet" href="/a.css"><title>',
      'ahead of <meta charset>',
    ],
    [
      'a wasm preload',
      '</head>',
      '<link rel="preload" as="fetch" href="/assets/app_bg-dxhaaaa.wasm" crossorigin></head>',
      'preloads a .wasm file',
    ],
    [
      'a wasm preload that names its file first',
      '</head>',
      '<link href="/assets/app_bg-dxhaaaa.wasm" as="fetch" rel="preload"></head>',
      'preloads a .wasm file',
    ],
    [
      'a commented-out charset ahead of the live one',
      '<title>',
      '<!-- <meta charset="UTF-8"> --><title>',
      'holds an HTML comment',
    ],
    [
      'a commented-out head tag',
      '</head>',
      '<!-- <meta name="description" content="old"> --></head>',
      'holds an HTML comment',
    ],
    [
      'a commented-out head tag in the body',
      '</body>',
      '<!-- <meta name="description" content="old"> --></body>',
      'holds an HTML comment',
    ],
    [
      'a single-quoted stylesheet ahead of the charset',
      '<title>',
      "<link rel='stylesheet' href='/a.css'><title>",
      'ahead of <meta charset>',
    ],
    [
      'an unquoted stylesheet ahead of the charset',
      '<title>',
      '<link href=/a.css REL = Stylesheet><title>',
      'ahead of <meta charset>',
    ],
    [
      'a single-quoted wasm preload',
      '</head>',
      "<link rel='preload' as='fetch' href='/assets/app_bg-dxhaaaa.wasm'></head>",
      'preloads a .wasm file',
    ],
    [
      'an unquoted wasm modulepreload',
      '</head>',
      '<link rel=modulepreload href=/assets/app_bg-dxhaaaa.wasm></head>',
      'preloads a .wasm file',
    ],
    ['no </head> to add a tag before', '</head>', '', 'has no </head>'],
    ['a root that is not empty', '<div id="root"></div>', '<div id="root">hi</div>', 'empty #root'],
  ])('refuses a page with %s', (_, from, to, message) => {
    writeFileSync(join(dist, 'index.html'), DX_PAGE.replace(from, to))

    expect(toolPage).toThrow(message)
  })
})

describe('a checkout with other line endings', () => {
  // A browser reads CRLF and CR as LF before it hashes an inline script.
  const committed = readFileSync(new URL('./wasm-early-fetch.js', import.meta.url), 'utf8').trim()

  it.each([
    ['CRLF', '\r\n'],
    ['CR', '\r'],
  ])('inlines and hashes the script with LF, when the file has %s', (_, ending) => {
    // The real module, beside a copy of the script with those line endings.
    cpSync(new URL('./early-fetch.ts', import.meta.url), join(dist, 'early-fetch.ts'))
    writeFileSync(join(dist, 'wasm-early-fetch.js'), `${committed}\n`.replaceAll('\n', ending))
    const print = `const { EARLY_FETCH_SOURCE, withEarlyFetch } = await import('./early-fetch.ts')
      console.log(JSON.stringify([EARLY_FETCH_SOURCE, withEarlyFetch('<meta charset="UTF-8">', [])]))`

    const out = execFileSync(process.execPath, ['--input-type=module', '--eval', print], { cwd: dist, stdio: 'pipe' })
    const [source, html] = JSON.parse(out.toString()) as [string, string]

    expect(html).toContain(`<script>${committed}</script>`)
    expect(source).toBe(`'sha256-${createHash('sha256').update(committed).digest('base64')}'`)
  })
})

describe('_headers', () => {
  it('sends the post-migration CSP with one added source: the hash of the script a Tool page holds', () => {
    stampBuild(dist, ['base64-codec'])

    // What a browser hashes: the text between the tags of the stamped page.
    const inline = page('tools/base64-codec/index.html').match(/<script>([\s\S]*?)<\/script>/)?.[1] ?? ''
    const hash = createHash('sha256').update(inline).digest('base64')
    const policy = readFileSync(new URL('../../docs/quality/post-migration-csp.txt', import.meta.url), 'utf8')
      .split('\n')
      .filter((line) => line.trim() !== '' && !line.startsWith('#'))
      .join(' ')
    const scriptSrc = "script-src 'self' 'wasm-unsafe-eval' https://static.cloudflareinsights.com"
    expect(policy).toContain(`${scriptSrc};`)

    expect(inline).toContain('wasm-early-fetch')
    expect(page('_headers').split('\n').slice(1)).toEqual([
      '/assets/*',
      '  Cache-Control: public, max-age=31536000, immutable',
      '/*',
      `  Content-Security-Policy: ${policy.replace(scriptSrc, `${scriptSrc} 'sha256-${hash}'`)}`,
      '',
    ])
  })

  it('is written when no Tool is ported yet, with the same hash', () => {
    stampBuild(dist, [])

    expect(page('_headers')).toMatch(/script-src [^;]* 'sha256-[A-Za-z0-9+/]{43}=';/)
  })
})

describe('portedKeys', () => {
  it('is the directories under crates/tools, not the README that keeps the glob matching', () => {
    const tools = join(dist, 'crates/tools')
    mkdirSync(join(tools, 'url-parser'), { recursive: true })
    mkdirSync(join(tools, 'base64-codec'))
    writeFileSync(join(tools, 'README.md'), '')

    expect(portedKeys(dist)).toEqual(['base64-codec', 'url-parser'])
  })
})

describe('node scripts/dioxus/stamp.ts', () => {
  const cli = fileURLToPath(new URL('./stamp.ts', import.meta.url))

  it("stamps a build under plain Node, which cannot import React's prerender unaided", () => {
    // From another directory: it reads its own checkout, wherever it is run.
    execFileSync(process.execPath, [cli, dist], { cwd: dist, stdio: 'pipe' })

    expect(page('index.html')).toContain('<link rel="canonical" href="https://csr-dev-tools.pages.dev/">')
    expect(page('_headers')).toContain("'sha256-")
  })

  it('exits non-zero without a build to stamp', () => {
    expect(() => execFileSync(process.execPath, [cli], { stdio: 'pipe' })).toThrow('usage: stamp.ts <dist-dioxus>')
  })
})
