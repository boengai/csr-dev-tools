/**
 * Keeps the stored-value contract's two data files in step (ADR-0032 decision 8,
 * `e2e/stored-values/README.md`). The Rust key table is held to keys.json by
 * `crates/registry`, and every golden value is run by `crates/persist`.
 */
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

import { describe, expect, it } from 'vitest'

type ContractKey = { key: string; legacy?: boolean; owner: string; reader: string }
type ContractEntry = {
  deliberate?: string
  expected: unknown
  id: string
  key: string
  react?: string
  shape: string
  storageAfterOpen?: Record<string, string | null>
  storageAfterWrite?: Record<string, string | null>
  stored: Record<string, string | null>
}

const CONTRACT_DIR = join(import.meta.dirname, '..', '..', 'e2e', 'stored-values')
const readJson = <T>(name: string): T => JSON.parse(readFileSync(join(CONTRACT_DIR, name), 'utf8')) as T

const keyList = readJson<{ keys: Array<ContractKey>; neverSaved: Array<{ keys?: Array<string>; tool: string }> }>(
  'keys.json',
)
const golden = readJson<{ defaults: Record<string, unknown>; entries: Array<ContractEntry> }>('golden.json')
const listed = new Set(keyList.keys.map(({ key }) => key))

/** Keys a Tool reads back. The rest are migration sources, the handoff and the diagram backup. */
const RESTORED = keyList.keys.filter(({ reader }) => !['handoff', 'migration-source', 'none'].includes(reader))

describe('stored-value contract', () => {
  it('lists each key once', () => {
    expect(keyList.keys.length).toBe(listed.size)
  })

  it('lists no key for a Tool that never saves, beyond the ones it names', () => {
    for (const { keys: allowed = [], tool } of keyList.neverSaved) {
      expect(keyList.keys.filter((k) => k.owner === tool && !allowed.includes(k.key)).map((k) => k.key)).toEqual([])
    }
  })

  it('has golden values only for listed keys', () => {
    expect(golden.entries.filter((e) => !listed.has(e.key)).map((e) => e.id)).toEqual([])
  })

  it('names only listed keys in every snapshot of storage', () => {
    const offList = golden.entries.flatMap((e) =>
      [e.stored, e.storageAfterOpen ?? {}, e.storageAfterWrite ?? {}]
        .flatMap((snapshot) => Object.keys(snapshot))
        .filter((key) => !listed.has(key))
        .map((key) => `${e.id}: ${key}`),
    )
    expect(offList).toEqual([])
  })

  it.each(RESTORED.map(({ key }) => key))('has a current shape and a default for %s', (key) => {
    expect(golden.entries.some((e) => e.key === key && e.shape === 'current')).toBe(true)
    expect(Object.hasOwn(golden.defaults, key)).toBe(true)
  })

  it('records what React restores beside every deliberate difference', () => {
    for (const entry of golden.entries.filter((e) => e.deliberate !== undefined)) {
      expect(typeof entry.react, entry.id).toBe('string')
      expect(JSON.parse(entry.react ?? 'null'), entry.id).not.toEqual(entry.expected)
    }
  })

  it('expects no lone surrogate, which a Rust String cannot hold', () => {
    const lone = /[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/
    // Walks parsed names and values: JSON.stringify escapes a lone surrogate, which would hide it.
    const holdsLone = (value: unknown): boolean =>
      typeof value === 'string'
        ? lone.test(value)
        : typeof value === 'object' &&
          value !== null &&
          Object.entries(value).some(([name, field]) => holdsLone(name) || holdsLone(field))
    expect(holdsLone({ source: 'a\ud83d' })).toBe(true)
    expect(holdsLone({ 'a\ud83d': '' })).toBe(true)
    // Anywhere in the file: one would make all of it unreadable to serde_json.
    expect(golden.entries.filter((e) => holdsLone(e)).map((e) => e.id)).toEqual([])
    expect(holdsLone(golden.defaults)).toBe(false)
  })
})
