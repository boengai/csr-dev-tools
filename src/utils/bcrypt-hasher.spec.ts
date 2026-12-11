import { describe, expect, it } from 'vitest'

import {
  BCRYPT_MAX_COST,
  checkPasswordTruncation,
  exceedsMaxBcryptCost,
  hashPassword,
  isValidBcryptHash,
  parseBcryptHash,
  verifyPassword,
} from './bcrypt-hasher'

describe('bcrypt-hasher', () => {
  describe('hashPassword', () => {
    it('produces a valid bcrypt hash with default rounds (10)', async () => {
      const result = await hashPassword('testpassword', 10)
      expect(result.hash).toMatch(/^\$2b\$10\$.{53}$/)
      expect(result.hash).toHaveLength(60)
      expect(result.rounds).toBe(10)
    })

    it('produces a valid hash with custom rounds (4)', async () => {
      const result = await hashPassword('testpassword', 4)
      expect(result.hash).toMatch(/^\$2b\$04\$.{53}$/)
      expect(result.hash).toHaveLength(60)
      expect(result.rounds).toBe(4)
    })

    it(`rejects a cost above ${BCRYPT_MAX_COST} without running it`, async () => {
      await expect(hashPassword('testpassword', BCRYPT_MAX_COST + 1)).rejects.toThrow(/cost/i)
    })

    it('tracks elapsed time (> 0)', async () => {
      const result = await hashPassword('testpassword', 4)
      expect(result.elapsed).toBeGreaterThan(0)
    })
  })

  describe('verifyPassword', () => {
    it('returns match: true for the correct password', async () => {
      const { hash } = await hashPassword('mypassword', 4)
      const result = await verifyPassword('mypassword', hash)
      expect(result.match).toBe(true)
    })

    it('returns match: false for the wrong password', async () => {
      const { hash } = await hashPassword('mypassword', 4)
      const result = await verifyPassword('wrongpassword', hash)
      expect(result.match).toBe(false)
    })
  })

  describe('isValidBcryptHash', () => {
    it('returns true for valid $2a$ hash', () => {
      expect(isValidBcryptHash('$2a$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(true)
    })

    it('returns true for valid $2b$ hash', () => {
      expect(isValidBcryptHash('$2b$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(true)
    })

    it('returns true for valid $2y$ hash', () => {
      expect(isValidBcryptHash('$2y$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(true)
    })

    it('returns false for random strings', () => {
      expect(isValidBcryptHash('notahash')).toBe(false)
    })

    it('returns false for empty string', () => {
      expect(isValidBcryptHash('')).toBe(false)
    })

    it('returns false for partial hash (too short)', () => {
      expect(isValidBcryptHash('$2b$10$N9qo8uLO')).toBe(false)
    })

    it('returns false for invalid cost factor (00, 03, 32, 99)', () => {
      expect(isValidBcryptHash('$2b$00$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(false)
      expect(isValidBcryptHash('$2b$03$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(false)
      expect(isValidBcryptHash('$2b$32$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(false)
      expect(isValidBcryptHash('$2b$99$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')).toBe(false)
    })
  })

  describe('isValidBcryptHash tail', () => {
    const GOOD = '$2b$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy'
    const ALPHABET = './ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
    const SALT_LAST = 28 // 7-char prefix + 22 salt chars: the last salt char
    const HASH_LAST = 59
    const withChar = (index: number, ch: string) => GOOD.slice(0, index) + ch + GOOD.slice(index + 1)

    it('refuses any character outside ./A-Za-z0-9 after the cost', () => {
      for (const bad of ['!', '-', '_', ' ', '+', '=', '$', 'é', '\n']) {
        for (const index of [7, 20, 29, 45, 58]) {
          expect(isValidBcryptHash(withChar(index, bad)), `${JSON.stringify(bad)} at ${index}`).toBe(false)
        }
      }
    })

    it('refuses 53 "a": spare bits of the last salt and hash characters are set', () => {
      expect(isValidBcryptHash(`$2b$16$${'a'.repeat(53)}`)).toBe(false)
    })

    it('accepts only the last salt characters an encoder writes (4 spare bits are zero)', () => {
      const accepted = [...ALPHABET].filter((ch) => isValidBcryptHash(withChar(SALT_LAST, ch)))
      expect(accepted.join('')).toBe('.Oeu')
    })

    it('accepts only the last hash characters an encoder writes (2 spare bits are zero)', () => {
      const accepted = [...ALPHABET].filter((ch) => isValidBcryptHash(withChar(HASH_LAST, ch)))
      expect(accepted.join('')).toBe('.CGKOSWaeimquy26')
    })

    it('refuses only hashes the wasm verify can never accept', async () => {
      // verify re-encodes salt and hash and compares the strings, so a non-canonical last character never matches.
      const { hash } = await hashPassword('pw', 4)
      for (const index of [SALT_LAST, HASH_LAST]) {
        for (const ch of ALPHABET) {
          const variant = hash.slice(0, index) + ch + hash.slice(index + 1)
          if (isValidBcryptHash(variant)) continue
          expect((await verifyPassword('pw', variant)).match, `${ch} at ${index}`).toBe(false)
        }
      }
      expect(isValidBcryptHash(hash)).toBe(true)
      expect((await verifyPassword('pw', hash)).match).toBe(true)
    })
  })

  describe('exceedsMaxBcryptCost', () => {
    it('is false for hashes at or below the max cost', () => {
      expect(exceedsMaxBcryptCost(`$2b$10$${'a'.repeat(53)}`)).toBe(false)
      expect(exceedsMaxBcryptCost(`$2b$16$${'a'.repeat(53)}`)).toBe(false)
    })

    it('is true for hashes above the max cost', () => {
      expect(exceedsMaxBcryptCost(`$2b$17$${'a'.repeat(53)}`)).toBe(true)
      expect(exceedsMaxBcryptCost(`$2b$31$${'a'.repeat(53)}`)).toBe(true)
    })
  })

  describe('verifyPassword cost guard', () => {
    it('rejects a hash whose cost exceeds the max without running it', async () => {
      await expect(verifyPassword('pw', `$2b$20$${'a'.repeat(53)}`)).rejects.toThrow(/cost/i)
    })
  })

  describe('parseBcryptHash', () => {
    it('extracts version, rounds, and salt correctly', () => {
      const result = parseBcryptHash('$2b$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy')
      expect(result.version).toBe('2b')
      expect(result.rounds).toBe(10)
      expect(result.salt).toBe('N9qo8uLOickgx2ZMRZoMye')
    })
  })

  describe('checkPasswordTruncation', () => {
    it('returns false for short passwords', () => {
      expect(checkPasswordTruncation('short')).toBe(false)
    })

    it('returns false for exactly 72 bytes', () => {
      expect(checkPasswordTruncation('a'.repeat(72))).toBe(false)
    })

    it('returns true for passwords exceeding 72 bytes', () => {
      expect(checkPasswordTruncation('a'.repeat(73))).toBe(true)
    })

    it('handles multi-byte UTF-8 characters correctly (emoji count as 4 bytes)', () => {
      expect(checkPasswordTruncation('😀'.repeat(19))).toBe(true)
      expect(checkPasswordTruncation('😀'.repeat(18))).toBe(false)
    })
  })
})
