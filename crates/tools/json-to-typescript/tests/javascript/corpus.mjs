// The answers of `main`'s JSON to TypeScript that tool-json-to-typescript is held to
// (src/tests/javascript.rs). `main` runs no TypeScript of its own here: `JsonToTypeScript.tsx`
// narrates a parse failure with `getJsonParseError` and converts with `jsonToTypeScript`
// (src/wasm/json-tools.ts), both exports of the `json-tools` wasm package. So this loads that
// package as `wasm-pack build wasm/crates/json-tools --target nodejs` makes it and asks it what
// the component asks: `narrateParseError('json', source)`, then
// `jsonToTypeScript(source, { optionalProperties, rootName: rootName.trim() || 'Root', useInterface })`,
// and `Unable to generate TypeScript from this JSON` for a failure of the second. The shell
// shows the empty state, not a conversion, for a source that is blank to `trim`. Regenerate the
// corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/json-to-typescript/tests/javascript/corpus.mjs /tmp/pkg-json \
//     > crates/tools/json-to-typescript/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const json = require(resolve(process.argv[2], 'json_tools.js'))

const narrate = (source) => {
  const reason = json.get_json_parse_error(source) ?? null
  return reason != null ? `Invalid JSON: ${reason}` : null
}

const convert = (source, { optionalProps, rootName, useInterface }) => {
  const narrated = narrate(source)
  if (narrated != null) return { ok: false, text: narrated }
  try {
    return { ok: true, text: json.json_to_typescript(source, useInterface, optionalProps, rootName.trim() || 'Root') }
  } catch {
    return { ok: false, text: 'Unable to generate TypeScript from this JSON' }
  }
}

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(113)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

const KEYS = [
  'id', 'name', 'user', 'users', 'items', 'data', 'a', 'b', 'z', 'x', 'item', 'Items', 'ITEMS', 's', 'as', 'ss',
  '2fa', '10', '2', '1', '0', '-1', '1.5', '007', '4294967295', '4294967296',
  'user_name', 'user-name', 'first name', 'x y z', 'a: b', 'a:b', 'a\nb', 'a"b', 'a\\b', '$ref', '@id', '#',
  '', ' ', 'ünï', 'été', '日本語', '😀', 'é', 'İ', 'ß', 'ǆ',
  '__proto__', 'constructor', 'toString', 'hasOwnProperty', 'prototype',
  'class', 'default', 'null', 'true', 'interface', 'type', 'Record', 'unknown', 'string',
]
const SCALARS = [
  'null', 'true', 'false', '0', '1', '-1', '1.5', '1e5', '1E-7', '12345678901234567890', '-0', '0.1',
  '""', '"a"', '"héllo"', '"line\\nbreak"', '"\\u00e9"', '"😀"',
]

const text = (depth) => {
  const roll = below(10)
  if (depth <= 0 || roll < 4) return pick(SCALARS)
  if (roll < 7) {
    const items = Array.from({ length: below(5) }, () => text(depth - 1))
    return `[${items.join(',')}]`
  }
  const members = Array.from({ length: below(6) }, () => `${JSON.stringify(pick(KEYS))}:${text(depth - 1)}`)
  return `{${members.join(',')}}`
}

// A value nested `depth` levels deep, in objects or in arrays.
const deepObject = (depth) => '{"a":'.repeat(depth) + '1' + '}'.repeat(depth)
const deepArray = (depth) => '['.repeat(depth) + '1' + ']'.repeat(depth)
const deepMixed = (depth) =>
  Array.from({ length: depth }, (_, i) => (i % 2 === 0 ? '{"k":' : '[')).join('') +
  '1' +
  Array.from({ length: depth }, (_, i) => (((depth - 1 - i) % 2) === 0 ? '}' : ']')).join('')

const SPEC = [
  '{"name":"John","age":30,"active":true}',
  '{"user":{"name":"John","address":{"city":"NYC"}}}',
  '{"items":[{"id":1},{"id":2}]}',
  '{"data":[1,"hello",true]}',
  '{"value":null}',
  '{"meta":{}}',
  '{"items":[]}',
  '{"name":"John"}',
  '{"name":"John","age":30}',
  '{"id":1}',
  '{\n  "name": "John",\n  "age": 30\n}',
]

const SHAPES = [
  // Arrays: one type, several, nested, empty, of objects that differ.
  '{"a":[1,2,3]}', '{"a":[1,"x",null,true,2,"y"]}', '{"a":[[1],[2,3],[]]}', '{"a":[[],[]]}', '{"a":[[[1]]]}',
  '{"a":[{"x":1},{"y":2}]}', '{"a":[{"x":1},{"x":"s"}]}', '{"a":[{"x":1},null,{"y":[]}]}', '{"a":[{}]}',
  '{"a":[{},{"b":1}]}', '{"a":[1,[2],{"b":3}]}', '{"users":[{"id":1,"tags":["a","b"]},{"id":2,"tags":[]}]}',
  '{"s":[{"a":1}],"as":[{"b":1}],"ss":[{"c":1}],"S":[{"d":1}]}',
  // Naming: Pascal case, a digit first, the same name taken twice, a name that collides with the root.
  '{"user_home-page v2":{"a":1},"2fa":{"b":1}}', '{"a":{"item":{"x":1}},"b":{"item":{"y":"s"}}}',
  '{"root":{"a":1}}', '{"Root":{"a":1}}', '{"a":{"a":{"a":{"a":1}}}}', '{"":{"a":1}}', '{" ":{"a":1}}',
  '{"é":{"a":1},"ünï":{"b":1},"日本語":{"c":1},"😀":{"d":1}}', '{"ß":{"a":1},"ǆ":{"b":1},"İ":{"c":1}}',
  '{"a:b":{"x":1},"a-b":{"y":1},"a b":{"z":1}}', '{"x":{"a":1},"X":{"b":1}}',
  // Keys that need quoting, or that read as other things.
  '{"a: b":1}', '{"a: b\\nc":1}', '{"a\\nb":1,"c":2}', '{"a\\"b":1}', '{"a\\\\b":{"x":1}}', '{"":1}', '{" ":1}',
  '{"class":1,"default":{"a":1},"interface":[1],"type":null}', '{"null":null,"true":true}',
  // Index-like keys: this Tool reads the text, so they stay where they were written.
  '{"b":1,"2":2,"a":3,"1":4}', '{"10":1,"9":2,"-1":3,"1.5":4,"007":5}', '{"4294967295":1,"4294967296":2,"0":3}',
  '{"2":{"x":1},"1":{"y":1}}',
  // Names `Object` has on its prototype, and keys written twice.
  '{"__proto__":{"a":1}}', '{"__proto__":1,"a":2}', '{"a":1,"__proto__":[1,2]}', '{"constructor":{"a":1}}',
  '{"toString":1,"hasOwnProperty":{"a":1}}', '{"a":1,"a":2}', '{"a":1,"b":2,"a":{"x":1}}', '{"a":{"x":1},"a":{"y":2}}',
  // Roots that are not objects.
  '[]', '[1]', '[1,"a"]', '[{"id":1}]', '[[1]]', '[{"a":1},{"b":2}]', '[null]', '1', '-1.5', '"text"', 'true', 'null',
  '{}', '{"a":{}}', '{"a":{},"b":{}}', '{"a":[{}],"b":{}}',
  // Values.
  '{"n":12345678901234567890,"f":1.5,"e":1e5,"z":-0}', '{"s":"line\\nbreak","t":"\\u00e9"}',
  // Whitespace JSON allows, and what it does not.
  ' {"a":1} ', '\n\t{"a":1}\r\n', '{ "a" : 1 , "b" : [ 1 , 2 ] }', '{"a":\n1}',
  '﻿{"a":1}', '{"a":1}﻿', ' {"a":1}', '{"a":1} ', ' {"a":1}', '{"a":1}　', '\u0085{"a":1}',
]

const INVALID = [
  '{', '}', '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a":1,}', '[1,]', '[1', '[', ']', '{bad', '{invalid}', "{'a':1}",
  '{a:1}', 'undefined', 'NaN', 'Infinity', '{"a":NaN}', '{"a":undefined}', '{"a":1}}', '{"a":1}{"b":2}', '{"a":1} x',
  '01', '+1', '.5', '1.', '1e', '0x10', '"unterminated', '"a" "b"', '{"a":"\\x"}', '{"a":"\\u12"}', '{"a":"tab\there"}',
  '{"a":1e999}', '{"a":-1e999}', '{"a":1,"b"}', '{"a":1 "b":2}', '// c\n{"a":1}', '{"a":1} // c', '/* c */{}', "'text'",
  'true false', 'tru', 'nul', '{"a":[1,2}', '{"a":{"b":1]}', '{"a":1}\u0000', '\u0000', ',', ':',
]

const BLANK = ['', ' ', '\n', '\t \r\n', ' ', '﻿', ' ', '　', '\u0085', '​', '᠎']

const ROOTS = ['Root', 'ApiResponse', '', '   ', '  Doc  ', 'a b', 'ünï', '﻿X', ' Y ', '\u0085Z', '1st', 'class', 'Record', 'x:y', '日本']

const cases = []
const add = (source, options) => {
  const blank = source.trim().length === 0
  cases.push({ source, ...options, blank, ...(blank ? {} : convert(source, options)) })
}
const options = (rootName, useInterface, optionalProps) => ({ rootName, useInterface, optionalProps })
const defaults = options('Root', true, false)
const everyOption = (source) => {
  for (const useInterface of [true, false]) {
    for (const optionalProps of [false, true]) add(source, options('Root', useInterface, optionalProps))
  }
}

for (const source of [...SPEC, ...SHAPES]) everyOption(source)
for (const source of [...SPEC, ...SHAPES]) add(source, options(pick(ROOTS), rand() < 0.5, rand() < 0.5))
for (const source of INVALID) add(source, defaults)
for (const source of BLANK) add(source, defaults)
for (const rootName of ROOTS) {
  for (const source of ['{"a":1}', '{}', '[1]', '{"x":{"y":[{"z":1}]}}']) {
    add(source, options(rootName, true, false))
    add(source, options(rootName, false, true))
  }
}

// Nesting: the parser stops at 128 levels, and the inference is recursive to that depth.
for (const depth of [1, 2, 10, 50, 100, 126, 127, 128, 129, 200, 1000]) {
  for (const source of [deepObject(depth), deepArray(depth), deepMixed(depth)]) add(source, defaults)
}
add(deepObject(20), options('Root', false, true))

// Width: many keys, many items, many distinct item types, and a long array of the same object.
const wide = (n) => `{${Array.from({ length: n }, (_, i) => `"k${i}":${i % 3 === 0 ? '{"v":1}' : i}`).join(',')}}`
add(wide(1000), defaults)
add(`{"a":[${Array.from({ length: 2000 }, (_, i) => `{"id":${i}}`).join(',')}]}`, defaults)
add(`{"a":[${Array.from({ length: 300 }, (_, i) => `{"k${i}":${i}}`).join(',')}]}`, defaults)
add(`{"a":[${Array.from({ length: 300 }, (_, i) => `[${'1,'.repeat(i % 7)}"s"]`).join(',')}]}`, defaults)
add(`{${Array.from({ length: 300 }, (_, i) => `"item${i % 40}":{"v${i % 5}":${i}}`).join(',')}}`, defaults)
add(`[${Array.from({ length: 500 }, (_, i) => (i % 2 ? '"s"' : String(i))).join(',')}]`, defaults)

// Random values, each under one set of options.
for (let i = 0; i < 500; i += 1) {
  const root = rand() < 0.15 ? text(3) : `{${Array.from({ length: 1 + below(5) }, () => `${JSON.stringify(pick(KEYS))}:${text(4)}`).join(',')}}`
  add(root, options(pick(ROOTS), rand() < 0.5, rand() < 0.5))
}

process.stdout.write(`${JSON.stringify(cases)}\n`)
