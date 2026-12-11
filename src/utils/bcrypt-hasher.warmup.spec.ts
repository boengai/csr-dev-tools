import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

// The facade is mocked so the worker spawn + wasm load can take "a long time" under fake timers.
const mocks = vi.hoisted(() => ({
  hashPassword: vi.fn(),
  verifyPassword: vi.fn(),
  warmUpBcrypt: vi.fn(),
}))

vi.mock('@/wasm/bcrypt', () => ({ ...mocks, cancelBcrypt: vi.fn() }))

const { hashPassword, verifyPassword } = await import('./bcrypt-hasher')

const HASH = '$2b$04$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy'
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['performance', 'setTimeout'] })
  mocks.warmUpBcrypt.mockReset().mockImplementation(() => sleep(900)) // worker spawn + wasm init
  mocks.hashPassword.mockReset().mockImplementation(async () => {
    await sleep(30)
    return HASH
  })
  mocks.verifyPassword.mockReset().mockImplementation(async () => {
    await sleep(30)
    return true
  })
})

afterEach(() => {
  vi.useRealTimers()
})

describe('bcrypt-hasher timing', () => {
  it('"Generated in" counts the hashing only, not the worker spawn and wasm load', async () => {
    const pending = hashPassword('pw', 4)
    await vi.advanceTimersByTimeAsync(2000)
    const result = await pending

    expect(result.elapsed).toBe(30)
    expect(mocks.warmUpBcrypt.mock.invocationCallOrder[0]).toBeLessThan(mocks.hashPassword.mock.invocationCallOrder[0]!)
  })

  it('"Verified in" counts the verification only', async () => {
    const pending = verifyPassword('pw', HASH)
    await vi.advanceTimersByTimeAsync(2000)
    const result = await pending

    expect(result.elapsed).toBe(30)
    expect(result.match).toBe(true)
    expect(mocks.warmUpBcrypt.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.verifyPassword.mock.invocationCallOrder[0]!,
    )
  })

  it('a failed warm-up rejects the call without hashing', async () => {
    mocks.warmUpBcrypt.mockRejectedValue(new Error('worker failed'))

    await expect(hashPassword('pw', 4)).rejects.toThrow('worker failed')
    expect(mocks.hashPassword).not.toHaveBeenCalled()
  })

  it('warms up on every call, so a worker respawned after Cancel is also timed from a warm start', async () => {
    const first = hashPassword('pw', 4)
    await vi.advanceTimersByTimeAsync(2000)
    await first
    const second = hashPassword('pw', 4)
    await vi.advanceTimersByTimeAsync(2000)

    expect((await second).elapsed).toBe(30)
    expect(mocks.warmUpBcrypt).toHaveBeenCalledTimes(2)
  })
})
