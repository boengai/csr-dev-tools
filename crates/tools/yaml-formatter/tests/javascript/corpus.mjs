// The answers of `main`'s YAML Formatter that tool-yaml-formatter is held to (src/tests/javascript.rs).
// `main` runs no YAML of its own here: `YamlFormatter.tsx`'s `compute` asks the `parsers` wasm package
// (src/wasm/parsers.ts) for `get_yaml_parse_error(source)` and, when that finds none, for
// `format_yaml(source, indent, sortKeys)`, so this loads that package as
// `wasm-pack build wasm/crates/parsers --target nodejs` makes it from `main`, and asks it the same, for every
// source under what the Tool's controls can hold: the indents 2 and 4, each with Sort Keys off and on. A sixth
// of the sources are also asked for an indent the select does not list (0, 1, 3, 8, 16, 17 or 300), which a
// saved value can hold. Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/parsers --target nodejs --out-dir /tmp/pkg-parsers
//   node crates/tools/yaml-formatter/tests/javascript/corpus.mjs /tmp/pkg-parsers \
//     > crates/tools/yaml-formatter/tests/javascript/corpus.json
// Each case keeps `[ok, text]` for the four settings in the order 2 spaces, 4 spaces, 2 sorted, 4 sorted
// (`text` is the output, or the status slot's message); a case whose answer is longer than 3,000 characters has `long` instead, the length and hash of each. `huge` holds the sources too long to keep: each is
// `unit` written `times` over, with the length (in UTF-16 code units) and the FNV-1a hash (64 bits, of the
// UTF-8 bytes) of what `main` answered under each setting, and whether it was an error.
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'parsers.js'))

// `YamlFormatter.tsx`'s `compute`, as `TransformerShell` runs it: a blank source is never computed, a
// source `get_yaml_parse_error` finds fault with is `Invalid YAML: <reason>`, and a failure to write is
// `Unable to format YAML`. A trap in the wasm (a panic) is kept as such, so the corpus shows there is none.
const isBlank = (input) => input.trim().length === 0
const answer = (source, indent, sortKeys) => {
  let reason
  try {
    reason = wasm.get_yaml_parse_error(source) ?? null
  } catch (error) {
    return [false, `TRAP ${error}`]
  }
  if (reason != null) return [false, `Invalid YAML: ${reason}`]
  try {
    return [true, wasm.format_yaml(source, indent, sortKeys)]
  } catch {
    return [false, 'Unable to format YAML']
  }
}
const SETTINGS = [[2, false], [4, false], [2, true], [4, true]]
const OTHER_INDENTS = [0, 1, 3, 8, 16, 17, 300]

// A small deterministic generator, so the corpus is the same on every run.
let seed = 121
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// The cases of `src/utils/yaml.spec.ts` (formatYaml) and of `e2e/yaml-formatter.spec.ts`.
const SPEC = [
  'a:\n    b: 1', 'a:\n  b: 1', 'z: 1\na: 2\nm: 3', 'a:\n  b:\n    c: 1', 'items:\n  - 1\n  - 2\n  - 3', '', '   ',
  'key: [unclosed', 'name: John\nage: 30\ntags:\n  - dev\n  - tools', 'name: John\nage: 30', 'b: 1\na: 2',
]

// Scalars in every spelling a formatter might read as another type, quote or split.
const SCALARS = [
  'a', 'John', 'hello world', '30', '-1', '0', '1.5', '1e3', '1E3', '1_000', '0x1F', '0o17', '0b11', '.5', '5.', '+1', '-.5', '.inf', '-.inf', '.nan', '.NaN', 'Infinity',
  '007', '1e999', '9007199254740993', '18446744073709551616', '123456789012345678901234567890', '0.30000000000000004', '2001-01-01', '12:30:45', '1.2.3',
  'true', 'false', 'True', 'FALSE', 'yes', 'no', 'on', 'off', 'y', 'n', 'null', 'Null', '~', '', 'nil', '"quoted"', "'single'", '"a\\nb"', '"a\\tb"', '"a\\u00e9b"',
  '"a\\x41b"', '"a\\\\b"', '"a\\"b"', "'it''s'", "'a\\nb'", '""', "''", '"', "'", '"a', "'a", 'a"', "a'", '"true"', '"1"', '"null"', '"~"', "'true'", "'1'",
  'a: b', 'a:b', 'a #b', 'a#b', 'a # comment', '"a # b"', 'a: b: c', '- a', '-a', '? a', '[a', 'a]', '{a', 'a}', '[a, b]', '[]', '{}', '[ ]', '{ }', '{a: 1}',
  '{a: 1, b: 2}', '[{a: 1}, {b: 2}]', '[a, [b, [c]]]', '{a: {b: {c: 1}}}', '[a, b', '{a: 1', '[a,, b]', '[a, b,]', '{a: 1,}', '{"a": "b, c"}', "{'a': 'b'}",
  '&a x', '*a', '&a', '!!str 1', '!!int "1"', '!tag x', '<<: *a', '|', '>', '日本語', '🎉', 'é', 'é', '🚀👨‍👩‍👧', 'a\tb', '\\', '@a', '`a`', '%a', '=', '---', '...', '--- a',
]
const KEYS = [
  'a', 'b', 'c', 'name', 'age', 'z', 'id', 'Z', 'B', '_a', 'a_', '1', '2', '10', '0', '01', '-1', 'true', 'null', '~', '"a b"', "'a b'", 'a b', 'a-b', 'a.b', 'é', 'e', 'f',
  '日本語', '😀', '"a: b"', '? a', '<<', '&a', '*a', '!a', 'ä', 'z1', 'z10', 'z2', 'Ab', 'aB', 'AB', 'ab', ' ', 'ÿ', 'ǆ', 'ß', 'ss', 'İ', 'ı', '﻿k',
]
const BLOCK_SCALARS = ['|', '>', '|-', '>-', '|+', '>+']
const STEPS = [2, 2, 2, 4, 1, 3]

// A block collection of `depth` more levels, every line `pad` deep.
const lines = (depth, pad) => {
  const out = []
  const sequence = next(3) === 0
  for (let i = 0, count = 1 + next(4); i < count; i += 1) {
    const step = pick(STEPS)
    const lead = ' '.repeat(pad)
    if (sequence) {
      if (depth > 0 && next(3) === 0) out.push(`${lead}-`, ...lines(depth - 1, pad + step))
      else if (depth > 0 && next(4) === 0) out.push(`${lead}- ${pick(KEYS)}: ${pick(SCALARS)}`, `${lead}  ${pick(KEYS)}: ${pick(SCALARS)}`)
      else out.push(`${lead}- ${pick(SCALARS)}`)
    } else if (depth > 0 && next(3) === 0) {
      out.push(`${lead}${pick(KEYS)}:`, ...lines(depth - 1, pad + step))
    } else if (next(8) === 0) {
      out.push(`${lead}${pick(KEYS)}: ${pick(BLOCK_SCALARS)}`, ...Array.from({ length: next(3) }, () => `${lead}${' '.repeat(step)}${pick(['line', 'two words', '', '  indented', '# not a comment'])}`))
    } else if (next(10) === 0) {
      out.push(`${lead}# ${pick(['note', 'a: b', '- c', ''])}`, `${lead}${pick(KEYS)}: ${pick(SCALARS)}`)
    } else {
      out.push(`${lead}${pick(KEYS)}: ${pick(SCALARS)}${next(12) === 0 ? ' # trailing' : ''}`)
    }
  }
  return out
}
const document = () => {
  const text = lines(next(4), 0).join(pick(['\n', '\n', '\n', '\r\n']))
  const comment = next(6) === 0 ? '# top comment\n' : ''
  const marker = next(8) === 0 ? pick(['---\n', '--- \n', '---\r\n', '%YAML 1.2\n---\n']) : ''
  const end = next(10) === 0 ? pick(['\n...', '\n---\nb: 2', '\n--- \nb: 2', '\n...\n---\nb: 2', '\n---']) : ''
  return `${comment}${marker}${text}${end}${pick(['', '', '\n', '\r\n', '\n\n'])}`
}

// Flow collections nested, written with and without spaces, to see them laid out in block style.
const flow = (depth) => {
  if (depth <= 0 || next(3) === 0) return pick(SCALARS.filter((text) => !/[,\[\]{}:#]|^[-?&*!|>%@`'"]/.test(text) && text !== ''))
  const join = pick([',', ', ', ' , '])
  if (next(2) === 0) return `[${Array.from({ length: next(4) }, () => flow(depth - 1)).join(join)}]`
  return `{${Array.from({ length: next(4) }, () => `${pick(['a', 'b', 'c', 'z', 'k1', 'k2'])}${pick([': ', ':  ', ': '])}${flow(depth - 1)}`).join(join)}}`
}
const flowDocument = () => (next(2) === 0 ? flow(1 + next(4)) : `${pick(['a', 'z', 'k'])}: ${flow(1 + next(4))}${pick(['', '\n', ' # c'])}`)

const FIXED = [
  'a: 1', 'a: 1\nb: 2\n', '- a\n- b', '- a\n-\n  - b', '- - a\n  - b\n- - c', '- a: 1\n  b: 2\n- c: 3', '- a: 1\n    b: 2', '-\n  a: 1\n  b: 2', 'a:\n- 1\n- 2',
  'a:\n- b: 1\n  c: 2\n- d: 3', 'a: [1, 2, 3]', 'a: {b: 1, c: 2}', '[1, 2, 3]', '{a: 1}', '[a, b', '{a: 1', 'a: [b', '- [a', '[a]\nb: 1', '[a]\n[b]', 'a: 1\n  b: 2',
  'a:\n b: 1\n  c: 2', 'a: 1\n b: 2', 'a:\n    b: 1\n  c: 2', 'a:\n  b: 1\n c: 2', '  a: 1\n  b: 2', '  a: 1\nb: 2', 'a: 1\n  - b', '- a\n b', '\ta: 1', 'a:\tb', 'a:\n\tb: 1',
  'a: |\n  one\n  two\nb: 1', 'a: |-\n  one\n  two\n\nb: 1', 'a: |+\n  one\n\n\nb: 1', 'a: >\n  one\n  two\n\n  three\nb: 1', 'a: >-\n  one\n  two', 'a: |\n\n  one', 'a: |\n    deep\n  shallow',
  'a: |2\n    x', 'a: |\n', 'a: |', 'a: |\n  x\n b: 1', 'a: |\n  # not a comment\n  b: not a key', 'a:\n  b: |\n    x\n  c: 1', '- |\n  x\n- y', '|\n  x', 'a: "multi\n  line"',
  "a: 'multi\n  line'", 'a: plain\n  continued', '---\na: 1', '---\na: 1\n---\nb: 2', 'a: 1\n---\nb: 2', 'a: 1\n...\nb: 2', '---\n---\na: 1', '---\n--- [1]', '---', '--- a', '--- |\n  x', '...',
  '# only a comment', '# a\n# b', '# a\na: 1', 'a: 1 # c', '%YAML 1.2\n---\na: 1', '%TAG ! tag:x,2000:\n---\na: 1', 'a: &anchor 1\nb: *anchor', 'a: &x\n  b: 1\nc: *x', 'a: &x [1, 2]\nb: *x',
  'base: &b\n  x: 1\nd:\n  <<: *b\n  y: 2', '- &a 1\n- *a', 'a: *missing', '&a a: 1', '&a\na: 1', 'a: &a\nb: *a', 'a: !!str 1', 'a: !!int "1"', 'a: !custom x', 'a: !!binary aGVsbG8=', '!!map\na: 1',
  '? a\n: 1', '? [a, b]\n: 1', '"a b": 1', "'a b': 1", '"a: b": 1', 'a b: 1', '1: a', 'true: a', 'null: a', '~: a', ': a', 'a: 1\na: 2', 'a: 1\nb: 2\na: 3', '{a: 1, a: 2}', '1: a\n01: b\n1.0: c',
  'z: 1\na: 2\nm: 3\nZ: 4\nA: 5\n_: 6\n1: 7\n10: 8\n2: 9', 'b: {z: 1, a: 2}\na: [{y: 1, x: 2}, {b: 1, a: 2}]', 'é: 1\ne: 2\nf: 3\nz: 4\n日本語: 5\n😀: 6', 'k:\n  z: 1\n  a:\n    y: 1\n    x: 2\n',
  'a: 1\r\nb: 2\r\n', 'a: 1\rb: 2', 'a:\r\n  - 1\r\n  - 2', 'a: 1\n\n\nb: 2', '\n\na: 1', 'a: 1\n\n\n', '﻿a: 1', 'a: [1, [2, [3, [4]]]]', 'a: {b: {c: {d: 1}}}', 'a: [{b: 1}, {c: [2, 3]}]',
  'a: [,]', 'a: [1,,2]', 'a: [1 2]', 'a: {b}', 'a: {b:1}', 'a: [a: 1]', 'a: b: c', 'a: - b', 'a:b', ':', '-', '- ', '-\n-', '- -', '- - -', 'a:', 'a: ', 'a: 1\u2028b: 2', 'a: 1\u0085b: 2',
  'a: yes\nb: no\nc: on\nd: off', 'a: ~\nb: null\nc:\nd: ""', 'a: 9007199254740993\nb: 18446744073709551616\nc: 1e999\nd: 5e-324', 'a: "\\u00e9"\nb: "\\U0001F600"\nc: "\\x41"\nd: "\\0"\ne: "\\z"',
  'a: 日本語\nb: 🎉\nc: é\nd: 🚀👨‍👩‍👧', 'a: "line\\nbreak"\nb: "tab\\t"', 'a: " lead"\nb: "trail "\nc: " "', 'a: x\n\u00a0b: y', 'a:\u00a0b', 'a: 1\u00a0',
]
const CASES = [...SPEC, ...FIXED]
for (let i = 0; i < 700; i += 1) CASES.push(document())
for (let i = 0; i < 250; i += 1) CASES.push(flowDocument())
// Cut a valid document short, or break it, to give the parser what it reports.
for (let i = 0; i < 160; i += 1) {
  const text = document()
  CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick([':', '-', '[', ']', '{', '}', '"', "'", ' ', '\n', '#', '&', '*']), pick(['', ':', '[', '"', '\t', ' ', '\n', '#', '*'])))
}
// Whole lines taken out, doubled, swapped or indented otherwise, which is where a map and a sequence meet.
for (let i = 0; i < 160; i += 1) {
  const all = document().split('\n')
  const at = next(all.length)
  const edit = next(4)
  if (edit === 0) all.splice(at, 1)
  else if (edit === 1) all.splice(at, 0, all[at])
  else if (edit === 2) all.push(all.splice(at, 1)[0])
  else all[at] = ' '.repeat(next(5)) + all[at].trimStart()
  CASES.push(all.join('\n'))
}
// Duplicated keys and keys of every spelling, in an order the sort has to change.
for (let i = 0; i < 90; i += 1) CASES.push(Array.from({ length: 2 + next(8) }, () => `${pick(KEYS)}: ${pick(SCALARS)}`).join('\n'))

// A pile of aliases that would be a billion strings if they were expanded.
const bomb = (levels) => ['a0: &a0 ["lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol"]']
  .concat(Array.from({ length: levels }, (_, i) => `a${i + 1}: &a${i + 1} [${Array(9).fill(`*a${i}`).join(', ')}]`)).join('\n')
CASES.push(bomb(8), `${bomb(8)}\nb: *a8`, bomb(3), bomb(40))

// The depth where a document is refused, on each side of the limit.
for (const levels of [126, 127, 128, 129, 130, 300]) {
  const block = (tail) => Array.from({ length: levels }, (_, level) => `${' '.repeat(level)}a:`).join('\n') + `\n${' '.repeat(levels)}${tail}`
  CASES.push(
    `${'['.repeat(levels)}1${']'.repeat(levels)}`, `a: ${'['.repeat(levels)}1${']'.repeat(levels)}`, `a: ${'{b: '.repeat(levels)}1${'}'.repeat(levels)}`,
    block('k: v'), block('k: [1]'), block('- 1'),
    Array.from({ length: levels }, (_, level) => `${' '.repeat(level * 2)}- a:`).join('\n') + `\n${' '.repeat(levels * 2)}- 1`,
    Array.from({ length: levels }, (_, level) => `${' '.repeat(level)}-`).join('\n') + `\n${' '.repeat(levels)}- 1`,
  )
}

// A long answer is kept as its length and its hash.
const fnv1a = (text) => {
  let hash = 0xcbf29ce484222325n
  for (const byte of Buffer.from(text, 'utf8')) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn
  return hash.toString(16).padStart(16, '0')
}
const digest = ([ok, text]) => ({ ok, length: text.length, hash: fnv1a(text) })
const KEEP = 3000
const cases = CASES.map((source) => {
  if (isBlank(source)) return { source, blank: true }
  const out = SETTINGS.map(([indent, sort]) => answer(source, indent, sort))
  // The answers to a deep or long source are kept as digests, so the file stays small.
  if (out.some(([, text]) => text.length > KEEP)) return { source, long: out.map(digest) }
  const entry = { source, out }
  if (next(6) === 0) {
    const indent = pick(OTHER_INDENTS)
    entry.other = [indent, answer(source, indent, false), answer(source, indent, true)]
  }
  return entry
})

const HUGE = [
  ['a: x\n', 40000], ['- a\n', 60000], ['key: value\n', 20000], ['a:\n  b: 1\n  c: [1, 2]\n', 15000], ['x'.repeat(1000), 400], ['a: ' + 'word '.repeat(100) + '\n', 3000],
  ['# c\n', 80000], ['a: "é\\n"\n', 30000], ['- - - a\n', 20000], ['a: [', 50000], ['[', 5000], ['{a: ', 5000], ['a: &x 1\nb: *x\n', 20000], ['---\na: 1\n', 20000],
  ['k0: 1\nk1: 2\n', 30000], ['  - a\n', 30000], ['a:\n', 3000], ['é: 😀\n', 30000],
]
const huge = HUGE.map(([unit, times]) => {
  const source = unit.repeat(times)
  return { unit, times, out: SETTINGS.map(([indent, sort]) => digest(answer(source, indent, sort))) }
})

// One case a line, so a change to the corpus reads as a diff.
console.log(`{\n"cases": [\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n],\n"huge": ${JSON.stringify(huge)}\n}`)
