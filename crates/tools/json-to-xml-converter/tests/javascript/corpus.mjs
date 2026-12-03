// The answers of `main`'s JSON ↔ XML Tool that tool-json-to-xml-converter is held to
// (tests/javascript.rs). `main` runs its conversions in the `parsers` and `json-tools` wasm
// packages (src/wasm/parsers.ts, src/wasm/json-tools.ts), so this loads those two packages
// as `wasm-pack build wasm/crates/<name> --target nodejs` makes them, and asks them what
// `JsonToXmlConverter.tsx` asks (`compute`, and the codec shell's narration of a failure).
// Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/parsers --target nodejs --out-dir /tmp/pkg-parsers
//   wasm-pack build wasm/crates/json-tools --target nodejs --out-dir /tmp/pkg-json
//   node crates/tools/json-to-xml-converter/tests/javascript/corpus.mjs /tmp/pkg-parsers /tmp/pkg-json \
//     > crates/tools/json-to-xml-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const parsers = require(resolve(process.argv[2], 'parsers.js'))
const json = require(resolve(process.argv[3], 'json_tools.js'))

// `JsonToXmlConverter.tsx`'s `compute`, as `CodecShell`'s `wrappedCompute` wraps it: a failure
// whose source has a parse error is `Invalid <FORMAT>: <reason>`, any other failure is as thrown.
const answer = (mode, source) => {
  // `isEmpty`: a blank source is not converted.
  if (source.trim().length === 0) return { blank: true }
  try {
    return { ok: true, text: mode === 'json-to-xml' ? parsers.json_to_xml(source) : parsers.xml_to_json(source) }
  } catch (error) {
    const reason = mode === 'json-to-xml' ? json.get_json_parse_error(source) : parsers.get_xml_parse_error(source)
    const label = mode === 'json-to-xml' ? 'JSON' : 'XML'
    return { ok: false, text: reason != null ? `Invalid ${label}: ${reason}` : String(error?.message ?? error) }
  }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261208
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// ---- XML → JSON

const NAMES = ['a', 'b', 'root', 'item', 'name', 'age', 'x', 'Y', 'a-b', 'a_b', 'a.b', 'ns:tag', 'xml:lang', '_a', '1a', '-a', '.a', ':a', 'a1', 'é', '日本', 'a b']
const ATTR_VALUES = ['1', '"x"', "'y'", 'true', 'false', '1.5', '-0', '1e3', '0x1F', '', ' ', 'a b', 'a&amp;b', 'a&lt;b', '&quot;', '&#65;', '&#x41;', 'a"b', "a'b", 'null', '007', '+1', '1_000', '9007199254740993', '18446744073709551615', '1e999', 'NaN', 'Infinity', '日本語', '🎉']
const TEXTS = [
  'text', 'John', '30', '1.5', 'true', 'false', 'null', ' padded ', 'a b', 'a\nb', 'a\r\nb', 'a\tb', '&amp;', '&lt;', '&gt;', '&quot;', '&apos;', '&amp;amp;', '&amp;lt;', '&lt;&gt;', '&#65;', '&#x41;', '&#38;', '&nbsp;', '&unknown;', '&', 'a & b', '> ok', "it's", 'say "hi"',
  '日本語', '🎉', 'é', '1e3', '-0', '007', '0x1F', '+1', '1_000', '9007199254740993', '18446744073709551615', '1e999', 'NaN', 'Infinity', '.5', '5.',
]

const attrs = () =>
  Array.from({ length: next(3) }, () => {
    const quote = pick(['"', "'"])
    const value = pick(ATTR_VALUES).replace(new RegExp(quote, 'g'), '')
    return ` ${pick(NAMES.slice(0, 14))}${pick(['=', ' = ', '= ', ' ='])}${quote}${value}${quote}`
  }).join('')
const comment = () => pick(['', '', '', '<!-- c -->', '<!---->', '<!-- a -- b -->', '\n  <!-- multi\nline -->\n'])
const element = (depth) => {
  const name = pick(NAMES.slice(0, 14))
  const open = `<${name}${attrs()}`
  if (depth <= 0 || next(4) === 0) {
    if (next(4) === 0) return `${open}${pick(['/>', ' />'])}`
    return `${open}>${pick(TEXTS)}</${name}>`
  }
  let body = ''
  for (let i = 0, count = next(5); i < count; i += 1) {
    body += pick(['', '', '\n  ', ' ']) + comment()
    switch (next(5)) {
      case 0: body += pick(TEXTS); break
      case 1: body += `<![CDATA[${pick(['x', '<b>&amp;</b>', ' ', '', ']]', 'a]b', '\n'])}]]>`; break
      default: body += element(depth - 1)
    }
  }
  return `${open}>${body}${pick(['', '\n'])}</${name}${pick(['', ' '])}>`
}
const xmlDocument = () => `${pick(['', '', '<?xml version="1.0"?>', '<?xml version="1.0" encoding="UTF-8"?>\n', '<?pi?>', '\n  '])}${comment()}${element(1 + next(3))}${pick(['', '', '\n', comment()])}`

const XML_CASES = [
  '<root><name>John</name><age>30</age></root>', '<root>\n  <name>John</name>\n  <age>30</age>\n</root>', '<item id="1">test</item>', "<item id='1'>test</item>", '<item id="1" name="x" on="true">test</item>', '<item id="1"/>', '<item id="1" />', '<a/>', '<a />', '<a></a>', '<a> </a>', '<a>\n</a>', '<a>x</a>',
  '<a><b/></a>', '<a><b>1</b><b>2</b></a>', '<a><b>1</b><c>x</c><b>2</b></a>', '<a><b>1</b><c/><b>2</b><b>3</b></a>', '<a><b>1</b><b>2</b><b>3</b><c>x</c></a>', '<a><b>1</b><c>2</c><d>3</d><b>4</b><c>5</c></a>', '<a><b/><b/></a>', '<a><b><c>1</c></b><b><c>2</c></b></a>', '<a><b id="1"/><b id="2"/></a>',
  '<a><b>1</b></a>', '<list><item>1</item></list>', '<list><item>1</item><item>2</item></list>', '<list><item a="1">x</item><item a="2">y</item></list>',
  '<a>text<b>1</b>more</a>', '<a>text<b/></a>', '<a>text<b>1</b></a>', '<a><b>1</b>text</a>', '<a>one<b>1</b>two<c>2</c>three</a>', '<a x="1">text</a>', '<a x="1">text<b>1</b></a>', '<a> text <b>1</b> more </a>', '<a>  </a>', '<a>\n  text\n  </a>', '<a>a\nb</a>',
  '<a>&amp;</a>', '<a>&lt;b&gt;</a>', '<a>&quot;x&quot;&apos;y&apos;</a>', '<a>&amp;amp;</a>', '<a>&amp;lt;</a>', '<a>&lt;&amp;&gt;</a>', '<a>&#65;</a>', '<a>&#x41;</a>', '<a>&#128512;</a>', '<a>&nbsp;</a>', '<a>&unknown;</a>', '<a>&</a>', '<a>a & b</a>', '<a>&amp</a>', '<a>&;</a>', '<a>&#;</a>', '<a>&#xZZ;</a>',
  '<a x="&amp;">t</a>', '<a x="&lt;">t</a>', '<a x="&quot;">t</a>', '<a x="&#65;">t</a>', '<a x="a&amp;b"/>', '<a x="1&amp;2"/>',
  '<a><![CDATA[<b>text</b>]]></a>', '<a><![CDATA[x]]></a>', '<a><![CDATA[]]></a>', '<a><![CDATA[&amp;]]></a>', '<a>pre<![CDATA[mid]]>post</a>', '<a><![CDATA[a]]><![CDATA[b]]></a>', '<a><![CDATA[1]]></a>', '<a><![CDATA[ ]]></a>', '<a><![CDATA[a]]]]><![CDATA[>b]]></a>', '<a><![CDATA[unterminated</a>', '<a><![CDATA[x]]><b/></a>', '<a><![CDATA[x]]>text</a>', '<a><![CDATA[x</a>]]></a>', '<a><![CDATA[x]]]></a>',
  '<a><!-- c --></a>', '<a><!-- c -->x</a>', '<a>x<!-- c --></a>', '<a>x<!-- c -->y</a>', '<a><!-- c --><b/></a>', '<a><b/><!-- c --></a>', '<!-- c --><a/>', '<a/><!-- c -->', '<!-- a --><!-- b --><a/>', '<!-- unterminated <a/>', '<a><!-- unterminated </a>', '<a><!----></a>', '<a><!-- -- --></a>', '<a><!-- > --></a>',
  '<?xml version="1.0"?><a/>', '<?xml version="1.0" encoding="UTF-8"?><a/>', '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<a/>', '<?xml version="1.0"?>\n<!-- c -->\n<a/>', '<?xml version="1.0"?><?pi data?><a/>', '<?xml', '<?xml version="1.0"', '<?pi?><a/>', '<a><?pi?></a>', '<a><?pi data?>x</a>', '<a>x<?pi?>y</a>', '<?xml-stylesheet href="a.css"?><a/>', '<?xml ?>', '<??><a/>',
  '<ns:root xmlns:ns="http://example.com"><ns:item>1</ns:item></ns:root>', '<root xmlns="http://example.com"><item>1</item></root>', '<a xmlns:x="u" x:b="1"/>', '<a xml:lang="en">t</a>', '<a:b:c/>', '<:a/>', '<a:/>', '<a xmlns:a="u"><a:b/><a:b/></a>', '<x:a xmlns:x="1"><y:a xmlns:y="2"/></x:a>',
  '<!DOCTYPE a><a/>', '<!DOCTYPE a [<!ENTITY x "y">]><a>&x;</a>', '<?xml version="1.0"?><!DOCTYPE a SYSTEM "a.dtd"><a/>', '<!DOCTYPE html><html/>', '<a>&x;</a>', '<!ENTITY x "y"><a/>', '<!DOCTYPE a [<!ENTITY x SYSTEM "file:///etc/passwd">]><a>&x;</a>', '<!DOCTYPE a [<!ENTITY x SYSTEM "http://example.com/x">]><a>&x;</a>', '<!DOCTYPE a [<!ENTITY % x SYSTEM "http://example.com/x.dtd"> %x;]><a/>',
  // Entity-expansion bombs: the entities are never defined or expanded, so these stay tiny.
  '<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;"><!ENTITY lol3 "&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;"><!ENTITY lol4 "&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;&lol3;">]><lolz>&lol4;</lolz>',
  '<!DOCTYPE a [<!ENTITY a "x"><!ENTITY b "&a;&a;"><!ENTITY c "&b;&b;">]><r>&c;</r>', '<r>&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;</r>', `<r>${'&amp;'.repeat(5000)}</r>`, `<r>${'&amp;lt;'.repeat(2000)}</r>`, `<r a="${'&amp;'.repeat(2000)}"/>`,
  '<a b=1/>', '<a b/>', '<a b=/>', '<a b="1/>', '<a b=\'1"/>', '<a b="1" b="2"/>', '<a b="1"c="2"/>', '<a b = "1" c = \'2\' />', '<a\tb="1"/>', '<a\nb="1"\nc="2"/>', '<a b="<"/>', '<a b=">"/>', '<a b="a\nb"/>', '<a @b="1"/>', '<a b="1"  >x</a>', '<a b="1"\n>x</a>',
  '<a>', '<a><b>', '<a></b>', '<a><b></a></b>', '<a></a><b></b>', '<a/><b/>', '<a/>text', '<a/> <b/>', 'text', 'text<a/>', '<a>text', '<a', '<', '<>', '</a>', '<a></a', '<a></ a>', '<a></a >', '<a>< /a>', '< a/>', '<a/ >', '<a / >', '<a></a b="1">', '<a><b/></a><c/>', '<a><</a>', '<a>1 < 2</a>', '<a><b></a>', '<a></>',
  '<1/>', '<-a/>', '<.a/>', '<a$/>', '<a b$="1"/>', '<é/>', '<日本>x</日本>', '<a>日本語</a>', '<a>🎉</a>', '<a x="日本語"/>', '<a>é</a>', '<a>\u0000</a>', '<a>\u0001</a>', '<a>\u00a0</a>', '<a>\u2028</a>', '<a>\ufeff</a>', '\ufeff<a/>', '\ufeff<?xml version="1.0"?><a/>', '<a>\r\n</a>', '<a>\r</a>', '<a>x\ry</a>',
  '<a>1</a>', '<a>-1</a>', '<a>+1</a>', '<a>1.0</a>', '<a>1.50</a>', '<a>1e3</a>', '<a>1E3</a>', '<a>1e+3</a>', '<a>-0</a>', '<a>0</a>', '<a>007</a>', '<a>0x1F</a>', '<a>.5</a>', '<a>5.</a>', '<a>1_000</a>', '<a>1,000</a>', '<a>9007199254740991</a>', '<a>9007199254740993</a>', '<a>18446744073709551615</a>', '<a>18446744073709551616</a>', '<a>-9223372036854775809</a>', '<a>123456789012345678901234567890</a>', '<a>0.1234567890123456789</a>', '<a>1e999</a>', '<a>-1e999</a>', '<a>5e-324</a>', '<a>1.7976931348623157e308</a>', '<a>NaN</a>', '<a>Infinity</a>', '<a>-Infinity</a>', '<a>inf</a>', '<a>nan</a>',
  '<a>true</a>', '<a>false</a>', '<a>True</a>', '<a>TRUE</a>', '<a>yes</a>', '<a>null</a>', '<a> true </a>', '<a> 1 </a>', '<a>1 2</a>', '<a>1\n</a>', '<a>\n1\n</a>', '<a>"x"</a>', '<a>{"a":1}</a>', '<a>[1]</a>',
  '<a __proto__="1"/>', '<__proto__>x</__proto__>', '<a><__proto__>x</__proto__></a>', '<a><constructor>x</constructor></a>', '<a><#text>x</#text></a>', '<a><b>1</b><b x="1">2</b></a>', '<a><b>1</b><b><c/></b></a>', '<a text="1">t</a>', '<a><text>1</text>t</a>',
  '', '   ', '\n', '\t', '\r\n\r\n',
]
for (let i = 0; i < 700; i += 1) XML_CASES.push(xmlDocument())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 160; i += 1) {
  const text = xmlDocument()
  XML_CASES.push(text.slice(0, next(text.length + 1)), text.replace(pick(['<', '>', '/', '"', "'", '=', '&', ';', '!', '-', '?', ' ', '[', ']']), pick(['', '<', '>', '/', '"', "'", '=', '&', ' ', '!'])))
}

// ---- JSON → XML

// Every kind of text a value or key can hold, to see what is escaped and what is not.
const STRINGS = [
  '', 'a', 'John', 'hello world', 'hello\nworld', 'a\r\nb', 'tab\there', 'a & b', '&amp;', '<b>', '</a>', '<![CDATA[x]]>', '<!-- c -->', '"', "'", 'say "hi"', "it's", '>', '&lt;', ' padded ', ' ',
  '日本語', '🎉', '🚀👨‍👩‍👧', 'é', '\u0000', '\u0001', '\u001f', '\u007f', '\ufeff', '\u2028', '\u0085',
  'true', 'false', 'null', '1', '-1', '1.5', '1e3', '1_000', '0x1F',
]
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.0', '1.5', '-1.5', '0.1', '0.10', '1.50', '100', '1e2', '1E2', '1e+2', '1e-2', '1.5e3', '1e21', '1e20', '1e-6', '1e-7', '123456789', '12345678901234567890', '9007199254740991',
  '9007199254740992', '9007199254740993', '18446744073709551615', '18446744073709551616', '-9223372036854775808', '-9223372036854775809', '123456789012345678901234567890', '0.1234567890123456789', '1.7976931348623157e308', '5e-324',
  '0.30000000000000004', '100000000000000000000', '0e0', '-0.0', '0.0', '1e999', '-1e999', '1e309',
]
const KEYS = [
  'a', 'b', 'name', 'age', 'root', 'item', 'items', 'z', 'id', '1', '0', '01', '-1', 'a-b', 'a_b', 'a.b', 'A', 'é', '😀', '日本', '', ' ', 'a b', 'a"b', "a'b", 'a=b', 'a<b', 'a>b', 'a&b', 'a/b', 'a\nb', 'a\tb', '[a]', '-a', '.a', '_', '__proto__', 'xml', 'xml:lang', 'ns:tag', ':a', 'a:',
  '@_id', '@_', '@_a b', '@_a"b', '@_é', '@id', '@', '#text', '#text2', '#', '#cdata', '#comment', '@_xmlns:a', '@_a@_b', '@_@_a',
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
  `{${Array.from({ length: next(5) }, () => `${JSON.stringify(pick(KEYS))}${pick([':', ': '])}${value(depth)}`).join(pick([',', ', ']))}}`
const rootObject = (depth) =>
  `{${Array.from({ length: 1 + next(3) }, () => `${JSON.stringify(pick(KEYS))}:${value(depth)}`).join(',')}}`
const document = () => (next(12) === 0 ? value(3) : rootObject(1 + next(3)))

const JSON_CASES = [
  '{"root":{"name":"John","age":30}}', '{\n  "root": {\n    "name": "John",\n    "age": 30\n  }\n}', '{"root":{"@_id":1,"#text":"test"}}', '{"item":{"@_id":1}}', '{"a":1}', '{"a":"x"}', '{"a":null}', '{"a":true}', '{"a":false}', '{"a":[]}', '{"a":{}}', '{"a":[{}]}', '{"a":[[]]}', '{"a":[[1,2],[3]]}',
  '{"a":[1,2,3]}', '{"a":["x","y"]}', '{"a":[1,"x",null,true,{"b":2}]}', '{"a":[{"b":1},{"b":2}]}', '{"a":[{"b":1},{"c":2}]}', '{"a":[{"b":[{"c":1}]}]}', '{"a":{"b":{"c":{"d":1}}}}', '{"a":{"b":[1,2]}}', '{"a":{"b":[]}}', '{"a":{"b":{}}}', '{"a":{"b":null}}',
  '{"a":1,"b":2}', '{"b":1,"a":2}', '{"a":1,"a":2}', '{"a":1}{"b":2}', '{"a":{"@_x":1}}', '{"a":{"@_x":1,"b":2}}', '{"a":{"@_x":"1","#text":"t"}}', '{"a":{"#text":"t"}}', '{"a":{"#text":"t","b":1}}', '{"a":{"b":1,"#text":"t"}}', '{"a":{"#text":1}}', '{"a":{"#text":null}}', '{"a":{"#text":""}}', '{"a":{"#text":[1,2]}}', '{"a":{"#text":{"b":1}}}', '{"a":{"#text":"<b>&</b>"}}', '{"a":{"#text":"t","#text":"u"}}',
  '{"a":{"@_x":null}}', '{"a":{"@_x":true}}', '{"a":{"@_x":[1,2]}}', '{"a":{"@_x":{"y":1}}}', '{"a":{"@_x":"a\\"b"}}', '{"a":{"@_x":"a<b&c>d\'e"}}', '{"a":{"@_x":"\\n"}}', '{"a":{"@_":1}}', '{"a":{"@_x y":1}}', '{"a":{"@_x":1,"@_x":2}}', '{"a":{"@_x":1,"@_y":2}}', '{"a":{"@x":1}}',
  '{"a":"&"}', '{"a":"<"}', '{"a":">"}', '{"a":"\\""}', '{"a":"\'"}', '{"a":"a & b < c > d \\" e \' f"}', '{"a":"&amp;"}', '{"a":"line1\\nline2"}', '{"a":"line1\\r\\nline2"}', '{"a":"\\t"}', '{"a":"\\u0000"}', '{"a":"\\u0001"}', '{"a":"\\ud83d\\ude00"}', '{"a":"\\ud800"}', '{"a":"é\\u0301"}', '{"a":" "}', '{"a":"  x  "}', '{"a":""}',
  '{"a":1e2}', '{"a":-0}', '{"a":0.1}', '{"a":1.50}', '{"a":1E+2}', '{"a":18446744073709551615}', '{"a":18446744073709551616}', '{"a":123456789012345678901234567890}', '{"a":0.1234567890123456789}', '{"a":1e999}', '{"a":1e21}', '{"a":1e-7}', '{"a":-0.0}', '{"a":1.7976931348623157e308}',
  '{"a b":1}', '{"a.b":1}', '{"a-b":1}', '{"a_b":1}', '{"1":1}', '{"-a":1}', '{".a":1}', '{"":1}', '{" ":1}', '{"a=b":1}', '{"a<b":1}', '{"a>b":1}', '{"a&b":1}', '{"a\\"b":1}', '{"a/b":1}', '{"a\\nb":1}', '{"é":1}', '{"😀":1}', '{"日本":1}', '{"ns:tag":1}', '{"xml:lang":1}', '{"a:":1}', '{":a":1}', '{"<a>":1}', '{"a></a><b":1}', '{"a\\u0000":1}', '{"__proto__":1}', '{"__proto__":{"a":1}}', '{"constructor":1}', '{"#cdata":1}', '{"#comment":1}', '{"#":1}', '{"@":1}',
  '{"":{"":[]}}', '{"":[{"":1}]}', '{"a b":{"c d":[{"e f":1}]}}', '{"a":{"b c":1}}', '{"a":{"":1}}', '{"a":{"é":1}}', '{"a":{"1":1}}',
  '{"a":[1,2],"b":[3]}', '{"a":[{"@_x":1},{"@_x":2}]}', '{"a":[{"@_x":1,"#text":"t"}]}', '{"a":[{"#text":"t"}]}', '{"a":[null,null]}', '{"a":[true,false]}', '{"a":[[],[]]}', '{"a":[{},{}]}', '{"a":[[{"b":1}]]}', '{"a":[[[1]]]}', '{"a":[1,[2,[3,[4]]]]}',
  '[1,2,3]', '[]', '{}', '[{}]', '[{"a":1}]', '[[1]]', '"hello"', '42', 'true', 'null', '1.5', '"<a/>"', '[{"a":1},{"a":2}]', '{"a":1} x', '{"a":1}}',
  '[', ']', '{', '{"a":1', '{a:1}', "{'a':1}", '{"a":1,}', '[1,2,3,]', '{invalid}', '{bad', '﻿{"a":1}', '﻿', ' {"a":1} ', '\n{"a":1}\n', '{"a":01}', '{"a":.5}', '{"a":+1}', '{"a":NaN}', '{"a":Infinity}', '{"a":"\\x"}', '{"a":"tab\there"}', '{"a":1e}', '{"a" 1}',
  '', '   ', '\n\t', 'undefined', 'nul', '"unterminated', '{"a":"unterminated', '[{"a":1},]', '{"a":[1,2}', '{"a":{"b":1]}',
]
for (let i = 0; i < 560; i += 1) JSON_CASES.push(document())
// Cut a valid document short or break it, to give the parser what it reports.
for (let i = 0; i < 80; i += 1) {
  const text = document()
  JSON_CASES.push(text.slice(0, next(text.length)), text.replace(pick([',', ':', '"', '{', '}', '[', ']']), pick(['', ',', ';', "'"])))
}

// ---- depth and size: what a hostile document costs

// The depth where a document is refused, on each side of the limit (127 and 129 levels), and far past it.
for (const levels of [1, 64, 100, 126, 127, 128, 129, 130, 1000]) {
  XML_CASES.push(`${'<a>'.repeat(levels)}x${'</a>'.repeat(levels)}`, `${'<a>'.repeat(levels)}`, `${'<a b="1">'.repeat(levels)}${'</a>'.repeat(levels)}`, `${'<a><!-- c -->'.repeat(levels)}${'</a>'.repeat(levels)}`)
  JSON_CASES.push(`${'['.repeat(levels)}1${']'.repeat(levels)}`, `${'{"a":'.repeat(levels)}1${'}'.repeat(levels)}`, `{"a":${'['.repeat(levels)}1${']'.repeat(levels)}}`, `${'{"a":'.repeat(levels)}`, `{"a":${'[{"@_x":'.repeat(levels)}1${'}]'.repeat(levels)}}`)
}
// Far past it, where an unbounded reader would run out of stack: only the cheapest shapes.
XML_CASES.push('<a>'.repeat(10000), '<a>'.repeat(10000) + 'x' + '</a>'.repeat(10000))
JSON_CASES.push('['.repeat(10000), '['.repeat(100000), '{"a":'.repeat(10000))
// A very wide document, and a very long run of siblings of one name, which a quadratic reader would feel.
XML_CASES.push(
  `<r>${Array.from({ length: 2000 }, (_, i) => `<k${i}>${i}</k${i}>`).join('')}</r>`,
  `<r>${'<k>1</k>'.repeat(5000)}</r>`,
  `<r>${'<k/>'.repeat(5000)}</r>`,
  `<r ${Array.from({ length: 2000 }, (_, i) => `a${i}="${i}"`).join(' ')}/>`,
  `<r>${'text '.repeat(5000)}</r>`,
  `<r>${'&amp;'.repeat(5000)}</r>`,
  `<r>${'<![CDATA[x]]>'.repeat(5000)}</r>`,
  `<r>${'<!-- c -->'.repeat(5000)}</r>`,
  `<r>${'<k>1</k><j>2</j>'.repeat(2500)}</r>`,
  `<r>${'<a>'.repeat(20)}${'<k>1</k>'.repeat(2000)}${'</a>'.repeat(20)}</r>`,
)
JSON_CASES.push(
  `{"r":{"k":[${Array(5000).fill('1').join(',')}]}}`,
  `{"r":{${Array.from({ length: 2000 }, (_, i) => `"k${i}":${i}`).join(',')}}}`,
  `{"r":{${Array.from({ length: 2000 }, (_, i) => `"@_a${i}":${i}`).join(',')}}}`,
  `{"r":"${'&'.repeat(5000)}"}`,
  `{"r":[${Array(1000).fill('{"k":[1,2]}').join(',')}]}`,
  `{${Array.from({ length: 2000 }, (_, i) => `"k${i}":{"a":${i}}`).join(',')}}`,
)

// A cut can leave half of a surrogate pair, which no Rust string holds and which wasm-bindgen
// passes on as U+FFFD, so the corpus holds the text as that.
const entry = (mode, raw) => {
  const input = raw.toWellFormed()
  return { mode, input, ...answer(mode, input) }
}
const cases = []
for (const raw of XML_CASES) cases.push(entry('xml-to-json', raw))
for (const raw of JSON_CASES) cases.push(entry('json-to-xml', raw))

// One case a line, so a change to the corpus reads as a diff.
console.log(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`)
