// The answers of `main`'s JSON ↔ CSV Tool that tool-json-to-csv-converter is held to
// (tests/javascript.rs). `main` runs its conversions in the `csv` and `json-tools` wasm
// packages (src/wasm/csv.ts, src/wasm/json-tools.ts), so this loads those two packages
// as `wasm-pack build wasm/crates/<name> --target nodejs` makes them, and asks them what
// `JsonToCsvConverter.tsx` asks (`compute`, and the codec shell's narration of a failure).
// Regenerate the corpus with Node:
//   wasm-pack build wasm/crates/csv --target nodejs --out-dir /tmp/pkg-csv
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/json-to-csv-converter/tests/javascript/corpus.mjs /tmp/pkg-csv /tmp/pkg-json \
//     > crates/tools/json-to-csv-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const csv = require(resolve(process.argv[2], 'csv.js'))
const json = require(resolve(process.argv[3], 'json_tools.js'))

// `JsonToCsvConverter.tsx`'s `compute`, as `CodecShell`'s `wrappedCompute` wraps it: a failure
// whose source has a parse error is `Invalid <FORMAT>: <reason>`, any other failure is as thrown.
const answer = (mode, source) => {
  // `isEmpty`: a blank source is not converted.
  if (source.trim().length === 0) return { blank: true }
  try {
    return { ok: true, text: mode === 'json-to-csv' ? csv.json_to_csv(source) : csv.csv_to_json(source, 2) }
  } catch (error) {
    const reason = mode === 'json-to-csv' ? json.get_json_parse_error(source) : csv.get_csv_parse_error(source)
    const label = mode === 'json-to-csv' ? 'JSON' : 'CSV'
    return { ok: false, text: reason != null ? `Invalid ${label}: ${reason}` : error.message }
  }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261205
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Cells: every kind of text a field can hold.
const STRINGS = [
  '', 'a', 'Alice', 'Smith, Jr.', 'He said "hello"', 'line1\nline2', 'a\rb', 'a\r\nb', 'tab\there', ' padded ', '日本語', '🎉', '🚀👨‍👩‍👧', 'é', 'é', '\u0000', '\u0001', '\u007f',
  '﻿', ' ', ' ', '\\', 'a\\b', '"', '""', ',', ',,', '\n', '\r', "it's", '<b>&amp;</b>', 'a.b', '0', '007', '1e3', 'true', 'null', '=1+1', '{"a":1}', '[1,2]',
]
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '1e21', '1e20', '1e-6', '1e-7', '123456789', '12345678901234567890',
  '9007199254740991', '9007199254740992', '9007199254740993', '18446744073709551615', '18446744073709551616', '-9223372036854775808', '123456789012345678901234567890', '0.1234567890123456789',
  '1.7976931348623157e308', '5e-324', '2.2250738585072014e-308', '0.30000000000000004', '100000000000000000000', '0e0', '-0.0', '0.0', '12e-10', '3.14159', '2.718281828459045', '4.35', '1.005', '0.7',
  '1e999', '-1e999', '1e309',
]
const KEYS = ['a', 'b', 'name', 'age', 'z', 'id', '1', '2', '10', '0', '01', '-1', '4294967295', '__proto__', 'é', '😀', '', ' ', 'a b', 'a"b', 'a,b', 'a\nb', 'a.b', 'a.', '.a', 'x.y.z']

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
const table = () => `[${Array.from({ length: 1 + next(4) }, () => object(1 + next(3))).join(pick([',', ',\n', ', ']))}]`

const JSON_CASES = [
  '[{"name":"Alice","age":30},{"name":"Bob","age":25}]', '[{"user":{"name":"Alice","city":"NYC"}}]', '[{"name":"Smith, Jr.","age":40}]', '[{"quote":"He said \\"hello\\""}]',
  '[{"text":"line1\\nline2"}]', '[{"emoji":"🎉","cjk":"日本語"}]', '[]', '[{"a":1}]', '[{"a":1,"b":2},{"b":3,"c":4}]', '', '   ', '\n\t ', '{"a":1}', '"hello"', '[1,2,3]', '[{"a":{"b":{"c":"deep"}}}]',
  '[{"note":"foo\\"bar"}]', '{invalid}', '[{"tags":["dev","tools"]}]', '[{"active":true,"deleted":false,"note":null}]', '[{"a.b":1,"a":{"b":2}}]', '[{"a":{"b":2},"a.b":1}]', '[{"a":1},{"a.b":2,"a":{"b":3}}]',
  '[{}]', '[{},{}]', '[{},{"a":1}]', '[{"a":{}}]', '[{"a":[]}]', '[{"a":{"b":{}}}]', '[null]', '[[1]]', '[[{"a":1}]]', '[{"a":1},2]', '[{"a":1},null]', '[{"a":1},[]]', 'null', 'true', '1', '[', ']', '[{"a":1}', '[{"a":1},]',
  '[{"a":1,}]', '[{a:1}]', "[{'a':1}]", '[{"a":1}] x', '[{"a":1}][{"a":2}]', '﻿[{"a":1}]', '﻿', ' [{"a":1}] ', '\n[{"a":1}]\n', '[{"a":1,"a":2}]', '[{"a":1},{"a":2,"a":3}]', '[{"1":"x","2":"y","10":"z","0":"w"}]',
  '[{"b":1,"a":2,"B":3,"A":4}]', '[{"é":1,"e":2,"z":3,"😀":4}]', '[{"":1}]', '[{"":1,"a":2}]', '[{" ":1}]', '[{"a b":1}]', '[{"a,b":1}]', '[{"a\\nb":1}]', '[{"a\\"b":1}]', '[{"a":"\\u0000"}]', '[{"a":"\\ud800"}]',
  '[{"a":"\\ud83d\\ude00"}]', '[{"a":"é\\u0301"}]', '[{"a":"a\\rb"}]', '[{"a":"\\r\\n"}]', '[{"a":"\\n"}]', '[{"a":"\\t"}]', '[{"a":"  "}]', '[{"a":""}]', '[{"a":" a "}]', '[{"a":"1,2"}]', '[{"a":"\\"\\""}]', '[{"a":"a\\\\b"}]',
  '[{"a":1e2}]', '[{"a":-0}]', '[{"a":0.1}]', '[{"a":1.50}]', '[{"a":1E+2}]', '[{"a":18446744073709551615}]', '[{"a":18446744073709551616}]', '[{"a":123456789012345678901234567890}]', '[{"a":0.1234567890123456789}]',
  '[{"a":1e999}]', '[{"a":[1e2,-0.0]}]', '[{"a":[1,"x",null,true,{"b":2}]}]', '[{"a":{"b":[1,2],"c":null}}]', '[{"a":{"b":{"c":{"d":{"e":1}}}}}]', '[{"a":"x"},{"a":"y"},{"a":"z"}]', '[{"a":1},{"b":2},{"c":3}]',
  '[{"c":1,"b":2,"a":3},{"a":4}]', '[{"user":{"id":1},"user.id":2}]', '[{"a":{"b":1},"a.b":2}]', '[{"a..b":1,"a":{"":{"b":2}}}]', '[{"a":{"":1},"a.":2}]', '[{"":{"":1}}]', '[{"":{"":1},".":2}]',
]
for (let i = 0; i < 520; i += 1) JSON_CASES.push(table())
// Cut a valid table short or break it, to give the parser what it reports.
for (let i = 0; i < 80; i += 1) {
  const text = table()
  JSON_CASES.push(text.slice(0, next(text.length)), text.replace(pick([',', ':', '"', '{', '}', '[', ']']), pick(['', ',', ';', "'"])))
}

const CELLS = [
  '', 'a', 'Alice', '30', 'x y', 'Smith', '"Smith, Jr."', '"He said ""hello"""', '"line1\nline2"', '"a\r\nb"', '日本語', '🎉', 'é', '""', '"', '"a', 'a"', 'a"b', '"a"b', '"a" ', ' "a"', '"a""', '"a"""', ' ', '\t', '\u0001', '\\', '=1+1', '0', '007', 'true', 'null', '1e3',
  '"', ',', '"a,b"', '"a;b"', '﻿a', 'a﻿', "it's", '<b>', '{"a":1}', '[1,2]',
]
const LINE_ENDS = ['\n', '\n', '\n', '\r\n', '\r']
const csvDocument = () => {
  const width = 1 + next(4)
  const lines = Array.from({ length: 1 + next(5) }, () => Array.from({ length: next(5) === 0 ? 1 + next(5) : width }, () => pick(CELLS)).join(','))
  return lines.join(pick(LINE_ENDS)) + pick(['', '', '\n', '\r\n', '\n\n', '\r'])
}

const CSV_CASES = [
  'name,age\nAlice,30\nBob,25', 'name,title\nAlice,"CTO, Inc"', 'name,bio\nAlice,"line1\nline2"', 'name,quote\nAlice,"He said ""hello"""', 'name,age\r\nAlice,30\r\nBob,25', 'name\nAlice\n', 'a,b,c\n1,,3', 'name,age', '', '   ',
  '\n', '\n\n', ',\n,', 'a\n"b', 'name\n"Alice', 'a,a\n1,2', 'a,b,a\n1,2,3', 'name\nfoo"bar', 'a\n1', 'a\r1', 'a\r\n1\r\n', 'a\n\n1', 'a\n\n\n', '\na\n1', 'a,b\n1', 'a,b\n1,2,3', 'a,b\n1,2,3,4,5', 'a\n1,2', 'a,b,c\n1\n2,3\n4,5,6,7',
  'a,\n1,2', ',a\n1,2', ',\n1,2', ',,\n1,2,3', 'a,,b\n1,2,3', ',a,,\n1,2,3,4', '"a","b"\n"1","2"', '"a,b",c\n1,2', '"a""b",c\n1,2', '"a\nb",c\n1,2', '"a\r\nb",c\n1,2', '"a",\n1,2', '"a"b,c\n1,2', 'a"b,c\n1,2', 'a,"b\n1,2', 'a,b"\n1,2',
  '"a"\n"1"', '"a"\n"1', '"a"\n""', '"a"\n""""', '"a"\n"""', '"a"\n""""""', '"""a"""\n1', '"a"\n"1"x', '"a"\n"1" ', '"a"\n "1"', 'a\n"1"\n"2', '﻿a,b\n1,2', 'a,b\n﻿1,2', '﻿', '﻿\n', ' a , b \n 1 , 2 ', 'a\tb\n1\t2', 'a;b\n1;2',
  'a,b\n1,2\n', 'a,b\n1,2\n\n', 'a,b\n1,2\r\n\r\n', 'a,b\r\n1,2\r', 'a,b\n,\n,', 'a,b\n\n,', 'a\n日本語\n🎉', 'é,😀\n1,2', 'a,b\n"1\n2","3\r\n4"', 'a\n\u0000', 'a\n\u0001', 'a\n\\', 'a\n"\\"', 'a\n ', 'a\n ',
  'a,b,c,d,e,f,g,h,i,j\n1,2,3,4,5,6,7,8,9,10', 'id,name\n1,a\n2,b\n3,c\n4,d\n5,e', '__proto__,constructor\n1,2', 'a,__proto__\n1,2', '1,2\n3,4', '1,1\n3,4', '0,01,1\nx,y,z', '10,9,1,0\n1,2,3,4', 'b,a\n1,2', 'B,a,A,b\n1,2,3,4',
  '"a"\r\n"1"\r\n', '"a"\r"1"\r', 'a,b\n"x""y","z"', 'a\n"x"\n"y"\n"z"', '"a,b","c,d"\n"1,2","3,4"', 'a b,c d\ne f,g h', '"a b"\n"c d"',
]
for (let i = 0; i < 520; i += 1) CSV_CASES.push(csvDocument())
for (let i = 0; i < 80; i += 1) {
  const text = csvDocument()
  CSV_CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick([',', '"', '\n']), pick(['', '"', ',', '\r\n'])))
}

const cases = []
for (const input of JSON_CASES) cases.push({ mode: 'json-to-csv', input, ...answer('json-to-csv', input) })
for (const input of CSV_CASES) cases.push({ mode: 'csv-to-json', input, ...answer('csv-to-json', input) })

// One case a line, so a change to the corpus reads as a diff.
console.log(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`)
