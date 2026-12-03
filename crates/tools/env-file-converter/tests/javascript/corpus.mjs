// The answers of `main`'s ENV File Converter that tool-env-file-converter is held to
// (tests/javascript.rs). `main` parses `.env` in TypeScript (`src/utils/env.ts`), which is
// transcribed below as it is, and runs the YAML and JSON work in the `parsers` and `json-tools`
// wasm packages (src/wasm/parsers.ts, src/wasm/json-tools.ts), so this loads those two packages
// as `wasm-pack build wasm/crates/<name> --target nodejs` makes them, and asks them what
// `EnvFileConverter.tsx` asks (`compute`, the codec shell's `isEmpty` and narration of a failure,
// and `notices`). Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/parsers --target nodejs --out-dir /tmp/pkg-parsers
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/env-file-converter/tests/javascript/corpus.mjs /tmp/pkg-parsers /tmp/pkg-json \
//     > crates/tools/env-file-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const parsers = require(resolve(process.argv[2], 'parsers.js'))
const json = require(resolve(process.argv[3], 'json_tools.js'))

// ---- `src/utils/env.ts`, as it is

const parseEnv = (input) => {
  if (input.trim().length === 0) throw new Error('Empty input')
  const lines = input.split('\n')
  const entries = []
  const warnings = []

  for (const [i, rawLine] of lines.entries()) {
    const line = rawLine.trim()
    if (line.length === 0 || line.startsWith('#')) continue

    const eqIndex = line.indexOf('=')
    if (eqIndex === -1) {
      warnings.push(`Line ${i + 1}: malformed (no = sign)`)
      continue
    }

    const key = line.slice(0, eqIndex).trim()
    let value = line.slice(eqIndex + 1).trim()

    if ((value.startsWith('"') && value.endsWith('"')) || (value.startsWith("'") && value.endsWith("'"))) {
      value = value.slice(1, -1)
    }

    if (key.length === 0) {
      warnings.push(`Line ${i + 1}: empty key`)
      continue
    }

    entries.push({ key, value })
  }

  return { entries, warnings }
}

const needsQuoting = (value) => /[\s"'#=\\]/.test(value) || value.length === 0

const toObject = (entries) => {
  const obj = {}
  for (const { key, value } of entries) obj[key] = value
  return obj
}

const envToJson = (input) => {
  const { entries, warnings } = parseEnv(input)
  return { output: JSON.stringify(toObject(entries), null, 2), warnings }
}

const envToYaml = (input) => {
  const { entries, warnings } = parseEnv(input)
  return { output: parsers.json_to_yaml(JSON.stringify(toObject(entries))), warnings }
}

const objectToEnv = (obj) =>
  Object.entries(obj)
    .map(([key, value]) => {
      if (value !== null && typeof value === 'object') {
        throw new Error(`Value for "${key}" is a nested object/array — .env only supports flat key=value pairs`)
      }
      const strVal = String(value ?? '')
      if (needsQuoting(strVal)) {
        const escaped = strVal.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
        return `${key}="${escaped}"`
      }
      return `${key}=${strVal}`
    })
    .join('\n')

const jsonToEnv = (input) => {
  if (input.trim().length === 0) throw new Error('Empty input')
  const obj = JSON.parse(input)
  if (typeof obj !== 'object' || obj === null || Array.isArray(obj)) throw new Error('Input must be a JSON object')
  return objectToEnv(obj)
}

const yamlToEnv = (input) => {
  if (input.trim().length === 0) throw new Error('Empty input')
  let text
  try {
    text = parsers.yaml_to_json(input, 2)
  } catch {
    throw new Error('Input must be a YAML mapping')
  }
  const obj = JSON.parse(text)
  if (typeof obj !== 'object' || obj === null || Array.isArray(obj)) throw new Error('Input must be a YAML mapping')
  return objectToEnv(obj)
}

// `EnvFileConverter.tsx`'s `compute`, as `CodecShell`'s `wrappedCompute` wraps it: a failure of a
// mode with a `sourceFormat` whose source has a parse error is `Invalid <FORMAT>: <reason>`, any
// other failure is as thrown. `notices` joins the warnings into one line.
const answer = (mode, source) => {
  // `isEmpty`: a blank source is not converted.
  if (source.trim().length === 0) return { blank: true }
  try {
    const result =
      mode === 'env-to-json'
        ? envToJson(source)
        : mode === 'env-to-yaml'
          ? envToYaml(source)
          : { output: mode === 'json-to-env' ? jsonToEnv(source) : yamlToEnv(source), warnings: [] }
    return { ok: true, text: result.output, notice: result.warnings.length > 0 ? result.warnings.join('; ') : null }
  } catch (error) {
    const reason = mode === 'json-to-env' ? json.get_json_parse_error(source) : mode === 'yaml-to-env' ? parsers.get_yaml_parse_error(source) : null
    const label = mode === 'json-to-env' ? 'JSON' : 'YAML'
    return { ok: false, text: reason != null ? `Invalid ${label}: ${reason}` : error.message }
  }
}

// A lone surrogate (JSON's `\ud800`) is left out: JavaScript strings hold one, Rust strings and
// JSON text read by `serde_json` do not, so the answer cannot be written in the corpus.

// Seeded, so the corpus is the same on every run.
let seed = 20261208
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// ---- .env sources

const ENV_KEYS = [
  'FOO', 'BAR', 'DATABASE_URL', 'API_KEY', 'a', 'z', 'db_host', 'PORT', 'DEBUG', 'A.B', 'a-b', 'é', '日本語', '😀', 'export FOO', 'export  BAR', 'A B', 'A\tB', '1', '2', '10', '0', '01', '-1', '+1', '4294967294', '4294967295',
  '4294967296', '__proto__', 'constructor', 'toString', 'hasOwnProperty', 'A"B', "A'B", 'A#B', 'A\\B', '[a]', 'a[0]', 'key with spaces', 'KEY\u0085', '\u0085KEY', 'KEY\u00a0', 'X', 'Y',
]
const ENV_VALUES = [
  '', ' ', 'bar', 'hello world', '123', '1.5', 'true', 'null', 'postgres://localhost:5432/mydb', 'a=b', 'a=b=c', '=', '==', 'x=', '=x', '"quoted"', "'quoted'", '"two words"', "'two words'", '""', "''", '"', "'", '"unclosed', "unclosed'",
  '"mismatch\'', '\'mismatch"', '"a"b"', '"a" "b"', "'a' 'b'", '"  padded  "', "'  padded  '", '  padded  ', '`backtick`', '${OTHER}', '$HOME', 'a # inline comment', '"a # not a comment"', '#hash', 'a#b', 'a\\nb', '"a\\nb"', 'a\\tb', '"a\\"b"', 'C:\\path\\to',
  'tab\there', 'é', '日本語', '😀', 'a\u0085b', '\u0085', 'a\u00a0b', '\u00a0', 'a\u2028b', 'a\ufeffb', '\ufeff', '"\u00a0"', 'line1\\', 'a,b,c', '[1,2]', '{"a":1}', '-1', '0x1F', 'yes', 'no', '~',
]
const SEPARATORS = ['=', '=', '=', ' = ', ' =', '= ', '\t=\t', ' ==', '=  ']
const NOISE = ['', '', '# comment', '  # indented comment', '#', ' ', '\t', 'nonsense', 'no equals sign here', 'KEY', '=novalue', ' = x', '=', '"quoted only"', '# KEY=commented', 'export', 'export FOO', '  ', 'A B C', '[section]', '- item', 'multi: colon']
const ENDINGS = ['\n', '\n', '\n', '\n', '\r\n', '\r\n', '\r']

const envLine = () => `${pick(['', '', '', ' ', '  ', '\t', '\ufeff'])}${pick(ENV_KEYS)}${pick(SEPARATORS)}${pick(ENV_VALUES)}${pick(['', '', '', ' ', '\t'])}`
const envDocument = () => {
  const lines = []
  for (let i = 0, count = 1 + next(6); i < count; i += 1) lines.push(next(4) === 0 ? pick(NOISE) : envLine())
  const ending = pick(ENDINGS)
  return `${lines.join(ending)}${pick(['', '', ending, `${ending}${ending}`])}`
}

const ENV_CASES = [
  'FOO=bar\nBAZ=123', 'DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY="sk-abc123"\n# Comment line', 'DATABASE_URL=postgres://localhost:5432/mydb\nAPI_KEY="sk-abc123"', 'A=1', 'A=1\n', '\nA=1\n\n', 'A=\nB=\nC=""',
  'A=1\nA=2', 'A=1\nB=2\nA=3', 'A=1\nA=2\nA=3', 'b=1\na=2', 'B=1\n10=x\n2=y\nA=2', '2=a\n1=b\n0=c', '01=a\n1=b', '4294967294=a\n4294967295=b\nz=c', '__proto__=x', '__proto__=x\nA=1', 'A=1\n__proto__=x\n__proto__=y', 'constructor=x\ntoString=y',
  'export FOO=bar', 'export FOO="bar baz"', 'FOO=bar # comment', 'FOO="bar" # comment', "FOO='bar'", "FOO='it''s'", 'FOO="a\\"b"', 'FOO="a\\nb"', 'FOO=`cmd`', 'FOO=$BAR', 'FOO=${BAR:-default}', 'FOO=a=b=c', 'FOO==', 'FOO=x=', '=x', ' = x', '=',
  'FOO', 'FOO\nBAR', 'FOO=1\nBAR\nBAZ=3', '# only comments', '# a\n# b', '#A=1\nB=2', '  #A=1\nB=2', 'A=1 #b', 'A="1 #b"', 'A=\'x\'y\'', 'A="', "A='", 'A=""', "A=''", 'A=" "', "A=' '", 'A="""', 'A="""b"""', 'A=\'"\'', 'A="\'"',
  'A=1\r\nB=2\r\n', 'A=1\rB=2', 'A=1\n\rB=2', '\ufeffA=1', '\ufeff\nA=1', 'A=1\u2028B=2', 'A=\u00a0b\u00a0', '\u00a0A=b', 'A\u00a0=b', '\u0085A=b', 'A=b\u0085', 'A\u0085=b', '\ta\t=\tb\t', '   A   =   b   ',
  'KEY=multi\nline', 'KEY="multi\nline"', 'KEY="multi\nline"\nOTHER=1', "KEY='''multi\nline'''", 'KEY=a\\\nb', 'A=1\n  B=2\n    C=3', 'A=1\n\n\n\nB=2', 'A B=1', 'A\tB=1', 'A-B=1', 'A.B.C=1', '1=a', '日本語=値', '😀=😀', 'é=é',
  'A=true\nB=false\nC=null\nD=1e3\nE=0x1F\nF=1_000', '{"a":1}', '[1,2]', '"just a string"', '42', 'a: 1\nb: 2', '<xml/>', 'not an env file at all', '=====', '#', '# ', 'A=1 # one\nB=2 # two\nC',
  'A=1\nbad one\nB=2\n=empty key\nC=3\nbad two', 'bad\n=\n=x\nbad', '\n\nbad', 'ok=1\n\n\n  \nbad line here',
]
for (let i = 0; i < 520; i += 1) ENV_CASES.push(envDocument())
// Many entries, one long value and many lines: a quadratic reader would feel them.
ENV_CASES.push(Array.from({ length: 1500 }, (_, i) => `K${i}=${i}`).join('\n'), `A=${'x'.repeat(3000)}`, Array.from({ length: 1500 }, (_, i) => `bad line ${i}`).join('\n'), Array.from({ length: 800 }, (_, i) => `${i}=${i}`).reverse().join('\n'))

// ---- JSON sources

const JSON_STRINGS = [
  '', ' ', 'bar', 'hello world', 'a b', 'a=b', '#hash', 'a#b', "it's", 'say "hi"', 'back\\slash', 'a\\nb', 'line1\nline2', 'line1\r\nline2', 'tab\there', '\u0000', '\u0001', '\u007f', '\u0085', 'a\u0085b', '\u00a0', 'a\u00a0b', '\ufeff', 'a\u2028b', '\u2029',
  '日本語', '😀', 'é', 'é', '${VAR}', '$HOME', '`cmd`', 'true', 'null', '123', '1.5', '-1', '1e3', 'postgres://localhost:5432/mydb', 'a,b', '"', "'", '\\', '\\"', '"\\', 'a"b"c', '  padded  ', 'a  b', '=', '==', 'a=', '=a', '# c', '#', '\t', '\n', '\r',
]
const JSON_NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '1e20', '1e21', '1e22', '1.5e21', '1e-6', '1e-7', '1.5e-7', '123456789', '12345678901234567890', '9007199254740991', '9007199254740992', '9007199254740993',
  '18446744073709551615', '18446744073709551616', '-9223372036854775808', '-9223372036854775809', '123456789012345678901234567890', '0.1234567890123456789', '1.7976931348623157e308', '5e-324', '2.2250738585072014e-308', '0.30000000000000004',
  '100000000000000000000', '0e0', '-0.0', '0.0', '12e-10', '3.14159', '2.718281828459045', '4.35', '1.005', '0.7', '0.000001', '0.0000001', '1e300', '-1e300', '123e-20', '5e-7', '4.9e-324', '1e309', '-1e999', '1e999', '8589934592.0078125', '0.000030517578125', '4503599627370497.5', '1.00000000000000011102230246251565404236316680908203125',
]
const JSON_KEYS = [
  'FOO', 'BAR', 'DATABASE_URL', 'API_KEY', 'a', 'b', 'z', 'name', 'A.B', 'a-b', 'a b', '', ' ', 'é', '日本語', '😀', '1', '2', '10', '0', '01', '-1', '+1', '4294967294', '4294967295', '4294967296', '__proto__', 'constructor', 'toString', 'A=B', 'A#B', 'A"B', 'A\\nB', 'A\nB',
]
const jsonScalar = () => {
  switch (next(6)) {
    case 0: return 'null'
    case 1: return pick(['true', 'false'])
    case 2: return pick(JSON_NUMBERS)
    default: return JSON.stringify(pick(JSON_STRINGS))
  }
}
const jsonValue = () => (next(9) === 0 ? pick(['[]', '{}', '[1]', '{"a":1}', '[{"a":1}]', '{"a":{"b":2}}', '[[]]']) : jsonScalar())
const jsonObject = (nested) =>
  `{${Array.from({ length: next(6) }, () => `${JSON.stringify(pick(JSON_KEYS))}${pick([':', ': '])}${nested ? jsonValue() : jsonScalar()}`).join(pick([',', ', ']))}}`

const JSON_CASES = [
  '{"FOO":"bar","BAZ":"123"}', '{"DATABASE_URL":"postgres://localhost:5432/mydb"}', '{\n  "DATABASE_URL": "postgres://localhost:5432/mydb"\n}', '{"A":1,"B":true,"C":null,"D":1.5}', '{"A":"a b"}', '{"A":""}', '{}', '{ }', ' {"A":1} ', '\n{"A":1}\n',
  '{"A":"1","A":"2"}', '{"A":1,"B":2,"A":3}', '{"b":1,"a":2}', '{"b":1,"2":2,"1":3}', '{"01":1,"1":2}', '{"4294967295":1,"4294967294":2,"a":3}', '{"__proto__":"x"}', '{"__proto__":{"a":1}}', '{"a":{"__proto__":1}}',
  '{"A":{"b":1}}', '{"A":[1,2]}', '{"A":[]}', '{"A":{}}', '{"A":1,"B":{"c":1}}', '{"B":{"c":1},"A":[1]}', '{"z":[],"2":{}}', '{"2":1,"1":{"x":1},"a":[]}', '{"a":{"b":{"c":1}}}', '{"A":[{"b":1}]}', '{"A":null,"B":{}}',
  '[1,2]', '[]', '[{"A":1}]', '"string"', '42', 'true', 'null', '1.5', '', '   ', '{', '}', '{"A":1', '{A:1}', "{'A':1}", '{"A":1,}', '{"A":01}', '{"A":.5}', '{"A":+1}', '{"A":NaN}', '{"A":Infinity}', '{"A":"\\x"}', '{"A":"tab\there"}', '{"A" 1}',
  '{"A":1}{"B":2}', '{"A":1} x', '\ufeff{"A":1}', '\u00a0{"A":1}', '{"A":1}\u00a0', '\u2028{"A":1}', 'undefined', '{"A":"unterminated', '{"A":1}}', '{"A":[1,2}', '{"A":"\\ud83d\\ude00"}', '{"A":"\\u0000"}', '{"A":"\\u00e9"}',
  '{"A":"a\\nb"}', '{"A":"a\\\\nb"}', '{"A":"\\"q\\""}', '{"A":"\\\\"}', '{"A":"it\'s"}', '{"A":"a#b"}', '{"A":" "}', '{"A":"\\t"}', '{"A":"\\u0085"}', '{"A":"\\u00a0"}', '{"A":"\\u2028"}', '{"A":"\\ufeff"}', '{"A":"${HOME}"}',
  '{"A":1e2}', '{"A":-0}', '{"A":0.1}', '{"A":1.50}', '{"A":1E+2}', '{"A":18446744073709551615}', '{"A":18446744073709551616}', '{"A":123456789012345678901234567890}', '{"A":1e21}', '{"A":1e-7}', '{"A":1e999}', '{"A":-1e999}', '{"A":5e-324}', '{"A":1e309}',
  '{"":1}', '{" ":1}', '{"a b":1}', '{"a.b":1}', '{"a=b":1}', '{"é":1}', '{"😀":1}', '{"a\\nb":1}', '{"a\\"b":1}',
]
for (let i = 0; i < 380; i += 1) JSON_CASES.push(next(8) === 0 ? pick(['[1]', '"x"', '1', 'null', jsonObject(true)]) : jsonObject(next(5) === 0))
for (let i = 0; i < 40; i += 1) {
  const text = jsonObject(false)
  JSON_CASES.push(text.slice(0, next(text.length)), text.replace(pick([',', ':', '"', '{', '}']), pick(['', ',', ';', "'"])))
}
JSON_CASES.push(`{${Array.from({ length: 1500 }, (_, i) => `"k${i}":${i}`).join(',')}}`, `{${Array.from({ length: 800 }, (_, i) => `"${i}":"${i}"`).reverse().join(',')}}`)
for (const levels of [127, 129]) JSON_CASES.push(`{"a":${'['.repeat(levels)}1${']'.repeat(levels)}}`, `${'{"a":'.repeat(levels)}1${'}'.repeat(levels)}`)

// ---- YAML sources

const YAML_SCALARS = [
  'bar', 'hello world', '123', '1.5', '-1', '+1', '0', '-0', '0.0', '1e3', '1E3', '1e+3', '1.5e-7', '1e21', '1e20', '12345678901234567890', '9007199254740993', '0x1F', '0o17', '0b11', '010', '1_000', '.5', '5.', '.inf', '-.inf', '.nan', '.Inf', '.NaN',
  'true', 'false', 'True', 'FALSE', 'yes', 'no', 'Yes', 'on', 'off', 'null', 'Null', '~', '', '"quoted"', "'quoted'", '"a b"', "'a b'", '"a: b"', "'it''s'", '"a\\nb"', '"a\\"b"', '"\\u00e9"', '"\\x41"', '""', "''", '"  padded  "', 'a: b', 'a #b', '"a #b"', '#c',
  '2001-12-14', '2001-12-14t21:59:43.10-05:00', '2001-12-14 21:59:43', '12:30:45', '1:30', 'é', '日本語', '😀', '"😀"', '[1, 2]', '[]', '{}', '{a: 1}', '[a, [b, c]]', '{a: {b: 1}}', '*alias', '&anchor x', '!!str 123', '!!int "5"', '!tag x', '|\n  block\n  text', '>\n  folded\n  text',
  '|-\n  keep', '|+\n  keep\n\n', '"multi\n  line"', 'a\n  b', "'a\n  b'", '? complex', '- item', '@at', '`tick', '%percent', '| x', 'a, b', 'a,b', 'a=b', 'a b c', 'tab\there', '"tab\\there"', '<<', '=', ':',
]
const YAML_KEYS = ['FOO', 'BAR', 'DATABASE_URL', 'API_KEY', 'a', 'b', 'z', 'name', 'A.B', 'a-b', 'é', '日本語', '1', '2', '10', '0', '01', '1.5', 'true', 'null', '~', '"a b"', "'a b'", '"a: b"', '"1"', '? x', '__proto__', '"__proto__"', '<<']
const yamlDocument = () => {
  const lines = []
  for (let i = 0, count = 1 + next(5); i < count; i += 1) {
    const value = pick(YAML_SCALARS)
    lines.push(next(10) === 0 ? pick(['# comment', '', '---', '...', '  ']) : `${pick(YAML_KEYS)}:${pick([' ', ' ', ' ', '  ', ''])}${value}`)
  }
  return `${pick(['', '', '', '---\n'])}${lines.join('\n')}${pick(['', '\n', '\n\n'])}`
}

const YAML_CASES = [
  'DATABASE_URL: postgres://localhost:5432/mydb\nAPI_KEY: sk-abc123', 'FOO: bar\nBAZ: 123', 'a: 1', 'a: 1\n', 'a: 1\nb: 2\na: 3', 'b: 1\na: 2', 'b: 1\n2: 2\n1: 3', '"01": 1\n1: 2', 'a:', 'a: ~', 'a: null', 'a: ""', 'a: " "', 'a: true\nb: false\nc: 1.5\nd: 0x1F', '---\na: 1', '---\na: 1\n...', '# c\na: 1',
  'a: |\n  line1\n  line2\n', 'a: >\n  line1\n  line2\n', 'a: "x y"', 'a: x y', 'a: x # c', 'a: "x # c"', 'a: \'it\'\'s\'', 'a: "q\\"q"', 'a: 1e3', 'a: 1e21', 'a: 12345678901234567890', 'a: .inf', 'a: .nan', 'a: 2001-12-14', 'a: 1_000',
  'a:\n  b: 1', 'a:\n  - 1\n  - 2', 'a: [1, 2]', 'a: {b: 1}', 'a: []', 'a: {}', 'a: 1\nb:\n  c: 2', 'b:\n  c: 2\na: 1', 'a: &x 1\nb: *x', 'a: &x\n  b: 1\nc: *x', 'base: &base\n  x: 1\nother:\n  <<: *base', '<<: {a: 1}\nb: 2',
  '- 1\n- 2', '- a: 1', '[1, 2]', '[]', '{}', '"s"', 'plain scalar', '42', 'true', 'null', '~', '', '   ', '---', '...', '# only a comment', 'a: 1\n---\nb: 2', 'a: 1\n...\n---\nb: 2',
  'a: b: c', 'a: [1', 'a: {b', 'a: "unterminated', 'a: \'unterminated', ': x', 'a b: c', '? a\n: b', '? [1]\n: x', '{a: 1}', '{a: 1, b: 2}', '{a: 1, a: 2}', 'a: 1\n  b: 2', '\ta: 1', 'a:\t1', '\ufeffa: 1', 'a: 1\r\nb: 2\r\n', 'a: 1\rb: 2', '日本語: 値', '😀: 😀', 'é: é',
  '__proto__: x', '"__proto__": x\nA: 1', 'constructor: x', 'a: !!str 123', 'a: !!int "5"', 'a: !tag x', 'a: @x', 'a: `x`', 'a: %x', 'a: |\n', 'a: >-\n  x\n  y\n\n', 'a: "multi\n  line"',
  'DEBUG: true\nPORT: 8080\nRATIO: 0.5\nEMPTY:\nNAME: "my app"\nPATH: C:\\temp\nURL: https://x.y/z?a=b#c\nTAGS: "a, b"\nSECRET: \'p@ss w0rd\'',
]
for (let i = 0; i < 360; i += 1) YAML_CASES.push(yamlDocument())
for (let i = 0; i < 30; i += 1) {
  const text = yamlDocument()
  YAML_CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick([':', '"', "'", '[', ']', '{', '}', '#', '-']), pick(['', ':', '"', "'", '\t', ' '])))
}
for (const levels of [127, 129]) YAML_CASES.push(`a: ${'['.repeat(levels)}1${']'.repeat(levels)}`, `${'a:\n'.repeat(levels)} 1`)
YAML_CASES.push(Array.from({ length: 1500 }, (_, i) => `k${i}: ${i}`).join('\n'), Array.from({ length: 800 }, (_, i) => `${i}: ${i}`).reverse().join('\n'))

const cases = []
for (const input of ENV_CASES) {
  cases.push({ mode: 'env-to-json', input, ...answer('env-to-json', input) })
  cases.push({ mode: 'env-to-yaml', input, ...answer('env-to-yaml', input) })
}
for (const input of JSON_CASES) cases.push({ mode: 'json-to-env', input, ...answer('json-to-env', input) })
for (const input of YAML_CASES) cases.push({ mode: 'yaml-to-env', input, ...answer('yaml-to-env', input) })

// One case a line, so a change to the corpus reads as a diff.
console.log(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`)
