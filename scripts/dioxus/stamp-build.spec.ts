import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { DX_MAKE_LOAD } from './dx-make-load.fixture.ts'
import { HOME_WIDGETS } from './early-fetch.ts'
import { readHomeHead } from './home-head.ts'
import { renderNotFoundPage } from './not-found-page.ts'
import { gluedScript, moduleBytes } from './short-imports.fixture.ts'
import { reportFailedLoads } from './split-loader.ts'
import { portedKeys, stampBuild } from './stamp-build.ts'

// A stand-in for the page dx 0.7.10 writes, with the shape of its head but not its tags: only a <title>,
// where crates/app/index.html now holds all eight head tags (#323) and much else. So each test that needs
// a tag the stamper must replace writes it in, and the tags the stamper adds are what most tests read.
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

/** The one script `assets` holds under the app's name, whatever the stamper named it. */
const patchedScript = (): string => {
  const [name, ...others] = readdirSync(join(dist, 'assets')).filter((file) => /^app-dxh[0-9a-f]+\.js$/.test(file))
  if (!name || others.length > 0) throw new Error('assets does not hold one app script')
  return name
}

const beforeEachDist = (): void => {
  dist = mkdtempSync(join(tmpdir(), 'stamp-'))
  mkdirSync(join(dist, 'assets'))
  writeFileSync(join(dist, 'index.html'), DX_PAGE)
  asset('app_bg-dxhaaaa.wasm')
  asset('chunk_0_split-dxhbbbb.wasm')
  // The script the page loads, which holds the split loader the stamper patches.
  writeFileSync(join(dist, 'assets', 'app-dxh2.js'), DX_MAKE_LOAD)
}

beforeEach(beforeEachDist)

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

    expect(page(`assets/${patchedScript()}`)).toBe(reportFailedLoads(DX_MAKE_LOAD))
  })

  describe('the script it patched', () => {
    const pagesOf = (): Array<string> => ['index.html', 'tools/base64-codec/index.html', 'tools/url-parser/index.html']
    const stampWith = (patch: (script: string) => string): string => {
      stampBuild(dist, ['base64-codec', 'url-parser'], patch)
      return patchedScript()
    }

    it('is named by a hash of its final bytes, and each page names it so', () => {
      const name = stampWith(reportFailedLoads)

      const hash = createHash('sha256')
        .update(readFileSync(join(dist, 'assets', name)))
        .digest('hex')
        .slice(0, 16)
      expect(name).toBe(`app-dxh${hash}.js`)
      for (const path of pagesOf()) {
        expect(page(path)).toContain(`src="/./assets/${name}"`)
        expect(page(path)).not.toContain('app-dxh2.js')
      }
    })

    it('is renamed, and no page names the old file, when only the patch changes', () => {
      const first = stampWith(reportFailedLoads)
      rmSync(dist, { force: true, recursive: true })
      beforeEachDist()

      const second = stampWith((script) => `${reportFailedLoads(script)}\n// a changed patch`)

      expect(second).not.toBe(first)
      expect(readdirSync(join(dist, 'assets')).filter((file) => file.startsWith('app-'))).toEqual([second])
      for (const path of pagesOf()) {
        expect(page(path)).toContain(`/./assets/${second}"`)
        expect(page(path)).not.toContain(first)
        expect(page(path)).not.toContain('app-dxh2.js')
      }
    })

    it('keeps its name when stamped again with the same patch', () => {
      const first = stampWith(reportFailedLoads)
      writeFileSync(join(dist, 'index.html'), DX_PAGE.replaceAll('app-dxh2.js', first))

      expect(stampWith(reportFailedLoads)).toBe(first)
    })

    it('fails the build when another script names it, since only pages are rewritten', () => {
      writeFileSync(join(dist, 'assets', 'other-dxh3.js'), 'import "./app-dxh2.js"')

      expect(() => stampBuild(dist, ['base64-codec'])).toThrow('other-dxh3.js names assets/app-dxh2.js')
    })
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

  // A quoted value may hold a `>`, which does not end the tag: the old tag must go whole.
  it.each([
    ['description', '<meta name="description" content="a > b">'],
    ['og:title', '<meta property="og:title" content=\'a > b\'>'],
    ['canonical', '<link rel="canonical" href="a > b">'],
  ])('replaces the whole of a %s tag whose value holds a >', (_, spelled) => {
    writeFileSync(join(dist, 'index.html'), DX_PAGE.replace('</head>', `${spelled}</head>`))

    stampBuild(dist, ['base64-codec'])

    for (const path of ['index.html', 'tools/base64-codec/index.html']) {
      expect(page(path)).not.toMatch(/a ?>/)
      expect(page(path)).not.toMatch(/ b["']>/)
    }
  })

  it.each([
    ['with its attributes reordered', '<meta content="old" name="description">'],
    // The claim reads the name after a `>` that a quoted value holds.
    ['with its attributes reordered, a value holding >', '<meta content="a > b" name="description">'],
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
  /** What the page's meta names: fetched at once, fetched later, and the main module's size. */
  const early = (html: string): { content: string; later: string; size: string } | undefined => {
    const found = html.match(
      /<meta name="wasm-early-fetch" content="([^"]*)" data-size="(\d+)"(?: data-later="([^"]*)")?[^>]*>/,
    )
    return found ? { content: found[1] ?? '', later: found[3] ?? '', size: found[2] ?? '' } : undefined
  }
  const toolPage = (): string => {
    stampBuild(dist, ['base64-codec'])
    return page('tools/base64-codec/index.html')
  }

  it('is a meta and the committed script, straight after the charset and ahead of the stylesheet', () => {
    asset('module_3_Base64CodecEntry-dxhcccc.wasm')
    const meta =
      '<meta name="wasm-early-fetch" content="/assets/app_bg-dxhaaaa.wasm /assets/module_3_Base64CodecEntry-dxhcccc.wasm" data-size="8">'

    const html = toolPage()

    expect(html).toContain(`<meta charset="UTF-8">${meta}<script>${script}</script>`)
    expect(html.indexOf(meta)).toBeLessThan(html.indexOf('rel="stylesheet"'))
    expect(html).not.toMatch(/<link rel="preload"[^>]*\.wasm/)
  })

  it("names the main module's size, uncompressed, for the script to count its download against", () => {
    asset('app_bg-dxhaaaa.wasm', 737_051)

    expect(early(toolPage())?.size).toBe('737051')
  })

  // The byte check counts what `content` names, as the page's own bytes, and reads nothing else.
  it.each([
    ['at 128 KiB', 128 * 1024, '/assets/app_bg-dxhaaaa.wasm /assets/module_0_Base64CodecEntry-dxhcccc.wasm', ''],
    [
      'one byte over 128 KiB',
      128 * 1024 + 1,
      '/assets/app_bg-dxhaaaa.wasm',
      '/assets/module_0_Base64CodecEntry-dxhcccc.wasm',
    ],
  ])('names the route module up to 128 KiB as its own, and over it for later: %s', (_, bytes, content, later) => {
    asset('module_0_Base64CodecEntry-dxhcccc.wasm', bytes)

    expect(early(toolPage())).toMatchObject({ content, later })
  })

  it("names the main module alone when the build holds no module for the Tool's entry", () => {
    // Another Tool's module, and one whose name only ends the same way.
    asset('module_0_UrlParserEntry-dxhcccc.wasm')
    asset('module_1_XBase64CodecEntry-dxhdddd.wasm')

    expect(early(toolPage())).toMatchObject({ content: '/assets/app_bg-dxhaaaa.wasm', later: '' })
  })

  describe('the CodeMirror bridge', () => {
    const route = 'module_0_Base64CodecEntry-dxhcccc.wasm'
    // dx writes the asset's path in a module's data, as a name that has no folder.
    const holds = (...names: Array<string>) => writeFileSync(join(dist, 'assets', route), `\0${names.join('\0')}\0`)

    it('is named for later when the Tool module names it, once', () => {
      holds('bridge-codemirror-dxh1111.js', 'bridge-codemirror-dxh1111.js')

      expect(early(toolPage())).toMatchObject({
        content: '/assets/app_bg-dxhaaaa.wasm /assets/module_0_Base64CodecEntry-dxhcccc.wasm',
        later: '/assets/bridge-codemirror-dxh1111.js',
      })
    })

    it('is the language build too, and no other bridge', () => {
      holds('bridge-codemirror-lang-dxh2222.js', 'bridge-mermaid-dxh3333.js', 'bridge-codemirror.LICENSES.txt')

      expect(early(toolPage())?.later).toBe('/assets/bridge-codemirror-lang-dxh2222.js')
    })

    it('is not named for a Tool module that does not name it', () => {
      holds('bridge-mermaid-dxh3333.js')

      expect(early(toolPage())?.later).toBe('')
    })
  })

  describe('on the home page', () => {
    const homePageEarly = (): ReturnType<typeof early> => {
      stampBuild(dist, ['base64-codec'])
      return early(page('index.html'))
    }

    it('is the main module at once, then the dashboard and the one module of the six default widgets', () => {
      asset('module_0_DashboardEntry-dxh0000.wasm')
      asset('module_1_HomeWidgetsEntry-dxh1111.wasm')
      // A Tool's own module, which the default widgets do not need together, is not fetched.
      asset('module_2_UuidGeneratorEntry-dxh2222.wasm')
      asset('module_7_HashGeneratorEntry-dxh7777.wasm')

      expect(homePageEarly()).toEqual({
        content: '/assets/app_bg-dxhaaaa.wasm',
        later: ['module_0_DashboardEntry-dxh0000', 'module_1_HomeWidgetsEntry-dxh1111']
          .map((name) => `/assets/${name}.wasm`)
          .join(' '),
        size: '8',
      })
      expect(page('index.html')).toContain(`<script>${script}</script>`)
    })

    it('does not start the widgets module for a visitor with a saved layout', () => {
      asset('module_0_DashboardEntry-dxh0000.wasm')
      asset('module_1_HomeWidgetsEntry-dxh1111.wasm')

      stampBuild(dist, ['base64-codec'])

      expect(page('index.html')).toContain(
        ' data-skip-when-stored="feature_layout" data-skip="/assets/module_1_HomeWidgetsEntry-dxh1111.wasm">',
      )
    })

    it('names no bridge: starting one with the page delayed its Ready', () => {
      asset('module_1_HomeWidgetsEntry-dxh1111.wasm')
      writeFileSync(join(dist, 'assets', 'module_1_HomeWidgetsEntry-dxh1111.wasm'), '\0bridge-codemirror-dxh9999.js\0')

      expect(homePageEarly()?.later).not.toContain('bridge-codemirror')
    })

    it('names the main module alone when the build holds no widgets module', () => {
      expect(homePageEarly()).toEqual({ content: '/assets/app_bg-dxhaaaa.wasm', later: '', size: '8' })
      expect(page('index.html')).not.toContain('data-skip-when-stored="')
    })

    const rust = (path: string): string => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8')
    /** The keys of a Rust list of `ToolKey::<Variant>`, as the registry's kebab-case keys. */
    const keysIn = (list: string): Array<string> =>
      [...list.matchAll(/ToolKey::(\w+)/g)].map((found) =>
        (found[1] ?? '').replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase(),
      )

    it('lists the Tools crates/ui/src/app/layout.rs shows by default, in its order', () => {
      const defaults = /const DEFAULTS: \[ToolKey; \d+\] = \[([^\]]*)\]/.exec(rust('crates/ui/src/app/layout.rs'))?.[1]

      expect(defaults, 'DEFAULTS was found').toBeDefined()
      expect(HOME_WIDGETS).toEqual(keysIn(defaults ?? ''))
    })

    it('lists the Tools the home-widgets bundle holds, which are the same six', () => {
      const widgets = /pub const WIDGETS: \[ToolKey; \d+\] = \[([^\]]*)\]/.exec(
        rust('crates/bundles/home-widgets/src/lib.rs'),
      )?.[1]

      expect(widgets, 'WIDGETS was found').toBeDefined()
      expect(HOME_WIDGETS).toEqual(keysIn(widgets ?? ''))
    })

    it('skips the widgets module under the key the app saves the dashboard layout under', () => {
      const saved = /pub const FEATURE_LAYOUT: Self = Self\("([^"]+)"\)/.exec(
        rust('crates/registry/src/storage.rs'),
      )?.[1]
      asset('module_0_DashboardEntry-dxh0000.wasm')
      asset('module_1_HomeWidgetsEntry-dxh1111.wasm')

      stampBuild(dist, ['base64-codec'])

      expect(saved, 'FEATURE_LAYOUT was found').toBeDefined()
      expect(page('index.html')).toContain(` data-skip-when-stored="${saved}" `)
    })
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
      console.log(JSON.stringify([EARLY_FETCH_SOURCE, withEarlyFetch('<meta charset="UTF-8">', { content: [], later: [], size: 0 })]))`

    const out = execFileSync(process.execPath, ['--input-type=module', '--eval', print], { cwd: dist, stdio: 'pipe' })
    const [source, html] = JSON.parse(out.toString()) as [string, string]

    expect(html).toContain(`<script>${committed}</script>`)
    expect(source).toBe(`'sha256-${createHash('sha256').update(committed).digest('base64')}'`)
  })
})

describe('_headers', () => {
  it('sends the post-migration CSP with one added source, the hash of the script a Tool page holds, and three headers beside it', () => {
    stampBuild(dist, ['base64-codec'])

    // What a browser hashes: the text between the tags of the stamped page.
    const inline = page('tools/base64-codec/index.html').match(/<script>([\s\S]*?)<\/script>/)?.[1] ?? ''
    const hash = createHash('sha256').update(inline).digest('base64')
    const policy = readFileSync(new URL('../../docs/quality/post-migration-csp.txt', import.meta.url), 'utf8')
      .split('\n')
      .filter((line) => line.trim() !== '' && !line.startsWith('#'))
      .join(' ')
    const scriptSrc = policy.match(/script-src [^;]*/)?.[0] ?? ''
    expect(scriptSrc).toContain("'self'")

    expect(inline).toContain('wasm-early-fetch')
    expect(page('_headers').split('\n').slice(1)).toEqual([
      '/assets/*',
      '  Cache-Control: public, max-age=31536000, immutable',
      '/*',
      `  Content-Security-Policy: ${policy.replace(scriptSrc, `${scriptSrc} 'sha256-${hash}'`)}`,
      '  X-Content-Type-Options: nosniff',
      '  Referrer-Policy: strict-origin-when-cross-origin',
      '  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()',
      '',
    ])
  })

  it('is written when no Tool is ported yet, with the same hash', () => {
    stampBuild(dist, [])

    expect(page('_headers')).toMatch(/script-src [^;]* 'sha256-[A-Za-z0-9+/]{43}=';/)
  })

  it('sets the three headers under the `/*` rule only, never under the cache rule', () => {
    stampBuild(dist, [])

    const [cacheRule, otherRule] = page('_headers').split('\n/*\n')
    expect(cacheRule).not.toMatch(/Referrer-Policy|X-Content-Type-Options|Permissions-Policy/)
    expect(otherRule).toMatch(/^ {2}Content-Security-Policy: /)
    // An indented header line: the host reads a line that is not indented as a path.
    for (const line of (otherRule ?? '').split('\n').filter(Boolean)) expect(line).toMatch(/^ {2}[A-Za-z-]+: /)
  })
})

describe('the page a missing file under assets/ answers with', () => {
  it('is written as assets/404.html, even when no Tool is ported yet', () => {
    stampBuild(dist, [])

    expect(page('assets/404.html')).toBe(renderNotFoundPage())
    expect(page('assets/404.html')).toContain('<title>Not found</title>')
  })

  it('is a few bytes that load and run nothing, so the CSP has nothing to allow for it', () => {
    stampBuild(dist, [])

    const html = page('assets/404.html')
    // asset_names.rs lets the path through at 512 bytes (brotli) or less; the text is far under it.
    expect(Buffer.byteLength(html)).toBeLessThanOrEqual(512)
    expect(html).not.toMatch(/<script|<link|<img|<iframe|<style|\bsrc\s*=|\bhref\s*=|\bon[a-z]+\s*=|https?:|url\(/i)
    expect(html).toContain('<meta name="robots" content="noindex">')
  })

  it('does not change the pages or the other files of assets/', () => {
    stampBuild(dist, ['base64-codec'])

    expect(readdirSync(join(dist, 'assets')).sort()).toEqual([
      '404.html',
      patchedScript(),
      'app_bg-dxhaaaa.wasm',
      'chunk_0_split-dxhbbbb.wasm',
    ])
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
    writeFileSync(join(dist, 'assets', 'app_bg-dxhaaaa.wasm'), moduleBytes())
    writeFileSync(join(dist, 'assets', 'app-dxh2.js'), `${gluedScript('app_bg-dxhaaaa.wasm')};${DX_MAKE_LOAD}`)

    // From another directory: it reads its own checkout, wherever it is run.
    execFileSync(process.execPath, [cli, dist], { cwd: dist, stdio: 'pipe' })

    expect(page('index.html')).toContain('<link rel="canonical" href="https://csr-dev-tools.pages.dev/">')
    expect(page('_headers')).toContain("'sha256-")
    // The names are shortened first, and each page's early fetch names the module that leaves.
    const [main] = readdirSync(join(dist, 'assets')).filter((file) => file.startsWith('app_bg-'))
    expect(main).not.toBe('app_bg-dxhaaaa.wasm')
    expect(page('index.html')).toContain(`content="/assets/${main}"`)
  })

  it('exits non-zero without a build to stamp', () => {
    expect(() => execFileSync(process.execPath, [cli], { stdio: 'pipe' })).toThrow('usage: stamp.ts <dist-dioxus>')
  })
})
