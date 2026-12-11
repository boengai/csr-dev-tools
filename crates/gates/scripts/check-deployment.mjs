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
// Exit 0 when every check passes, 1 with every failed check listed, 2 on usage.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

/** `_headers` as Cloudflare Pages reads it: a path line, then indented `Name: value` lines. */
export const readRules = (dist) => {
  const rules = []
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

/** The one value `name` has in `pattern`'s rule; a file that sets it twice is not one this check can judge. */
const ruleValue = (rules, pattern, name) => {
  const set = rules.filter((rule) => rule.pattern === pattern && rule.headers.has(name))
  if (set.length !== 1) throw new Error(`_headers must set ${name} in exactly one \`${pattern}\` rule, and it has ${set.length}`)
  return set[0].headers.get(name)
}

const only = (names, pattern, what) => {
  const found = names.filter((name) => pattern.test(name)).sort()
  if (found.length === 0) throw new Error(`the build has no ${what}`)
  return found[0]
}

/** What the folder says the site must serve. */
export const readExpectations = (dist) => {
  const rules = readRules(dist)
  const home = readFileSync(join(dist, 'index.html'), 'utf8')
  const assets = readdirSync(join(dist, 'assets'))
  const tools = readdirSync(join(dist, 'tools')).sort()
  if (tools.length === 0) throw new Error('the build has no Tool page')
  const tool = tools[0]
  const worker = only(assets, /^worker-.*-dxh[0-9a-f]+$/, 'worker folder')
  const file = (path) => ({ bytes: readFileSync(join(dist, path)), path: `/${path}` })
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
    homeTitle: home.match(/<title>([^<]*)<\/title>/)?.[1],
    texts: [file('robots.txt'), file('sitemap.xml')],
    toolPage: `/tools/${tool}/`,
    toolTitle: readFileSync(join(dist, 'tools', tool, 'index.html'), 'utf8').match(/<title>([^<]*)<\/title>/)?.[1],
  }
}

const REQUEST_MS = 120_000

const get = async (base, path, fetcher) => {
  try {
    // A stalled request must fail this attempt, not hold the job until its limit.
    const response = await fetcher(new URL(path, base), { headers: { 'accept-encoding': 'identity' }, signal: AbortSignal.timeout(REQUEST_MS) })
    return { bytes: Buffer.from(await response.arrayBuffer()), headers: response.headers, status: response.status }
  } catch (error) {
    return { bytes: Buffer.alloc(0), error: String(error?.cause?.message ?? error), headers: new Headers(), status: 0 }
  }
}

/**
 * Every problem with one page: it answers, it carries the CSP, and, for a page of the production URL,
 * it may be indexed. The deployment's own URL is not judged for that: whether Pages marks it noindex
 * is not ours to rely on.
 */
const checkPage = (name, page, want, indexable = true) => {
  const problems = []
  if (page.status !== 200) return [`${name}: status ${page.status}${page.error ? ` (${page.error})` : ''}, not 200`]
  const robots = page.headers.get('x-robots-tag') ?? ''
  if (indexable && /noindex/i.test(robots)) problems.push(`${name}: x-robots-tag is "${robots}", so it would not be indexed`)
  const csp = page.headers.get('content-security-policy')
  if (csp !== want.csp) problems.push(`${name}: the CSP is not the one in _headers (${csp === null ? 'none sent' : 'different'})`)
  return problems
}

const checkHtml = (name, page, title, want) => {
  const problems = checkPage(name, page, want)
  if (page.status !== 200) return problems
  const body = page.bytes.toString('utf8')
  if (!body.includes(`<title>${title}</title>`)) problems.push(`${name}: the title is not "${title}"`)
  if (/<meta name="robots"[^>]*noindex/i.test(body)) problems.push(`${name}: the page asks not to be indexed`)
  if (/immutable/i.test(page.headers.get('cache-control') ?? '')) problems.push(`${name}: an HTML page is cached as immutable`)
  return problems
}

/** One pass over the site. `fetcher` is `fetch`, or a stand-in. */
export const checkOnce = async (want, production, deployment, fetcher = fetch) => {
  const problems = []
  const home = await get(production, '/', fetcher)
  problems.push(...checkHtml('production home page', home, want.homeTitle, want))
  if (!want.canonical) problems.push("the build's home page has no canonical link")
  else if (new URL(want.canonical).origin !== new URL(production).origin) {
    problems.push(`the home page's canonical ${want.canonical} is not on the production origin ${new URL(production).origin}`)
  }
  const deployed = await get(deployment, '/', fetcher)
  problems.push(...checkPage('deployment home page', deployed, want, false))
  if (home.status === 200 && deployed.status === 200 && !home.bytes.equals(deployed.bytes)) {
    problems.push('the production URL does not serve this deployment yet: its home page differs from the deployment URL\'s')
  }
  problems.push(...checkHtml('Tool page', await get(production, want.toolPage, fetcher), want.toolTitle, want))
  for (const text of want.texts) {
    const page = await get(production, text.path, fetcher)
    problems.push(...checkPage(text.path, page, want))
    if (page.status === 200 && !page.bytes.equals(text.bytes)) problems.push(`${text.path}: differs from the build's file`)
  }
  for (const file of want.files) {
    const page = await get(production, file.path, fetcher)
    problems.push(...checkPage(file.path, page, want))
    if (page.status !== 200) continue
    const type = page.headers.get('content-type') ?? ''
    if (/text\/html/i.test(type)) problems.push(`${file.path}: answered with an HTML page (a missing file falls back to the home page)`)
    else if (page.bytes.length !== file.length) problems.push(`${file.path}: ${page.bytes.length} bytes, the build's file has ${file.length}`)
    if (page.headers.get('cache-control') !== want.assetsCache) {
      problems.push(`${file.path}: cache-control is "${page.headers.get('cache-control')}", _headers says "${want.assetsCache}"`)
    }
  }
  return problems
}

export const checkDeployment = async (dist, production, deployment, { attempts = 12, delayMs = 10_000, fetcher = fetch } = {}) => {
  if (!existsSync(join(dist, '_headers'))) throw new Error(`${dist} has no _headers`)
  const want = readExpectations(dist)
  let problems = []
  for (let attempt = 1; attempt <= attempts; attempt++) {
    problems = await checkOnce(want, production, deployment, fetcher)
    if (problems.length === 0) return []
    if (attempt < attempts) await new Promise((resolve) => setTimeout(resolve, delayMs))
  }
  return problems
}

const main = async () => {
  const args = process.argv.slice(2)
  const option = (name, fallback) => {
    const at = args.indexOf(name)
    if (at === -1) return fallback
    const [value] = args.splice(at, 2).slice(1)
    return Number(value)
  }
  const attempts = option('--attempts', 12)
  const delayMs = option('--delay-ms', 10_000)
  const [dist, production, deployment] = args
  if (!dist || !/^https?:\/\//.test(production ?? '') || !/^https?:\/\//.test(deployment ?? '')) {
    process.stderr.write('usage: check-deployment.mjs <dist-dioxus> <production-url> <deployment-url> [--attempts N] [--delay-ms N]\n')
    process.exit(2)
  }
  const problems = await checkDeployment(dist, production, deployment, { attempts, delayMs })
  if (problems.length === 0) {
    process.stdout.write(`${production} serves the deployment ${deployment}: indexable, with the CSP and cache rule of ${dist}/_headers\n`)
    return
  }
  for (const problem of problems) process.stderr.write(`::error::${problem}\n`)
  process.exit(1)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main()
