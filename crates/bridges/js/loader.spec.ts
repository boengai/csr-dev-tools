import { describe, expect, it } from 'vitest'

import { load } from './loader.js'

const MODULE = 'data:text/javascript,export const answer = 42'

describe('the loader shim', () => {
  it('imports the module at the URL', async () => {
    await expect(load(MODULE)).resolves.toMatchObject({ answer: 42 })
  })

  it('imports each URL once', () => {
    expect(load(MODULE)).toBe(load(MODULE))
  })

  it('tries again after a load that failed', async () => {
    const missing = './no-such-bridge.js'
    const first = load(missing)
    await expect(first).rejects.toThrow()

    const second = load(missing)

    expect(second).not.toBe(first)
    await expect(second).rejects.toThrow()
  })

  // A browser may keep a failed fetch under its URL, and the loader cannot be
  // asked which URL it used. Vitest's error names what was asked for.
  it('asks again under a new URL after each failure', async () => {
    const missing = './no-such-retry.js'

    await expect(load(missing)).rejects.toThrow("no-such-retry.js'")
    await expect(load(missing)).rejects.toThrow("no-such-retry.js?retry=1'")
    await expect(load(missing)).rejects.toThrow("no-such-retry.js?retry=2'")
  })
})
