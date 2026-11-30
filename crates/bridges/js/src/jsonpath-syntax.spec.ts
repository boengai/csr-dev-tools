// Today's syntax, and the evaluation cases of React's
// `src/utils/jsonpath-evaluator.spec.ts`. Vitest loads jsonpath-plus's Node
// build; the bridge ships its browser build, which no spec here runs.
import { describe, expect, it } from 'vitest'

import { evaluate } from './jsonpath.ts'

const BOOKS = [
  { author: 'Nigel Rees', category: 'reference', price: 8.95, title: 'Sayings of the Century' },
  { author: 'Evelyn Waugh', category: 'fiction', price: 12.99, title: 'Sword of Honour' },
  { author: 'Herman Melville', category: 'fiction', isbn: '0-553-21311-3', price: 8.99, title: 'Moby Dick' },
  {
    author: 'J. R. R. Tolkien',
    category: 'fiction',
    isbn: '0-395-19395-8',
    price: 22.99,
    title: 'The Lord of the Rings',
  },
]
const STORE = { store: { bicycle: { color: 'red', price: 19.95 }, book: BOOKS } }
const DOCUMENT = JSON.stringify(STORE)

/** The values matched, read back from their JSON. */
const values = (path: string): Array<unknown> =>
  evaluate(DOCUMENT, path).map((match) => JSON.parse(match.valueJson!) as unknown)
const paths = (path: string) => evaluate(DOCUMENT, path).map((match) => match.path)

describe('React’s evaluation cases', () => {
  it.each<[string, Array<unknown>]>([
    ['$.store.bicycle.color', ['red']],
    ['$.store.book[*].author', ['Nigel Rees', 'Evelyn Waugh', 'Herman Melville', 'J. R. R. Tolkien']],
    ['$..price', [19.95, 8.95, 12.99, 8.99, 22.99]],
    ['$.store.book[0]', [BOOKS[0]]],
    ['$..book[?(@.price<10)]', [BOOKS[0], BOOKS[2]]],
    ['$', [STORE]],
    ['$.nonExistent', []],
  ])('matches %s', (path, expected) => {
    expect(values(path)).toEqual(expected)
  })

  it('throws for a filter that does not parse', () => {
    expect(() => evaluate(DOCUMENT, '$[?(@.price<)]')).toThrow('Expected expression after < at character 11')
  })
})

describe('today’s syntax, which RFC 9535 lacks', () => {
  it.each<[string, Array<unknown>]>([
    ['$.store.bicycle.color^', [STORE.store.bicycle]],
    ['$.store.bicycle.*~', ['color', 'price']],
    ['$.store.bicycle..*@string()', ['red']],
    ['$.store.bicycle..*@number()', [19.95]],
    ['store.bicycle.color', ['red']],
    ['$.store.book[(@.length-1)].title', ['The Lord of the Rings']],
    ['$.store.book[-1:].title', ['The Lord of the Rings']],
    ['$.store.book[0,2].price', [8.95, 8.99]],
    ['$.store.book[0:4:2].price', [8.95, 8.99]],
    ["$..book[?(@property === 1 && @parentProperty === 'book')].price", [12.99]],
    ['$..book[?(@.author.match(/^her/i))].title', ['Moby Dick']],
    ['$..book[?(@.price < @root.store.bicycle.price && @.isbn)].title', ['Moby Dick']],
    [`$..[?(@path === "$['store']['bicycle']['color']")]`, ['red']],
  ])('matches %s', (path, expected) => {
    expect(values(path)).toEqual(expected)
  })

  it('writes each path in bracket form', () => {
    expect(paths('$.store.book[1].author')).toEqual(["$['store']['book'][1]['author']"])
  })
})

describe('the safe evaluator', () => {
  // The library's `native` evaluator would run each of these.
  it.each<[string, string]>([
    ['$.store.book[?(Math.round(@.price) > 9)]', 'jsonPath: Math is not defined: Math.round(@.price) > 9'],
    ['$.store.book[?(globalThis)]', 'jsonPath: globalThis is not defined: globalThis'],
    [
      '$.store.book[?(@.constructor.constructor("return 1")())]',
      'jsonPath: Cannot read properties of [object Object] (reading \'constructor\'): @.constructor.constructor("return 1")()',
    ],
  ])('refuses %s', (path, message) => {
    expect(() => evaluate(DOCUMENT, path)).toThrow(message)
  })

  it('keeps the library’s message for a selector it cannot serve', () => {
    expect(() => evaluate(DOCUMENT, '$..*@other()')).toThrow(
      'You must supply an otherTypeCallback callback option with the @other() operator.',
    )
  })
})
