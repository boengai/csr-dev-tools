// The home page's head: crates/app/index.html with the title `dx` writes into
// it from crates/app/Dioxus.toml (ADR-0041).
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

import { type HomeHead, readHomeHead } from './home-head.ts'

const PLACEHOLDER = '<title>{app_title}</title>'

// By directory, not `new URL(…, import.meta.url)`, which jsdom resolves over http.
const appFile = (name: string): string => readFileSync(join(import.meta.dirname, '../../crates/app', name), 'utf8')

export const appPage = (): string => {
  const title = /^title = "([^"\\\n]+)"$/m.exec(appFile('Dioxus.toml'))?.[1]
  if (!title) throw new Error('crates/app/Dioxus.toml has no `title = "…"` line')
  const page = appFile('index.html')
  if (!page.includes(PLACEHOLDER)) throw new Error(`crates/app/index.html has no ${PLACEHOLDER}`)
  return page.replace(PLACEHOLDER, () => `<title>${title}</title>`)
}

export const appHomeHead = (): HomeHead => readHomeHead(appPage())
