// The answers of `main`'s JSON Diff that the Tool is held to (src/tests/javascript.rs).
// `JsonDiffChecker.tsx`'s `compute` asks three things of two wasm packages: whether each text is
// JSON (`getJsonDiffError`), each text normalized (`normalizeJson`), and the rows and unified diff
// of the two (`computeSideBySideDiff`, `createUnifiedDiff`, from `src/utils/diff.ts`, imported as it
// is). The wasm is `main`'s own `wasm/crates/json-tools` and `wasm/crates/diff`, built for Node
// from `origin/main`, not `logic-json-tools` or `logic-diff`; the only line of `main` replaced is
// the import of `@/wasm/diff`, which the packages answer. `compute` below is the component's own,
// line for line, and `blank` is the shell's `isEmpty`. The corpus is hand-picked texts (invalid
// JSON of every kind, blank and whitespace-only sides of every kind, numbers, strings, nesting at
// and past the reader's limit, duplicate keys) and seeded random ones: documents written several
// ways, the same documents after random edits, and the same documents with a character broken.
// Regenerate it with Node 24 or later:
//   git worktree add --detach /tmp/main origin/main
//   (cd /tmp/main/wasm && wasm-pack build crates/json-tools --target nodejs --out-dir /tmp/pkg-json &&
//    wasm-pack build crates/diff --target nodejs --out-dir /tmp/pkg-diff --out-name diff)
//   node crates/tools/json-diff-checker/tests/javascript/corpus.mjs /tmp/pkg-json /tmp/pkg-diff \
//     > crates/tools/json-diff-checker/tests/javascript/corpus.json
import { createRequire, registerHooks } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const require = createRequire(import.meta.url)
const json = require(resolve(process.argv[2], 'json_tools.js'))
const diff = require(resolve(process.argv[3], 'diff.js'))

globalThis.mainDiffWasm = diff
const shim = `
  const wasm = globalThis.mainDiffWasm
  export const diffLines = async (a, b) => wasm.diff_lines(a, b)
  export const diffWords = async (a, b) => wasm.diff_words(a, b)
  export const createUnifiedDiffWasm = async (a, b, context) => wasm.create_unified_diff(a, b, context)
`
const shimUrl = `data:text/javascript,${encodeURIComponent(shim)}`
registerHooks({
  resolve: (specifier, context, next) =>
    specifier === '@/wasm/diff' ? { shortCircuit: true, url: shimUrl } : next(specifier, context),
})
const { computeSideBySideDiff, createUnifiedDiff } = await import(
  pathToFileURL(resolve(import.meta.dirname, '../../../../../src/utils/diff.ts')).href
)

// `src/wasm/json-tools.ts`: `getJsonDiffError` and `normalizeJson`.
const getJsonDiffError = (input, label) => json.get_json_diff_error(input, label) ?? null
const normalizeJson = (input) => json.normalize_json(input)

// `JsonDiffChecker.tsx`'s `compute`. A failure is the message the shell shows in the status slot.
const compute = async (original, modified) => {
  const validationError = getJsonDiffError(original, 'Original') ?? getJsonDiffError(modified, 'Modified')
  if (validationError) throw new Error(validationError)
  const normalizedOrig = original.trim().length === 0 ? '' : normalizeJson(original)
  const normalizedMod = modified.trim().length === 0 ? '' : normalizeJson(modified)
  const [sideBySide, patch] = await Promise.all([
    computeSideBySideDiff(normalizedOrig, normalizedMod),
    createUnifiedDiff(normalizedOrig, normalizedMod),
  ])
  return { rows: sideBySide, unifiedDiff: patch }
}

const cases = []
const seen = new Set()
const add = async (label, original, modified) => {
  const key = `${original}\u0000${modified}`
  if (seen.has(key)) return
  seen.add(key)
  // `ComparatorShell`'s `isEmpty`: two blank texts are not computed.
  if (original.trim().length === 0 && modified.trim().length === 0) {
    cases.push({ label, original, modified, blank: true })
    return
  }
  try {
    const { rows, unifiedDiff } = await compute(original, modified)
    cases.push({
      label,
      original,
      modified,
      rows: rows.map((r) => [
        r.leftLineNum,
        r.leftType,
        r.leftContent,
        r.leftSpans?.map((s) => [s.type, s.text]) ?? null,
        r.rightLineNum,
        r.rightType,
        r.rightContent,
        r.rightSpans?.map((s) => [s.type, s.text]) ?? null,
      ]),
      unified: unifiedDiff,
    })
  } catch (error) {
    cases.push({ label, original, modified, error: String(error?.message ?? error) })
  }
}

// A small seeded generator, so the corpus is the same every time.
let seed = 20261206
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const deep = (levels, open, close, core) => open.repeat(levels) + core + close.repeat(levels)

const picked = [
  // Valid, blank and one-sided.
  ['both blank', '', ''],
  ['blank and spaces', '', '   \n\t'],
  ['one blank', '', '{"a":1}'],
  ['other blank', '{"a":1}', ''],
  ['one only spaces', '  ', '[1]'],
  ['identical', '{"a":1}', '{"a":1}'],
  ['key order only', '{"a":1,"b":2}', '{"b":2,"a":1}'],
  ['array order only', '[3,1,2]', '[1,2,3]'],
  ['whitespace only', '{"a":1}', '{\n  "a" :  1\n}'],
  ['nested key order', '{"x":{"b":1,"a":2},"y":[{"d":1,"c":2}]}', '{"y":[{"c":2,"d":1}],"x":{"a":2,"b":1}}'],
  ['type change', '{"v":"123"}', '{"v":123}'],
  ['value change', '{"a":1}', '{"a":2}'],
  ['key added', '{"a":1}', '{"a":1,"b":2}'],
  ['key removed', '{"a":1,"b":2}', '{"a":1}'],
  ['null, true, false', '{"a":null,"b":true,"c":false}', '{"a":false,"b":null,"c":true}'],
  ['array of objects sorted by text', '[{"b":1,"a":9},{"a":2}]', '[{"a":2},{"a":9,"b":1}]'],
  ['mixed array', '[{"z":1},"hello",42,{"a":2}]', '[42,"hello",{"a":2},{"z":1}]'],
  ['numbers sort as text', '[9,10,1]', '[1,10,9]'],
  ['nested arrays', '[[2,1],[1],[1,[3,2]],[]]', '[[],[1],[1,2],[1,[2,3]]]'],
  ['empty containers', '{"a":{},"b":[]}', '{"b":[],"a":{}}'],
  ['top-level primitives', '42', '"42"'],
  ['top-level null', 'null', 'true'],
  ['top-level string', '"a\\nb"', '"a\\nc"'],
  ['top-level array against object', '[1]', '{"a":1}'],
  ['surrounding whitespace', ' \n{"a":1}\n ', '{"a":1}'],
  ['crlf inside', '{\r\n"a":1,\r\n"b":2\r\n}', '{"b":2,"a":1}'],
  // Strings.
  ['escapes', '{"s":"a\\tb\\n\\"q\\" \\\\ \\/"}', '{"s":"a\\tb\\n\\"q\\" \\\\ /"}'],
  ['unicode escapes', '{"s":"\\u00e9\\u65e5\\ud83d\\ude00"}', '{"s":"é日😀"}'],
  ['control characters escaped', '{"s":"\\u0000\\u001f\\u007f\\u0085\\u2028"}', '{"s":"x"}'],
  ['emoji and combining marks', '{"s":"👍🏽 é"}', '{"s":"👍 é"}'],
  ['lone surrogate escape', '{"s":"\\ud800"}', '{"s":"a"}'],
  ['lone low surrogate escape', '{"s":"\\udc00x"}', '{"s":"a"}'],
  ['key with escapes', '{"a\\nb":1,"c\\"d":2}', '{"c\\"d":2,"a\\nb":1}'],
  ['empty key', '{"":1,"a":2}', '{"a":2,"":1}'],
  ['keys sort by bytes, not letters', '{"b":1,"B":2,"é":3,"a":4,"é2":5,"日":6,"😀":7}', '{"😀":7,"日":6,"a":4}'],
  ['keys that are numbers as text', '{"10":1,"9":2,"1":3}', '{"1":3,"9":2,"10":1}'],
  ['long string', `{"s":"${'ab '.repeat(200)}"}`, `{"s":"${'ab '.repeat(199)}cd "}`],
  ['html is text', '{"h":"<b>bold</b><script>alert(1)</script>"}', '{"h":"<i>bold</i>"}'],
  // Numbers.
  ['integers', '{"n":[0,-1,1,100,-100]}', '{"n":[0,1,-1,100]}'],
  ['negative zero', '{"n":-0}', '{"n":0}'],
  ['negative zero float', '{"n":-0.0}', '{"n":0.0}'],
  ['floats', '{"n":[0.5,1.5,2.25,0.1,123.456]}', '{"n":[0.5,1.5,2.25,0.1]}'],
  ['float written as integer', '{"n":1.0}', '{"n":1}'],
  ['exponents', '{"n":[1e3,1E3,1e+3,1e-3,1.5e2,2E-2]}', '{"n":[1000,0.001]}'],
  ['large exponents', '{"n":[1e21,1e22,1e-7,1e-6,1e300,1e-300]}', '{"n":[1e21]}'],
  ['number out of range', '{"n":1e400}', '{"n":1}'],
  ['negative number out of range', '{"n":-1e400}', '{"n":1}'],
  ['tiny number', '{"n":1e-400}', '{"n":0}'],
  ['integers past 2^53', '{"n":[9007199254740993,9007199254740992]}', '{"n":[9007199254740993]}'],
  ['u64 max and one more', '{"n":[18446744073709551615,18446744073709551616]}', '{"n":[18446744073709551615]}'],
  ['i64 min and one less', '{"n":[-9223372036854775808,-9223372036854775809]}', '{"n":[-9223372036854775808]}'],
  ['long integer as float', '{"n":123456789012345678901234567890}', '{"n":1}'],
  ['many digits of a short float', '{"n":0.30000000000000004}', '{"n":0.3}'],
  ['float with many zeros', '{"n":100000000000000000000.0}', '{"n":1e20}'],
  ['leading zero', '{"n":01}', '{"n":1}'],
  ['plus sign', '{"n":+1}', '{"n":1}'],
  ['bare dot', '{"n":.5}', '{"n":1}'],
  ['trailing dot', '{"n":5.}', '{"n":1}'],
  ['hex', '{"n":0x1F}', '{"n":1}'],
  ['NaN', '{"n":NaN}', '{"n":1}'],
  ['Infinity', '{"n":Infinity}', '{"n":1}'],
  ['negative Infinity', '{"n":-Infinity}', '{"n":1}'],
  ['minus alone', '{"n":-}', '{"n":1}'],
  // Duplicate keys.
  ['duplicate keys, last wins', '{"a":1,"a":2}', '{"a":2}'],
  ['duplicate keys, first wins would differ', '{"a":2,"a":1}', '{"a":2}'],
  ['duplicate keys nested', '{"o":{"a":1,"a":{"b":1,"b":2}},"o":{"x":1}}', '{"o":{"x":1}}'],
  ['duplicate keys with different escapes', '{"a":1,"\\u0061":2}', '{"a":2}'],
  // Invalid JSON, each as the reader words it.
  ['empty object missing brace', '{', '{}'],
  ['unterminated string', '{"a":"b', '{}'],
  ['unterminated array', '[1,2', '[1,2]'],
  ['trailing comma in object', '{"a":1,}', '{"a":1}'],
  ['trailing comma in array', '[1,2,]', '[1,2]'],
  ['leading comma', '[,1]', '[1]'],
  ['double comma', '[1,,2]', '[1,2]'],
  ['missing colon', '{"a" 1}', '{"a":1}'],
  ['missing comma', '{"a":1 "b":2}', '{"a":1}'],
  ['unquoted key', '{a:1}', '{"a":1}'],
  ['single quotes', "{'a':1}", '{"a":1}'],
  ['single quoted value', '{"a":\'b\'}', '{"a":"b"}'],
  ['comment', '{"a":1 /* c */}', '{"a":1}'],
  ['line comment', '{"a":1} // c', '{"a":1}'],
  ['trailing text', '{"a":1} x', '{"a":1}'],
  ['two documents', '{"a":1}{"b":2}', '{"a":1}'],
  ['two numbers', '1 2', '1'],
  ['bad literal', '{"a":tru}', '{"a":true}'],
  ['capitalised literal', '{"a":True}', '{"a":true}'],
  ['undefined', '{"a":undefined}', '{"a":1}'],
  ['bad escape', '{"a":"\\x"}', '{"a":"x"}'],
  ['bad unicode escape', '{"a":"\\u12"}', '{"a":"x"}'],
  ['raw newline in string', '{"a":"b\nc"}', '{"a":"b"}'],
  ['raw tab in string', '{"a":"b\tc"}', '{"a":"b"}'],
  ['raw control character', '{"a":"\u0001"}', '{"a":"b"}'],
  ['number key', '{1:2}', '{"1":2}'],
  ['array as key', '{[1]:2}', '{"a":2}'],
  ['stray close', ']', '[]'],
  ['mismatched close', '[1}', '[1]'],
  ['only a comma', ',', '[]'],
  ['only a colon', ':', '[]'],
  ['only text', 'hello', '"hello"'],
  ['both invalid, Original is told first', '{', '['],
  ['Modified invalid, Original fine', '{"a":1}', '{"a":'],
  ['Original invalid, Modified blank', '{"a":', ''],
  ['Modified invalid, Original blank', '', '{"a":'],
  ['Original invalid, Modified blank with spaces', '{"a":', '  '],
  // Whitespace of every kind, which the reader, Rust's `trim` and JavaScript's `trim` each decide.
  ['BOM alone, with JSON', '﻿', '{"a":1}'],
  ['BOM alone, both', '﻿', '﻿'],
  ['BOM before JSON', '﻿{"a":1}', '{"a":1}'],
  ['NEL alone', '\u0085', '{"a":1}'],
  ['NEL alone, both', '\u0085', '\u0085'],
  ['NEL around JSON', '\u0085{"a":1}\u0085', '{"a":1}'],
  ['NBSP alone', ' ', '{"a":1}'],
  ['NBSP both', ' ', ' '],
  ['NBSP around JSON', ' {"a":1} ', '{"a":1}'],
  ['ideographic space alone', '　', '[1]'],
  ['line separator alone', ' ', '[1]'],
  ['paragraph separator around', ' [1] ', '[1]'],
  ['vertical tab alone', '\u000b', '[1]'],
  ['vertical tab around', '\u000b[1]\u000b', '[1]'],
  ['form feed alone', '\u000c', '[1]'],
  ['form feed around', '\u000c[1]\u000c', '[1]'],
  ['zero width space alone', '​', '[1]'],
  ['em space around', ' [1] ', '[1]'],
  ['line feed, carriage return, tab, space around', ' \t\r\n[1] \t\r\n', '[1]'],
  ['mongolian vowel separator', '᠎', '[1]'],
  ['U+001C to U+001F alone', '\u001c\u001d\u001e\u001f', '[1]'],
  // Nesting at and past the reader's limit of 128 levels.
  ['127 arrays', deep(127, '[', ']', '1'), deep(127, '[', ']', '2')],
  ['128 arrays', deep(128, '[', ']', '1'), deep(128, '[', ']', '2')],
  ['129 arrays', deep(129, '[', ']', '1'), '[1]'],
  ['300 arrays', deep(300, '[', ']', '1'), '[1]'],
  ['5000 arrays', deep(5000, '[', ']', '1'), '[1]'],
  ['127 objects', deep(127, '{"a":', '}', '1'), deep(127, '{"a":', '}', '2')],
  ['128 objects', deep(128, '{"a":', '}', '1'), '{}'],
  ['129 objects', deep(129, '{"a":', '}', '1'), '{}'],
  ['open arrays past the limit', '['.repeat(500), '[]'],
  ['Modified past the limit', '[1]', deep(200, '[', ']', '1')],
  ['both 100 deep, one leaf differs', deep(100, '[', ']', '1'), deep(100, '[', ']', '2')],
  ['mixed deep', deep(60, '{"a":[', ']}', '1'), deep(60, '{"a":[', ']}', '2')],
  // Size.
  ['1000 keys', JSON.stringify(Object.fromEntries(Array.from({ length: 1000 }, (_, i) => [`k${i}`, i]))), '{}'],
  ['1000 items', JSON.stringify(Array.from({ length: 1000 }, (_, i) => i)), JSON.stringify(Array.from({ length: 999 }, (_, i) => i))],
]
for (const [label, original, modified] of picked) await add(label, original, modified)

// ---- Random documents

const KEYS = ['a', 'b', 'c', 'id', 'name', 'items', 'z', 'A', 'é', '日本', 'a b', '', '0', '10', '2']
const STRINGS = ['', 'x', 'hello', 'a b', 'tab\there', 'line\nbreak', 'quote"d', 'back\\slash', '日本語', '😀', 'é', '<b>', '0', 'null', '1e3', '\u0000', '\u007f', ' ', 'a/b', ' padded ']
const NUMBERS = [
  '0', '1', '-1', '2', '10', '100', '42', '-42', '3.14', '0.5', '1.5', '2.5', '-0.5', '0.1', '0.25', '1e3', '1E3', '1e-3', '2.5e2', '1e21', '1e-7',
  '-0', '-0.0', '1.0', '100.0', '9007199254740993', '18446744073709551615', '-9223372036854775808', '123456789012345678901234567890', '12345.6789', '0.000001',
]
const scalar = () => {
  const kind = next(10)
  if (kind < 3) return JSON.stringify(pick(STRINGS))
  if (kind < 7) return pick(NUMBERS)
  return pick(['true', 'false', 'null'])
}
// A value as a tree, so it can be written several ways.
const value = (depth) => {
  const kind = next(depth <= 0 ? 1 : 6)
  if (kind === 0) return { scalar: scalar() }
  if (kind <= 2) {
    const count = next(5)
    const entries = []
    for (let i = 0; i < count; i++) entries.push([JSON.stringify(pick(KEYS)), value(depth - 1)])
    return { object: entries }
  }
  return { array: Array.from({ length: next(5) }, () => value(depth - 1)) }
}
const clone = (v) => structuredClone(v)
const shuffle = (items) => items.map((x) => [next(1 << 20), x]).sort((a, b) => a[0] - b[0]).map((x) => x[1])
// How a document is written: compact, indented, odd spacing, keys shuffled.
const write = (v, style, indent = '') => {
  if (v.scalar !== undefined) return v.scalar
  const items = v.object ? (style.shuffle ? shuffle(v.object) : v.object) : v.array
  const open = v.object ? '{' : '['
  const close = v.object ? '}' : ']'
  if (items.length === 0) return open + close
  const inner = indent + style.unit
  const one = (item) => (v.object ? `${item[0]}${style.colon}${write(item[1], style, inner)}` : write(item, style, inner))
  if (style.unit === '') return open + items.map(one).join(style.comma) + close
  return `${open}\n${items.map((item) => inner + one(item)).join(`,\n`)}\n${indent}${close}`
}
const style = () => ({
  unit: pick(['', '  ', '    ', '\t', '']),
  colon: pick([':', ': ', ' : ', ': ']),
  comma: pick([',', ', ', ' , ']),
  shuffle: next(2) === 0,
})
// A random edit of a document: one value replaced, an entry added or removed, an array reordered.
const edit = (v) => {
  const out = clone(v)
  const spots = []
  const walk = (node) => {
    spots.push(node)
    for (const child of node.object?.map((e) => e[1]) ?? node.array ?? []) walk(child)
  }
  walk(out)
  const spot = pick(spots)
  const kind = next(5)
  if (kind === 0) Object.assign(spot, { scalar: scalar() }, { object: undefined, array: undefined })
  else if (kind === 1 && spot.object) spot.object.push([JSON.stringify(pick(KEYS)), value(1)])
  else if (kind === 2 && spot.object && spot.object.length > 0) spot.object.splice(next(spot.object.length), 1)
  else if (kind === 3 && spot.array) spot.array.push(value(1))
  else if (kind === 4 && spot.array && spot.array.length > 0) spot.array.splice(next(spot.array.length), 1)
  else if (spot.scalar !== undefined) spot.scalar = scalar()
  return out
}
const clean = (v) => JSON.parse(JSON.stringify(v, (k, x) => (x === undefined ? undefined : x)))
// A text with one character broken. It is cut between code points: a text cannot hold half of one.
const corrupt = (text) => {
  const chars = [...text]
  if (chars.length === 0) return '{'
  const at = next(chars.length)
  const kind = next(5)
  const head = chars.slice(0, at).join('')
  if (kind === 0) return head + chars.slice(at + 1).join('')
  if (kind === 1) return head + pick(['}', ']', ',', ':', '"', '{', '[', 'x', "'", '\\']) + chars.slice(at).join('')
  if (kind === 2) return head
  if (kind === 3) return text + pick([',', '}', ']', ' x', '\n{'])
  return head + pick(['}', ']', ',', '"']) + chars.slice(at + 1).join('')
}

for (let i = 0; i < 1200; i++) {
  const doc = clean(value(1 + next(3)))
  await add(`rewritten ${i}`, write(doc, style()), write(doc, style()))
}
for (let i = 0; i < 1500; i++) {
  const doc = clean(value(1 + next(3)))
  await add(`edited ${i}`, write(doc, style()), write(clean(edit(doc)), style()))
}
for (let i = 0; i < 400; i++) {
  await add(`unrelated ${i}`, write(clean(value(1 + next(3))), style()), write(clean(value(1 + next(3))), style()))
}
for (let i = 0; i < 700; i++) {
  const doc = clean(value(1 + next(3)))
  const text = write(doc, style())
  const broken = corrupt(text)
  const [original, modified] = next(2) === 0 ? [broken, text] : [text, broken]
  await add(`broken ${i}`, original, modified)
}
for (let i = 0; i < 300; i++) {
  // Whitespace of every kind around or in place of a document.
  const ws = () => pick(['', ' ', '\n', '\t', '\r\n', ' ', '﻿', '\u0085', ' ', '　', '\u000b', '\u000c', '​'])
  const doc = write(clean(value(2)), style())
  await add(`spaced ${i}`, ws() + (next(3) === 0 ? '' : doc) + ws(), next(2) === 0 ? ws() : doc + ws())
}
for (let i = 0; i < 300; i++) {
  // Arrays of many alike items, whose order is by their text.
  const items = () => Array.from({ length: 1 + next(8) }, () => pick(['1', '10', '2', '"a"', '"B"', 'null', 'true', '[]', '[1]', '[1,2]', '{}', '{"a":1}', '{"a":[1]}', '-1', '0.5']))
  await add(`sorted ${i}`, `[${items().join(',')}]`, `[${items().join(', ')}]`)
}

process.stdout.write(JSON.stringify({ cases }))
