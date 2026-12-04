// The answers of `main`'s CSS Formatter that tool-css-formatter is held to
// (src/tests/javascript.rs). `main` runs no CSS of its own here: `CssFormatter.tsx` calls
// `formatCss(source, indent)` or `minifyCss(source)` (src/wasm/formatter.ts), which return ''
// for a source that is blank to JavaScript's `trim` and otherwise ask the `formatter` wasm
// package (`format_css(source, n, useTabs)` with `1, true` for a tab, `minify_css(source)`).
// So this loads that package as `wasm-pack build wasm/crates/formatter --target nodejs` makes
// it from `main`, and asks it what the wrapper asks, for every source under each of the four
// settings the Tool has: Beautify with 2 spaces, 4 spaces and a tab, and Minify. Regenerate the
// corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/formatter --target nodejs --out-dir /tmp/pkg-formatter
//   node crates/tools/css-formatter/tests/javascript/corpus.mjs /tmp/pkg-formatter \
//     > crates/tools/css-formatter/tests/javascript/corpus.json
// `huge` holds the sources too long to keep: each is `unit` written `times` over, with the
// length and the FNV-1a hash (64 bits, of the UTF-8 bytes) of what `main` answered. None nests
// deeper than 64 levels: `main` indents without a limit, and answers a run of 40,000 `a{` with
// `RuntimeError: unreachable` (#654).
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'formatter.js'))

const isEmpty = (input) => input.trim().length === 0
const answer = (source) => ({
  source,
  beautify2: isEmpty(source) ? '' : wasm.format_css(source, 2, false),
  beautify4: isEmpty(source) ? '' : wasm.format_css(source, 4, false),
  beautifyTab: isEmpty(source) ? '' : wasm.format_css(source, 1, true),
  minify: isEmpty(source) ? '' : wasm.minify_css(source),
})

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(115)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

// The cases of `src/wasm/formatter.spec.ts` and of the journeys (`e2e/code-tools-extended.spec.ts`).
const SPEC = [
  'body{color:red;margin:0}',
  'body{color:red}',
  '',
  'a:hover{b:c}',
  'a::before{b:c}',
  'a{background:url(x/*y)}b:hover{c:d}',
  '@supports selector(a:hover){b{c:d}}',
  'body {\n  color: red;\n  margin: 0;\n}',
  '/* comment */body { color: red; }',
  '.foo { content: "hello { world }"; }',
  '.bar { background: url("data:image/svg+xml;base64,abc"); }',
  'a{content:";}"}',
  'a{b:c}',
]

// Nested rules and at-rules.
const NESTED = [
  '@media screen{a{color:red}p{x:y;}}q{}',
  '@media (min-width:100px){a:hover{b:c}}',
  '@media screen and (max-width:600px){.a{color:red}.b{color:blue}}',
  '@media (min-width: 640px) and (max-width: 1023px){.a{b:c}}',
  '@media print{@media (orientation:landscape){a{b:c}}}',
  '@supports (display:grid) and (not (display:inline-grid)){a{display:grid}}',
  '@supports (a:b) and selector(c:focus-within){d{e:f}}',
  '@supports not (display:grid){a{float:left}}',
  '@keyframes spin{from{transform:rotate(0deg)}to{transform:rotate(360deg)}}',
  '@keyframes pulse{0%{opacity:1}50%{opacity:.5}100%{opacity:1}}',
  '@-webkit-keyframes x{0%{a:b}100%{a:c}}',
  '@font-face{font-family:"X";src:url(x.woff2) format("woff2"),url(x.woff) format("woff")}',
  '@import url("a.css");@import "b.css" screen;a{b:c}',
  '@charset "utf-8";a{b:c}',
  '@page :first{margin:1in}',
  '@layer base,components;@layer base{a{b:c}}',
  '@container (min-width:400px){.card{display:grid}}',
  '@namespace svg url(http://www.w3.org/2000/svg);',
  '.a{&:hover{x:y}.b &{z:w}&.c{q:r}}',
  '.a{.b{.c{.d{e:f}}}}',
  'a{b{c:d}e:f;g{h:i}}',
  'html,body{margin:0;padding:0}ul li>a+b~c{d:e}',
  '.a>.b+.c~.d .e{f:g}',
  'a[href^="http"]:not([href*="x.com"])::after{content:" ↗"}',
  'input[type=text]:focus,input[type="email"]:focus-visible{outline:2px solid #00f}',
  'li:nth-child(2n+1):not(:last-child)::before{x:y}',
  ':root{--a:1px;--b:calc(var(--a)*2)}a{margin:var(--b,0)}',
  ':is(h1,h2,h3):where(.a,.b) > p{x:y}',
  'a:has(> img){x:y}',
]

// Comments, strings with braces, escapes.
const COMMENTS_AND_STRINGS = [
  'a{/* c { */color:red}',
  'a{x:y}/* never closed }',
  '/**/a/*b*/c',
  '/* a /*/ b */x',
  '/* a /*/ x',
  'w:calc(1px / 2 * 3)/',
  'a { /* one */ b: c; /* two */ d: e }',
  '/* header */\n/* second */\na{b:c}\n/* footer */',
  'a{content:"x { ; : }  /* y */ \\" z";q:\'\\\'}\'}',
  'a "b  {',
  "'a\\",
  '"a" b',
  'a{content:"\\201C";quotes:"«" "»"}',
  'a{content:\'\'}b{content:""}',
  'a{font-family:"Helvetica Neue",Arial,sans-serif}',
  'a::after{content:"\\f101";font-family:"Icons"}',
  'a{b:c\;d}',
  'a\\:b{c:d}',
  '.\\31 0{a:b}',
  '.a\\.b{c:d}',
]

// `!important`, custom properties, `url()` with odd characters.
const VALUES = [
  'a{color:red!important;margin:0 ! important}',
  'a{color:red !important;b:c}',
  'a{--x: { a: b };--y:[1,2];--z:}',
  'a{--empty:;--s:"a;b"}',
  'a{background:url(data:image/png;base64,AAAA==)}',
  'a{background:URL( data:image/png;base64,AA== )}',
  'a{background:url(http://x/y.png);b:c}',
  'a{background:url(//x/y.png)}',
  'a{background:url(x.png?a=1&b=2#c)}',
  'a{background:url( "x y.png" )}',
  'a{background:url(\'x;y.png\')}',
  'a{background:url(a)url(b)}',
  'a{background:url(a;b)c;d:e}',
  'a{background:url(a\\)b;c)}',
  'a{background:url(',
  'a{background:url(x',
  'a{b:xurl(c;d)e}',
  'a{filter:progid:DX.Foo(x=1)}',
  'a{filter:alpha(opacity=50);-ms-filter:"progid:x"}',
  'a{width:calc(100% - (2*var(--x)))}',
  'a{grid-template-areas:"a b" "c d";grid-area:1/2/3/4}',
  'a{transition:opacity .3s ease-in-out,transform .3s cubic-bezier(.4,0,.2,1)}',
  'a{margin:-1px -2px;padding:+1px;width:1e3px}',
  'a{color:#FFF;background:#aabbcc80;c:rgb(0 0 0 / 50%)}',
  'a{font:12px/1.5 "A",serif}',
  'a{unicode-range:U+0025-00FF,u+4??}',
  'a{b:c;;d:e;}',
  'a{;}',
  'a{b:c;/* x */}',
  'a { b : c ; d : e }',
  'a,\nb,\nc\n{\n  d : e\n}',
]

// Minify against beautify, invalid CSS, odd whitespace.
const ODD = [
  ' ',
  '\n\t ',
  '/* only */',
  '\u00a0\u2003',
  '\ufeff',
  '\u0085',
  'a\u00a0\u2028b{}',
  '}a{}}b',
  '}}}',
  '{{{',
  'a{',
  'a}',
  '{}',
  ';;;',
  'a:b',
  'a:b;c:d',
  'color:red;margin:0',
  ':hover{a:b}',
  'a:{b}',
  'a:b{:c}',
  'a:(x;c:d{e}',
  'x(:b{c:d}',
  'a:b(c;d){e:f}',
  'a{b:(c;d)}',
  'a{b:c)}d:e{f:g}',
  '@',
  '@media',
  '@media{',
  '@media (min-width:100px',
  '@media x{"a":b;c:d}',
  '@supports selector(a:hover) and (b:c){d{e:f}}',
  '@supports selector(a:not(b):hover){c{d:e}}',
  '@supports selector(a:is(:not(b):hover):focus){c{d:e}}',
  '@media xxxxxxx (a:b){c{d:e}}',
  'a{b:"unclosed}c:d',
  'a{b:\'unclosed',
  'a/*unclosed',
  'a/**',
  'a/*/',
  'é{ü:ß}😀{a:b}',
  'a{content:"😀 \u2028 x"}',
  'a\tb\nc\r\nd{e\tf:g}',
  'a{b:c}\r\n\r\nd{e:f}',
  '<style>a{b:c}</style>',
  'not css at all',
  '{"json": true}',
  'a { b: c }\n\n\n\nd { e: f }\n',
]

// A stylesheet of rules, drawn from what the Tool is for.
const SELECTORS = ['a', '.b', '#c', 'ul li', 'a:hover', 'a::before', 'a > b', 'a + b', 'a ~ b', '[x="y"]', '*', 'html', ':root', 'a:not(.b)', 'li:nth-child(2n+1)', '.a.b', 'a,b']
const PROPS = ['color', 'margin', 'padding', 'background', 'font', 'width', 'content', '--v', 'transition', 'grid-area', 'filter']
const VALUES_LIST = ['red', '0', '1px 2px', '#fff', 'url(x.png)', 'url("a b.png")', '"s;t"', "'u{v}'", 'calc(1px + 2px)', 'var(--v)', 'red !important', '1px/2px', 'a,b', 'x y z', 'rgba(0,0,0,.5)']
const AT = ['@media screen', '@media (min-width:100px)', '@supports (a:b)', '@supports selector(a:hover)', '@keyframes k', '@layer l', '@container (min-width:1px)']

const rule = (depth) => {
  const roll = below(10)
  if (depth > 0 && roll < 2) {
    const inner = Array.from({ length: 1 + below(3) }, () => rule(depth - 1)).join(pick(['', ' ', '\n']))
    return `${pick(AT)}${pick(['', ' '])}{${pick(['', '\n'])}${inner}${pick(['', '\n'])}}`
  }
  const decls = Array.from({ length: below(4) }, () => `${pick(PROPS)}${pick(['', ' '])}:${pick(['', ' '])}${pick(VALUES_LIST)}`)
  const body = decls.join(pick([';', '; ', ';\n  ', ' ;'])) + pick(['', ';'])
  const comment = below(5) === 0 ? `/* ${pick(['c', '}', '{', ';', ':'])} */` : ''
  return `${comment}${pick(SELECTORS)}${pick(['', ' ', '\n'])}{${pick(['', ' ', '\n'])}${body}${pick(['', ' ', '\n'])}}`
}
const stylesheets = Array.from({ length: 400 }, () => Array.from({ length: 1 + below(5) }, () => rule(2)).join(pick(['', '\n', '\n\n', ' '])))

// Token soup: whatever order the characters CSS cares about come in.
const TOKENS = [
  'a', 'b', 'u', 'url(', 'URL(', 'xurl(', '-url(', 'selector(', 'selector', ' ', '  ', '\n', '\t', '{', '}', ';', ':', '::', '(', ')', ',',
  '"', "'", '\\', '/', '*', '/*', '*/', '@media', '@supports', '@', 'x', '!important', '--v', '=', 'é', '\u00a0', '>', '+', '1px', '1',
  '"s"', "'s'", 'url(x)', 'url("x")', '[', ']', '#', '.', '%', '&', '~', '|', '^', '$', '!', '?',
]
const soup = Array.from({ length: 1200 }, () => Array.from({ length: 1 + below(16) }, () => pick(TOKENS)).join(''))

// Nested as deep as the formatter indents (a line goes in at most 64 levels), and past it in
// the Tool's own tests, since `main` indents without a limit.
const deep = [1, 2, 3, 8, 20, 62, 63].flatMap((depth) => [
  'a{'.repeat(depth) + 'b:c' + '}'.repeat(depth),
  '@media x{'.repeat(depth) + 'a{b:c}' + '}'.repeat(depth),
  '('.repeat(depth) + ')'.repeat(depth),
  '{'.repeat(depth),
  '}'.repeat(depth),
])

const sources = [...SPEC, ...NESTED, ...COMMENTS_AND_STRINGS, ...VALUES, ...ODD, ...stylesheets, ...soup, ...deep]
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
  ['a{b:c}', 20000],
  ['/* c */ a , b { color : red ; margin : 0 }\n', 3000],
  ['a:hover{b:url(x;y)}', 5000],
  ['@media x{a{b:c}}', 5000],
  ['a{b:"{;}"}', 8000],
  ['a:', 40000],
  ['/*', 40000],
  ['url(', 20000],
  ['"', 40000],
  ['a:(;', 20000],
]
const huge = HUGE.map(([unit, times]) => {
  const source = unit.repeat(times)
  const out = (text) => ({ length: text.length, hash: fnv1a(text) })
  return {
    unit,
    times,
    beautify2: out(wasm.format_css(source, 2, false)),
    beautify4: out(wasm.format_css(source, 4, false)),
    beautifyTab: out(wasm.format_css(source, 1, true)),
    minify: out(wasm.minify_css(source)),
  }
})

process.stdout.write(`${JSON.stringify({ cases, huge })}\n`)
