// What `main`'s `src/utils/http-status.ts` holds and answers, that
// logic-http-status-codes is held to (tests/javascript.rs). Regenerate the
// corpus with Node:
//   node crates/logic/http-status-codes/tests/javascript/corpus.mjs > crates/logic/http-status-codes/tests/javascript/corpus.json
import { filterHttpStatusCodes, HTTP_STATUS_CODES } from '../../../../../src/utils/http-status.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const CATEGORIES = [null, '1xx Informational', '2xx Success', '3xx Redirection', '4xx Client Error', '5xx Server Error']

// What a visitor types: codes whole and in part, words, the marks the text
// holds, whitespace on either side (where `trim` and Rust's differ: U+0085 is
// not JavaScript's whitespace and U+FEFF is), and letters whose case JavaScript
// and Rust may fold apart.
const FIXED = [
  '', ' ', '  ', '\t', '\n', ' ', '\u0085', '﻿', ' ', '　', ' 404', '404 ', ' 404 ', '\u0085404', '404\u0085',
  '﻿404', '404﻿', ' 404', '40', '4', '0', '00', '000', '99', '1', '2', '3', '5', '20', '30', '41', '50', '04', '4040',
  '599', '600', '100', '101', '103', '200', '204', '301', '302', '404', '418', '429', '451', '500', '503', '504', '511',
  'not found', 'NOT FOUND', 'Not Found', 'nOt FoUnD', 'not  found', 'notfound', 'found', 'ok', 'OK', 'Ok', 'o', 'timeout', 'TIMEOUT',
  'redirect', 'Redirect', 'REDIRECT', 'server', 'client', 'request', 'the', 'a', 'e', ' ', 'e.g.', 'e.g', '(', ')', '/', '-', '—', '→',
  'login → dashboard', '100-continue', 'Expect: 100-continue', 'WebSocket', 'websocket', 'WEBSOCKET', 'webdav', 'RFC 2324', 'rfc',
  'İ', 'i̇', 'I', 'ı', 'ß', 'SS', 'ss', 'Σ', 'σ', 'ς', 'ΑΣ', 'ǅ', 'ǆ', 'K', 'k', 'K', 'Å', 'å', 'Å', 'é', 'É', '😀',
  'zzzzz', '%', '.*', '[a-z]', '\\d', '$', '^', '?', '+', '*', '|',
]
for (const row of HTTP_STATUS_CODES) FIXED.push(String(row.code), row.name, row.name.toUpperCase(), row.name.toLowerCase())

const queries = [...FIXED]
const slice = (text) => {
  const start = next(text.length)
  const end = start + 1 + next(Math.min(40, text.length - start))
  return text.slice(start, end)
}
const recase = (text) => {
  switch (next(4)) {
    case 0: return text.toUpperCase()
    case 1: return text.toLowerCase()
    case 2: return [...text].map((ch) => (next(2) === 0 ? ch.toUpperCase() : ch.toLowerCase())).join('')
    default: return text
  }
}
for (const row of HTTP_STATUS_CODES) {
  for (const field of [row.name, row.description, row.useCase]) {
    for (let i = 0; i < 3; i += 1) queries.push(recase(slice(field)))
  }
  queries.push(String(row.code).slice(0, 1 + next(3)), ` ${row.name} `, `${row.name}\u0085`, `${row.name}﻿`)
}

const filters = []
for (const query of queries) {
  const wanted = [null, ...new Set([pick(CATEGORIES), pick(CATEGORIES)])]
  for (const category of wanted) {
    const found = filterHttpStatusCodes(HTTP_STATUS_CODES, query, category ?? undefined)
    filters.push({ query, category, codes: found.map((row) => row.code) })
  }
}
// Every category with no query and every category with every code.
for (const category of CATEGORIES) {
  filters.push({ query: '', category, codes: filterHttpStatusCodes(HTTP_STATUS_CODES, '', category ?? undefined).map((row) => row.code) })
}

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"table":[\n${lines(HTTP_STATUS_CODES)}\n],\n"filters":[\n${lines(filters)}\n]}`)
