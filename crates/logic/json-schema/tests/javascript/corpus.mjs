// The answers of `main`'s JSON Schema Validator that logic-json-schema is held
// to (tests/javascript.rs). `validateJsonSchema` is imported from
// `src/utils/json-schema.ts` as it is, ajv 8.20.0 included; `describeErrors`
// and `computeValidation` of `JsonSchemaValidator.tsx` cannot be imported from
// a component, so the lines that join them are copied here. The corpus has
// four parts: the JSON-Schema-Test-Suite (MIT, the `json/` directory of the
// `jsonschema` 4.23.0 sdist, passed as the first argument), schemas and data
// written for each keyword, seeded random schemas with data that sits on
// their edges, and input that is malformed, deep or wide. Regenerate the
// corpus with Node 24 or later:
//   node crates/logic/json-schema/tests/javascript/corpus.mjs <suite>/json \
//     > crates/logic/json-schema/tests/javascript/corpus.json
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'

import Ajv from 'ajv'

const { validateJsonSchema } = await import('../../../../../src/utils/json-schema.ts')

// What `main` shows: `computeValidation` over `describeErrors`.
const asked = (source, schema) => {
  const result = validateJsonSchema(source, schema)
  if (result.valid) return { kind: 'valid', text: JSON.stringify(JSON.parse(source), null, 2) }
  const errors = result.errors ?? []
  const [first] = errors
  if (first && errors.length === 1 && first.keyword === 'parse') {
    return { kind: first.message.includes('data') ? 'data' : 'schema-text' }
  }
  if (first && errors.length === 1 && first.keyword === 'schema') return { kind: 'schema', reason: reasonOf(schema) }
  return { kind: 'violations', violations: errors.map(({ keyword, path }) => ({ keyword, path })) }
}

// Why ajv refused a schema, as its own message says it (`validateJsonSchema`
// keeps only "Invalid JSON Schema"): the case is compiled again to read it.
const reasonOf = (schema) => {
  try {
    new Ajv({ allErrors: true }).compile(JSON.parse(schema))
    // It compiles and then throws as it runs: a `$ref` that loops.
    return 'ref-loop'
  } catch (error) {
    const why = String(error.message)
    if (why.includes('unknown keyword')) return 'unknown-keyword'
    if (why.includes('unknown format')) return 'unknown-format'
    if (why.includes('no schema with key or ref')) return 'unknown-draft'
    if (why.includes('strict mode')) return 'strict'
    if (why.includes("can't resolve reference")) return 'ref-unresolved'
    if (why.includes('Maximum call stack')) return 'ref-loop'
    if (why.includes('regular expression')) return 'regex'
    if (why.includes('schema is invalid') || why.includes('must be object or boolean')) return 'meta'
    return 'other'
  }
}

const cases = []
const seen = new Set()
const add = (source, schema, label, expected = null, draft = 'draft7') => {
  const key = `${draft}\u0000${schema}\u0000${source}`
  if (seen.has(key)) return
  seen.add(key)
  cases.push({ label, draft, source, schema, expected, main: asked(source, schema) })
}

// 1. The JSON-Schema-Test-Suite, every draft. `main` knows draft-07, so the
// others are written with their `$schema`, as a user who pastes one writes it.
const SCHEMA_URIS = {
  draft4: 'http://json-schema.org/draft-04/schema#',
  draft6: 'http://json-schema.org/draft-06/schema#',
  draft7: 'http://json-schema.org/draft-07/schema#',
  'draft2019-09': 'https://json-schema.org/draft/2019-09/schema',
  'draft2020-12': 'https://json-schema.org/draft/2020-12/schema',
}
const suite = process.argv[2]
const filesOf = (directory) =>
  readdirSync(directory)
    .sort()
    .flatMap((name) => {
      const path = join(directory, name)
      if (name === 'format') return []
      return statSync(path).isDirectory() ? filesOf(path) : name.endsWith('.json') ? [path] : []
    })
for (const [draft, uri] of Object.entries(SCHEMA_URIS)) {
  const directory = join(suite, 'tests', draft)
  for (const path of filesOf(directory)) {
    const name = path.slice(directory.length + 1).replace(/\.json$/, '')
    for (const group of JSON.parse(readFileSync(path, 'utf8'))) {
      let { schema } = group
      if (draft !== 'draft7' && schema !== null && typeof schema === 'object' && !Array.isArray(schema) && !('$schema' in schema)) {
        schema = { $schema: uri, ...schema }
      }
      for (const test of group.tests) {
        add(JSON.stringify(test.data), JSON.stringify(schema), `${draft}/${name}: ${group.description}: ${test.description}`, test.valid, draft)
      }
    }
  }
}

// 2. Seeded random schemas of draft-07, with data on their edges.
let seed = 20261205
const next = () => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return seed / 4294967296
}
const int = (n) => Math.floor(next() * n)
const pick = (list) => list[int(list.length)]
const TYPES = ['string', 'number', 'integer', 'boolean', 'null', 'array', 'object']
const STR = ['', 'a', 'abc', 'abcd', 'ABC', 'a1', '日本語', '😀', '😀😀', 'é', 'é', 'foo@bar.com', '2024-01-01', ' ', 'x'.repeat(20), 'ab', 'ba']
const NUM = [0, 1, -1, 2, 3, 5, 10, 100, 0.5, 1.5, 0.1, 0.2, 0.3, 0.07, 0.01, 1e21, 1e-7, 2.5, 7, 9007199254740993, -0, 4, 6]
const PATTERNS = ['^a', 'b$', '^[a-z]+$', '\\d', '^\\w+$', '(?=a)abc', '^(a|b)+$', '^.{2,3}$', '\\p{L}', '^[^a]*$', 'é', '^$', '^\\S+$']
const KEYS = ['a', 'b', 'c', 'name', 'id', 'x', '0', '1', 'é', 'a.b', 'a/b', 'a~b', '']
const scalar = () => pick([() => pick(STR), () => pick(NUM), () => pick([true, false, null])])()
const json = (depth = 0) => {
  const roll = int(depth > 2 ? 5 : 9)
  if (roll < 5) return scalar()
  if (roll < 7) return Array.from({ length: int(5) }, () => json(depth + 1))
  return Object.fromEntries(Array.from({ length: int(5) }, () => [pick(KEYS), json(depth + 1)]))
}
const subschema = (depth) => {
  const out = {}
  const count = 1 + int(3)
  for (let i = 0; i < count; i += 1) {
    const roll = int(34)
    if (roll === 0) out.type = pick(TYPES)
    else if (roll === 1) out.type = [...new Set([pick(TYPES), pick(TYPES)])]
    else if (roll === 2) out.enum = [...new Map(Array.from({ length: 1 + int(3) }, () => json(2)).map((v) => [JSON.stringify(v), v])).values()]
    else if (roll === 3) out.const = json(2)
    else if (roll === 4) out.minimum = pick(NUM)
    else if (roll === 5) out.maximum = pick(NUM)
    else if (roll === 6) out.exclusiveMinimum = pick(NUM)
    else if (roll === 7) out.exclusiveMaximum = pick(NUM)
    else if (roll === 8) out.multipleOf = pick([1, 2, 0.1, 0.01, 0.5, 3, 0.25])
    else if (roll === 9) out.minLength = int(5)
    else if (roll === 10) out.maxLength = int(5)
    else if (roll === 11) out.pattern = pick(PATTERNS)
    else if (roll === 12) out.minItems = int(4)
    else if (roll === 13) out.maxItems = int(4)
    else if (roll === 14) out.uniqueItems = pick([true, false])
    else if (roll === 15) out.minProperties = int(4)
    else if (roll === 16) out.maxProperties = int(4)
    else if (roll === 17) out.required = [...new Set(Array.from({ length: 1 + int(3) }, () => pick(KEYS)))]
    else if (roll === 18 && depth < 3) out.items = subschema(depth + 1)
    else if (roll === 19 && depth < 3) out.items = [subschema(depth + 1), subschema(depth + 1)]
    else if (roll === 20 && depth < 3) (out.items = [subschema(depth + 1)]), (out.additionalItems = pick([false, subschema(depth + 1)]))
    else if (roll === 21 && depth < 3) out.properties = Object.fromEntries(Array.from({ length: 1 + int(3) }, () => [pick(KEYS), subschema(depth + 1)]))
    else if (roll === 22 && depth < 3) out.additionalProperties = pick([false, true, subschema(depth + 1)])
    else if (roll === 23 && depth < 3) out.patternProperties = { [pick(['^a', '^[a-c]$', 'x$'])]: subschema(depth + 1) }
    else if (roll === 24 && depth < 3) out.propertyNames = subschema(depth + 1)
    else if (roll === 25 && depth < 3) out.contains = subschema(depth + 1)
    else if (roll === 26 && depth < 3) out.allOf = [subschema(depth + 1), subschema(depth + 1)]
    else if (roll === 27 && depth < 3) out.anyOf = [subschema(depth + 1), subschema(depth + 1)]
    else if (roll === 28 && depth < 3) out.oneOf = [subschema(depth + 1), subschema(depth + 1)]
    else if (roll === 29 && depth < 3) out.not = subschema(depth + 1)
    else if (roll === 30 && depth < 3) out.if = subschema(depth + 1), (out.then = subschema(depth + 1)), (out.else = subschema(depth + 1))
    else if (roll === 31 && depth < 3) out.dependencies = { [pick(KEYS)]: pick([[pick(KEYS)], subschema(depth + 1)]) }
    else if (roll === 32) out.title = 'a title'
    else if (roll === 33) out.default = json(1)
  }
  return out
}
for (let i = 0; i < 1000; i += 1) {
  const schema = subschema(0)
  const datas = Array.from({ length: 3 }, () => json())
  // Data that satisfies some of the schema's own values sits on its edges.
  if ('const' in schema) datas.push(schema.const)
  if (schema.enum) datas.push(schema.enum[0])
  for (const data of datas) add(JSON.stringify(data), JSON.stringify(schema), `random ${i}`)
}

// 3. Written for each keyword, and for what the Tool is asked in practice.
const SIMPLE = { type: 'object', required: ['name', 'age'], properties: { name: { type: 'string' }, age: { type: 'number' } } }
const written = [
  [{ name: 'John', age: 30 }, SIMPLE], [{ name: 'John', age: 'thirty' }, SIMPLE], [{ name: 'John' }, SIMPLE], [{ name: 123 }, SIMPLE],
  [[1, 'two', 3], { type: 'array', items: { type: 'number' } }], [{ address: { zip: 12345 } }, { type: 'object', properties: { address: { type: 'object', properties: { zip: { type: 'string' } } } } }],
  [{ a: 1 }, { $ref: '#/definitions/x', definitions: { x: { type: 'string' } } }], [{ a: { a: { a: 1 } } }, { definitions: { n: { properties: { a: { $ref: '#/definitions/n' } }, type: 'object' } }, $ref: '#/definitions/n' }],
  [1, { $ref: '#' }], [1, { allOf: [{ $ref: '#' }] }], [1, { definitions: { a: { $ref: '#/definitions/b' }, b: { $ref: '#/definitions/a' } }, $ref: '#/definitions/a' }],
  [1, { $ref: 'http://example.com/remote.json' }], [1, { $ref: 'file:///etc/passwd' }], [1, { $ref: 'https://json-schema.org/draft-07/schema#' }], [{ type: 'string' }, { $ref: 'http://json-schema.org/draft-07/schema#' }], [{ type: 5 }, { $ref: 'http://json-schema.org/draft-07/schema#' }],
  [1, { $id: 'http://example.com/root.json', definitions: { a: { $id: 'a.json', type: 'string' } }, $ref: 'a.json' }],
  [1, true], [1, false], [{}, {}], [[], []], [1, 5], [1, null], [1, 'x'], [1, [1]],
  ['a@b.co', { type: 'string', format: 'email' }], ['nope', { type: 'string', format: 'email' }], ['2024-01-01', { format: 'date' }], ['x', { format: 'no-such-format' }],
  ['abc', { pattern: '[' }], ['abc', { pattern: '(?=a)abc' }], ['abc', { pattern: '(?<=a)bc' }], ['aaaaaaaaaaaaaaaaaaaa!', { pattern: '^(a+)+$' }], ['é', { pattern: '^\\w$' }], ['😀', { maxLength: 1 }], ['😀', { pattern: '^.$' }], ['ab', { pattern: '\\p{L}+' }],
  ['\n', { pattern: '^.$' }], ['a\n', { pattern: 'a$' }], [' ', { pattern: '^.$' }], ['A', { pattern: '(?i)a' }], ['a', { pattern: 'a{2' }], ['aa', { pattern: 'a{2}' }], ['a', { pattern: '\\cJ' }], ['/', { pattern: '\\/' }],
  [1, { type: 'integer' }], [1.0, { type: 'integer' }], [1.5, { type: 'integer' }], [1e300, { type: 'integer' }], [-0, { type: 'integer' }], [0.07, { multipleOf: 0.01 }], [0.3, { multipleOf: 0.1 }], [1e308, { multipleOf: 0.5 }], [9007199254740993, { maximum: 9007199254740992 }], [123456789012345678901234567890, { maximum: 1e29 }],
  [{ a: 1, b: 2 }, { additionalProperties: false, properties: { a: {} } }], [{ a: 1 }, { dependencies: { a: ['b'] } }], [{ a: 1 }, { dependencies: { a: { required: ['b'] } } }],
  [{ a: 1 }, { if: { required: ['a'] }, then: { required: ['b'] } }], [{ a: 1 }, { if: { required: ['z'] }, else: { required: ['b'] } }],
  [5, { oneOf: [{ type: 'number' }, { minimum: 3 }] }], [5, { anyOf: [{ type: 'string' }, { minimum: 30 }] }], [5, { not: { type: 'number' } }], [[1, 1], { uniqueItems: true }], [[{ a: 1 }, { a: 1 }], { uniqueItems: true }], [[1, true], { uniqueItems: true }], [[0, false], { uniqueItems: true }], [[1, 1.0], { uniqueItems: true }],
  [{ '': 1, '0': 1, a: 1 }, { required: ['0', ''] }], [{ a: 1 }, { propertyNames: { maxLength: 0 } }], [[1, 2, 3], { contains: { const: 4 } }], [[1, 2, 3], { items: [{ type: 'number' }], additionalItems: { type: 'string' } }],
  [{ a: 1 }, { type: 'object', unknownKeyword: 1 }], [{ a: 1 }, { type: 'object', 'x-note': 'hi' }], [{ a: 1 }, { type: 'object', $comment: 'hi', title: 't', description: 'd', examples: [1] }], [1, { nullable: true, type: 'string' }], [null, { nullable: true, type: 'string' }], [1, { type: 'number', default: 'x' }],
  [1, { $schema: 'http://json-schema.org/draft-07/schema#', type: 'number' }], [1, { $schema: 'http://json-schema.org/draft-07/schema', type: 'number' }], [1, { $schema: 'http://json-schema.org/draft-04/schema#', type: 'number' }], [1, { $schema: 'http://json-schema.org/draft-06/schema#', type: 'number' }], [1, { $schema: 'https://json-schema.org/draft/2019-09/schema', type: 'number' }], [1, { $schema: 'https://json-schema.org/draft/2020-12/schema', type: 'number' }], [1, { $schema: 'http://example.com/custom', type: 'number' }], [1, { $schema: 5, type: 'number' }], [1, { $schema: 'http://json-schema.org/schema#', type: 'number' }],
  [1, { type: 999 }], [1, { type: 'nope' }], [1, { minimum: 'a' }], [1, { required: 'a' }], [1, { properties: 5 }], [1, { items: 5 }], [1, { enum: [] }], [1, { enum: 5 }], [1, { minLength: -1 }], [1, { multipleOf: 0 }], [1, { multipleOf: -1 }], [1, { minLength: 1.5 }], [1, { required: ['a', 'a'] }], [1, { enum: [1, 1] }], [1, { allOf: [] }], [1, { additionalProperties: 5 }],
  [{}, { properties: { __proto__: { type: 'string' } } }], [{ __proto__: 1 }, { required: ['__proto__'] }], [{ constructor: 1 }, { required: ['constructor'] }],
]
written.forEach(([data, schema], i) => add(JSON.stringify(data), JSON.stringify(schema), `written ${i}`))
// Text as it is typed, which `JSON.stringify` cannot write.
const RAW = [
  ['{"a":1}', '{"type":"object"}'], [' {"a":1} ', ' {"type":"object"} '], ['\n\t{"a":1}\r\n', '{}'], ['', '{}'], ['{}', ''], ['{bad', '{}'], ['{}', '{bad'], ['{bad', '{bad'], ['undefined', '{}'], ['{}', 'undefined'], ["{'a':1}", '{}'], ['{"a":1,}', '{}'], ['[1,]', '{}'], ['{"a":01}', '{}'], ['{"a":.5}', '{}'], ['{"a":1e5}', '{}'], ['{"a":1E+5,"b":-0,"c":1.0}', '{}'],
  ['﻿{}', '{}'], ['{}', '﻿{}'], [' {}', '{}'], ['{"a":"\\ud800"}', '{}'], ['{"a":"\\ud83d\\ude00"}', '{"properties":{"a":{"maxLength":1}}}'], ['{"a":"\\u0000\\u001f\\u007f\\u2028"}', '{}'],
  ['{"a":1,"a":2}', '{"properties":{"a":{"const":2}}}'], ['{"b":1,"2":1,"1":1,"a":1,"01":1}', '{}'], ['{"__proto__":{"x":1}}', '{}'], ['{"a":1e999}', '{}'], ['{"a":-1e999}', '{}'], ['[1e999]', '{"items":{"maximum":1}}'], ['1e999', '{"maximum":1}'],
  ['123456789012345678901234567890', '{}'], ['100000000000000.125', '{}'], ['0.1', '{"multipleOf":0.1}'], ['[0.1,0.2,0.30000000000000004,1e21,1e-7,5e-324,1.7976931348623157e308,100000000000000000000,12345678901234567890]', '{}'],
  ['{"a":1}', '{"type":"object","properties":{"a":{"type":"string"}}}'], ['{"a":1}', '{"$ref":"#/definitions/missing"}'], ['{"a":1}', '{"$ref":"#/properties/x"}'], ['{"a":1}', '{"$ref":"#/$defs/x","$defs":{"x":{"type":"string"}}}'],
  ['null', 'null'], ['true', 'true'], ['"s"', '"s"'], ['0', '[]'], ['[]', '[]'],
]
RAW.forEach(([source, schema], i) => add(source, schema, `raw ${i}`))

// 4. Deep and wide. The depth `serde_json` reads is 128 levels; the rest of
// these stay under the 2 MiB a document may be.
const nest = (depth, leaf, open, close) => open.repeat(depth) + leaf + close.repeat(depth)
for (const depth of [1, 2, 10, 50, 100, 127, 128, 129]) {
  add(nest(depth, '1', '[', ']'), '{}', `deep array ${depth}`)
  add(nest(depth, '1', '{"a":', '}'), '{}', `deep object ${depth}`)
  add('{}', nest(depth, '{}', '{"not":', '}'), `deep not ${depth}`)
  add(nest(depth, '1', '{"a":', '}'), nest(depth, '{"type":"string"}', '{"properties":{"a":', '}}'), `deep properties ${depth}`)
  add(nest(depth, '1', '[', ']'), nest(depth, '{"type":"string"}', '{"items":', '}'), `deep items ${depth}`)
}
add(JSON.stringify(Array.from({ length: 500 }, (_, i) => i)), '{"type":"array","items":{"type":"integer"},"uniqueItems":true}', 'wide array')
add(JSON.stringify(Array.from({ length: 500 }, (_, i) => `v${i}`)), '{"type":"array","items":{"type":"integer"}}', 'wide array, every item wrong')
add(JSON.stringify(Object.fromEntries(Array.from({ length: 300 }, (_, i) => [`k${i}`, i]))), '{"type":"object","additionalProperties":false,"properties":{"k1":{"type":"string"}}}', 'wide object, many extras')
add(JSON.stringify('x'.repeat(10000)), '{"maxLength":9999}', 'long string')
add(JSON.stringify('x'.repeat(10000)), '{"pattern":"^x+$"}', 'long string, pattern')
// `main` takes 2^n steps for n letters here (30 of them hang its tab), so the
// corpus keeps n small enough for Node to answer; the Rust side is held to a
// bound on far more in tests/bounds.rs.
add(JSON.stringify(['a'.repeat(20) + '!']), '{"items":{"pattern":"^(a+)+$"}}', 'ReDoS pattern')
add(JSON.stringify(Array.from({ length: 50 }, () => 'a'.repeat(20) + '!')), '{"items":{"pattern":"^(a|aa)+$"}}', 'ReDoS pattern, many items')
add('{}', JSON.stringify({ allOf: Array.from({ length: 200 }, () => ({ type: 'object' })) }), 'wide allOf')
add('{}', JSON.stringify({ definitions: Object.fromEntries(Array.from({ length: 200 }, (_, i) => [`d${i}`, { $ref: `#/definitions/d${i + 1}` }])), $ref: '#/definitions/d0' }), 'ref chain of 200')

process.stdout.write(JSON.stringify({ cases }))
