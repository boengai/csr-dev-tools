// Writes crates/registry/src/generated.rs from tool-routes.ts, site.ts and
// crates/app/index.html (ADR-0035 §6).
// Usage: node scripts/dioxus/generate-registry.ts
import { writeFileSync } from 'node:fs'

import { appHomeHead } from './app-home-head.ts'
import { renderRegistry } from './registry.ts'
import { CATEGORY_ORDER, RENAMED_KEYS, SITE_ORIGIN } from './site.ts'
import { TOOL_ROUTES } from './tool-routes.ts'

writeFileSync(
  new URL('../../crates/registry/src/generated.rs', import.meta.url),
  renderRegistry(TOOL_ROUTES, {
    categoryOrder: CATEGORY_ORDER,
    homeHead: appHomeHead(),
    renamedKeys: RENAMED_KEYS,
    siteOrigin: SITE_ORIGIN,
  }),
)
