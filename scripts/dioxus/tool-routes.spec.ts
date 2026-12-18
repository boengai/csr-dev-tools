import { existsSync } from 'node:fs'

import { describe, expect, it } from 'vitest'

import { TOOL_ROUTES, toolCanonicalPath, toolRoutePath } from './tool-routes.ts'

describe('TOOL_ROUTES', () => {
  it('derives routePath from the key', () => {
    for (const route of TOOL_ROUTES) expect(route.routePath).toBe(`/tools/${route.key}`)
    expect(toolRoutePath('json-formatter')).toBe('/tools/json-formatter')
  })

  it('derives canonicalPath as the routePath with a trailing slash, the URL the host serves with a 200', () => {
    for (const route of TOOL_ROUTES) expect(route.canonicalPath).toBe(`${route.routePath}/`)
    expect(toolCanonicalPath('json-formatter')).toBe('/tools/json-formatter/')
  })

  it('defaults seo.title to "<name> - CSR Dev Tools"', () => {
    const route = TOOL_ROUTES.find((r) => r.key === 'aes-encrypt-decrypt')
    expect(route?.seo.title).toBe('AES Encrypt/Decrypt - CSR Dev Tools')
  })

  it('keeps an explicit seo.title override', () => {
    const route = TOOL_ROUTES.find((r) => r.key === 'http-status-codes')
    expect(route?.seo.title).toBe('HTTP Status Codes Reference - CSR Dev Tools')
  })

  it('has unique keys', () => {
    expect(new Set(TOOL_ROUTES.map((r) => r.key)).size).toBe(TOOL_ROUTES.length)
  })

  // The other half, that every custom Tool names an ADR that exists, is the
  // gates crate's (check_opt_out_adrs).
  it('sets layoutOptOutAdr only on custom Tools', () => {
    const stray = TOOL_ROUTES.filter((r) => r.layout !== 'custom' && r.layoutOptOutAdr !== undefined)
    expect(stray.map((r) => r.key)).toEqual([])
  })

  it('has a docs/ux page for every layout shell', () => {
    for (const layout of new Set(TOOL_ROUTES.map((r) => r.layout))) {
      if (layout === 'custom') continue
      expect(existsSync(new URL(`../../docs/ux/${layout}.md`, import.meta.url)), layout).toBe(true)
    }
  })
})
