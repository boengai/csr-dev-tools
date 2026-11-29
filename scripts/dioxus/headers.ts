// The Dioxus build's `_headers` (docs/quality/gates.md → "CSP"). It holds the
// post-migration CSP, with the early-fetch script's hash added to script-src,
// and nothing else yet: which other headers the static host sends is not
// decided. serve-dioxus.mjs serves this CSP only when it is exactly that.
import { readFileSync } from 'node:fs'

import { EARLY_FETCH_SOURCE } from './early-fetch.ts'

const policy = (): string =>
  readFileSync(new URL('../../docs/quality/post-migration-csp.txt', import.meta.url), 'utf8')
    .split('\n')
    .filter((line) => line.trim() && !line.startsWith('#'))
    .map((line) => line.trim())
    .join(' ')

export const renderHeaders = (): string => {
  const csp = policy()
  const stamped = csp.replace(/(^|; )(script-src [^;]*)/, (_, start: string, scriptSrc: string) =>
    [start, scriptSrc, ' ', EARLY_FETCH_SOURCE].join(''),
  )
  if (stamped === csp) throw new Error('[stamp] the post-migration CSP has no script-src to add the hash to')
  return `# Written by scripts/dioxus/stamp.ts: do not edit.
/*
  Content-Security-Policy: ${stamped}
`
}
