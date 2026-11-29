import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

import { describe, expect, it } from 'vitest'

import { CATEGORY_ORDER, RENAMED_KEYS, SITE_ORIGIN } from './site'
import { TOOL_ROUTES } from './tool-routes'

describe('site constants', () => {
  it('loads under plain Node, without Vite or the @/ alias', () => {
    // The Dioxus registry generator imports this file with Node itself.
    const url = new URL('./site.ts', import.meta.url).href
    const script = `const m = await import(${JSON.stringify(url)}); console.log(JSON.stringify([m.CATEGORY_ORDER, [...m.RENAMED_KEYS], m.SITE_ORIGIN]))`
    const output = execFileSync(process.execPath, ['--input-type=module', '-e', script], {
      cwd: fileURLToPath(new URL('../..', import.meta.url)),
      encoding: 'utf8',
    })
    expect(JSON.parse(output)).toEqual([CATEGORY_ORDER, [...RENAMED_KEYS], SITE_ORIGIN])
  })

  it('orders every category a tool uses, once each', () => {
    const used = new Set(TOOL_ROUTES.map(({ category }) => category))
    expect(new Set(CATEGORY_ORDER).size).toBe(CATEGORY_ORDER.length)
    expect([...used].filter((category) => !CATEGORY_ORDER.includes(category))).toEqual([])
  })

  it('renames only to current tool keys', () => {
    const keys = new Set<string>(TOOL_ROUTES.map(({ key }) => key))
    expect([...RENAMED_KEYS.values()].filter((key) => !keys.has(key))).toEqual([])
    expect([...RENAMED_KEYS.keys()].filter((key) => keys.has(key))).toEqual([])
  })

  it('is an https origin with no path or trailing slash', () => {
    expect(new URL(SITE_ORIGIN).origin).toBe(SITE_ORIGIN)
    expect(SITE_ORIGIN).toMatch(/^https:\/\//)
  })
})
