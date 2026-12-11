import { describe, expect, it, vi } from 'vitest'

import { nth } from '@/test/nth'

import { createCachedJsonParser, evaluateJsonPath, parseJsonInput } from './jsonpath-evaluator'

describe('jsonpath-evaluator', () => {
  describe('createCachedJsonParser', () => {
    it('returns the identical result for repeated input and re-parses on change', () => {
      const parse = createCachedJsonParser()
      const first = parse('{"a":1}')
      expect(parse('{"a":1}')).toBe(first)
      const second = parse('{"a":2}')
      expect(second).not.toBe(first)
      expect(second).toEqual(parseJsonInput('{"a":2}'))
    })

    it('caches failures too', () => {
      const parse = createCachedJsonParser()
      const bad = parse('{')
      expect(bad.success).toBe(false)
      expect(parse('{')).toBe(bad)
    })
  })

  describe('parseJsonInput', () => {
    it('parses a valid JSON object', () => {
      const result = parseJsonInput('{"name":"test","value":42}')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.data).toEqual({ name: 'test', value: 42 })
        expect(result.formatted).toBe(JSON.stringify({ name: 'test', value: 42 }, null, 2))
      }
    })

    it('parses a valid JSON array', () => {
      const result = parseJsonInput('[1, 2, 3]')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.data).toEqual([1, 2, 3])
      }
    })

    it('returns error for empty string', () => {
      const result = parseJsonInput('')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toContain('Empty input')
      }
    })

    it('returns error for whitespace-only string', () => {
      const result = parseJsonInput('   ')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toContain('Empty input')
      }
    })

    it('returns error for invalid JSON (missing quotes)', () => {
      const result = parseJsonInput('{name: "test"}')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toBeTruthy()
      }
    })

    it('returns error for invalid JSON (trailing comma)', () => {
      const result = parseJsonInput('{"name": "test",}')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toBeTruthy()
      }
    })

    it('parses deeply nested JSON', () => {
      const deepJson = JSON.stringify({ a: { b: { c: { d: { e: 'deep' } } } } })
      const result = parseJsonInput(deepJson)
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.data).toEqual({ a: { b: { c: { d: { e: 'deep' } } } } })
      }
    })

    it('trims whitespace before parsing', () => {
      const result = parseJsonInput('  {"key": "value"}  ')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.data).toEqual({ key: 'value' })
      }
    })
  })

  describe('evaluateJsonPath', () => {
    const sampleData = {
      store: {
        bicycle: { color: 'red', price: 19.95 },
        book: [
          { author: 'Nigel Rees', category: 'reference', price: 8.95, title: 'Sayings of the Century' },
          { author: 'Evelyn Waugh', category: 'fiction', price: 12.99, title: 'Sword of Honour' },
          {
            author: 'Herman Melville',
            category: 'fiction',
            isbn: '0-553-21311-3',
            price: 8.99,
            title: 'Moby Dick',
          },
          {
            author: 'J. R. R. Tolkien',
            category: 'fiction',
            isbn: '0-395-19395-8',
            price: 22.99,
            title: 'The Lord of the Rings',
          },
        ],
      },
    }

    it('evaluates simple path `$.store.bicycle.color`', () => {
      const result = evaluateJsonPath(sampleData, '$.store.bicycle.color')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(1)
        expect(nth(result.results, 0).value).toBe('red')
      }
    })

    it('evaluates wildcard `$.store.book[*].author`', () => {
      const result = evaluateJsonPath(sampleData, '$.store.book[*].author')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(4)
        expect(result.results.map((r) => r.value)).toEqual([
          'Nigel Rees',
          'Evelyn Waugh',
          'Herman Melville',
          'J. R. R. Tolkien',
        ])
      }
    })

    it('evaluates recursive descent `$..price`', () => {
      const result = evaluateJsonPath(sampleData, '$..price')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results.length).toBeGreaterThan(1)
        const prices = result.results.map((r) => r.value)
        expect(prices).toContain(8.95)
        expect(prices).toContain(19.95)
      }
    })

    it('evaluates array index `$.store.book[0]`', () => {
      const result = evaluateJsonPath(sampleData, '$.store.book[0]')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(1)
        expect((nth(result.results, 0).value as Record<string, unknown>).author).toBe('Nigel Rees')
      }
    })

    it('evaluates filter expression `$..book[?(@.price<10)]`', () => {
      const result = evaluateJsonPath(sampleData, '$..book[?(@.price<10)]')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(2)
        const titles = result.results.map((r) => (r.value as Record<string, unknown>).title)
        expect(titles).toContain('Sayings of the Century')
        expect(titles).toContain('Moby Dick')
      }
    })

    it('evaluates root `$`', () => {
      const result = evaluateJsonPath(sampleData, '$')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(1)
        expect(nth(result.results, 0).value).toEqual(sampleData)
      }
    })

    it('returns empty results for non-matching path', () => {
      const result = evaluateJsonPath(sampleData, '$.nonExistent')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(result.results).toHaveLength(0)
      }
    })

    it('returns error for invalid expression', () => {
      const result = evaluateJsonPath(sampleData, '$[?(@.price<)]')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toBeTruthy()
      }
    })

    it('returns error for empty expression', () => {
      const result = evaluateJsonPath(sampleData, '')
      expect(result.success).toBe(false)
      if (!result.success) {
        expect(result.error).toContain('Empty expression')
      }
    })

    it('returns results with path strings', () => {
      const result = evaluateJsonPath(sampleData, '$.store.book[0].author')
      expect(result.success).toBe(true)
      if (result.success) {
        expect(nth(result.results, 0).path).toBeTruthy()
        expect(typeof nth(result.results, 0).path).toBe('string')
      }
    })

    describe.each([
      { label: '0', root: 0, standIn: 5 },
      { label: 'false', root: false, standIn: true },
      { label: '""', root: '', standIn: 'a' },
      { label: 'null', root: null, standIn: 5 },
    ])('falsy root $label', ({ root, standIn }) => {
      it('`$` gives one match: path `$` and the root value', () => {
        expect(evaluateJsonPath(root, '$')).toEqual({ results: [{ path: '$', value: root }], success: true })
      })

      it.each(['$.a', '$..*', '$[?(@)]', '$.*', '$[?(@ == 0)]'])(
        '`%s` finds nothing, like a truthy primitive',
        (expr) => {
          expect(evaluateJsonPath(standIn, expr)).toEqual({ results: [], success: true })
          expect(evaluateJsonPath(root, expr)).toEqual({ results: [], success: true })
        },
      )

      it('`$..` matches the root like a truthy primitive', () => {
        expect(evaluateJsonPath(root, '$..')).toEqual({ results: [{ path: '$', value: root }], success: true })
      })
    })

    it.each([0, false, null])('reports a script that fails on a truthy primitive as an error on root %s', (root) => {
      expect(evaluateJsonPath(5, '$[(@.length-1)]').success).toBe(false)
      expect(evaluateJsonPath(root, '$[(@.length-1)]').success).toBe(false)
    })

    it.each([
      { root: 0, types: ['number', 'integer', 'scalar'] },
      { root: false, types: ['boolean', 'scalar'] },
      { root: '', types: ['string', 'scalar'] },
      { root: null, types: ['null', 'scalar'] },
    ])('type selectors read the real type of root $root', ({ root, types }) => {
      const matching = ['number', 'integer', 'boolean', 'string', 'null', 'object', 'array', 'scalar'].filter(
        (type) => {
          const result = evaluateJsonPath(root, `$@${type}()`)
          return result.success && result.results.length > 0
        },
      )
      expect(matching.sort()).toEqual(types.sort())
      expect(evaluateJsonPath(root, `$@${nth(types, 0)}()`)).toEqual({
        results: [{ path: '$', value: root }],
        success: true,
      })
    })

    it.each([0, false, '', null])('a script sees the real document as `@root` for root %j', (root) => {
      expect(evaluateJsonPath(root, '$[(@root === @ ? "$" : "x")]')).toEqual({
        results: [{ path: '$', value: root }],
        success: true,
      })
    })

    it('keeps `$~` (the name selector) the same on a falsy root as on a truthy one', () => {
      expect(evaluateJsonPath(0, '$~')).toEqual(evaluateJsonPath(5, '$~'))
    })

    it('does not change the document when a filter writes to it', () => {
      const doc = { items: [{ a: [1] }, { a: [2] }] }
      const result = evaluateJsonPath(doc, '$.items[?(@.a.push(9))]')
      expect(result.success).toBe(true)
      expect(doc).toEqual({ items: [{ a: [1] }, { a: [2] }] })
    })

    it('shows the next evaluation the original document, not an earlier write', () => {
      const doc = { items: [{ a: [1] }, { a: [2] }] }
      evaluateJsonPath(doc, '$.items[?(@.a.push(9))]')
      const next = evaluateJsonPath(doc, '$.items[*].a')
      expect(next.success && next.results.map((r) => r.value)).toEqual([[1], [2]])
    })

    it('reports the evaluation as it ran: a filter that writes still matches', () => {
      const result = evaluateJsonPath({ items: [{ a: [1] }] }, '$.items[?(@.a.push(9))]')
      expect(result.success && result.results.map((r) => r.path)).toEqual(["$['items'][0]"])
    })

    it('still runs a filter, on a copy, when the document is nested too deep for structuredClone', () => {
      const spy = vi.spyOn(globalThis, 'structuredClone').mockImplementation(() => {
        throw new RangeError('Maximum call stack size exceeded')
      })
      try {
        const doc = { items: [{ a: [1] }] }
        const result = evaluateJsonPath(doc, '$.items[?(@.a.push(9))]')
        expect(result.success && result.results.map((r) => r.path)).toEqual(["$['items'][0]"])
        expect(doc).toEqual({ items: [{ a: [1] }] })
      } finally {
        spy.mockRestore()
      }
    })

    it('does not copy the document for a plain path', () => {
      const spy = vi.spyOn(globalThis, 'structuredClone')
      try {
        evaluateJsonPath({ a: { b: 1 } }, '$.a.b')
        evaluateJsonPath({ a: { b: 1 } }, '$..*')
        expect(spy).not.toHaveBeenCalled()
        evaluateJsonPath({ a: { b: 1 } }, '$[?(@.b)]')
        expect(spy).toHaveBeenCalledTimes(1)
      } finally {
        spy.mockRestore()
      }
    })
  })
})
