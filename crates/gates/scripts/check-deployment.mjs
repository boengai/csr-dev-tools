// The last step of the production deploy (docs/quality/gates.md → "Production
// deploy"): the site that answers is the build that was uploaded, and it may be
// indexed. It compares what the production URL and the deployment's own URL
// serve with the `dist-dioxus` folder that was deployed, so nothing here
// hard-codes the policy: the CSP and the cache rule are read from that
// folder's `_headers`, and the files from the folder itself.
//
// The production URL answers the old deployment for a moment after an upload,
// so the whole check repeats until it passes or the attempts run out.
//
// Usage: node crates/gates/scripts/check-deployment.mjs <dist-dioxus> <production-url> <deployment-url> [--attempts N] [--delay-ms N]
//        node crates/gates/scripts/check-deployment.mjs --build-only <dist-dioxus> <production-url>   (before the upload: needs no network)
// Exit 0 when every check passes, 1 with every failed check listed, 2 on usage.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { pathToFileURL } from 'node:url'

/**
 * @typedef {{ headers: Map<string, string>, pattern: string }} Rule
 * @typedef {{ bytes: Buffer, path: string }} StaticFile
 * @typedef {{ length: number, path: string }} SizedFile
 * @typedef {{
 *   assetsCache: string,
 *   canonical: string | undefined,
 *   csp: string,
 *   files: SizedFile[],
 *   homeAssets: string[],
 *   homeTitle: string | undefined,
 *   statics: StaticFile[],
 *   toolAssets: string[],
 *   toolCanonical: string | undefined,
 *   toolPage: string,
 *   toolTitle: string | undefined,
 * }} Expectations
 * @typedef {typeof fetch} Fetcher
 * @typedef {{ bytes: Buffer, error?: string, headers: Headers, status: number }} Page
 * @typedef {{ deadline: number, fetcher: Fetcher, requestMs: number }} Limits
 */

/**
 * `_headers` as Cloudflare Pages reads it: a path line, then indented `Name: value` lines.
 * @param {string} dist
 */
export const readRules = (dist) => {
  /** @type {Rule[]} */
  const rules = []
  /** @type {Rule | null} */
  let current = null
  for (const line of readFileSync(join(dist, '_headers'), 'utf8').split('\n')) {
    if (!line.trim() || line.trim().startsWith('#')) continue
    if (/^\s/.test(line)) {
      if (!current) throw new Error('_headers has a header before any path')
      const colon = line.indexOf(':')
      current.headers.set(line.slice(0, colon).trim().toLowerCase(), line.slice(colon + 1).trim())
    } else {
      current = { headers: new Map(), pattern: line.trim() }
      rules.push(current)
    }
  }
  return rules
}

/**
 * The one value `name` has in `pattern`'s rule; a file that sets it twice is not one this check can judge.
 * @param {Rule[]} rules
 * @param {string} pattern
 * @param {string} name
 * @returns {string}
 */
const ruleValue = (rules, pattern, name) => {
  const set = rules.filter((rule) => rule.pattern === pattern && rule.headers.has(name))
  if (set.length !== 1) throw new Error(`_headers must set ${name} in exactly one \`${pattern}\` rule, and it has ${set.length}`)
  return /** @type {string} */ (/** @type {Rule} */ (set[0]).headers.get(name))
}

/**
 * Every file of `dist` outside `assets/` and `tools/` that the host serves as it is: robots, sitemap, manifest, icons, licences.
 * @param {string} dist
 */
const staticFiles = (dist) => {
  /** @type {StaticFile[]} */
  const found = []
  /** @param {string} dir */
  const walk = (dir) => {
    for (const entry of readdirSync(join(dist, dir), { withFileTypes: true })) {
      const path = join(dir, entry.name)
      if (entry.isDirectory()) {
        if (dir !== '' || (entry.name !== 'assets' && entry.name !== 'tools')) walk(path)
      } else if (dir !== '' || (entry.name !== '_headers' && entry.name !== 'index.html')) {
        found.push({ bytes: readFileSync(join(dist, path)), path: `/${relative('.', path)}` })
      }
    }
  }
  walk('')
  // Crawlers read these two; a build without one is not one this check can call served.
  for (const required of ['/robots.txt', '/sitemap.xml']) {
    if (!found.some((file) => file.path === required)) throw new Error(`the build has no ${required.slice(1)}`)
  }
  return found.sort((a, b) => a.path.localeCompare(b.path))
}

/**
 * @param {string[]} names
 * @param {RegExp} pattern
 * @param {string} what
 * @returns {string}
 */
const only = (names, pattern, what) => {
  const found = names.filter((name) => pattern.test(name)).sort()
  if (found.length === 0) throw new Error(`the build has no ${what}`)
  return /** @type {string} */ (found[0])
}

/**
 * The `/assets/…` URLs a page loads: a stale page keeps its title and names the previous release's files.
 * @param {string} html
 * @returns {string[]}
 */
const assetUrls = (html) =>
  [...new Set([...html.matchAll(/(?:src|href)="(\/assets\/[^"]+)"/g)].map((match) => /** @type {string} */ (match[1])))].sort()

/**
 * What the folder says the site must serve.
 * @param {string} dist
 * @returns {Expectations}
 */
export const readExpectations = (dist) => {
  const rules = readRules(dist)
  const home = readFileSync(join(dist, 'index.html'), 'utf8')
  const assets = readdirSync(join(dist, 'assets'))
  const tools = readdirSync(join(dist, 'tools')).sort()
  if (tools.length === 0) throw new Error('the build has no Tool page')
  const tool = /** @type {string} */ (tools[0])
  const worker = only(assets, /^worker-.*-dxh[0-9a-f]+$/, 'worker folder')
  /** @param {string} path */
  const sized = (path) => ({ length: statSync(join(dist, path)).size, path: `/${path}` })
  return {
    assetsCache: ruleValue(rules, '/assets/*', 'cache-control'),
    canonical: home.match(/<link rel="canonical" href="([^"]+)"/)?.[1],
    csp: ruleValue(rules, '/*', 'content-security-policy'),
    files: [
      sized(`assets/${only(assets, /^app-dxh[0-9a-f]+\.js$/, 'main script')}`),
      sized(`assets/${only(assets, /^app_bg-dxh[0-9a-f]+\.wasm$/, 'main wasm module')}`),
      sized(`assets/${worker}/entry.js`),
      sized(`assets/${only(assets, /^modnet-dxh[0-9a-f]+\.onnx$/, 'background-removal model')}`),
    ],
    homeAssets: assetUrls(home),
    homeTitle: home.match(/<title>([^<]*)<\/title>/)?.[1],
    statics: staticFiles(dist),
    toolAssets: assetUrls(readFileSync(join(dist, 'tools', tool, 'index.html'), 'utf8')),
    toolCanonical: readFileSync(join(dist, 'tools', tool, 'index.html'), 'utf8').match(/<link rel="canonical" href="([^"]+)"/)?.[1],
    toolPage: `/tools/${tool}/`,
    toolTitle: readFileSync(join(dist, 'tools', tool, 'index.html'), 'utf8').match(/<title>([^<]*)<\/title>/)?.[1],
  }
}

/** What the browser needs a script and a module to be served as. */
/** @type {Record<string, RegExp>} */
const MIME = { '.js': /javascript/i, '.wasm': /^application\/wasm\b/i }

const REQUEST_MS = 30_000
const DEADLINE_MS = 20 * 60_000

/**
 * One request. It never follows a redirect, so the page judged is the one the URL itself serves; it ends at its own limit or the whole check's `deadline`, whichever is first.
 * @param {string} base
 * @param {string} path
 * @param {Limits} limits
 * @returns {Promise<Page>}
 */
const get = async (base, path, { deadline, fetcher, requestMs }) => {
  const left = deadline - Date.now()
  if (left <= 0) return { bytes: Buffer.alloc(0), error: 'the check ran out of time', headers: new Headers(), status: 0 }
  try {
    const response = await fetcher(new URL(path, base), {
      headers: { 'accept-encoding': 'identity' },
      redirect: 'manual',
      signal: AbortSignal.timeout(Math.min(requestMs, left)),
    })
    return { bytes: Buffer.from(await response.arrayBuffer()), headers: response.headers, status: response.status }
  } catch (error) {
    return { bytes: Buffer.alloc(0), error: String(/** @type {{ cause?: { message?: unknown } } | undefined} */ (error)?.cause?.message ?? error), headers: new Headers(), status: 0 }
  }
}

/**
 * Every problem with one page: it answers, it carries the CSP, and, for a page of the production URL,
 * it may be indexed. The deployment's own URL is not judged for that: whether Pages marks it noindex
 * is not ours to rely on.
 * @param {string} name
 * @param {Page} page
 * @param {Expectations} want
 * @param {boolean} [indexable]
 * @returns {string[]}
 */
const checkPage = (name, page, want, indexable = true) => {
  /** @type {string[]} */
  const problems = []
  if (page.status !== 200) return [`${name}: status ${page.status}${page.error ? ` (${page.error})` : ''}, not 200`]
  const robots = page.headers.get('x-robots-tag') ?? ''
  if (indexable && /\b(?:noindex|none)\b/i.test(robots)) problems.push(`${name}: x-robots-tag is "${robots}", so it would not be indexed`)
  const csp = page.headers.get('content-security-policy')
  if (csp !== want.csp) problems.push(`${name}: the CSP is not the one in _headers (${csp === null ? 'none sent' : 'different'})`)
  return problems
}

/**
 * @param {string} name
 * @param {Page} page
 * @param {string | undefined} title
 * @param {string[]} assets
 * @param {Expectations} want
 */
const checkHtml = (name, page, title, assets, want) => {
  const problems = checkPage(name, page, want)
  if (page.status !== 200) return problems
  const body = page.bytes.toString('utf8')
  if (!body.includes(`<title>${title}</title>`)) problems.push(`${name}: the title is not "${title}"`)
  const robotsMeta = (body.match(/<meta\b[^>]*>/gi) ?? []).some((tag) => /\bname=["']?robots\b/i.test(tag) && /\bcontent=["'][^"']*\b(?:noindex|none)\b/i.test(tag))
  if (robotsMeta) problems.push(`${name}: the page asks not to be indexed`)
  if (/immutable/i.test(page.headers.get('cache-control') ?? '')) problems.push(`${name}: an HTML page is cached as immutable`)
  if (assetUrls(body).join('\n') !== assets.join('\n')) problems.push(`${name}: it loads other /assets files than the build's page does (an earlier release)`)
  return problems
}

/**
 * The build's canonical must be on the production origin, where saved inputs live (ADR-0032 §9), and a Tool page's
 * must be the URL the page is served at, which the host answers with a 200 and not a redirect (`/tools/<key>` is a
 * 308 to `/tools/<key>/`). Needs no network.
 * @param {Expectations} want
 * @param {string} production
 * @returns {string[]}
 */
const canonicalProblems = (want, production) => {
  if (!want.canonical) return ["the build's home page has no canonical link"]
  if (new URL(want.canonical).origin !== new URL(production).origin) {
    return [`the home page's canonical ${want.canonical} is not on the production origin ${new URL(production).origin}`]
  }
  if (!want.toolCanonical) return [`the build's Tool page ${want.toolPage} has no canonical link`]
  const served = new URL(want.toolPage, production).href
  if (want.toolCanonical !== served) {
    return [`the Tool page's canonical ${want.toolCanonical} is not the URL the page is served at, ${served}`]
  }
  return []
}

/**
 * What can be judged before the upload, so a build that would be wrong is never published.
 * @param {string} dist
 * @param {string} production
 */
export const checkBuild = (dist, production) => {
  if (!existsSync(join(dist, '_headers'))) throw new Error(`${dist} has no _headers`)
  return canonicalProblems(readExpectations(dist), production)
}

/**
 * One pass over the site. `fetcher` is `fetch`, or a stand-in.
 * @param {Expectations} want
 * @param {string} production
 * @param {string} deployment
 * @param {Partial<Limits>} [limits]
 * @returns {Promise<string[]>}
 */
export const checkOnce = async (want, production, deployment, { deadline = Infinity, fetcher = fetch, requestMs = REQUEST_MS } = {}) => {
  /** @type {string[]} */
  const problems = []
  /**
   * @param {string} base
   * @param {string} path
   */
  const send = (base, path) => get(base, path, { deadline, fetcher, requestMs })
  const home = await send(production, '/')
  problems.push(...checkHtml('production home page', home, want.homeTitle, want.homeAssets, want))
  if (home.status === 200 && want.canonical && home.bytes.toString('utf8').match(/<link rel="canonical" href="([^"]+)"/)?.[1] !== want.canonical) {
    problems.push(`the production home page's canonical is not the build's ${want.canonical}`)
  }
  problems.push(...canonicalProblems(want, production))
  const deployed = await send(deployment, '/')
  problems.push(...checkPage('deployment home page', deployed, want, false))
  if (home.status === 200 && deployed.status === 200 && !home.bytes.equals(deployed.bytes)) {
    problems.push('the production URL does not serve this deployment yet: its home page differs from the deployment URL\'s')
  }
  const tool = await send(production, want.toolPage)
  problems.push(...checkHtml('Tool page', tool, want.toolTitle, want.toolAssets, want))
  if (tool.status === 200 && tool.bytes.toString('utf8').match(/<link rel="canonical" href="([^"]+)"/)?.[1] !== want.toolCanonical) {
    problems.push(`the production Tool page's canonical is not the build's ${want.toolCanonical}`)
  }
  for (const text of want.statics) {
    const page = await send(production, text.path)
    problems.push(...checkPage(text.path, page, want))
    if (page.status === 200 && !page.bytes.equals(text.bytes)) problems.push(`${text.path}: differs from the build's file`)
  }
  // The model is 25 MB and a pass repeats while the alias catches up: fetch the files once the pages agree.
  if (problems.length > 0) return problems
  for (const file of want.files) {
    const page = await send(production, file.path)
    problems.push(...checkPage(file.path, page, want))
    if (page.status !== 200) continue
    const type = page.headers.get('content-type') ?? ''
    if (/text\/html/i.test(type)) problems.push(`${file.path}: answered with an HTML page (a missing file falls back to the home page)`)
    else if (MIME[file.path.slice(file.path.lastIndexOf('.'))] && !(/** @type {RegExp} */ (MIME[file.path.slice(file.path.lastIndexOf('.'))])).test(type)) {
      // A module worker and streaming compilation both refuse a file served with another type.
      problems.push(`${file.path}: content-type is "${type}", which a browser would refuse for it`)
    } else if (page.bytes.length !== file.length) problems.push(`${file.path}: ${page.bytes.length} bytes, the build's file has ${file.length}`)
    if (page.headers.get('cache-control') !== want.assetsCache) {
      problems.push(`${file.path}: cache-control is "${page.headers.get('cache-control')}", _headers says "${want.assetsCache}"`)
    }
  }
  return problems
}

/**
 * @param {string} dist
 * @param {string} production
 * @param {string} deployment
 * @param {{ attempts?: number, deadlineMs?: number, delayMs?: number, fetcher?: Fetcher, requestMs?: number }} [options]
 * @returns {Promise<string[]>}
 */
export const checkDeployment = async (
  dist,
  production,
  deployment,
  { attempts = 12, deadlineMs = DEADLINE_MS, delayMs = 10_000, fetcher = fetch, requestMs = REQUEST_MS } = {},
) => {
  // A count that is not a whole number of at least one would run no pass and report success.
  if (!Number.isInteger(attempts) || attempts < 1) throw new Error(`attempts must be a whole number of at least 1, not ${attempts}`)
  if (!Number.isFinite(delayMs) || delayMs < 0) throw new Error(`delay-ms must be a number of at least 0, not ${delayMs}`)
  if (!existsSync(join(dist, '_headers'))) throw new Error(`${dist} has no _headers`)
  const want = readExpectations(dist)
  const deadline = Date.now() + deadlineMs
  /** @type {string[]} */
  let problems = []
  for (let attempt = 1; attempt <= attempts; attempt++) {
    problems = await checkOnce(want, production, deployment, { deadline, fetcher, requestMs })
    if (problems.length === 0) return []
    if (attempt < attempts && Date.now() + delayMs < deadline) await new Promise((resolve) => setTimeout(resolve, delayMs))
    else break
  }
  return problems
}

const main = async () => {
  const args = process.argv.slice(2)
  if (args[0] === '--build-only') {
    const [, dist, production] = args
    if (!dist || !/^https?:\/\//.test(production ?? '')) {
      process.stderr.write('usage: check-deployment.mjs --build-only <dist-dioxus> <production-url>\n')
      process.exit(2)
    }
    // `production` is a URL here: the usage check above refused anything else.
    const problems = checkBuild(dist, /** @type {string} */ (production))
    for (const problem of problems) process.stderr.write(`::error::${problem}\n`)
    if (problems.length > 0) process.exit(1)
    process.stdout.write(`${dist} names a canonical URL on ${production}\n`)
    return
  }
  /**
   * @param {string} name
   * @param {number} fallback
   */
  const option = (name, fallback) => {
    const at = args.indexOf(name)
    if (at === -1) return fallback
    const [value] = args.splice(at, 2).slice(1)
    return Number(value)
  }
  const attempts = option('--attempts', 12)
  const delayMs = option('--delay-ms', 10_000)
  const [dist, production, deployment] = args
  if (!Number.isInteger(attempts) || attempts < 1 || !Number.isFinite(delayMs) || delayMs < 0 || !dist || !/^https?:\/\//.test(production ?? '') || !/^https?:\/\//.test(deployment ?? '')) {
    process.stderr.write('usage: check-deployment.mjs <dist-dioxus> <production-url> <deployment-url> [--attempts N] [--delay-ms N]\n')
    process.exit(2)
  }
  // Both are URLs here: the usage check above refused anything else.
  const problems = await checkDeployment(dist, /** @type {string} */ (production), /** @type {string} */ (deployment), {
    attempts,
    delayMs,
  })
  if (problems.length === 0) {
    process.stdout.write(`${production} serves the deployment ${deployment}: indexable, with the CSP and cache rule of ${dist}/_headers\n`)
    return
  }
  for (const problem of problems) process.stderr.write(`::error::${problem}\n`)
  process.exit(1)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main()
