import { describe, expect, it, vi } from 'vitest'

import { evaluate } from './jsonpath.ts'

describe('the jsonpath-plus bridge', () => {
  it('gives each match its path and its value as JSON indented by two', () => {
    expect(evaluate('{"store":{"book":[{"author":"Nigel Rees"}]}}', '$.store.book[0]')).toEqual([
      { path: "$['store']['book'][0]", valueJson: '{\n  "author": "Nigel Rees"\n}' },
    ])
  })

  it.each(['', '   ', '\n\ufeff\t'])("refuses the blank document %j with React's message", (blank) => {
    expect(() => evaluate(blank, '$')).toThrow(new Error('Empty input — paste JSON to evaluate'))
  })

  it('trims the document and the path as JavaScript does, a byte order mark included', () => {
    expect(evaluate('\ufeff {"key":1} \n', '\ufeff $.key ')).toEqual([{ path: "$['key']", valueJson: '1' }])
  })

  it.each(['{name: "test"}', '{"name": "test",}', '{'])("throws JSON.parse's own error for %j", (bad) => {
    let thrown: unknown
    try {
      JSON.parse(bad)
    } catch (error) {
      thrown = error
    }
    expect(() => evaluate(bad, '$')).toThrow(thrown as Error)
  })

  // The documents of React's `parseJsonInput` cases, each read back whole.
  it.each<[string, string, unknown]>([
    ['an object', '{"name":"test","value":42}', { name: 'test', value: 42 }],
    ['an array', '[1, 2, 3]', [1, 2, 3]],
    ['a deeply nested object', '{"a":{"b":{"c":{"d":{"e":"deep"}}}}}', { a: { b: { c: { d: { e: 'deep' } } } } }],
    ['a document with space around it', '  {"key": "value"}  ', { key: 'value' }],
  ])('parses %s', (_name, document, data) => {
    expect(evaluate(document, '$')).toEqual([{ path: '$', valueJson: JSON.stringify(data, null, 2) }])
  })

  // As React's Tool: the document is judged, then nothing is evaluated.
  it('finds nothing for a blank path, in a document it has parsed', () => {
    expect(evaluate('{"a":1}', '  ')).toEqual([])
    expect(() => evaluate('{', '  ')).toThrow(SyntaxError)
  })

  // #913: jsonpath-plus returns undefined, not an array, for a falsy root, which React answered with
  // an internal error. These are valid documents, and answer as a truthy primitive does.
  describe.each<[string, string, string]>([
    ['0', '0', 'number'],
    ['false', 'false', 'boolean'],
    ['""', '""', 'string'],
    ['null', 'null', 'null'],
  ])('the falsy root %s', (text, json, type) => {
    it.each(['$', '$..'])('is the one match of %s, with its own value', (path) => {
      expect(evaluate(text, path)).toEqual([{ path: '$', valueJson: json }])
    })

    it.each(['$.a', '$..*', '$.*', '$[?(@)]'])('has no match for %s, and no error', (path) => {
      expect(evaluate(text, path)).toEqual([])
    })

    // The root has its real type, so a type selector sees it: not a stand-in for it.
    it.each(['number', 'boolean', 'string', 'null'])('answers $@%s() by its real type', (selector) => {
      expect(evaluate(text, `$@${selector}()`).map((match) => match.path)).toEqual(selector === type ? ['$'] : [])
    })

    // A script reads the real root as @root; it is no stand-in and not undefined.
    it('lets a script read the real root', () => {
      expect(evaluate(text, `$[(@root === ${json} ? "k" : @root.x.y)]`)).toEqual([])
    })

    it('still reports a script that throws', () => {
      expect(() => evaluate(text, '$[(@.length-1)]')).toThrow()
    })

    it('finds nothing for a blank path', () => {
      expect(evaluate(text, '  ')).toEqual([])
    })
  })

  it('answers a truthy primitive root as it did', () => {
    expect(evaluate('5', '$')).toEqual([{ path: '$', valueJson: '5' }])
    expect(evaluate('5', '$.a')).toEqual([])
  })

  // #913: a filter or script can write into what it reads. It runs on a copy of the document, so a
  // write is gone with the evaluation and a later expression answers from the document as pasted.
  it("keeps a filter's write out of the parsed document", () => {
    const text = '{"a":[1]}'
    // The write is made, and the matches are those of the evaluation as it ran.
    expect(evaluate(text, '$.a[?(@root.a.push(2))]')).toEqual([{ path: "$['a'][0]", valueJson: '1' }])
    expect(evaluate(text, '$.a[*]').map((match) => match.valueJson)).toEqual(['1'])
    expect(evaluate(`${text} `, '$.a[*]').map((match) => match.valueJson)).toEqual(['1'])
  })

  it('gives no JSON for a value a filter left undefined in its own copy', () => {
    const text = '{"a":[true]}'
    expect(evaluate(text, '$..[?(@root.a.push(@root.nope))]').map((match) => match.valueJson)).toContain(undefined)
    // The next expression has the document as pasted: the one value, and no hole.
    expect(evaluate(text, '$.a[*]')).toEqual([{ path: "$['a'][0]", valueJson: 'true' }])
  })

  it('copies the document only for an expression that can run code', () => {
    const clone = vi.spyOn(globalThis, 'structuredClone')
    try {
      evaluate('{"a":[1]}', '$.a[0]')
      expect(clone).not.toHaveBeenCalled()
      evaluate('{"a":[1]}', '$.a[?(@ > 0)]')
      expect(clone).toHaveBeenCalledTimes(1)
    } finally {
      clone.mockRestore()
    }
  })

  // A quoted key with a parenthesis costs a copy, and answers right.
  it('answers a quoted key that holds a parenthesis', () => {
    expect(evaluate('{"build(version)":"1.2"}', '$["build(version)"]')).toEqual([
      { path: "$['build(version)']", valueJson: '"1.2"' },
    ])
  })

  // structuredClone stops at a lower depth than the parse does; the copy then goes by JSON text.
  it('copies by JSON text when structuredClone cannot', () => {
    const clone = vi.spyOn(globalThis, 'structuredClone').mockImplementation(() => {
      throw new RangeError('Maximum call stack size exceeded')
    })
    try {
      const text = '{"a":[1]}'
      expect(evaluate(text, '$.a[?(@root.a.push(2))]')).toEqual([{ path: "$['a'][0]", valueJson: '1' }])
      expect(evaluate(text, '$.a[*]').map((match) => match.valueJson)).toEqual(['1'])
    } finally {
      clone.mockRestore()
    }
  })

  // React formats the whole document as it parses it, so one too deep to format fails for any path.
  it('refuses a document too deep to format, even for a shallow path', () => {
    const deep = `{"a":1,"deep":${'['.repeat(100_000)}${']'.repeat(100_000)}}`
    expect(() => evaluate(deep, '$.a')).toThrow(RangeError)
    expect(() => evaluate(deep, '$.a')).toThrow(RangeError)
  })
})
