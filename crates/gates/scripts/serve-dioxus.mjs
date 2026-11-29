#!/usr/bin/env node
// Serves a Dioxus build under the post-migration CSP, for the Dioxus
// Playwright project (docs/quality/gates.md → "CSP"). It routes as the repo's
// model of the static host does (e2e/perf/pages-server.ts): a directory URL
// redirects to its trailing slash, and a path with no file gets the root
// index.html, the app shell.
// The CSP is the policy file's plus one source: the hash of the committed
// early-fetch script, which the stamper inlines in every Tool page. The build's
// `_headers` must hold exactly that CSP, once, for every path, or the server
// does not start. So the run judges what the static host will send, and a build
// cannot loosen the policy. Its fixture is serve-dioxus-fixture.sh.
// Usage: node crates/gates/scripts/serve-dioxus.mjs <dist-dioxus> <port> <csp-file>
import { createHash } from 'node:crypto'
import { existsSync, readFileSync, realpathSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize, sep } from 'node:path'

const [dist, port, cspFile] = process.argv.slice(2)
if (!dist || !port || !cspFile) {
  process.stderr.write('usage: serve-dioxus.mjs <dist-dioxus> <port> <csp-file>\n')
  process.exit(2)
}

/** A file's lines but for the blank ones and the `#` comments. */
const lines = (path) =>
  readFileSync(path, 'utf8')
    .split('\n')
    .filter((line) => line.trim() && !line.trim().startsWith('#'))

const policy = lines(cspFile)
  .map((line) => line.trim())
  .join(' ')

// This checkout's script. The stamper inlines it trimmed, with LF line endings,
// and a browser hashes exactly the text between the tags, after it has read CRLF
// and CR as LF.
const script = readFileSync(new URL('../../../scripts/dioxus/wasm-early-fetch.js', import.meta.url), 'utf8')
  .replace(/\r\n?/g, '\n')
  .trim()
const scriptHash = `'sha256-${createHash('sha256').update(script).digest('base64')}'`
const csp = policy.replace(/(^|; )(script-src [^;]*)/, `$1$2 ${scriptHash}`)

/** Why `_headers` does not send `csp`, and only it, on every path; undefined when it does. */
const headersProblem = (path) => {
  if (csp === policy) return `${cspFile} has no script-src to add the early-fetch hash to`
  if (!existsSync(path)) return 'the build has no _headers: build it with build-dioxus.sh, which stamps it'
  const held = lines(path)
  // Any mention: another path's CSP counts too, and a `! Content-Security-Policy` that detaches it.
  const mentions = held.flatMap((line, index) => (/content-security-policy/i.test(line) ? [index] : []))
  if (mentions.length !== 1) return `_headers names the CSP ${mentions.length} times, not once`
  const [at] = mentions
  // A header's path is the nearest line above it that is not indented.
  if (
    held
      .slice(0, at)
      .findLast((line) => !/^\s/.test(line))
      ?.trim() !== '/*'
  ) {
    return '_headers does not set the CSP for every path (/*)'
  }
  if (held[at].trim() !== `Content-Security-Policy: ${csp}`) {
    return `_headers holds another CSP than ${cspFile} plus the early-fetch hash\n  wanted: ${csp}\n  holds:  ${held[at].trim()}`
  }
  return undefined
}

const problem = headersProblem(join(dist, '_headers'))
if (problem) {
  process.stderr.write(`serve-dioxus: ${problem}\n`)
  process.exit(1)
}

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

const root = realpathSync(normalize(dist))
/** Inside the build, after following any symlink. */
const inside = (path) => {
  const real = realpathSync(path)
  return real === root || real.startsWith(root + sep)
}
/** What a request URL gets: a file, a redirect, or nothing; a URL that does not decode gets nothing. */
const resolve = (url) => {
  let pathname
  let rawPathname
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
  // A client route, at any depth: the app shell, never a Tool page above it.
  const shell = join(root, 'index.html')
  return existsSync(shell) && inside(shell) ? { file: shell } : undefined
}

const server = createServer((request, response) => {
  const served = resolve(request.url ?? '/')
  if (!served) {
    response.writeHead(404).end()
    return
  }
  if (served.redirect) {
    response.writeHead(308, { Location: served.redirect }).end()
    return
  }
  response.writeHead(200, {
    'Content-Security-Policy': csp,
    'Content-Type': TYPES[extname(served.file)] ?? 'application/octet-stream',
  })
  response.end(readFileSync(served.file))
})
// Loopback only: the test run is the one client.
server.listen(Number(port), '127.0.0.1', () =>
  process.stdout.write(`serving ${dist} on ${server.address().port} under the post-migration CSP\n`),
)
