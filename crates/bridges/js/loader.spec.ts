import { afterEach, describe, expect, it, vi } from 'vitest'

import { load, warm } from './loader.js'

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

  describe('warm', () => {
    afterEach(() => {
      vi.unstubAllGlobals()
    })

    it('imports the bridge, so that a later load is the same import', async () => {
      const bridge = 'data:text/javascript,export const warmed = true'
      vi.stubGlobal(
        'fetch',
        vi.fn(() => Promise.resolve(new Response())),
      )

      warm(bridge)

      await expect(load(bridge)).resolves.toMatchObject({ warmed: true })
    })

    it('fetches each other file, and ignores one that fails', async () => {
      const fetched: Array<string> = []
      vi.stubGlobal('fetch', (url: string) => {
        fetched.push(url)
        return Promise.reject(new Error('offline'))
      })

      warm('data:text/javascript,export const other = 1', '/worker-a.mjs', '/worker-b.mjs')
      await new Promise((resolve) => setTimeout(resolve, 0))

      expect(fetched).toEqual(['/worker-a.mjs', '/worker-b.mjs'])
    })

    it('leaves a failed import to be tried again by load', async () => {
      vi.stubGlobal(
        'fetch',
        vi.fn(() => Promise.resolve(new Response())),
      )
      const missing = './no-such-warm.js'

      warm(missing)
      await new Promise((resolve) => setTimeout(resolve, 20))

      await expect(load(missing)).rejects.toThrow("no-such-warm.js?retry=1'")
    })
  })
})
