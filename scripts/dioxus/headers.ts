// The Dioxus build's `_headers` (docs/quality/gates.md → "CSP", "Cache rule for
// /assets/*"). It holds the post-migration CSP, with the early-fetch script's
// hash added to script-src, and React's one cache rule, `/assets/*` immutable.
// Which other headers the static host sends is not decided (#971).
// serve-dioxus.mjs serves this CSP only when it is exactly that.
import { readFileSync } from 'node:fs'

import { EARLY_FETCH_SOURCE } from './early-fetch.ts'

/** React's rule (`public/_headers`): a hashed name never changes in place. */
const CACHE_RULE = `/assets/*
  Cache-Control: public, max-age=31536000, immutable`

const policy = (): string =>
  readFileSync(new URL('../../docs/quality/post-migration-csp.txt', import.meta.url), 'utf8')
    .split('\n')
    .filter((line) => line.trim() && !line.startsWith('#'))
    .map((line) => line.trim())
    .join(' ')

export const renderHeaders = (): string => {
  const csp = policy()
  const stamped = csp.replace(/(^|; )(script-src [^;]*)/, (directive) => `${directive} ${EARLY_FETCH_SOURCE}`)
  if (stamped === csp) throw new Error('[stamp] the post-migration CSP has no script-src to add the hash to')
  // Safe only while every file under /assets/ has a content hash in its name or its folder's:
  // the byte check fails the build otherwise (gates.md → "Cache rule for /assets/*").
  // A file under /assets/ matches both rules and gets both headers (the host merges rules),
  // so the CSP stays on workers and the model.
  return `# Written by scripts/dioxus/stamp.ts: do not edit.
${CACHE_RULE}
/*
  Content-Security-Policy: ${stamped}
`
}
