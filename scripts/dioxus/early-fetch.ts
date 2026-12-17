// The early download of a Tool page (docs/perf/wasm-early-fetch.md, ADR-0035 §7):
// a <meta> naming the modules, then wasm-early-fetch.js inline, which fetches the
// first at once and the rest as the first finishes, and hands each response to
// dx's loader. A CodeMirror bridge the Tool's module names is preloaded the same way.
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'

/**
 * The route module is named in `content`, which the byte check counts as the page's own bytes,
 * only up to this size, uncompressed. A larger one is named in `data-later`, which it does not.
 */
const ROUTE_MODULE_LIMIT = 128 * 1024

// The inline script, byte for byte on every page, so one hash covers them all.
// A browser reads CRLF and CR in a page as LF before it hashes the script, so a
// checkout with those line endings must not carry them into the page or the hash.
const SCRIPT = readFileSync(new URL('./wasm-early-fetch.js', import.meta.url), 'utf8')
  .replace(/\r\n?/g, '\n')
  .trim()

/** The `script-src` source that allows the inline script, and no other. */
export const EARLY_FETCH_SOURCE = `'sha256-${createHash('sha256').update(SCRIPT).digest('base64')}'`

const CHARSET = /<meta charset="[^"]*"\s*\/?>/i

/** dx's PascalCase for a Tool key, plus `Entry`: the function its loader loads. */
const entryOf = (key: string): string =>
  `${key
    .split('-')
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join('')}Entry`

/** The modules and scripts a Tool's page starts early. */
export type EarlyFetch = {
  /** The main module, which starts at the page's first tag, and the Tool's own when it is small. */
  content: Array<string>
  /** Started once the main module has about one round trip left to download. */
  later: Array<string>
  /** The main module's size, uncompressed, which the script counts its download against. */
  size: number
  /** Modules the script does not start when a value is saved under `key` (the dashboard's saved layout). */
  skipWhenStored?: { key: string; urls: Array<string> }
}

const BRIDGE = /bridge-codemirror(?:-lang)?-dxh[0-9a-f]+\.js/g

export const mainModule = (files: ReadonlyArray<string>): string => {
  const [main, ...otherMains] = files.filter((file) => /^app_bg-dxh[0-9a-f]+\.wasm$/.test(file))
  if (!main || otherMains.length > 0) {
    throw new Error(`[stamp] the build has ${main ? otherMains.length + 1 : 0} main modules, not one`)
  }
  return main
}

/** The module of the loader named `Entry`, or none when the build emits no such file. */
const moduleOf = (files: ReadonlyArray<string>, entry: string): string | undefined => {
  const pattern = new RegExp(`^module_\\d+_${entry}-dxh[0-9a-f]+\\.wasm$`)
  const [module, ...others] = files.filter((file) => pattern.test(file))
  if (others.length > 0) throw new Error(`[stamp] the build has ${others.length + 1} modules for ${entry}`)
  return module
}

/** The CodeMirror bridges a module names, as the paths they are served at. */
const bridgesOf = (dist: string, module: string | undefined): Array<string> =>
  module
    ? [
        ...new Set(
          readFileSync(join(dist, 'assets', module))
            .toString('latin1')
            .match(BRIDGE) ?? [],
        ),
      ].map((file) => `/assets/${file}`)
    : []

/**
 * What a Tool's page starts early: the main module, the Tool's own when it is
 * small enough, and for later the Tool's own when it is not, and the CodeMirror
 * bridge it names (the editor that Ready waits for). dx names a module's file
 * for the function it loads, `module_<n>_<Entry>-dxh<hex>.wasm`. A Tool with no
 * such file gets the main module alone: the byte check is what fails a Tool
 * that emits none. A module's data holds the path of each asset it uses, so
 * the bridge is found by reading the Tool's module.
 */
export const earlyModules = (dist: string, key: string): EarlyFetch => {
  const files = readdirSync(join(dist, 'assets'))
  const main = mainModule(files)
  const route = moduleOf(files, entryOf(key))
  const small = route && statSync(join(dist, 'assets', route)).size <= ROUTE_MODULE_LIMIT
  return {
    content: [main, ...(small ? [route] : [])].map((file) => `/assets/${file}`),
    later: [...(route && !small ? [`/assets/${route}`] : []), ...bridgesOf(dist, route)],
    size: statSync(join(dist, 'assets', main)).size,
  }
}

/** The one module the six default widgets' Tools share: `HomeWidgetsEntry` of crates/bundles/home-widgets. */
const HOME_MODULE = 'HomeWidgetsEntry'

/** What the dashboard shows when nothing is saved: `DEFAULTS` in crates/ui/src/app/layout.rs. */
export const HOME_WIDGETS = [
  'json-formatter',
  'uuid-generator',
  'base64-codec',
  'jwt-decoder',
  'unix-timestamp',
  'regex-tester',
]

/**
 * What the home page starts early: the main module at once, and once it is nearly
 * down the dashboard's module and the one module the six default widgets share.
 * A visitor with a saved layout may show other Tools, so the script does not start
 * the widgets module for one (`data-skip-when-stored`). None of them is counted in
 * the page's row (`data-later`, which the byte check skips).
 * No CodeMirror bridge: starting it with the page cost the home page's Ready about 500 ms.
 */
export const homeEarly = (dist: string): EarlyFetch => {
  const files = readdirSync(join(dist, 'assets'))
  const main = mainModule(files)
  const widgets = moduleOf(files, HOME_MODULE)
  const modules = [moduleOf(files, 'DashboardEntry'), widgets]
  return {
    content: [`/assets/${main}`],
    later: modules.filter((file): file is string => file !== undefined).map((file) => `/assets/${file}`),
    size: statSync(join(dist, 'assets', main)).size,
    skipWhenStored: widgets ? { key: 'feature_layout', urls: [`/assets/${widgets}`] } : undefined,
  }
}

const linksIn = (html: string): Array<string> => html.match(/<link\b[^>]*>/gi) ?? []

/** The keywords of a tag's `rel`, double-quoted, single-quoted or bare. */
const relsOf = (link: string): Array<string> => {
  const value = /\srel\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/i.exec(link)
  return (value?.[1] ?? value?.[2] ?? value?.[3] ?? '').toLowerCase().split(/\s+/)
}

/** What dx's page must be for a stamped copy of it to work. */
export const checkPage = (html: string): void => {
  // The tags are found in the text, so a commented-out charset or head tag would
  // pass for the live one. The template is ours, so it holds no comment.
  if (html.includes('<!--')) throw new Error('[stamp] index.html holds an HTML comment: remove it from the template')
  const charset = CHARSET.exec(html)
  if (!charset) throw new Error('[stamp] index.html has no <meta charset> to put the early fetch after')
  // A script below a stylesheet waits for that stylesheet.
  if (linksIn(html.slice(0, charset.index)).some((link) => relsOf(link).includes('stylesheet'))) {
    throw new Error('[stamp] index.html links a stylesheet ahead of <meta charset>')
  }
  // WebKit downloads a preloaded module a second time.
  const preloads = linksIn(html).filter((link) =>
    relsOf(link).some((rel) => rel === 'preload' || rel === 'modulepreload'),
  )
  if (preloads.some((link) => /\.wasm\b/i.test(link))) {
    throw new Error('[stamp] index.html preloads a .wasm file')
  }
  if (!html.includes('</head>')) throw new Error('[stamp] index.html has no </head>')
  if (!html.includes('<div id="root"></div>')) throw new Error('[stamp] index.html has no empty #root')
}

/** The page with `early` fetched, straight after its `<meta charset>`. */
export const withEarlyFetch = (html: string, { content, later, size, skipWhenStored }: EarlyFetch): string => {
  const rest = later.length > 0 ? ` data-later="${later.join(' ')}"` : ''
  const skip = skipWhenStored
    ? ` data-skip-when-stored="${skipWhenStored.key}" data-skip="${skipWhenStored.urls.join(' ')}"`
    : ''
  const meta = `<meta name="wasm-early-fetch" content="${content.join(' ')}" data-size="${size}"${rest}${skip}>`
  return html.replace(CHARSET, (charset) => `${charset}${meta}<script>${SCRIPT}</script>`)
}
