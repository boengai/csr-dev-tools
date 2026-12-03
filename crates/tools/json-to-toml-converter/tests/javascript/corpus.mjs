// The answers of `main`'s JSON ↔ TOML Tool that tool-json-to-toml-converter is held to
// (tests/javascript.rs). `main` runs its conversions in the `parsers` and `json-tools` wasm
// packages (src/wasm/parsers.ts, src/wasm/json-tools.ts), so this loads those two packages
// as `wasm-pack build wasm/crates/<name> --target nodejs` makes them, and asks them what
// `JsonToTomlConverter.tsx` asks (`compute`, and the codec shell's narration of a failure).
// Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/parsers --target nodejs --out-dir /tmp/pkg-parsers
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/json-to-toml-converter/tests/javascript/corpus.mjs /tmp/pkg-parsers /tmp/pkg-json \
//     > crates/tools/json-to-toml-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const parsers = require(resolve(process.argv[2], 'parsers.js'))
const json = require(resolve(process.argv[3], 'json_tools.js'))

// `JsonToTomlConverter.tsx`'s `compute`, as `CodecShell`'s `wrappedCompute` wraps it: a failure
// whose source has a parse error is `Invalid <FORMAT>: <reason>`, any other failure is as thrown.
const answer = (mode, source) => {
  // `isEmpty`: a blank source is not converted.
  if (source.trim().length === 0) return { blank: true }
  try {
    return { ok: true, text: mode === 'json-to-toml' ? parsers.json_to_toml(source) : parsers.toml_to_json(source) }
  } catch (error) {
    const reason = mode === 'json-to-toml' ? json.get_json_parse_error(source) : parsers.get_toml_parse_error(source)
    const label = mode === 'json-to-toml' ? 'JSON' : 'TOML'
    return { ok: false, text: reason != null ? `Invalid ${label}: ${reason}` : error.message }
  }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261207
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// ---- JSON → TOML

// Every kind of text a value or key can hold, to see what is escaped and what is not.
const STRINGS = [
  '', 'a', 'John', 'hello world', 'hello\nworld', 'a\r\nb', 'tab\there', 'cr\rhere', 'a = b', '[a]', '[[a]]', '{a}', '#a', 'a # b', "it's", 'say "hi"', 'back\\slash', '\\n', '"', "'", '\'\'\'', '"""', ' padded ', ' ',
  '日本語', '🎉', '🚀👨‍👩‍👧', 'é', 'é', '\u0000', '\u0001', '\u0008', '\u000c', '\u001b', '\u007f', '﻿', ' ', '\u2028', '\u0085',
  'true', 'false', 'null', '1', '-1', '1.5', '1e3', 'inf', 'nan', '0x1F', '1979-05-27', '1979-05-27T07:32:00Z', '07:32:00', '1_000',
]
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '1e21', '1e20', '1e-6', '1e-7', '123456789', '12345678901234567890', '9007199254740991',
  '9007199254740992', '9007199254740993', '18446744073709551615', '18446744073709551616', '-9223372036854775808', '-9223372036854775809', '123456789012345678901234567890', '0.1234567890123456789', '1.7976931348623157e308', '5e-324',
  '2.2250738585072014e-308', '0.30000000000000004', '100000000000000000000', '0e0', '-0.0', '0.0', '12e-10', '3.14159', '2.718281828459045', '4.35', '1.005', '0.7', '1e999', '-1e999', '1e309',
]
const KEYS = [
  'a', 'b', 'name', 'age', 'z', 'id', '1', '2', '10', '0', '01', '-1', 'a-b', 'a_b', 'A', 'é', '😀', '', ' ', 'a b', 'a"b', "a'b", 'a.b', 'a=b', 'a#b', 'a\nb', 'a\tb', 'a\\b', '[a]', '-a', 'a-', '_', 'true', 'null', '__proto__',
  'key with spaces', 'server', 'servers', 'owner', 'database', 'inline',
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
// Arrays of objects are what TOML writes as `[[tables]]`, so give them a share of the corpus.
const tableArray = (depth) => `[${Array.from({ length: next(4) }, () => object(depth)).join(',')}]`
const rootObject = (depth) =>
  `{${Array.from({ length: 1 + next(4) }, () => `${JSON.stringify(pick(KEYS))}:${next(4) === 0 ? tableArray(depth) : value(depth)}`).join(',')}}`
const document = () => (next(12) === 0 ? value(3) : rootObject(1 + next(3)))

const JSON_CASES = [
  '{"name":"John","age":30}', '{"server":{"host":"localhost","port":8080}}', '{\n  "server": {\n    "host": "localhost",\n    "port": 8080\n  }\n}', '{"a":{"b":{"c":1}}}', '{"items":[1,2,3]}', '{"a":1,"b":{"c":2},"d":3}',
  '{"b":1,"a":2}', '{"a":1,"a":2}', '{"z":{"y":1},"a":2,"m":[{"k":1}]}', '[1,2,3]', '[]', '{}', '[{}]', '[{"a":1}]', '"hello"', '42', 'true', 'null', '1.5', '[[1]]', '[{"a":1},{"a":2}]',
  '{"a":[]}', '{"a":{}}', '{"a":[{}]}', '{"a":[{},{}]}', '{"a":[[]]}', '{"a":[[1,2],[3,4]]}', '{"a":[1,"x",null,true,{"b":2}]}', '{"a":[{"b":1},{"c":2}]}', '{"a":[{"b":1},2]}', '{"a":[{"b":[{"c":1}]}]}', '{"a":{"b":[{"c":1}]}}',
  '{"a":{"b":{}}}', '{"a":{"b":[]}}', '{"a":{"b":null}}', '{"a":null}', '{"a":[null]}', '{"a":[null,null]}', '{"a":{"b":{"c":{"d":{"e":1}}}}}', '{"t":{"a":1},"u":{"b":2},"x":9}',
  '{"owner":{"name":"Tom","dob":"1979-05-27T07:32:00-08:00"},"database":{"ports":[8000,8001,8002],"enabled":true}}', '{"servers":[{"ip":"10.0.0.1","role":"frontend"},{"ip":"10.0.0.2","role":"backend"}]}',
  '{"a":"1"}', '{"a":"true"}', '{"a":""}', '{"a":" "}', '{"a":"a = b"}', '{"a":"line1\\nline2"}', '{"a":"line1\\r\\nline2"}', '{"a":"\\"quoted\\""}', '{"a":"back\\\\slash"}', '{"a":"\\t"}', '{"a":"\\u0000"}', '{"a":"\\u0001"}', '{"a":"\\u007f"}',
  '{"a":"\\ud800"}', '{"a":"\\ud83d\\ude00"}', '{"a":"é\\u0301"}', '{"a":"\'"}', '{"a":"\'\'\'"}', '{"a":"\\"\\"\\""}', '{"a":"\\b\\f"}', '{"a":"\\u2028"}',
  '{"a":1e2}', '{"a":-0}', '{"a":0.1}', '{"a":1.50}', '{"a":1E+2}', '{"a":18446744073709551615}', '{"a":18446744073709551616}', '{"a":-9223372036854775809}', '{"a":123456789012345678901234567890}', '{"a":0.1234567890123456789}', '{"a":1e999}', '{"a":1e21}', '{"a":1e-7}',
  '{"a":[1e2,-0.0]}', '{"": 1}', '{"":{"":[]}}', '{"":[{"":1}]}', '{" ":1}', '{"a b":1}', '{"a.b":1}', '{"a=b":1}', '{"a-b_c":1}', '{"-":1}', '{"é":1}', '{"😀":[{"😀":1}]}', '{"a\\nb":1}', '{"a\\"b":1}', '{"a\\\\b":1}', '{"[a]":1}', '{"a.b":{"c.d":1}}', '{"a b":{"c d":[{"e f":1}]}}',
  '{"inline":{"a":1,"b":[1,{"c":2}]}}', '{"a":[{"b":{"c":1}}]}', '{"a":[1,[2,[3,[4]]]]}', '{"a":[{"b":1},[{"c":2}]]}', '{"a":[[{"b":1}]]}',
  '{"a":1}{"b":2}', '{"a":1} x', '[', ']', '{', '{"a":1', '{a:1}', "{'a':1}", '{"a":1,}', '[1,2,3,]', '{invalid}', '{bad', '﻿{"a":1}', '﻿', ' {"a":1} ', '\n{"a":1}\n', '{"a":01}', '{"a":.5}', '{"a":+1}', '{"a":NaN}', '{"a":Infinity}', '{"a":"\\x"}', '{"a":"tab\there"}', '{"a":1e}', '{"a" 1}',
  '', '   ', '\n\t', 'undefined', 'nul', 'tru', '"unterminated', '{"a":"unterminated', '{"a":1}}', '[{"a":1},]', '{"a":[1,2}', '{"a":{"b":1]}',
]
for (let i = 0; i < 560; i += 1) JSON_CASES.push(document())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 80; i += 1) {
  const text = document()
  JSON_CASES.push(text.slice(0, next(text.length)), text.replace(pick([',', ':', '"', '{', '}', '[', ']']), pick(['', ',', ';', "'"])))
}

// ---- TOML → JSON

const TOML_STRINGS = [
  '"John"', '"hello world"', '""', '"a\\nb"', '"a\\tb"', '"a\\rb"', '"a\\\\b"', '"a\\"b"', '"a\\u00e9b"', '"a\\U0001F600b"', '"a\\x41b"', '"a\\bb"', '"a\\fb"', '"a\\/b"', '"a\\qb"', '"a\\ud800b"', '"a\\u12"', '"a\\U00110000b"', '"\\u0000"',
  "'literal'", "'a\\nb'", "''", "'it''s'", "'a\"b'", '"a # b"', "'a # b'", '"a = b"', '"[a]"', '"1979-05-27"', '"true"', '"1"',
  '"""multi"""', '"""\nfirst newline trimmed\nsecond"""', '"""a\nb"""', '"""a \\\n   b"""', '"""a\\nb"""', '"""a"b"""', '"""a""b"""', '"""a"""b"""', '"""', '"""unterminated', "'''literal'''", "'''\nline1\nline2'''", "'''a'b'''", "'''a\\nb'''", "'''", "'''unterminated",
  '"unterminated', "'unterminated", '"', "'", '"a" b', "'a' b", 'bare', 'bare word', 'a"b', "a'b", '"a""b"', '""""', '""""""',
  '日本語', '"日本語"', '"🎉"', '"é"', '"🚀👨‍👩‍👧"', '"\u0001"', '"\u007f"', '"tab\there"', '"\t"',
]
const TOML_SCALARS = [
  '0', '1', '-1', '+1', '30', '42', '8080', '1_000', '1__000', '_1', '1_', '0x1F', '0xDEADBEEF', '0o17', '0b11', '007', '+0', '-0', '1e3', '1E3', '1e+3', '1e-3', '1.5', '-1.5', '+1.5', '1.5e3', '.5', '5.', '1.', '-.5', '3.14159', '6.626e-34', '224_617.445_991',
  '9007199254740991', '9007199254740992', '9007199254740993', '-9007199254740993', '9223372036854775807', '9223372036854775808', '-9223372036854775808', '-9223372036854775809', '18446744073709551615', '18446744073709551616', '123456789012345678901234567890',
  '0.1234567890123456789', '0.30000000000000004', '1e999', '-1e999', '1e309', '5e-324', '1.7976931348623157e308', '100000000000000000000',
  'inf', '+inf', '-inf', 'nan', '+nan', '-nan', 'Inf', 'NaN', 'infinity', '.inf', '.nan',
  'true', 'false', 'True', 'FALSE', 'yes', 'no', 'on', 'off', 'null', 'nil', '~',
  '1979-05-27', '1979-05-27T07:32:00Z', '1979-05-27T07:32:00-08:00', '1979-05-27T00:32:00.999999-07:00', '1979-05-27 07:32:00Z', '1979-05-27T07:32:00', '1979-05-27 07:32:00', '07:32:00', '07:32:00.999', '1979-13-45', '1979-05-27T25:00:00Z', '2001-1-1',
  '[]', '[ ]', '[1]', '[1, 2, 3]', '[1,2,3]', '[ 1 , 2 , 3 ]', '[1, 2, 3,]', '[1, 2,, 3]', '[,]', '["a", "b"]', "['a', 'b']", '["a, b", "c"]', '["a]", "b"]', '[[1, 2], [3, 4]]', '[[1, 2], ["a", "b"]]', '[1, "a", true, 1.5]', '[[[]]]', '[{a = 1}, {b = 2}]', '[{a = 1}, 2]',
  '[1, 2', '[1, 2]]', '[1 2]', '[1, [2, 3]', '[\n  1,\n  2\n]', '[1, # c\n 2]', '[1,\n  2]', '[ "a", \'b\', 1 ]', '[true, false]', '[1979-05-27, 07:32:00]', '[inf, nan]', '[0x1F, 0b1]', '["unterminated]',
  '{}', '{ }', '{a = 1}', '{ a = 1 }', '{a = 1, b = 2}', '{ a = 1, b = "x" }', '{a = {b = 1}}', '{a = [1, 2]}', '{a = 1,}', '{a = 1,, b = 2}', '{a}', '{a = }', '{= 1}', '{a = 1', '{a = 1}}', '{"a b" = 1}', "{'a b' = 1}", '{a.b = 1}', '{a = 1, a = 2}', '{a = "x, y", b = 2}', '{a = {b = {c = {d = 1}}}}',
  '[a]', 'a b', '1 2', '1.2.3', '1e', '0x', '0xZZ', '0b2', '--1', '+-1', '1+', 'abc123', '123abc', '0123', '1.5.2', '1,5', '1 # comment', '"x" # comment', '[1] # comment', '{a = 1} # comment', '# comment',
]
const TOML_KEYS = ['a', 'b', 'name', 'age', 'z', 'id', '1', '2', 'true', 'null', 'a-b', 'a_b', 'A', 'é', '日本語', '"a b"', "'a b'", '"a.b"', "'a.b'", '""', "''", '"a=b"', 'a.b', 'a.b.c', 'a . b', '"a".b', 'a."b"', "a.'b'", '"a\\nb"', '"a\\u00e9"', '"é"', 'a b', 'a"b', "a'b", '-', '_', '1.2', 'inline', 'server']

const kv = () => `${pick(TOML_KEYS)}${pick([' = ', ' = ', '=', ' =', '= '])}${next(3) === 0 ? pick(TOML_STRINGS) : pick(TOML_SCALARS)}`
const header = () => {
  const name = pick(['a', 'b', 'a.b', 'a.b.c', 'server', 'servers', 'owner.name', '"a b"', "'a b'", '"a.b"', 'a."b c"', ' a ', 'a . b', '', ' ', 'é', 'x.y.z.w', '1', 'true'])
  return next(3) === 0 ? `[[${name}]]` : `[${name}]`
}
const tomlDocument = () => {
  const out = []
  if (next(8) === 0) out.push(pick(['# comment', '#', '  # indented comment', '']))
  for (let i = 0, count = 1 + next(3); i < count; i += 1) out.push(kv())
  for (let section = 0, count = next(4); section < count; section += 1) {
    out.push(header())
    for (let i = 0, lines = next(4); i < lines; i += 1) out.push(next(10) === 0 ? pick(['', '# note', '  ']) : kv())
  }
  const eol = pick(['\n', '\n', '\n', '\r\n'])
  return `${out.join(eol)}${pick(['', '', eol, `${eol}${eol}`])}`
}

const TOML_CASES = [
  'name = "John"\nage = 30', '[server]\nhost = "localhost"\nport = 8080', 'a = 1', 'a = 1\nb = 2\n', 'b = 1\na = 2', 'a = 1\na = 2', '[a]\nx = 1\n[a]\ny = 2', '[a]\n[a.b]\nx = 1', '[a.b]\nx = 1\n[a]\ny = 2', '[a.b.c]\nx = 1',
  'title = "TOML Example"\n\n[owner]\nname = "Tom Preston-Werner"\ndob = 1979-05-27T07:32:00-08:00\n\n[database]\nenabled = true\nports = [ 8000, 8001, 8002 ]\ndata = [ ["delta", "phi"], [3.14] ]\ntemp_targets = { cpu = 79.5, case = 72.0 }\n\n[servers]\n\n[servers.alpha]\nip = "10.0.0.1"\nrole = "frontend"\n\n[servers.beta]\nip = "10.0.0.2"\nrole = "backend"',
  '[[products]]\nname = "Hammer"\nsku = 738594937\n\n[[products]]\n\n[[products]]\nname = "Nail"\nsku = 284758393\ncolor = "gray"', '[[a]]\nx = 1\n[[a]]\nx = 2', '[[a]]\n[a.b]\nx = 1', '[[a]]\nx = 1\n[a.b]\ny = 2\n[[a]]\nx = 3', '[[a.b]]\nx = 1', '[[a]]\n[[a.b]]\nx = 1\n[[a.b]]\nx = 2\n[[a]]\n[[a.b]]\nx = 3',
  '[a]\nx = 1\n[[a]]\ny = 2', '[[a]]\nx = 1\n[a]\ny = 2', 'a = 1\n[[a]]', 'a = 1\n[a]', 'a = [1]\n[[a]]', 'a = {b = 1}\n[a]', 'a = {b = 1}\n[a.c]\nx = 1', 'a.b = 1\n[a]\nc = 2', '[a]\nb.c = 1\nb.d = 2', '[a]\nb.c = 1\n[a.b]\nd = 2',
  'a.b.c = 1', 'a.b = 1\na.c = 2', 'a.b = 1\na = 2', 'a = 1\na.b = 2', 'a.b = 1\nb.a = 2', '"a.b".c = 1', 'a."b.c" = 1', 'a . b . c = 1', "'a.b'.c = 1", 'a. b = 1', '.a = 1', 'a. = 1', 'a..b = 1', '"" = 1', "'' = 1", '"".a = 1', 'a."" = 1', '[""]\nx = 1', '[a.""]\nx = 1', '[ ]', '[]', '[[]]', '[.]', '[a.]', '[.a]', '[a..b]',
  'x = {a.b = 1}', 'x = {a = {b = 1}, c = 2}', 'x = {a = [{b = 1}]}', 'x = [{a = 1}, {a = 2}]', 'x = [{a = [1, 2]}, {a = {b = 3}}]', 'x = []\ny = {}\nz = [[]]', 'x = {}\n[x]\na = 1', 'x = {a = 1}\nx.b = 2',
  'a = "x"\nb = \'y\'\nc = """z"""\nd = \'\'\'w\'\'\'', 'a = """\nline1\nline2\n"""', 'a = """\r\nline1\r\nline2"""', 'a = """x\ny"""\nb = 1', 'a = """x\ny\nb = 1', 'a = \'\'\'\nraw \\n\n\'\'\'', 'a = """\\\n  trimmed"""', 'a = "tab\\there"\nb = "nl\\nhere"', 'a = "\\u00e9\\U0001F600"',
  'a = 1979-05-27\nb = 1979-05-27T07:32:00Z\nc = 07:32:00\nd = 1979-05-27 07:32:00\ne = 1979-05-27T07:32:00.123456+09:00', 'a = 0x1F\nb = 0o17\nc = 0b11\nd = 1_000\ne = +1\nf = 1e3\ng = 3.14\nh = -0.0',
  'a = 9007199254740993\nb = 18446744073709551615\nc = 18446744073709551616\nd = -9223372036854775808\ne = 123456789012345678901234567890\nf = 0.1234567890123456789\ng = 1e999\nh = 5e-324\ni = 1.7976931348623157e308',
  'a = inf\nb = +inf\nc = -inf\nd = nan\ne = +nan\nf = -nan', 'a = true\nb = false\nc = True\nd = yes', 'a = "x" # c\nb = 1 # c\nc = [1, 2] # c\nd = {a = 1} # c', '# c\na = 1\n# d\n\nb = 2\n  # e\n', 'a = "# not a comment"\nb = \'# nor this\'',
  'a = 1\r\nb = 2\r\n', 'a = 1\rb = 2', '\r\n\r\na = 1', '\ufeffa = 1', '  a = 1\n  [b]\n  c = 2', '\ta = 1', 'a\t=\t1', 'a = \t1', 'a=1', 'a =1', 'a= 1', 'a  =  1', 'a = 1  ',
  'a = 1\n\n\n\nb = 2', '\n\n\na = 1', '[a]\n\n\n[b]\n\n', '[a] # c\nx = 1', '[a] x', '[a]b', '[a] [b]', '[[a]] # c\nx = 1', '[a]]', '[[a]', '[a', '[[a', '[a]]\nx = 1', '[ a ]\nx = 1', '[ a . b ]\nx = 1', '[a b]\nx = 1', '["a"]\nx = 1', "['a']\nx = 1", '["a b".c]\nx = 1', '["a]b"]\nx = 1', '[a.b.c.d.e.f]\nx = 1',
  'key', 'key =', '= 1', 'key = ', 'key == 1', 'key = = 1', 'key 1', 'key = 1 2', 'key = "a" "b"', 'key = [', 'key = {', 'key = "', "key = '", 'key = """', 'a = 1 b = 2', 'a = 1, b = 2', 'a: 1', 'a => 1', 'a = 1;', 'a = 1\nb', 'a = 1\n[b', 'a = 1\n[[b',
  '=', '==', '"', "'", '"a', 'a"', "'a", "a'", '""', "''", '"""', "'''", '[', ']', '[[', ']]', '{', '}', '#', '# only a comment', '# a\n# b', '"a" = 1\n"b', 'a = 1\n"', 'a = 1\n\'', '"\n', "'\n", ' "', ' \'',
  '', '   ', '\n', '\t', '\r\n', '\n\n  \n',
]
for (let i = 0; i < 760; i += 1) TOML_CASES.push(tomlDocument())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 100; i += 1) {
  const text = tomlDocument()
  TOML_CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick(['=', '[', ']', '"', "'", '{', '}', ',', '.', ' ', '\n', '#']), pick(['', '=', '[', '"', "'", '\t', ' ', '\n', ','])))
}

// The depth where a document is refused, on each side of the limit (127 and 129 levels).
for (const levels of [127, 129]) {
  JSON_CASES.push(`${'['.repeat(levels)}1${']'.repeat(levels)}`, `${'{"a":'.repeat(levels)}1${'}'.repeat(levels)}`, `{"a":${'['.repeat(levels)}1${']'.repeat(levels)}}`)
  const dotted = Array.from({ length: levels }, (_, level) => `k${level}`).join('.')
  TOML_CASES.push(
    `[${dotted}]\nx = 1`,
    `${dotted} = 1`,
    `[[${dotted}]]\nx = 1`,
    `a = ${'['.repeat(levels)}1${']'.repeat(levels)}`,
    `a = ${'{b = '.repeat(levels)}1${'}'.repeat(levels)}`,
  )
}
// A very long line and a very long run of keys, which a quadratic reader would feel.
JSON_CASES.push(`{"a":[${Array(5000).fill('1').join(',')}]}`, `{${Array.from({ length: 1500 }, (_, i) => `"k${i}":${i}`).join(',')}}`)
TOML_CASES.push(`a = [${Array(5000).fill('1').join(', ')}]`, Array.from({ length: 1500 }, (_, i) => `k${i} = ${i}`).join('\n'))

const cases = []
for (const input of TOML_CASES) cases.push({ mode: 'toml-to-json', input, ...answer('toml-to-json', input) })
for (const input of JSON_CASES) cases.push({ mode: 'json-to-toml', input, ...answer('json-to-toml', input) })

// One case a line, so a change to the corpus reads as a diff.
console.log(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`)
