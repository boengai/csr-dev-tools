// The answers of `main`'s JavaScript Minifier that tool-javascript-minifier is held to
// (src/tests/javascript.rs). `main` runs no JavaScript of its own here: `JavaScriptMinifier.tsx`
// calls `formatJs(source, indent)` or `minifyJs(source)` (src/wasm/formatter.ts), which return ''
// for a source that is blank to JavaScript's `trim` and otherwise ask the `formatter` wasm
// package (`format_js(source, n, useTabs)` with `1, true` for a tab, `minify_js(source)`), and
// then shows `{originalSize} B → {resultSize} B ({savings}% savings)` from `new Blob([text]).size`
// and `((1 - resultSize / originalSize) * 100).toFixed(1)`. So this loads that package as
// `wasm-pack build wasm/crates/formatter --target nodejs` makes it from `main`, and asks it what
// the wrapper asks, for every source under each of the four settings the Tool has: Beautify with
// 2 spaces, 4 spaces and a tab, and Minify, with the note each makes. Regenerate the corpus with
// Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/formatter --target nodejs --out-dir /tmp/pkg-formatter
//   node crates/tools/javascript-minifier/tests/javascript/corpus.mjs /tmp/pkg-formatter \
//     > crates/tools/javascript-minifier/tests/javascript/corpus.json
// `huge` holds the sources too long to keep: each is `unit` written `times` over, with the
// length and the FNV-1a hash (64 bits, of the UTF-8 bytes) of what `main` answered. None nests
// deeper than 64 levels: `main` indents without a limit (#654).
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'formatter.js'))

const isEmpty = (input) => input.trim().length === 0
const noteOf = (source, result) => {
  if (!result) return ''
  const originalSize = new Blob([source]).size
  const resultSize = new Blob([result]).size
  const savings = originalSize > 0 ? ((1 - resultSize / originalSize) * 100).toFixed(1) : '0'
  return `${originalSize} B → ${resultSize} B (${savings}% savings)`
}
const run = (source, call) => {
  const result = isEmpty(source) ? '' : call(source)
  return [result, noteOf(source, result)]
}
const answer = (source) => {
  const [minify, minifyNote] = run(source, (s) => wasm.minify_js(s))
  const [beautify2, beautify2Note] = run(source, (s) => wasm.format_js(s, 2, false))
  const [beautify4, beautify4Note] = run(source, (s) => wasm.format_js(s, 4, false))
  const [beautifyTab, beautifyTabNote] = run(source, (s) => wasm.format_js(s, 1, true))
  return { source, minify, minifyNote, beautify2, beautify2Note, beautify4, beautify4Note, beautifyTab, beautifyTabNote }
}

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(117)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

// The cases of `src/wasm/formatter.spec.ts` and of the journeys (`e2e/code-tools-extended.spec.ts`).
const SPEC = [
  'function foo(){return 1}',
  'x=1// c\ny=2',
  'var a = 1; // comment\nvar b = 2;',
  '/* block */var a = 1;',
  '',
  'var url = "http://example.com";',
  "var s = '/* not a comment */';",
  'var a = 1;\nvar b = 2;',
  'x = "a    b"',
  'u = `${ /* } */ `a  b` }`; v()',
  'u = `http://host`; v()',
  'function hello(){return"world"}',
  'function hello(  ) {  return   "world" ;  }',
  'function hello() { return \'world\'; }',
  'const add = (a, b) => a + b;\nconsole.log(add(1, 2));',
]

// Whitespace, comments and line breaks.
const BLANKS = [
  ' ', '\n\t ', ' ', ' ', ' ', '﻿', '\u0085', '\f', '\v', 'a  b', 'a\f\fb', 'a b', 'a b',
  'a ', ' a', 'a  \t\r\n  b', '  a\r\n\r\n  b  ', 'a\t\tb', 'a\r\nb', 'a\rb',
  'a/*/ x */b/**/c', 'return/**/x', 'a // c\nb', 'a // c b', 'a //', 'a /* never closed', 'a/*x*', 'a / b * c /',
  '//c \nb', '//c\t\nb', 'x=1// c\r\ny=2', 'a=1 // last', '/* {;  ', '/*/ {x */{', '// {;  }', 'a /*{;  }*/ b', '/**/', '/*', '//', '/', '*/',
  '/* a */\n/* b */\nvar x = 1;\n// end',
  'return\nx', 'return x', 'if (a)\n  b\nelse\n  c',
]

// Braces, semicolons and blocks.
const BRACES = [
  'a{b{c;d}e}f', 'a{b}', 'a{b{c}d}', '{a;}', 'a{b; }', 'a;', '}}x{y', 'if (a) {b}', 'a{ \t\r\n b; \t\r\n c} \t\r\n d',
  'function f(){// c\nreturn 1}', 'for(var i=0;i<10;i++){console.log(i)}', 'for (;;) {}', 'if(a){b}else{c}', 'try{a()}catch(e){b(e)}finally{c()}',
  'class A{constructor(){this.x=1}get y(){return 2}static z(){}}', 'switch(a){case 1:b();break;default:c()}',
  'const o={a:1,b:{c:[1,2,{d:3}]}};', 'const f=async()=>{await g();return h}', 'label:{break label}',
  'a;;b;;;c', ';', ';;', '{}', '{{}}', '{', '}', '}{',
  'x = {};', 'x = {a: 1};  y = {b: 2};', 'do{a()}while(b);c()', 'while(1){if(a)continue;else break}',
  'export default function(){return 1}', 'import {a,b} from "x";export {a,b}', 'import("x").then(m=>m.default)',
]

// Strings, templates, regular expressions.
const STRINGS = [
  "'{;}  //' \"/* }  \\\" \" `a\n{`", "'a\\'{';x", "x'{a;b", "'a\\", "'a'{", '"unclosed', "'unclosed", '`unclosed', "'a\n//b'", '"//ab\\',
  "'a'//b", "'a   b'", '`//x`\ny', '`a/*b*/`', 'u = `a\n  b  ${x  +  1}`;  v()', 'u = `a ${ `}` /* x */ } b`; // gone\nv()', 'x = `abc  d',
  'u = `${ a // }\n `c  d` }`; v()', "'a\\'//x' \"\\\"/*y*/\"", '"\\\\"; // c', "'\\\\'//c", '"a\\\nb"',
  'x=`a ${ `}` + "`" }  b`;y=2', '``', '`${}`', '`a}  ;`', '`a$  b;`', '`$`', '`${a}  b;`', '`a${  b  }c${  d  }e;`',
  '`a\\`  b;`', '`a\\\\`', '`a\\$  {;`', '`a\\', '`${ {a:{b:1}}.a  }  ;`', '`${ {  } }  ;`', '`${ {a:1} + `x  ;` }  ;`',
  '`${ `${ `x  ;` }  ;` }  ;`', '`${ a  ;y', '`${`', '`${ "}`" + \'}`\' }  ;`', '`${ a /* } */ }  ;`', '`${ a // }\n }  ;`',
  'x = /ab+c/gi.test(s) // re', 'x = a / b / c', 'x = /[/]/; y = 1', 'x = /"/; y = "/"', 'x = a++ / 2 // c',
  'const s = "a" + \'b\' + `c` + "d\\"e"', 'const re = /\\/\\*/;/* c */', 'x = "😀  é"', "x = ' '", 'x = ` `',
  'é{ü:ß}😀{a:b}', 'var 😀 = 1;  var é = 2', 'a\tb\nc\r\nd{e\tf;g}',
]

// What a script looks like: statements drawn from the Tool's use.
const STATEMENTS = [
  'var a = 1;', 'let b   =   2', 'const c = "x";', 'function f(a,b){return a+b}', 'f(1,2);', 'if (a) b(); else c();',
  'for (const x of xs) { g(x) }', '// a comment', '/* a block\n comment */', 'x = `t ${y} u`;', 'a.b.c = d[e];', 'return;', 'throw new Error("x")',
  'const {a, b} = o;', 'const [c, d] = xs;', '(function(){ run() })();', 'document.querySelectorAll("a").forEach(el => el.remove())',
  'fetch(url).then(r => r.json()).then(d => { console.log(d) })', 'new Promise((res, rej) => setTimeout(res, 100))',
  'x = a ? b : c;', 'x = a ?? b', 'x = a?.b?.[c]', 'async function* g(){ yield* h() }', 'if (a) {\n  b();\n}\n',
]
const scripts = Array.from({ length: 500 }, () =>
  Array.from({ length: 1 + below(6) }, () => pick(STATEMENTS)).join(pick(['', ' ', '\n', '\n\n', ';', '; ', '\r\n'])),
)

// Token soup: whatever order the characters JavaScript cares about come in.
const TOKENS = [
  'a', 'b', 'x', 'if', 'return', 'function', ' ', '  ', '\n', '\r\n', '\t', '{', '}', ';', ':', '(', ')', '[', ']', ',', '.',
  '"', "'", '`', '${', '\\', '/', '*', '/*', '*/', '//', '=', '=>', '+', '-', '<', '>', '!', '?', '&', '|', 'é', ' ', ' ', '😀',
  '"s"', "'s'", '`t`', '`${a}`', '1', '0.5', '/re/g', '$', '#', '@', '~', '^', '%',
]
const soup = Array.from({ length: 1200 }, () => Array.from({ length: 1 + below(16) }, () => pick(TOKENS)).join(''))

// Nested as deep as the formatter indents (a line goes in at most 64 levels), and past it in
// the Tool's own tests, since `main` indents without a limit.
const deep = [1, 2, 3, 8, 20, 62, 63].flatMap((depth) => [
  'a{'.repeat(depth) + 'b;c' + '}'.repeat(depth),
  'function f(){'.repeat(depth) + 'return 1' + '}'.repeat(depth),
  '{'.repeat(depth),
  '}'.repeat(depth),
  '`${'.repeat(depth) + 'x' + '}`'.repeat(depth),
])

const sources = [...SPEC, ...BLANKS, ...BRACES, ...STRINGS, ...STATEMENTS, ...scripts, ...soup, ...deep]
const cases = [...new Set(sources)].map(answer)

// Sources too long to keep: written out by the test from `unit` and `times`.
const fnv1a = (text) => {
  let hash = 0xcbf29ce484222325n
  for (const byte of new TextEncoder().encode(text)) {
    hash ^= BigInt(byte)
    hash = (hash * 0x100000001b3n) & 0xffffffffffffffffn
  }
  return hash.toString(16).padStart(16, '0')
}
const HUGE = [
  ['a{b;c}', 20000],
  ['// c\nfunction f ( a , b ) { return a + b }\n', 3000],
  ['x = "{;}";\n', 8000],
  ['`${', 20000],
  ['/*', 40000],
  ['"', 40000],
  ["'a\\", 20000],
  ['a //', 40000],
  ['x = `a ${ b } c`; ', 5000],
  [';  ', 40000],
]
const huge = HUGE.map(([unit, times]) => {
  const source = unit.repeat(times)
  const out = (text) => ({ length: text.length, hash: fnv1a(text) })
  return {
    unit,
    times,
    minify: out(wasm.minify_js(source)),
    beautify2: out(wasm.format_js(source, 2, false)),
    beautify4: out(wasm.format_js(source, 4, false)),
    beautifyTab: out(wasm.format_js(source, 1, true)),
  }
})

process.stdout.write(`${JSON.stringify({ cases, huge })}\n`)
