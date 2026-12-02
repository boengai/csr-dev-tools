// The answers of `main`'s `src/utils/escaped-json.ts` that logic-escaped-json is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/escaped-json/tests/javascript/corpus.mjs > crates/logic/escaped-json/tests/javascript/corpus.json
import { parseStringifiedJson, stringifyJson } from '../../../../../src/utils/escaped-json.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261204
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// What a JSON text can hold: every kind of value, string escapes, non-ASCII at each UTF-8 length,
// emoji, the edges of UTF-16, a lone surrogate (the Tool is handed U+FFFD for it), and numbers
// written each way JSON allows.
const STRINGS = [
  '', 'a', 'John', 'hello world', 'a"b', 'a\\b', 'a/b', 'a\nb', 'a\tb', 'a\rb', 'a\bb', 'a\fb', '\u0000', '\u001f', '\u007f', '\u0080', 'é', 'ß', 'こんにちは', '漢字', '€', '😀', '🚀👨‍👩‍👧', '\u07ff', '\u0800', '\uffff',
  '\ufeff', '\u2028', '\u2029', 'e\u0301', '\u{10000}', '\u{10ffff}', '\ud800', '\udc00', '\ud83d', 'x\ude00y', '{"a":1}', '\\"', '\\u0041', '\\ud800', '</script>', "it's", 'C:\\path\\to\\file',
]
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '0.5e1', '1e21', '1e20', '1.5e21', '1e-6', '1e-7', '0.000001', '0.0000001', '123456789', '12345678901234567890',
  '9007199254740991', '9007199254740992', '9007199254740993', '123456789012345678901234567890', '0.1234567890123456789', '1.7976931348623157e308', '5e-324', '2.2250738585072014e-308', '4.9e-324', '1e308', '0.30000000000000004', '100000000000000000000', '1000000000000000000000',
  '0e0', '-0.0', '0.0', '1e0', '12e-10', '3.14159', '2.718281828459045', '4.35', '1.005', '0.7', '5e-7', '1.2e-6', '123e-20', '8.5e20', '8.5e21',
]
const OUT_OF_RANGE = ['1e999', '-1e999', '[1e999]', '{"a":1e400}', '1e309']

const scalar = () => {
  switch (next(5)) {
    case 0: return 'null'
    case 1: return pick(['true', 'false'])
    case 2: return pick(NUMBERS)
    default: return JSON.stringify(pick(STRINGS))
  }
}
const KEYS = ['a', 'name', 'age', 'b', 'z', '1', '2', '10', '0', '01', '-1', '4294967294', '4294967295', '9007199254740991', '__proto__', 'é', '😀', '', ' ', 'a b', 'a"b', '1.5']
const value = (depth) => {
  if (depth <= 0 || next(3) === 0) return scalar()
  if (next(2) === 0) return `[${Array.from({ length: next(4) }, () => value(depth - 1)).join(pick([',', ', ', ',\n  ']))}]`
  return `{${Array.from({ length: next(4) }, () => `${JSON.stringify(pick(KEYS))}${pick([':', ': ', ' : '])}${value(depth - 1)}`).join(pick([',', ', ', ',\n  ']))}}`
}

// JSON texts, and what is not JSON.
const VALID = [
  '{"name":"John","age":30}', '{"name":"John","age":30,"tags":["dev","tools"]}', '{\n  "name": "John"\n}', '[1,2,3]', '[]', '{}', '[[]]', '{"a":{}}', '[{}]', '1', '-1.5', '"text"', 'null', 'true', 'false', '""', '0',
  ' {"a":1} ', '\t{"a":1}\n', '\r\n[1]\r\n', '{"a":{"b":{"c":{"d":[1,[2,[3,[4]]]]}}}}', '{"b":1,"a":2}', '{"a":1,"a":2}', '{"a":1,"b":2,"a":3}',
  '{"b":1,"1":2,"a":3,"0":4,"10":5,"2":6}', '{"4294967295":1,"4294967294":2,"a":3,"01":4,"-1":5,"9007199254740991":6,"1.5":7}', '{"__proto__":1,"a":2}', '{"":1," ":2}',
  '"\\u0041\\u00e9\\ud83d\\ude00"', '"\\ud800"', '"\\udc00x"', '"\ud800"', '{"k\ud83d":"\udc00"}', '"x\ud83dy"', '"a\\/b\\\\c\\"d\\b\\f\\n\\r\\t"', '{"é":"ü","😀":"🚀"}', '"\u2028\u2029"', '"\u007f\u0080"',
  '[1.0,1.50,1e2,1E+2,-0,0.10]', '[0.1,0.2,0.30000000000000004]', '[1e21,1e-7,1e20,1e-6]', '[123456789012345678901234567890,9007199254740993]', '[1.7976931348623157e308,5e-324]',
  ...NUMBERS, ...OUT_OF_RANGE,
  `${'['.repeat(50)}${']'.repeat(50)}`, `${'['.repeat(128)}${']'.repeat(128)}`, `${'['.repeat(129)}${']'.repeat(129)}`, `${'['.repeat(300)}1${']'.repeat(300)}`, `${'{"a":'.repeat(150)}1${'}'.repeat(150)}`,
  JSON.stringify({ text: 'x'.repeat(3000), list: Array.from({ length: 200 }, (_, i) => i / 7) }),
  ...STRINGS.map((text) => JSON.stringify(text)), ...STRINGS.map((text) => JSON.stringify({ key: text, [text]: [text] })),
]
const INVALID = [
  '', ' ', '\n', '\t \r\n', '\u00a0', '\ufeff', '\u2028', '\u3000', '\u0085', '\u0085{}', '\u00a0{}', '{}\u00a0', '\ufeff{}', '\u000b{}', '\u000c{}', '{bad}', '{"a":1,}', '[1,]', '[,1]', "{'a':1}", '{a:1}', 'undefined', 'NaN', 'Infinity', '-Infinity', 'nul', 'tru', 'True', 'NULL', '[1,2', '[1 2]', '{"a" 1}', '{"a":}', '{"a"}', '{:1}', '{"a":1 "b":2}',
  '01', '00', '1.', '.5', '+1', '-', '--1', '1e', '1e+', '0x10', '1_000', '1,2', '"a', 'a"', '"a"b', '"\n"', '"\t"', '"\\x41"', '"\\u12"', '"\\u12g4"', '"\\"', '"\\a"', "'a'", '{"a":1}{"b":2}', '{"a":1} x', '[1] [2]', '// c\n{}', '/* c */ []', '{"a":1}//', '{"a":undefined}', '[undefined]', '{"a":NaN}',
  'not-json', 'hello', 'a b', '{"name":"John"', '{"name":"John"}}', ']', '}', '{', '[', '"', '\\', '{"a":"\u0000"}', '{"a":"\u001f"}',
]
const jsonTexts = [...VALID, ...INVALID]
for (let i = 0; i < 400; i += 1) jsonTexts.push(value(4))
// A text that is nearly JSON: one character of a valid one changed, dropped or doubled.
for (let i = 0; i < 150; i += 1) {
  const text = pick(VALID.slice(0, 40))
  const at = next(text.length + 1)
  const edit = pick(['drop', 'double', 'quote', 'brace', 'comma'])
  jsonTexts.push(
    edit === 'drop' ? text.slice(0, at) + text.slice(at + 1)
      : edit === 'double' ? text.slice(0, at) + text.slice(at - 1, at) + text.slice(at)
        : text.slice(0, at) + { quote: '"', brace: '}', comma: ',' }[edit] + text.slice(at),
  )
}

const well = (text) => text.toWellFormed()
const run = (compute) => {
  try {
    return compute()
  } catch {
    return null
  }
}

// What `main`'s Tool answers is handed the text with a lone surrogate as U+FFFD, so `input` is that
// text and `expected` is what `main` answers it.
const stringify = []
for (const text of jsonTexts) {
  const input = well(text)
  for (const double of [false, true]) stringify.push({ input, double, expected: run(() => stringifyJson(input, double)) })
}

// Text to parse: what Stringify writes (once and twice), a JSON text as it is, and what is not a
// string that holds JSON.
const parseInputs = []
for (const text of jsonTexts) {
  const input = well(text)
  for (const double of [false, true]) {
    const escaped = run(() => stringifyJson(input, double))
    if (escaped !== null) parseInputs.push(escaped)
  }
  parseInputs.push(input)
}
// A value written, then written as a string, as a page that shows it escaped does.
for (let i = 0; i < 300; i += 1) {
  const written = JSON.stringify(JSON.parse(value(4)), null, pick([0, 2, 4]))
  parseInputs.push(JSON.stringify(written).slice(1, -1))
}
const SEQUENCES = ['\\"', '\\\\', '\\/', '\\n', '\\t', '\\r', '\\b', '\\f', '\\u0041', '\\u00e9', '\\ud83d\\ude00', '\\ud83d', '\\ude00', '\\ud800', '\\udfff', '\\u', '\\x41', '\\a', '\\', '"', '{', '}', '[', ']', ':', ',', '1', '1.0', '-0', '1e999', 'a', 'null', 'true', ' ', '\n', '\t', 'é', '😀', '\u0000', '\\u0000', '\\\\"', '\\\\\\"']
for (let i = 0; i < 700; i += 1) {
  let input = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) input += pick(SEQUENCES)
  parseInputs.push(input)
}
// A string with each escape, that holds a JSON text.
for (const escape of ['\\ud83d\\ude00', '\\u00e9', '\\n', '\\t', '\\/', '\\\\', '\\u0041', '\\ud800', '\\udc00', '\\ud83d', '\\ude00\\ud83d', '\\ud83d\\u0041']) {
  parseInputs.push(`{\\"a\\":\\"${escape}\\"}`, `\\"${escape}\\"`, `[\\"${escape}\\", 1]`, `{"a":"${escape}"}`, `"${escape}"`, `["${escape}"]`)
}
// A surrogate pair split over the string's escapes and the JSON inside it, a backslash before a surrogate that is alone, and two keys that are one.
parseInputs.push(
  String.raw`\"\\ud83d\ude00\"`,
  String.raw`\"\ud83d\\ude00\"`,
  String.raw`\"\\ud83d\\ude00\"`,
  String.raw`\"\ud83d\ude00\"`,
  String.raw`\"\ude00\\ud83d\"`,
  String.raw`\"\ud83d\\u0041\"`,
  String.raw`\"\\ude00\ud83d\"`,
  String.raw`[\"\\ud83d\ude00\", \"\ud83d\\ude00\"]`,
  String.raw`{\"\ud83d\\ude00\":1}`,
  String.raw`\"x\ud83d\\ude00y\"`,
  String.raw`\"\udbff\\udfff\"`,
  String.raw`\"\ud800\\udc00\"`,
  String.raw`\"\ud800\\ud800\"`,
  String.raw`\"\ude00\\ude00\"`,
  String.raw`\"\\\ud800\"`,
  String.raw`\"\\\ude00\"`,
  String.raw`\"\\\\ud800\"`,
  String.raw`\"\\\ud83d\\ude00\"`,
  String.raw`{\"\ud800\":1,\"\ud801\":2}`,
  String.raw`{\"\ud800\":1,\"\ufffd\":2}`,
  String.raw`{\"\ud800\":1,\"\ud800\":2}`,
  String.raw`\"\ud83d\ud83d\\ude00\"`,
)
parseInputs.push('', ' ', '\u00a0', '\ufeff', '\u0085', ' \u00a0 ', '\u3000')
for (const text of OUT_OF_RANGE) parseInputs.push(text)
parseInputs.push('[1e999]', '{\\"a\\":1e999}', '[1e400, 1]', `${'['.repeat(129)}${']'.repeat(129)}`, `${'['.repeat(300)}1${']'.repeat(300)}`, `${'{\\"a\\":'.repeat(150)}1${'}'.repeat(150)}`)

// Why the Tool cannot read a value that `JSON.parse` can: it is 128 or more levels deep, or it
// holds a number past what a double holds (`Infinity` to `JSON.parse`).
const unreadable = (node, depth = 0) => {
  if (typeof node === 'number') return Number.isFinite(node) ? null : 'range'
  if (node === null || typeof node !== 'object') return null
  if (depth >= 127) return 'depth'
  for (const child of Object.values(node)) {
    const kind = unreadable(child, depth + 1)
    if (kind) return kind
  }
  return null
}

// The string the Tool's source is, and the value that string holds; `null` where either is not JSON.
const readValue = (input) => {
  try {
    const outer = JSON.parse(`"${input}"`)
    return { outer, tree: JSON.parse(outer) }
  } catch {
    return null
  }
}

// The text with each surrogate that has no partner written as its `\uXXXX`, which is what a JSON string holds it as.
const asEscapes = (text) =>
  text.replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, (unit) => `\\u${unit.charCodeAt(0).toString(16)}`)

// Whether a string, or a value, holds a surrogate with no partner, in a string or a key.
const holdsLoneSurrogate = (node) => {
  if (typeof node === 'string') return node !== well(node)
  if (node === null || typeof node !== 'object') return false
  return Object.entries(node).some(([key, child]) => key !== well(key) || holdsLoneSurrogate(child))
}
// The value with each lone surrogate U+FFFD. A key is defined, not assigned: `__proto__` is a key.
const withoutLone = (node) => {
  if (typeof node === 'string') return well(node)
  if (node === null || typeof node !== 'object') return node
  if (Array.isArray(node)) return node.map(withoutLone)
  const copy = {}
  for (const [key, child] of Object.entries(node)) {
    Object.defineProperty(copy, well(key), { value: withoutLone(child), enumerable: true, writable: true, configurable: true })
  }
  return copy
}

// What `main` answers where the Tool cannot: a lone surrogate it holds as it is, and a depth or a
// number the parser it has does not read. `expected` is what the Tool is held to; `main` is what
// `main` answers, and the corpus says where the two part.
const cases = []
const seen = new Set()
for (const text of parseInputs) {
  const input = well(text)
  if (seen.has(input)) continue
  seen.add(input)
  const main = run(() => parseStringifiedJson(input))
  const row = { input, expected: main }
  const read = readValue(input)
  if (read && (holdsLoneSurrogate(read.outer) || holdsLoneSurrogate(read.tree))) {
    // The Tool reads a surrogate that stays alone as U+FFFD, as every Tool does that is handed or writes one;
    // a surrogate of the string's own escape stays an escape, to be joined by one in the JSON inside it.
    row.expected = run(() => JSON.stringify(withoutLone(JSON.parse(asEscapes(read.outer))), null, 2))
    if (row.expected !== main) Object.assign(row, { main, kind: 'surrogate' })
  } else if (read && main !== null) {
    // The Tool builds a value: it stops at 128 levels of depth and at a number a double cannot hold.
    const kind = unreadable(read.tree)
    if (kind) Object.assign(row, { expected: null, main, kind })
  }
  cases.push(row)
}

console.log(`{"stringify":[\n${stringify.map((row) => JSON.stringify(row)).join(',\n')}\n],"parse":[\n${cases.map((row) => JSON.stringify(row)).join(',\n')}\n]}`)
