// Writes crates/registry/src/generated.rs from tool-routes.ts, site.ts and
// index.html (ADR-0035 §6).
// Usage: node scripts/dioxus/generate-registry.ts
import { readFileSync, writeFileSync } from 'node:fs'

import { CATEGORY_ORDER, RENAMED_KEYS, SITE_ORIGIN } from '../../src/constants/site.ts'
import { TOOL_ROUTES } from '../../src/constants/tool-routes.ts'
import { readHomeHead } from './home-head.ts'
import { renderRegistry } from './registry.ts'

const homeHead = readHomeHead(readFileSync(new URL('../../index.html', import.meta.url), 'utf8'))

writeFileSync(
  new URL('../../crates/registry/src/generated.rs', import.meta.url),
  renderRegistry(TOOL_ROUTES, {
    categoryOrder: CATEGORY_ORDER,
    homeHead,
    renamedKeys: RENAMED_KEYS,
    siteOrigin: SITE_ORIGIN,
  }),
)
