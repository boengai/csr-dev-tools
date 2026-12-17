import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'

import { answer, executeRegex, MAX_MATCHES, type Result } from './worker-regex.execute.ts'

const texts = (result: Result) => result.matches.map((match) => match.fullMatch)

describe('what the regex worker computes', () => {
  it('finds every match with the g flag, each with its index in UTF-16 units', () => {
    expect(executeRegex('\\d+', 'g', '😀 123 def 456')).toEqual({
      capped: false,
      error: null,
      matches: [
        { fullMatch: '123', groups: [], index: 3, namedGroups: null },
        { fullMatch: '456', groups: [], index: 11, namedGroups: null },
      ],
    })
  })

  it('finds only the first match without the g flag', () => {
    expect(texts(executeRegex('\\d+', '', 'abc 123 def 456'))).toEqual(['123'])
    expect(executeRegex('xyz', '', 'abc').matches).toEqual([])
  })

  it('reads the i and m flags', () => {
    expect(texts(executeRegex('hello', 'gi', 'Hello HELLO hello'))).toHaveLength(3)
    expect(texts(executeRegex('^\\w+', 'gm', 'hello\nworld'))).toEqual(['hello', 'world'])
  })

  it('gives the numbered groups, null for one that took no part', () => {
    expect(executeRegex('(a)(b)?', 'g', 'a').matches[0]?.groups).toEqual(['a', null])
  })

  it("gives the named groups as pairs in the pattern's order, null for one that took no part", () => {
    const [match] = executeRegex('(?<user>\\w+)@(?<domain>\\w+)(?<port>:\\d+)?', 'g', 'user@host').matches
    expect(match?.namedGroups).toEqual([
      ['user', 'user'],
      ['domain', 'host'],
      ['port', null],
    ])
    expect(match?.groups).toEqual(['user', 'host', null])
  })

  it('moves on from a zero-length match', () => {
    expect(executeRegex('', 'g', 'abc').matches.map((match) => match.index)).toEqual([0, 1, 2, 3])
  })

  it.each([
    ['[', 'g'],
    ['(', ''],
    ['a', 'gg'],
    ['a', 'z'],
  ])("returns the SyntaxError of /%s/%s inside the result, with the engine's message", (pattern, flags) => {
    let thrown: unknown
    try {
      new RegExp(pattern, flags)
    } catch (error) {
      thrown = error
    }
    expect(thrown).toBeInstanceOf(SyntaxError)
    expect(executeRegex(pattern, flags, 'test')).toEqual({
      capped: false,
      error: (thrown as SyntaxError).message,
      matches: [],
    })
  })

  it('stops at 5000 matches and says so only when there were more', () => {
    expect(MAX_MATCHES).toBe(5000)
    const over = executeRegex('a', 'g', 'a'.repeat(5001))
    expect([over.matches.length, over.capped]).toEqual([5000, true])
    const exact = executeRegex('a', 'g', 'a'.repeat(5000))
    expect([exact.matches.length, exact.capped]).toEqual([5000, false])
  })

  it('writes U+FFFD for a surrogate a match cuts out of its pair, and keeps a whole pair', () => {
    const halves = executeRegex('(?<half>.)', 'g', '😀')
    expect(halves.matches).toEqual([
      { fullMatch: '\ufffd', groups: ['\ufffd'], index: 0, namedGroups: [['half', '\ufffd']] },
      { fullMatch: '\ufffd', groups: ['\ufffd'], index: 1, namedGroups: [['half', '\ufffd']] },
    ])
    expect(texts(executeRegex('.', 'gu', 'a😀'))).toEqual(['a', '😀'])
  })

  it('reads a request from JSON and writes the result as JSON', () => {
    const request = JSON.stringify({ flags: 'g', pattern: 'b', text: 'abb' })
    expect(JSON.parse(answer(request))).toEqual(executeRegex('b', 'g', 'abb'))
    // Rust reads the result: no lone surrogate may be escaped into it.
    expect(answer(JSON.stringify({ flags: 'g', pattern: '.', text: '😀' }))).not.toMatch(/\\ud[89a-f]/i)
  })
})

describe('the regex worker', () => {
  const posted: Array<unknown> = []
  const scope: { onmessage?: (event: { data: unknown }) => void; postMessage: (message: unknown) => void } = {
    postMessage: (message) => posted.push(message),
  }

  beforeAll(async () => {
    vi.stubGlobal('self', scope)
    await import('./worker-regex.ts')
  })

  afterAll(() => vi.unstubAllGlobals())

  it('answers a request with its id and the result in JSON', () => {
    scope.onmessage?.({ data: { id: 7, payload: JSON.stringify({ flags: '', pattern: 'a', text: 'a' }) } })
    expect(posted.at(-1)).toEqual({ id: 7, result: JSON.stringify(executeRegex('a', '', 'a')) })
  })

  it('answers a request it cannot read with an error, under its id', () => {
    scope.onmessage?.({ data: { id: 8, payload: 'not JSON' } })
    expect(posted.at(-1)).toEqual({ id: 8, error: expect.stringContaining('JSON') })
  })
})
