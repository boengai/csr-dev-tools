import { describe, expect, it } from 'vitest'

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

  // React's parity: jsonpath-plus returns undefined for a falsy root, and React maps over it.
  it.each(['0', 'false', '""', 'null'])('fails on the falsy root %s as React does', (root) => {
    expect(() => evaluate(root, '$')).toThrow(new TypeError("Cannot read properties of undefined (reading 'map')"))
  })

  // React parses a document once, and again only when it changes, so what a filter writes into it stays.
  it('keeps the parsed document until the text changes', () => {
    const text = '{"a":[1]}'
    evaluate(text, '$.a[?(@root.a.push(2))]')
    expect(evaluate(text, '$.a[*]').map((match) => match.valueJson)).toEqual(['1', '2'])
    expect(evaluate(`${text} `, '$.a[*]').map((match) => match.valueJson)).toEqual(['1'])
  })

  it('forgets the document when other text fails to parse, as React does', () => {
    const text = '{"b":[1]}'
    evaluate(text, '$.b[?(@root.b.push(2))]')
    expect(() => evaluate('{', '$')).toThrow(SyntaxError)
    expect(evaluate(text, '$.b[*]').map((match) => match.valueJson)).toEqual(['1'])
  })

  it('gives no JSON for a value that has none', () => {
    const text = '{"a":[true]}'
    evaluate(text, '$.a[?(@root.a.push(@root.nope))]')
    expect(evaluate(text, '$.a[*]')).toEqual([
      { path: "$['a'][0]", valueJson: 'true' },
      { path: "$['a'][1]", valueJson: undefined },
    ])
  })

  // React formats the whole document as it parses it, so one too deep to format fails for any path.
  it('refuses a document too deep to format, even for a shallow path', () => {
    const deep = `{"a":1,"deep":${'['.repeat(100_000)}${']'.repeat(100_000)}}`
    expect(() => evaluate(deep, '$.a')).toThrow(RangeError)
    expect(() => evaluate(deep, '$.a')).toThrow(RangeError)
  })
})
