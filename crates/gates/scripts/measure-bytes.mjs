#!/usr/bin/env node
// Measures a Dioxus build for the byte check (docs/quality/gates.md → "Byte
// ceilings"): each file's brotli size and raw size, and the same-origin files
// each page's HTML loads. The `gates` crate turns this into ceiling rows and
// judges them, and the static host's per-file limit (tests/bytes.rs).
// Usage: node crates/gates/scripts/measure-bytes.mjs <dist-dioxus> > bytes.json
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative, sep } from 'node:path'
import { brotliCompressSync, constants } from 'node:zlib'

const dist = process.argv[2]
if (!dist) {
  process.stderr.write('usage: measure-bytes.mjs <dist-dioxus>\n')
  process.exit(2)
}

/**
 * @param {string} dir
 * @returns {string[]}
 */
const walk = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)],
  )

/** @param {Buffer} bytes */
const brotli = (bytes) =>
  brotliCompressSync(bytes, {
    params: { [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY },
  }).length

// The page loads these at first: a script, an image or media source, a video's poster,
// a stylesheet, preload or icon link, and each module a stamped page fetches early
// (`<meta name="wasm-early-fetch">`, docs/perf/wasm-early-fetch.md). A link to another
// page (`<a href>`) is not a load.
// A quoted attribute may hold `>`, so the tag runs to the first `>` outside quotes.
const LOADING_TAG = /<(script|img|source|link|video|meta)\b(?:[^>"']|"[^"]*"|'[^']*')*>/gi
// A commented-out tag loads nothing.
const HTML_COMMENT = /<!--[\s\S]*?-->/g
// The attribute that names what a tag loads; a video's own `src` streams on play, its poster at once.
/** @type {Record<string, string>} */
const LOADED_BY = { link: 'href', video: 'poster' }
const LOADING_REL = /^(?:stylesheet|modulepreload|preload|icon)$/i
const SITE = 'http://site.invalid'

// One attribute: its name, then a double-quoted, single-quoted or bare value, if any.
const ATTRIBUTE = /([^\s=>"'/]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g

/**
 * A tag's attributes by lower-case name, read in order, so text inside a quoted value is never a name.
 * @param {string} tag
 */
const attributes = (tag) => {
  const body = tag.replace(/^<\w+/, '').replace(/\/?>$/, '')
  return new Map([...body.matchAll(ATTRIBUTE)].map((m) => [/** @type {string} */ (m[1]).toLowerCase(), m[2] ?? m[3] ?? m[4] ?? '']))
}

/**
 * The URLs in a `srcset`, parsed as the HTML spec does: a URL runs to the next whitespace,
 * so a data URL's commas stay inside it, and a comma ends a candidate only after its URL.
 * @param {string} srcset
 * @returns {string[]}
 */
const srcsetUrls = (srcset) => {
  /** @type {string[]} */
  const urls = []
  let rest = srcset
  for (;;) {
    rest = rest.replace(/^[\s,]+/, '')
    if (!rest) return urls
    let url = /** @type {RegExpMatchArray} */ (rest.match(/^\S+/))[0]
    rest = rest.slice(url.length)
    if (url.endsWith(',')) {
      url = url.replace(/,+$/, '')
    } else {
      // Skip the descriptors ("2x", "400w") up to the comma that ends this candidate.
      const end = rest.indexOf(',')
      rest = end < 0 ? '' : rest.slice(end + 1)
    }
    urls.push(url)
  }
}

/**
 * A same-origin URL as a path in the build, or undefined for another origin.
 * @param {string} value
 * @param {string} base
 */
const sitePath = (value, base) => {
  // Relative, root-relative and dx's "/./assets/…" resolve against the page;
  // another origin, protocol-relative "//cdn…" included, is not the site's own bytes.
  const url = new URL(value, base)
  return url.origin === SITE ? decodeURIComponent(url.pathname).slice(1) : undefined
}

/**
 * The same-origin files a page's HTML loads at first, as paths in the build.
 * An image or source with a `srcset` loads one of its candidates (or its `src`);
 * which one depends on the screen, so the largest counts.
 * @param {string} html
 * @param {string} route
 * @param {Record<string, number>} files
 * @returns {string[]}
 */
const firstLoads = (html, route, files) => {
  // The static host redirects "/tools/x" to "/tools/x/" (e2e/perf/pages-server.ts models it,
  // and serve-dioxus.mjs does the same), so a relative URL resolves against the page's directory.
  const base = `${SITE}${route === '/' ? '/' : `${route}/`}`
  // Both groups always take part in a match.
  const tags = /** @type {Iterable<[string, string]>} */ (html.replace(HTML_COMMENT, '').matchAll(LOADING_TAG))
  return [...tags].flatMap(([tag, name]) => {
    const kind = name.toLowerCase()
    const isLink = kind === 'link'
    const parsed = attributes(tag)
    /** @param {string} key */
    const attribute = (key) => parsed.get(key)
    // Every module the meta names is fetched, and one the build does not hold is
    // returned too. Any other meta loads nothing.
    if (kind === 'meta') {
      if (attribute('name') !== 'wasm-early-fetch') return []
      return (attribute('content') ?? '')
        .split(' ')
        .filter(Boolean)
        .map((value) => sitePath(value, base))
        .filter((path) => path !== undefined)
    }
    if (isLink && !(attribute('rel') ?? '').split(/\s+/).some((rel) => LOADING_REL.test(rel))) return []
    const candidates = /** @type {string[]} */ ([
      attribute(LOADED_BY[kind] ?? 'src'),
      ...(isLink ? [] : srcsetUrls(attribute('srcset') ?? '')),
    ])
      .filter(Boolean)
      .map((value) => sitePath(value, base))
      .filter((path) => path !== undefined)
    if (candidates.length === 0) return []
    // A candidate the build does not hold is returned too, so the byte check reports it.
    const missing = candidates.filter((path) => files[path] === undefined)
    const held = candidates.filter((path) => files[path] !== undefined)
    const largest = held.reduce(
      /** @param {string | undefined} best */
      (best, path) => (best === undefined || /** @type {number} */ (files[path]) > /** @type {number} */ (files[best]) ? path : best),
      undefined,
    )
    return [...missing, ...(largest === undefined ? [] : [largest])]
  })
}

// Every file's size first, so a page can pick its largest srcset candidate.
const paths = walk(dist)
  .sort()
  .map((path) => ({ bytes: readFileSync(path), name: relative(dist, path).split(sep).join('/') }))
// A model is in no ceiling row, and brotli spends half a minute on 25 MiB of weights,
// so it stands at its raw size.
const files = Object.fromEntries(
  paths.map(({ bytes, name }) => [name, name.endsWith('.onnx') ? bytes.length : brotli(bytes)]),
)
const raw = Object.fromEntries(paths.map(({ bytes, name }) => [name, bytes.length]))
/** @type {Record<string, string[]>} */
const pages = {}
for (const { bytes, name } of paths) {
  // A page is a file named exactly index.html, not one whose name ends in it.
  if (name !== 'index.html' && !name.endsWith('/index.html')) continue
  const route = `/${name.slice(0, -'index.html'.length)}`.replace(/(.)\/$/, '$1')
  pages[route] = [name, ...new Set(firstLoads(bytes.toString('utf8'), route, files))]
}

process.stdout.write(`${JSON.stringify({ files, raw, pages }, null, 2)}\n`)
