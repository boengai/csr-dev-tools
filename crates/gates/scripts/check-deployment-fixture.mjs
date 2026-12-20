// Proves check-deployment.mjs (docs/quality/gates.md → "Production deploy"). Over a
// stand-in build served as Cloudflare Pages serves one (the rules of its
// `_headers`, the home page for a path with no file), the check must pass for a
// faithful site, and fail, naming the problem, for each way the site can go
// wrong: still noindex, another CSP, an alias that has not moved, a missing or
// short file, no immutable rule, a canonical off the production origin.
// Usage: node crates/gates/scripts/check-deployment-fixture.mjs
import { createServer } from 'node:http'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { checkBuild, checkDeployment, readRules } from './check-deployment.mjs'

const CSP = "default-src 'self'; script-src 'self' 'sha256-abc'; worker-src 'self'"
const CACHE = 'public, max-age=31536000, immutable'
/**
 * @param {string} title
 * @param {string} canonical
 * @param {string} [app]
 */
const page = (title, canonical, app = 'app-dxh1') =>
  `<!DOCTYPE html><html><head><title>${title}</title><meta name="robots" content="index, follow" /><link rel="canonical" href="${canonical}"><script src="/assets/${app}.js"></script></head><body><div id="root"></div></body></html>`

/**
 * @param {string} root
 * @param {string} name
 */
const makeDist = (root, name) => {
  const dist = join(root, name)
  for (const dir of ['assets/worker-bcrypt-dxh1', 'favicon', 'tools/hash-generator']) mkdirSync(join(dist, dir), { recursive: true })
  const files = {
    '_headers': `# stand-in\n/assets/*\n  Cache-Control: ${CACHE}\n/*\n  Content-Security-Policy: ${CSP}\n`,
    'assets/app-dxh1.js': 'export const app = 1\n',
    'assets/app_bg-dxh2.wasm': '\0asm-stand-in',
    'assets/modnet-dxh3.onnx': 'x'.repeat(5000),
    'assets/worker-bcrypt-dxh1/entry.js': 'export const worker = 1\n',
    'index.html': page('Home', 'https://example.test/'),
    'manifest.json': '{"name":"stand-in"}\n',
    'favicon/favicon.svg': '<svg></svg>\n',
    'robots.txt': 'User-agent: *\nAllow: /\n',
    'sitemap.xml': '<urlset></urlset>\n',
    'tools/hash-generator/index.html': page('Hash Generator', 'https://example.test/tools/hash-generator/'),
  }
  for (const [path, text] of Object.entries(files)) writeFileSync(join(dist, path), text)
  return dist
}

/** @type {Record<string, string>} */
const TYPES = { '.json': 'application/json', '.svg': 'image/svg+xml', '.js': 'text/javascript', '.onnx': 'application/octet-stream', '.txt': 'text/plain', '.wasm': 'application/wasm', '.xml': 'application/xml' }

/**
 * The faults a case asks the stand-in host for, each by the path it applies to or as a flag.
 * @typedef {{
 *   canonical?: string,
 *   csp?: string,
 *   hang?: string,
 *   metaFirst?: boolean,
 *   missing?: string,
 *   mime?: string,
 *   noCache?: boolean,
 *   noindex?: boolean,
 *   oldAssets?: string,
 *   redirect?: string,
 *   robots?: string,
 *   short?: string,
 *   stale?: boolean,
 *   staleFile?: string,
 * }} Fault
 */

/**
 * The static host: `_headers` applied, `index.html` for what has no file, and the faults a case asks for.
 * @param {string} dist
 * @param {Fault} [fault]
 * @returns {Promise<{ close: () => void, url: string }>}
 */
const serve = (dist, fault = {}) => {
  const rules = readRules(dist)
  return new Promise((resolve) => {
    const server = createServer((request, response) => {
      const { pathname } = new URL(/** @type {string} */ (request.url), 'http://x')
      /** @type {Record<string, string>} */
      const headers = {}
      for (const rule of rules) {
        const prefix = rule.pattern.replace(/\*$/, '')
        if (pathname.startsWith(prefix)) for (const [name, value] of rule.headers) headers[name] = value
      }
      if (fault.hang === pathname) return // never answers
      if (fault.redirect === pathname) {
        response.writeHead(301, { location: 'https://other.test/' })
        return response.end()
      }
      if (fault.noindex) headers['x-robots-tag'] = 'noindex'
      if (fault.robots) headers['x-robots-tag'] = fault.robots
      if (fault.csp) headers['content-security-policy'] = fault.csp
      if (fault.noCache && pathname.startsWith('/assets/')) delete headers['cache-control']
      let file = pathname.endsWith('/') ? `${pathname}index.html` : pathname
      if (fault.missing === pathname) file = '/no-such-file'
      /** @type {Buffer} */
      let body
      try {
        body = readFileSync(join(dist, file))
        if (fault.short === pathname) body = body.subarray(0, 10)
        if (fault.oldAssets === pathname) body = Buffer.from(page('Hash Generator', 'https://example.test/', 'app-dxh0'))
        if (fault.metaFirst && file === '/index.html') body = Buffer.from(page('Home', `http://${request.headers.host}/`).replace('<meta name="robots" content="index, follow" />', '<meta content="noindex" name="robots">'))
        if (fault.canonical && file === '/index.html') body = Buffer.from(page('Home', fault.canonical))
        if (fault.staleFile === pathname) body = Buffer.from('{"name":"previous release"}\n')
        if (fault.stale && file === '/index.html') body = Buffer.from(page('Old home', 'https://example.test/'))
      } catch {
        body = readFileSync(join(dist, 'index.html'))
        file = '/index.html'
      }
      headers['content-type'] = file.endsWith('.html') ? 'text/html; charset=utf-8' : (TYPES[file.slice(file.lastIndexOf('.'))] ?? 'text/plain')
      if (fault.mime === pathname) headers['content-type'] = 'text/plain'
      response.writeHead(200, headers)
      response.end(body)
    })
    server.listen(0, '127.0.0.1', () => resolve({ close: () => { server.close(); server.closeAllConnections() }, url: `http://127.0.0.1:${/** @type {import('node:net').AddressInfo} */ (server.address()).port}` }))
  })
}

const root = mkdtempSync(join(tmpdir(), 'check-deployment-'))
let failed = false
/**
 * @param {string} what
 * @param {boolean} ok
 * @param {string} [detail]
 */
const expect = (what, ok, detail = '') => {
  if (ok) return
  failed = true
  process.stderr.write(`::error::check-deployment.mjs ${what}${detail ? `: ${detail}` : ''}\n`)
}

// `production` and `deployment` are the two sites; a fault applies to the production one.
// The pages name `canonical` as their canonical URL, the production site's own by default.
/**
 * @param {string} name
 * @param {{
 *   canonical?: string,
 *   deploymentFault?: Fault,
 *   fault?: Fault,
 *   options?: { attempts?: number, deadlineMs?: number, delayMs?: number, requestMs?: number },
 *   toolCanonical?: string,
 *   want?: string,
 * }} options
 */
const run = async (name, { canonical, deploymentFault = {}, fault = {}, options = {}, toolCanonical, want }) => {
  const dist = makeDist(root, name)
  const production = await serve(dist, fault)
  const deployment = await serve(dist, deploymentFault)
  for (const path of ['index.html', 'tools/hash-generator/index.html']) {
    const title = path === 'index.html' ? 'Home' : 'Hash Generator'
    const own = path === 'index.html' ? `${production.url}/` : `${production.url}/tools/hash-generator/`
    writeFileSync(join(dist, path), page(title, (path === 'index.html' ? canonical : toolCanonical) ?? own))
  }
  try {
    const problems = await checkDeployment(dist, production.url, deployment.url, { attempts: 2, delayMs: 5, ...options })
    if (want === undefined) expect(`${name}: passes a faithful site`, problems.length === 0, problems.join('; '))
    else expect(`${name}: fails with "${want}"`, problems.some((problem) => problem.includes(want)), problems.join('; ') || 'it passed')
  } finally {
    production.close()
    deployment.close()
  }
}

try {
  await run('faithful', {})
  await run('deployment-noindex', { deploymentFault: { noindex: true } })
  await run('noindex', { fault: { noindex: true }, want: 'would not be indexed' })
  await run('other-csp', { fault: { csp: "default-src 'none'" }, want: 'the CSP is not the one in _headers' })
  await run('stale-alias', { fault: { stale: true }, want: 'does not serve this deployment yet' })
  await run('missing-model', { fault: { missing: '/assets/modnet-dxh3.onnx' }, want: 'answered with an HTML page' })
  await run('short-wasm', { fault: { short: '/assets/app_bg-dxh2.wasm' }, want: 'bytes, the build\'s file has' })
  await run('no-immutable', { fault: { noCache: true }, want: 'cache-control is' })
  await run('canonical-off-origin', { canonical: 'https://other.test/', want: 'is not on the production origin' })
  // A Tool page's canonical is the URL the host serves it at: the one it redirects from is refused, before the upload and live.
  await run('tool-canonical-redirects', { toolCanonical: 'http://127.0.0.1/tools/hash-generator', want: 'is not the URL the page is served at' })
  // A release that changed only a small file must not pass for the one before it.
  await run('stale-manifest', { fault: { staleFile: '/manifest.json' }, want: '/manifest.json: differs from the build' })
  await run('stale-icon', { fault: { staleFile: '/favicon/favicon.svg' }, want: '/favicon/favicon.svg: differs from the build' })
  // A page that keeps its title but loads the previous release's files, a `none` directive, and a rewritten canonical.
  await run('old-tool-assets', { fault: { oldAssets: '/tools/hash-generator/' }, want: 'loads other /assets files' })
  await run('meta-content-first', { fault: { metaFirst: true }, want: 'asks not to be indexed' })
  await run('worker-mime', { fault: { mime: '/assets/worker-bcrypt-dxh1/entry.js' }, want: 'a browser would refuse' })
  await run('robots-none', { fault: { robots: 'none' }, want: 'would not be indexed' })
  await run('other-canonical', { deploymentFault: { canonical: 'https://elsewhere.test/' }, fault: { canonical: 'https://elsewhere.test/' }, want: "canonical is not the build's" })
  // Before the upload: a build whose canonical is off the production origin is refused without any network.
  const offBuild = makeDist(root, 'off-build')
  writeFileSync(join(offBuild, 'index.html'), page('Home', 'https://other.test/'))
  expect('a canonical off the origin is refused before the upload', checkBuild(offBuild, 'https://example.test').some((p) => p.includes('is not on the production origin')))
  expect('a canonical on the origin passes before the upload', checkBuild(makeDist(root, 'on-build'), 'https://example.test').length === 0)
  const redirecting = makeDist(root, 'tool-redirecting')
  writeFileSync(join(redirecting, 'tools/hash-generator/index.html'), page('Hash Generator', 'https://example.test/tools/hash-generator'))
  expect(
    'a Tool canonical that redirects is refused before the upload',
    checkBuild(redirecting, 'https://example.test').some((p) => p.includes('is not the URL the page is served at')),
  )
  // A build without robots.txt cannot be called served.
  const bare = makeDist(root, 'no-robots')
  rmSync(join(bare, 'robots.txt'))
  try {
    await checkDeployment(bare, 'http://127.0.0.1:9', 'http://127.0.0.1:9', { attempts: 1 })
    expect('a build without robots.txt is refused', false, 'it passed')
  } catch (error) {
    expect('a build without robots.txt is refused', /has no robots\.txt/.test(String(error)), String(error))
  }
  // A redirect is a failure, not a page judged at its destination.
  await run('redirect', { fault: { redirect: '/' }, want: 'status 301, not 200' })
  // A stalled site ends at the deadline, with its problems listed, instead of retrying for hours.
  const started = Date.now()
  await run('stalled', { fault: { hang: '/' }, options: { attempts: 50, deadlineMs: 600, delayMs: 20, requestMs: 200 }, want: 'status 0' })
  expect('a stalled site ends at the deadline', Date.now() - started < 5000, `${Date.now() - started} ms`)

  // A count that would run no pass is refused rather than reported as a success.
  for (const attempts of [0, -1, 1.5, Number.NaN]) {
    const dist = makeDist(root, `attempts-${attempts}`)
    try {
      await checkDeployment(dist, 'http://127.0.0.1:9', 'http://127.0.0.1:9', { attempts })
      expect(`${attempts} attempts are refused`, false, 'it passed')
    } catch (error) {
      expect(`${attempts} attempts are refused`, /attempts must be/.test(String(error)), String(error))
    }
  }

  // A `_headers` the check cannot judge is an error, not a pass.
  const dist = makeDist(root, 'two-csp')
  writeFileSync(join(dist, '_headers'), `/*\n  Content-Security-Policy: a\n/*\n  Content-Security-Policy: b\n/assets/*\n  Cache-Control: ${CACHE}\n`)
  const site = await serve(makeDist(root, 'two-csp-site'))
  try {
    await checkDeployment(dist, site.url, site.url, { attempts: 1, delayMs: 1 })
    expect('two CSP rules in _headers are refused', false, 'it passed')
  } catch (error) {
    expect('two CSP rules in _headers are refused', /exactly one/.test(String(error)), String(error))
  } finally {
    site.close()
  }
} finally {
  rmSync(root, { force: true, recursive: true })
}
process.exit(failed ? 1 : 0)
