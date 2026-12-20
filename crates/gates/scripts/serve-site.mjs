#!/usr/bin/env node
// Serves a Dioxus build under the post-migration CSP, for the Dioxus
// Playwright project (docs/quality/gates.md → "CSP"). It routes as the repo's
// model of the static host does (e2e/perf/pages-server.ts): a directory URL
// redirects to its trailing slash, and a path with no file gets the root
// index.html, the app shell, except under /assets/: a missing file there gets
// the build's assets/404.html with a 404 (Cloudflare Pages' rule for a
// `404.html` in a subdirectory), so a module that is gone fails to load and is
// not read as the home page.
// The CSP is the policy file's plus one source: the hash of the committed
// early-fetch script, which the stamper inlines in every Tool page. The build's
// `_headers` must hold exactly that CSP, once, for every path, or the server
// does not start. So the run judges what the static host will send, and a build
// cannot loosen the policy. Its fixture is serve-dioxus-fixture.sh.
// Every response carries the CSP, `/assets/*` included, since a worker takes
// its CSP from its own response, not from the page (ADR-0040 §7); the build's
// `_headers` must set it for `/*` for the static host to do the same.
// A violation inside a worker fires on the worker, where the page fixture
// (e2e/parity/csp.ts) cannot listen (docs/quality/gates.md → "CSP"). So a
// script a worker asks for (`Sec-Fetch-Dest: worker`, which is also each module
// it imports) is sent with a one-line listener in front of it, which tells the
// pages of the browser context over a BroadcastChannel. It only listens: the
// worker's code, headers and CSP are the build's. The one other file served
// that is not the build's is the fixture's own violating worker.
// Usage: node crates/gates/scripts/serve-dioxus.mjs <dist-dioxus> <port> <csp-file>
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, realpathSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const [dist, port, cspFile] = process.argv.slice(2)
if (!dist || !port || !cspFile) {
  process.stderr.write('usage: serve-dioxus.mjs <dist-dioxus> <port> <csp-file>\n')
  process.exit(2)
}

const policy = readFileSync(cspFile, 'utf8')
  .split('\n')
  .map((line) => line.trim())
  .filter((line) => line && !line.startsWith('#'))
  .join(' ')

// This checkout's script. The stamper inlines it trimmed, with LF line endings,
// and a browser hashes exactly the text between the tags, after it has read CRLF
// and CR as LF.
const script = readFileSync(new URL('../../../scripts/dioxus/wasm-early-fetch.js', import.meta.url), 'utf8')
  .replace(/\r\n?/g, '\n')
  .trim()
const scriptHash = `'sha256-${createHash('sha256').update(script).digest('base64')}'`
const csp = policy.replace(/(^|; )(script-src [^;]*)/, `$1$2 ${scriptHash}`)

/**
 * `_headers` as the static host reads it, mirroring `readHeaderRules` in
 * e2e/perf/pages-server.ts: a line that is not indented names a path, and each
 * indented `Name: value` line below it is a header of that path. Blank lines and
 * lines that start with `#` are skipped.
 * @param {string} text
 */
const headerRules = (text) => {
  /** @type {{ headers: [string, string][], path: string }[]} */
  const rules = []
  for (const line of text.split('\n')) {
    if (line.trim() === '' || line.startsWith('#')) continue
    if (!/^\s/.test(line)) {
      rules.push({ headers: [], path: line.trim() })
      continue
    }
    const colon = line.indexOf(':')
    rules.at(-1)?.headers.push([line.slice(0, colon).trim().toLowerCase(), line.slice(colon + 1).trim()])
  }
  return rules
}

/**
 * Why `_headers` does not send `csp`, and only it, on every path; undefined when it does.
 * @param {string} path
 */
const headersProblem = (path) => {
  if (csp === policy) return `${cspFile} has no script-src to add the early-fetch hash to`
  if (!existsSync(path)) return 'the build has no _headers: build it with build-dioxus.sh, which stamps it'
  const text = readFileSync(path, 'utf8')
  // Any mention outside a comment: another path's CSP counts too, and a
  // `! Content-Security-Policy` that detaches it.
  const mentions = text
    .split('\n')
    .filter((line) => !line.startsWith('#') && /content-security-policy/i.test(line)).length
  if (mentions !== 1) return `_headers names the CSP ${mentions} times, not once`
  const [held, ...others] = headerRules(text).flatMap((rule) =>
    rule.headers
      .filter(([name]) => name === 'content-security-policy')
      .map(([, value]) => ({ path: rule.path, value })),
  )
  if (!held || others.length > 0) {
    return '_headers sends no CSP: write it as an indented "Content-Security-Policy: …" line under its path'
  }
  if (held.path !== '/*') return '_headers does not set the CSP for every path (/*)'
  if (held.value !== csp) {
    return `_headers holds another CSP than ${cspFile} plus the early-fetch hash\n  wanted: ${csp}\n  holds:  ${held.value}`
  }
  return undefined
}

const problem = headersProblem(join(dist, '_headers'))
if (problem) {
  process.stderr.write(`serve-dioxus: ${problem}\n`)
  process.exit(1)
}

/** @type {Record<string, string>} */
const TYPES = {
  '.css': 'text/css',
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
}

// The worker listener. Idempotent, since each module of a worker gets it. A
// classic worker's "use strict" would no longer lead its script: ours are modules.
const WORKER_PROBE = `if (!self.__cspProbe) { self.__cspProbe = true; const channel = new BroadcastChannel('__cspViolation'); self.addEventListener('securitypolicyviolation', (event) => channel.postMessage(event.effectiveDirective + ' blocked ' + (event.blockedURI || 'inline') + ' in the worker at ' + event.documentURI)) }\n`
// The fixture's own worker, for the must-fail check in e2e/parity/csp.spec.ts.
const VIOLATING_WORKER = '/__csp-fixture/violating-worker.js'
const violatingWorker = new URL('../fixtures/csp/violating-worker.js', import.meta.url)

const root = realpathSync(normalize(dist))
/**
 * Inside the build, after following any symlink.
 * @param {string} path
 */
const inside = (path) => {
  const real = realpathSync(path)
  return real === root || real.startsWith(root + sep)
}
/**
 * What a request URL gets: a file (with its status, 200 unless said), a redirect, or nothing; a URL that does not decode gets nothing.
 * @typedef {{ redirect: string } | { redirect?: undefined, file: string, status?: number }} Served
 * @param {string} url
 * @returns {Served | undefined}
 */
const resolve = (url) => {
  /** @type {string} */
  let pathname
  /** @type {string} */
  let rawPathname
  /** @type {string} */
  let search
  try {
    const parsed = new URL(url, 'http://localhost')
    rawPathname = parsed.pathname
    pathname = decodeURIComponent(rawPathname)
    search = parsed.search
  } catch {
    return undefined
  }
  const path = normalize(join(root, pathname))
  if (path !== root && !path.startsWith(root + sep)) return undefined
  // As the static host does (e2e/perf/pages-server.ts): a directory with an index.html is
  // served at its trailing-slash URL, so its page's relative URLs resolve as in production.
  const directoryIndex = join(path, 'index.html')
  if (!pathname.endsWith('/') && existsSync(directoryIndex) && !statSync(path).isFile()) {
    return inside(directoryIndex) ? { redirect: `${rawPathname}/${search}` } : undefined
  }
  if (existsSync(path) && statSync(path).isFile()) return inside(path) ? { file: path } : undefined
  if (existsSync(directoryIndex)) return inside(directoryIndex) ? { file: directoryIndex } : undefined
  // A missing file under /assets/: the page the stamper writes there, as a 404 (gates.md → "Cache rule for /assets/*").
  const notFound = join(root, 'assets', '404.html')
  if ((pathname === '/assets' || pathname.startsWith('/assets/')) && existsSync(notFound) && inside(notFound)) {
    return { file: notFound, status: 404 }
  }
  // A client route, at any depth: the app shell, never a Tool page above it.
  const shell = join(root, 'index.html')
  return existsSync(shell) && inside(shell) ? { file: shell } : undefined
}

const server = createServer((request, response) => {
  /** @type {Served | undefined} */
  const served = request.url === VIOLATING_WORKER ? { file: fileURLToPath(violatingWorker) } : resolve(request.url ?? '/')
  if (!served) {
    response.writeHead(404).end()
    return
  }
  // A redirect always names its target, so `!== undefined` tells the two kinds apart as a truthy test did.
  if (served.redirect !== undefined) {
    response.writeHead(308, { Location: served.redirect }).end()
    return
  }
  response.writeHead(served.status ?? 200, {
    'Content-Security-Policy': csp,
    'Content-Type': TYPES[extname(served.file)] ?? 'application/octet-stream',
  })
  const body = readFileSync(served.file)
  const isScript = ['.js', '.mjs'].includes(extname(served.file))
  const forWorker = request.headers['sec-fetch-dest'] === 'worker'
  response.end(isScript && forWorker ? Buffer.concat([Buffer.from(WORKER_PROBE), body]) : body)
})
// Loopback only: the test run is the one client.
server.listen(Number(port), '127.0.0.1', () =>
  process.stdout.write(`serving ${dist} on ${/** @type {import('node:net').AddressInfo} */ (server.address()).port} under the post-migration CSP\n`),
)
