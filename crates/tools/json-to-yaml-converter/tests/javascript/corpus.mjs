// The answers of `main`'s JSON ↔ YAML Tool that tool-json-to-yaml-converter is held to
// (tests/javascript.rs). `main` runs its conversions in the `parsers` and `json-tools` wasm
// packages (src/wasm/parsers.ts, src/wasm/json-tools.ts), so this loads those two packages
// as `wasm-pack build wasm/crates/<name> --target nodejs` makes them, and asks them what
// `JsonToYamlConverter.tsx` asks (`compute`, and the codec shell's narration of a failure).
// Regenerate the corpus with Node:
//   wasm-pack build wasm/crates/parsers --target nodejs --out-dir /tmp/pkg-parsers
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/json-to-yaml-converter/tests/javascript/corpus.mjs /tmp/pkg-parsers /tmp/pkg-json \
//     > crates/tools/json-to-yaml-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const parsers = require(resolve(process.argv[2], 'parsers.js'))
const json = require(resolve(process.argv[3], 'json_tools.js'))

// `JsonToYamlConverter.tsx`'s `compute`, as `CodecShell`'s `wrappedCompute` wraps it: a failure
// whose source has a parse error is `Invalid <FORMAT>: <reason>`, any other failure is as thrown.
const answer = (mode, source) => {
  // `isEmpty`: a blank source is not converted.
  if (source.trim().length === 0) return { blank: true }
  try {
    return { ok: true, text: mode === 'json-to-yaml' ? parsers.json_to_yaml(source) : parsers.yaml_to_json(source, 2) }
  } catch (error) {
    const reason = mode === 'json-to-yaml' ? json.get_json_parse_error(source) : parsers.get_yaml_parse_error(source)
    const label = mode === 'json-to-yaml' ? 'JSON' : 'YAML'
    return { ok: false, text: reason != null ? `Invalid ${label}: ${reason}` : error.message }
  }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261206
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Every kind of text a value or key can hold, to see what is quoted and what is not.
const STRINGS = [
  '', 'a', 'John', 'hello world', 'hello\nworld', 'a: b', 'a:b', 'a #b', '#a', 'a#b', ':', '-', '- a', '? a', '- ', '[a]', '{a}', '[', '{', ']', '}', ',', 'a, b', '&a', '*a', '!a', '!!str a', '|', '>', '|-', '%a', '@a', '`a`',
  "it's", 'say "hi"', 'back\\slash', 'tab\there', 'cr\rhere', '\r\n', ' padded ', ' ', '  ', '日本語', '🎉', '🚀👨‍👩‍👧', 'é', 'é', '\u0000', '\u0001', '\u007f', '﻿', ' ', '\u2028',
  'true', 'false', 'True', 'False', 'TRUE', 'FALSE', 'yes', 'no', 'on', 'off', 'Yes', 'NO', 'y', 'n', 'null', 'Null', 'NULL', '~', 'nil',
  '0', '1', '-1', '1.5', '1e3', '1E3', '1_000', '0x1F', '0o17', '0b11', '.5', '5.', '+1', '-.5', '.inf', '-.inf', '.nan', '.NaN', 'Infinity', 'NaN', '007', '1e999', '2001-01-01', '12:30:45', '1.2.3', '0.1', '1 2',
  '---', '...', '--- a', 'a ---', '<<', '=', '~a', 'a~',
]
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '1e21', '1e20', '1e-6', '1e-7', '123456789', '12345678901234567890', '9007199254740991',
  '9007199254740992', '9007199254740993', '18446744073709551615', '18446744073709551616', '-9223372036854775808', '123456789012345678901234567890', '0.1234567890123456789', '1.7976931348623157e308', '5e-324',
  '2.2250738585072014e-308', '0.30000000000000004', '100000000000000000000', '0e0', '-0.0', '0.0', '12e-10', '3.14159', '2.718281828459045', '4.35', '1.005', '0.7', '1e999', '-1e999', '1e309',
]
const KEYS = [
  'a', 'b', 'name', 'age', 'z', 'id', '1', '2', '10', '0', '01', '-1', '4294967295', '__proto__', 'é', '😀', '', ' ', 'a b', 'a"b', "a'b", 'a:b', 'a: b', 'a#b', 'a,b', 'a\nb', 'a.b', '-a', 'a-', '{a}', '[a]', '&a', '*a', '?a',
  '|a', '<a>', '!a', '%a', '@a', 'true', 'null', '~', 'a\\b', 'key with spaces', 'k:',
]

const scalar = () => {
  switch (next(6)) {
    case 0: return 'null'
    case 1: return pick(['true', 'false'])
    case 2: return pick(NUMBERS)
    default: return JSON.stringify(pick(STRINGS))
  }
}
const value = (depth) => {
  if (depth <= 0 || next(3) === 0) return scalar()
  if (next(2) === 0) return `[${Array.from({ length: next(4) }, () => value(depth - 1)).join(pick([',', ', ']))}]`
  return object(depth - 1)
}
const object = (depth) =>
  `{${Array.from({ length: next(4) }, () => `${JSON.stringify(pick(KEYS))}${pick([':', ': '])}${value(depth)}`).join(pick([',', ', ']))}}`
const document = () => (next(5) === 0 ? value(3) : object(1 + next(4)))

const JSON_CASES = [
  '{"name":"John","age":30}', '{"a":{"b":{"c":1}}}', '{"items":[1,2,3]}', '"hello"', '42', 'true', 'null', '{"msg":"hello\\nworld"}', '{"emoji":"🎉","cjk":"日本語"}', '', '   ', '{invalid}', '{"a":1,}', '[1,2,3,]',
  '{"name":"John","age":30,"tags":["dev","tools"],"nested":{"key":"value"}}', '{}', '[]', '[[]]', '[[],[]]', '{"a":{}}', '{"a":[]}', '{"a":[[]]}', '{"a":[{}]}', '[{}]', '[{},{}]', '[[1,2],[3,4]]', '[[[1]]]',
  '[{"a":1,"b":2},{"a":3,"b":4}]', '[{"a":{"b":1}}]', '[{"a":[1,2]}]', '[{"a":[{"b":1}]}]', '{"a":[{"b":[{"c":1}]}]}', '[1,[2,[3,[4]]]]', '{"a":1,"a":2}', '{"b":1,"a":2}', '{"a":null}', '[null,null]',
  '{"a":"1"}', '{"a":"true"}', '{"a":"null"}', '{"a":""}', '{"a":" "}', '{"a":"a: b"}', '{"a":"- b"}', '{"a":"# b"}', '{"a":"b #c"}', '{"a":"line1\\nline2"}', '{"a":"line1\\r\\nline2"}', '{"a":"\\"quoted\\""}',
  '{"a":"back\\\\slash"}', '{"a":"\\t"}', '{"a":"\\u0000"}', '{"a":"\\ud800"}', '{"a":"\\ud83d\\ude00"}', '{"a":"é\\u0301"}', '{"a":"~"}', '{"a":"yes"}', '{"a":"0x1F"}', '{"a":"1e3"}', '{"a":".inf"}', '{"a":"NaN"}',
  '{"a":1e2}', '{"a":-0}', '{"a":0.1}', '{"a":1.50}', '{"a":1E+2}', '{"a":18446744073709551615}', '{"a":18446744073709551616}', '{"a":123456789012345678901234567890}', '{"a":0.1234567890123456789}', '{"a":1e999}',
  '{"a":[1e2,-0.0]}', '{"a":[1,"x",null,true,{"b":2}]}', '{"": 1}', '{"":{"":[]}}', '{" ":1}', '{"a b":1}', '{"a:b":1}', '{"a#b":1}', '{"-":1}', '{"- a":1}', '{"true":1}', '{"null":1}', '{"1":1}', '{"é":1}', '{"😀":[{"😀":1}]}',
  '{"a":1}{"b":2}', '{"a":1} x', '[', ']', '{"a":1', '{a:1}', "{'a':1}", '﻿{"a":1}', '﻿', ' {"a":1} ', '\n{"a":1}\n', '{"a":01}', '{"a":.5}', '{"a":+1}', '{"a":NaN}', '{"a":Infinity}', '{"a":"\\x"}', '{"a":"tab\there"}',
]
for (let i = 0; i < 640; i += 1) JSON_CASES.push(document())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 80; i += 1) {
  const text = document()
  JSON_CASES.push(text.slice(0, next(text.length)), text.replace(pick([',', ':', '"', '{', '}', '[', ']']), pick(['', ',', ';', "'"])))
}

const YAML_SCALARS = [
  'a', 'John', 'hello world', '30', '-1', '0', '1.5', '1e3', '1E3', '1_000', '0x1F', '0o17', '0b11', '.5', '5.', '+1', '-.5', '.inf', '-.inf', '.nan', '.NaN', '.Inf', 'Infinity', 'NaN', '007', '1e999', '9007199254740993',
  '18446744073709551616', '123456789012345678901234567890', '0.30000000000000004', '2001-01-01', '12:30:45', '1.2.3', 'true', 'false', 'True', 'False', 'TRUE', 'FALSE', 'yes', 'no', 'on', 'off', 'Yes', 'NO', 'y', 'n',
  'null', 'Null', 'NULL', '~', '', 'nil', '"quoted"', "'single'", '"a\\nb"', '"a\\tb"', '"a\\u00e9b"', '"a\\x41b"', '"a\\\\b"', '"a\\"b"', "'it''s'", "'a\\nb'", '""', "''", '"', "'", '"a', "'a", 'a"', "a'", '"a" b', "'a' b",
  '"true"', '"1"', '"null"', '"~"', "'true'", "'1'", 'a: b', 'a:b', 'a #b', 'a#b', '# comment', 'a # comment', '"a # b"', 'a: b: c', '- a', '-a', '- ', '? a', '[a', 'a]', '{a', 'a}', '[a, b]', '[]', '{}', '[ ]', '{ }',
  '{a: 1}', '{a: 1, b: 2}', '{a: [1, 2]}', '[{a: 1}, {b: 2}]', '[a, [b, [c]]]', '{a: {b: {c: 1}}}', '[a, b', '{a: 1', '[a,, b]', '[a, b,]', '{a: 1,}', '{a}', '{a: }', '{: a}', '[1, 2]x', '[1] # c', '{"a": 1}', '{"a": "b, c"}', "{'a': 'b'}",
  '&a x', '*a', '&a', '&a\n', '!!str 1', '!!int "1"', '!tag x', '<<: *a', '<<', '|', '>', 'text', '日本語', '🎉', 'é', '\ttab', 'a\tb', '\\', 'a\\b', '@a', '`a`', '%a', '|a', '>a', '=', '---', '...', '--- a', 'a ---',
]
const YAML_KEYS = ['a', 'b', 'name', 'age', 'z', 'id', '1', 'true', 'null', '~', '"a b"', "'a b'", 'a b', 'a-b', 'a.b', '日本語', '😀', '"a: b"', '? a', '<<', '&a', '*a', '!a', '"', '"" ', 'a"b', "a'b", '-', '- a', '[a]', '{a}', '0x1', '1e3', '.5']

const scalarLine = () => pick(YAML_SCALARS)
const INDENTS = [2, 2, 2, 4, 1, 3]
const lines = (depth, indent) => {
  const pad = ' '.repeat(indent)
  const out = []
  const count = 1 + next(3)
  const asSequence = next(3) === 0
  for (let i = 0; i < count; i += 1) {
    const step = pick(INDENTS)
    if (asSequence) {
      if (depth > 0 && next(3) === 0) {
        out.push(`${pad}-`, ...lines(depth - 1, indent + step))
      } else if (depth > 0 && next(4) === 0) {
        out.push(`${pad}- ${pick(YAML_KEYS)}: ${scalarLine()}`, `${pad}${' '.repeat(2)}${pick(YAML_KEYS)}: ${scalarLine()}`)
      } else {
        out.push(`${pad}- ${scalarLine()}`)
      }
    } else if (depth > 0 && next(3) === 0) {
      out.push(`${pad}${pick(YAML_KEYS)}:`, ...lines(depth - 1, indent + step))
    } else if (next(8) === 0) {
      out.push(`${pad}${pick(YAML_KEYS)}: ${pick(['|', '>', '|-', '>-', '|+', '>+'])}`, ...Array.from({ length: next(3) }, () => `${pad}${' '.repeat(step)}${pick(['line', 'two words', '', '  indented', '# not a comment'])}`))
    } else {
      out.push(`${pad}${pick(YAML_KEYS)}: ${scalarLine()}`)
    }
  }
  return out
}
const yamlDocument = () => {
  const text = lines(1 + next(3), 0).join(pick(['\n', '\n', '\n', '\r\n']))
  const comment = next(6) === 0 ? '# top comment\n' : ''
  const marker = next(8) === 0 ? pick(['---\n', '--- \n', '---\r\n']) : ''
  const end = next(10) === 0 ? pick(['\n...', '\n---\nb: 2', '\n--- \nb: 2', '\n...\n---\nb: 2']) : ''
  return `${comment}${marker}${text}${end}${pick(['', '', '\n', '\r\n', '\n\n'])}`
}

const YAML_CASES = [
  'name: John\nage: 30', 'a:\n  b:\n    c: 1', 'items:\n  - 1\n  - 2\n  - 3', 'text: |\n  line one\n  line two', 'key: [unclosed', '', '   ', 'a: 1', 'a: 1\nb: 2\n', '- a\n- b', '- a\n-\n  - b', '- - a\n  - b\n- - c',
  '- a: 1\n  b: 2\n- c: 3', '- a: 1\n    b: 2', '-\n  a: 1\n  b: 2', 'a:\n- 1\n- 2', 'a:\n- b: 1\n  c: 2\n- d: 3', 'a: [1, 2, 3]', 'a: {b: 1, c: 2}', '[1, 2, 3]', '{a: 1}', '[a, b', '{a: 1', 'a: [b', '- [a', '[a]\nb: 1', '[a]\n[b]',
  'a: 1\n  b: 2', 'a:\n b: 1\n  c: 2', 'a: 1\n b: 2', 'a:\n    b: 1\n  c: 2', 'a:\n  b: 1\n c: 2', '  a: 1\n  b: 2', '  a: 1\nb: 2', 'a: 1\n  - b', '- a\n b', '\ta: 1', 'a:\tb', 'a: 1\n\tb: 2', 'a:\n\tb: 1',
  'a: |\n  one\n  two\nb: 1', 'a: |-\n  one\n  two\n\nb: 1', 'a: |+\n  one\n\n\nb: 1', 'a: >\n  one\n  two\n\n  three\nb: 1', 'a: >-\n  one\n  two', 'a: >+\n  one\n\n', 'a: |\n\n  one', 'a: |\n    deep\n  shallow', 'a: |2\n    x', 'a: |\n', 'a: |', 'a: >\n x\n  y\n z',
  'a: |\n  x\n b: 1', 'a: |\n x\n  y', 'a: |\n  # not a comment\n  b: not a key', 'a:\n  b: |\n    x\n  c: 1', '- |\n  x\n- y', '|\n  x', '>\n  x', 'a: "multi\n  line"', "a: 'multi\n  line'", 'a: plain\n  continued', 'a: plain\n\n  continued',
  '---\na: 1', '--- \na: 1', '---\na: 1\n---\nb: 2', 'a: 1\n---\nb: 2', 'a: 1\n...\nb: 2', 'a: 1\n...', '---\n---\na: 1', '---\n--- [1]', '---', '--- a', '--- |\n  x', '--- >\n  x', '... ', '---\n...', '# only a comment', '# a\n# b', '# a\na: 1', 'a: 1 # c', 'a: "1 # c"', 'a: 1 #c', 'a: 1#c',
  '%YAML 1.2\n---\na: 1', '%TAG ! tag:x,2000:\n---\na: 1', 'a: &anchor 1\nb: *anchor', 'a: &x\n  b: 1\nc: *x', 'a: &x [1, 2]\nb: *x', 'base: &b\n  x: 1\nd:\n  <<: *b\n  y: 2', '- &a 1\n- *a', 'a: *missing', '&a a: 1', '&a\na: 1', 'a: &a\nb: *a',
  'a: !!str 1', 'a: !!int "1"', 'a: !!float 1', 'a: !!bool yes', 'a: !!null x', 'a: !custom x', 'a: !!binary aGVsbG8=', 'a: !<tag:x> v', '!!map\na: 1', '!!seq\n- 1',
  '? a\n: 1', '? [a, b]\n: 1', '? |\n  a\n: 1', '"a b": 1', "'a b': 1", '"a: b": 1', 'a b: 1', '"a\\nb": 1', '1: a', 'true: a', 'null: a', '~: a', ': a', '? a', 'a: 1\na: 2', 'a: 1\nb: 2\na: 3', '{a: 1, a: 2}', '1: a\n01: b\n1.0: c', '-1: a', '.5: a', '1e3: a',
  'a: yes\nb: no\nc: on\nd: off\ne: Y\nf: N\ng: True\nh: TRUE', 'a: ~\nb: null\nc: Null\nd: NULL\ne:\nf: ""', 'a: 0x1F\nb: 0o17\nc: 0b11\nd: 017\ne: 1_000\nf: +1\ng: .5\nh: 5.\ni: -.5\nj: 1e3\nk: 1.5e-3', 'a: .inf\nb: -.inf\nc: .nan\nd: .Inf\ne: .INF\nf: .NaN',
  'a: 9007199254740993\nb: 18446744073709551615\nc: 18446744073709551616\nd: -9223372036854775808\ne: 123456789012345678901234567890\nf: 0.1234567890123456789\ng: 1e999\nh: 5e-324\ni: 1.7976931348623157e308',
  'a: 2001-01-01\nb: 2001-01-01T00:00:00Z\nc: 12:30:45\nd: 1:30', 'a: "\\u00e9"\nb: "\\U0001F600"\nc: "\\x41"\nd: "\\0"\ne: "\\e"\nf: "\\/"\ng: "\\N\\_\\L\\P"\nh: "\\z"', 'a: "tab\\there"\nb: "nl\\nhere"\nc: "q\\"q"\nd: "bs\\\\"', "a: 'it''s'\nb: 'a\\nb'\nc: ''''\nd: ''", 'a: "unterminated', "a: 'unterminated", 'a: "x" y', "a: 'x' y", 'a: x "y"', 'a: "x"\nb: \'y\'',
  'a: 日本語\nb: 🎉\nc: é\nd: 🚀👨‍👩‍👧', 'é: 1\n日本語: 2\n😀: 3', '﻿a: 1', 'a: 1\r\nb: 2\r\n', 'a: 1\rb: 2', 'a: |\r\n  x\r\n  y\r\n', 'a:\r\n  - 1\r\n  - 2', 'a: 1\n\n\nb: 2', '\n\na: 1', 'a: 1\n\n\n', 'a:\n\n  b: 1', 'a:\n  # c\n  b: 1', 'a:\n  b: 1\n  # c\n  c: 2', 'a:  \n  b: 1', 'a: 1  \nb: 2  ', 'a:    1',
  'a: [1, [2, [3, [4]]]]', 'a: {b: {c: {d: 1}}}', 'a: [{b: 1}, {c: [2, 3]}]', 'a: [1,2,3]', 'a: [ 1 , 2 ]', 'a: [1, 2]x', 'a: [1, 2] # c', 'a: [1, "b, c", \'d, e\']', 'a: ["x]", y]', "a: {b: 'c}', d: e}", 'a: [\n  1,\n  2\n]', 'a: {\n  b: 1\n}', 'a: [1,\n  2]', 'a: {b: 1,\n  c: 2}',
  'a: [,]', 'a: [1,,2]', 'a: [1 2]', 'a: {b}', 'a: {b:1}', 'a: {b: 1 c: 2}', 'a: [a: 1]', 'a: [? a]', 'a: [!!str x]', 'a: [&x 1, *x]', 'a: [|]', 'a: [>]', 'a: [-]', 'a: [- a]', 'a: [#c]', 'a: [a #c]', 'a: [~, null, true]',
  'a: b: c', 'a: - b', 'a: -b', 'a: [b]: c', 'a:b', 'a :b', 'a : b', 'a  :  b', ':a', ': ', 'a:', 'a: ', ':', '-', '- ', '-\n-', '- -', '- - -', '-a', '--a', '---a', '--- -', 'a: -', 'a: - ', 'a: --', 'a: ---',
  'a: |\n  x\n\nb: >\n  y\n\nc: z', 'a:\n  - b\n  - c\nd:\n  - e', 'a:\n  - b:\n      - c\n      - d\n  - e', 'a:\n    - b\n    - c', 'a:\n  -   b\n  -   c', 'a:\n  - b\n   - c', 'a:\n  - b\n - c', '- a\n  - b', '- a\n  b: 1', '- a: 1\n  - b', 'a:\n  - - 1\n    - 2\n  - - 3',
]
for (let i = 0; i < 640; i += 1) YAML_CASES.push(yamlDocument())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 80; i += 1) {
  const text = yamlDocument()
  YAML_CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick([':', '-', '[', ']', '{', '}', '"', "'", ' ', '\n']), pick(['', ':', '[', '"', '\t', ' ', '\n'])))
}

// A pile of aliases that would be a billion strings if they were expanded.
const bomb = (levels) => ['a0: &a0 ["lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol"]']
  .concat(Array.from({ length: levels }, (_, i) => `a${i + 1}: &a${i + 1} [${Array(9).fill(`*a${i}`).join(', ')}]`)).join('\n')
YAML_CASES.push(bomb(8), `${bomb(8)}\nb: *a8`, bomb(3))

// The depth where a document is refused, on each side of the limit (blocks nest to 128, a flow
// collection under a key to 126, which is why these two sizes tell the forms apart).
for (const levels of [127, 129]) {
  JSON_CASES.push(`${'['.repeat(levels)}1${']'.repeat(levels)}`, `${'{"a":'.repeat(levels)}1${'}'.repeat(levels)}`)
  YAML_CASES.push(
    `${'['.repeat(levels)}1${']'.repeat(levels)}`,
    `a: ${'['.repeat(levels)}1${']'.repeat(levels)}`,
    `a: ${'{b: '.repeat(levels)}1${'}'.repeat(levels)}`,
    Array.from({ length: levels }, (_, level) => `${' '.repeat(level)}a:`).join('\n') + `\n${' '.repeat(levels)}k: v`,
    Array.from({ length: levels }, (_, level) => `${' '.repeat(level)}a:`).join('\n') + `\n${' '.repeat(levels)}k: [1]`,
  )
}
YAML_CASES.push(Array.from({ length: 129 }, (_, level) => `${' '.repeat(level * 2)}- a:`).join('\n') + `\n${' '.repeat(258)}- 1`)

const cases = []
for (const input of JSON_CASES) cases.push({ mode: 'json-to-yaml', input, ...answer('json-to-yaml', input) })
for (const input of YAML_CASES) cases.push({ mode: 'yaml-to-json', input, ...answer('yaml-to-json', input) })

// One case a line, so a change to the corpus reads as a diff.
console.log(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`)
