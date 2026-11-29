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
})
