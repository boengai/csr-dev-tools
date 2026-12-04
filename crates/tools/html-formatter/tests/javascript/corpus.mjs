// The answers of `main`'s HTML Formatter that tool-html-formatter is held to
// (src/tests/javascript.rs). `main` runs no HTML of its own here: `HtmlFormatter.tsx` calls
// `formatHtml(source, indent)` or `minifyHtml(source)` (src/wasm/formatter.ts), which return ''
// for a source that is blank to JavaScript's `trim` and otherwise ask the `formatter` wasm
// package (`format_html(source, n, useTabs)` with `1, true` for a tab, `minify_html(source)`).
// So this loads that package as `wasm-pack build wasm/crates/formatter --target nodejs` makes
// it from `main`, and asks it what the wrapper asks, for every source under each of the four
// settings the Tool has: Beautify with 2 spaces, 4 spaces and a tab, and Minify. Regenerate the
// corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/formatter --target nodejs --out-dir /tmp/pkg-formatter
//   node crates/tools/html-formatter/tests/javascript/corpus.mjs /tmp/pkg-formatter \
//     > crates/tools/html-formatter/tests/javascript/corpus.json
// `huge` holds the sources too long to keep: each is `unit` written `times` over, with the
// length and the FNV-1a hash (64 bits, of the UTF-8 bytes) of what `main` answered. None nests
// deeper than 64 levels: `main` indents without a limit, and makes 400 MB of a run of 20,000
// `<pre>`, and fails with `RuntimeError: unreachable` on a run of 70,000 `<a>` (#654).
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'formatter.js'))

const isEmpty = (input) => input.trim().length === 0
const answer = (source) => ({
  source,
  beautify2: isEmpty(source) ? '' : wasm.format_html(source, 2, false),
  beautify4: isEmpty(source) ? '' : wasm.format_html(source, 4, false),
  beautifyTab: isEmpty(source) ? '' : wasm.format_html(source, 1, true),
  minify: isEmpty(source) ? '' : wasm.minify_html(source),
})

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(116)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

// The cases of `src/wasm/formatter.spec.ts` and of the journeys (`e2e/code-tools-extended.spec.ts`).
const SPEC = [
  '<div><p>hello</p></div>',
  '<div><p>Hello World</p></div>',
  '',
  '   ',
  '<div>\n  <p>hello</p>\n</div>',
  '<div><!-- comment --><p>hi</p></div>',
  '<div>\n  <pre>\n    code here\n  </pre>\n</div>',
  '<div>\n  <script>\n    const x = 1;\n  </script>\n</div>',
  '<div>\n  <style>\n    .foo { color: red; }\n  </style>\n</div>',
  '<div>\n  <code>  spaced  text  </code>\n</div>',
  '<div>\n  <br />\n  <img src="test.png" />\n</div>',
  '<div class="foo bar"  data-x="hello">\n  <p>hi</p>\n</div>',
]

// Void and self-closing elements, any case.
const VOIDS = [
  '<br>', '<br/>', '<br />', '<BR>', '<Br/>', '<hr><hr>', '<p>a<br>b</p>', '<p>a<br/>b<br />c</p>',
  '<img src=a.png alt="b"><img src="c.png">', '<input type=text disabled><input type="checkbox" checked>',
  '<meta charset="utf-8"><link rel="stylesheet" href="a.css"><base href="/">',
  '<area><col><embed><param><source><track><wbr>', '<AREA><COL><EMBED><PARAM><SOURCE><TRACK><WBR>',
  '<div/>', '<div />', '<span/>text<span/>', '<svg><path d="M0 0"/><circle r="1"/></svg>',
  '<custom-element/>', '<a href="x"/>', '<img/>', '<img / >', '<input/ >', '< br>', '<br\n/>',
  '<ul><li>a<li>b<li>c</ul>', '<p>one<p>two', '<table><tr><td>1<td>2<tr><td>3</table>',
  '<select><option>a<option>b</select>', '<dl><dt>a<dd>b<dt>c<dd>d</dl>',
]

// `<pre>`, `<textarea>`, `<code>`: whitespace kept, and the other kept tags.
const WHITESPACE = [
  '<pre>  a\n   b  </pre>', '<pre>\n\n  x\n</pre>', '<PRE>  a  </PRE>', '<Pre>  a  </pRE >',
  '<pre class="x">  a  </pre>', '<pre\nclass="x">  a  </pre\n>', '<pre><code>  a\n  b</code></pre>',
  '<div> <pre>  a  </pre> <pre>  b  </pre> </div>', '<pre>  a  <pre>  b  </pre>  c  </pre>',
  '<pre>  <b>  bold  </b>  </pre>', '<pre>a</pre   >', '<pre>unclosed  text  ', '<pre', '<pre>', '<pre >',
  '<textarea>  a\n  b  </textarea>', '<TEXTAREA rows=3>  x  </TEXTAREA>', '<div><textarea>\n  x\n</textarea></div>',
  '<textarea></textarea><textarea> </textarea>', '<textarea>  </pre>  </textarea>',
  '<p>a  <code>b   c</code>   d</p>', '<code>  </code>', '<codex>  x  </codex>', '<code-x>  x  </code-x>',
  '<prefix>  x  </prefix>', '<pre-x>  a  </pre-x>', '<preview>  x  </preview>', '<stylesheet>  x  </stylesheet>',
  '<script>\n  var a = 1;\n  var b = "</div>";\n</script>', '<script src="a.js"></script>',
  '<script type="text/template">\n  <div>  x  </div>\n</script>', '<SCRIPT>  a  </SCRIPT>',
  '<script>  if (a < b && c > d) {}  </script>', '<script>  a  </scripty>  b  </script>',
  '<style>\n  a { b: c }\n  d { e: f }\n</style>', '<style media="print">  a{}  </style>', '<STYLE>  x  </STYLE>',
  '<style>  </style>', '<style></style><script></script>',
  '<head>\n  <style>a{}</style>\n  <script>b()</script>\n</head>',
  '<p>text   with    many     spaces</p>\n\n\n<p>more\ttext\r\nhere</p>',
  '<div>   \n\n  </div>', '<div>\n\t<span>a</span>\n\t<span>b</span>\n</div>',
]

// Inline against block elements.
const INLINE_BLOCK = [
  '<p>Hello <b>bold</b> and <i>italic</i> text.</p>', '<div>text <span>inline</span> more</div>',
  '<p><a href="x">link</a>, <em>em</em>.</p>', '<ul><li><a href="#">One</a></li><li><a href="#">Two</a></li></ul>',
  '<h1>Title</h1><h2>Sub</h2><p>Body</p>', '<div><div><div>deep</div></div></div>',
  '<span>a</span><span>b</span>', '<span> a </span> <span> b </span>', '<b>a</b> <i>b</i>',
  '<p>\n  Line one\n  <br>\n  Line two\n</p>', '<button type="submit">Go</button>',
  '<label for="a">A</label><input id="a">', '<nav><ul><li>a</li></ul></nav>',
  '<table><thead><tr><th>A</th></tr></thead><tbody><tr><td>1</td></tr></tbody></table>',
  '<html><head><title>T</title></head><body><p>x</p></body></html>',
  '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Page</title></head><body><h1>Hi</h1></body></html>',
  '<form action="/s" method="post"><input name="a"><select name="b"><option value="1">One</option></select></form>',
  '<section><article><header><h1>x</h1></header><footer>f</footer></article></section>',
  '<div>text<div>block</div>text</div>', 'plain text only', 'a < b and c > d', 'text & more &amp; entities &lt;b&gt;',
  '&nbsp;&copy;&#169;&#xA9;&unknown;&', '<p>&lt;div&gt;</p>', '<p>a&nbsp;&nbsp;b</p>',
  '<p> nbsp </p>', '<p> em space </p>', '<p>a b c</p>', '<p>﻿<b>bom</b></p>',
  '<p>a\u0085b</p>', 'é<b>ü</b>😀<i>ß</i>', '<p lang="日本語">日本語のテキスト</p>',
]

// Comments, conditional comments, CDATA, doctype.
const MARKUP = [
  '<!-- c -->', '<!---->', '<!-- a --><!-- b -->', '<!-- a <b> c -->', '<!-- a --> text <!-- b -->',
  '<div><!-- a\n  multi\n  line --><p>x</p></div>', '<!-- never closed', '<!--', '<!-', '<!--->', '<!---->x', '<!-- a -- b -->',
  '<!-- a --!> b -->', '<!--a--><!--b-->', 'x<!--y-->z', '<p>a<!-- c -->b</p>', '<!-- <script> --><p>x</p>',
  '<!-- </div> --><div>x</div>', '<!--[if IE]><p>IE</p><![endif]-->', '<!--[if lt IE 9]>\n  <script src="a.js"></script>\n<![endif]-->',
  '<!--[if !IE]><!--><p>not IE</p><!--<![endif]-->', '<![if IE]><p>x</p><![endif]>',
  '<![CDATA[ a < b ]]>', '<![CDATA[ x ]]><p>y</p>', '<svg><![CDATA[ a  b ]]></svg>', '<![CDATA[ never closed',
  '<!DOCTYPE html>', '<!doctype html>', '<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd">',
  '<!DOCTYPE html>\n<html>\n<head></head>\n<body></body>\n</html>', '<?xml version="1.0" encoding="UTF-8"?><a/>',
  '<?php echo "<b>"; ?><p>x</p>', '<% a > b %><p>y</p>', '<!ENTITY a "b">', '<!>', '<!', '<?', '<?>',
  '<title>a <b> c</title>', '<title>a <!-- b --> c</title>', '<title>  spaced  </title>', '<TITLE>x<p>y</TITLE><p>z</p>',
  '<title>never closed <!-- x', '<title>', '<titlex>a <!-- b --> c</titlex>', '<title/>a<!-- b -->',
]

// Attributes: quotes, newlines, odd values.
const ATTRIBUTES = [
  '<a href="x" title=\'y\' data-z=w>t</a>', '<div class="a\n  b\n  c" id=x>y</div>', '<div  class = "a"   id = \'b\' >x</div>',
  '<a title="a > b">x</a>', '<a title=\'a > b\'>x</a>', '<a title="a < b">x</a>', '<a title="<!-- not a comment -->">x</a>',
  '<a title="a\nb">x</a>', '<a title="a  b">x</a>', '<a title="">x</a>', '<a title=>x</a>', '<a title= >x</a>',
  '<a title=a>b>c</a>', '<a title=a"b>x</a>', '<a title="a\'b">x</a>', '<a title=\'a"b\'>x</a>', '<a title="a"b="c">x</a>',
  '<a title="unclosed>x</a>', '<a title=\'unclosed>x</a>', '<a b="c>d</a><p>e</p>', '<a b=\'c>d</a><p>e</p>',
  '<div data-json=\'{"a": ">", "b": [1, 2]}\'>x</div>', '<div onclick="if (a > b) { c() }">x</div>',
  '<div style="color: red;\n  margin: 0">x</div>', '<input value="a  b" placeholder=\'  c  \'>',
  '<a href=x/y?a=1&b=2>t</a>', '<a href="x?a=1&amp;b=2">t</a>', '<a\nhref="x"\nclass="y"\n>t</a>', '<a\thref="x"\tclass="y">t</a>',
  '<a href="x" >t</a >', '<a href="x"\n>t</a\n>', '<a href="x"/>', '<a href="x" / >t', '<a / href="x">t</a>',
  '<A HREF="x" CLASS="y">T</A>', '<div class=a class=b>x</div>', '<div a b c>x</div>', '<div a=1 b=2 c=3>x</div>',
  '<div =x>y</div>', '<div ="x">y</div>', '<div "x">y</div>', '<div \'x\'>y</div>', '<div a=">" b="<">x</div>',
  '<pre title="a > b">  x  </pre>', '<pre title=">">  x  </pre>', '<script type="a>b">  x  </script>', '<style media="a>b">  x  </style>',
  '<textarea name="a>b">  x  </textarea>', '<code title="a > b">  x  </code>', '<pre title="<!--">  x  </pre>',
  '<div title="<!--"><p>x</p></div>', '<div title="-->"><p>x</p></div><!-- c -->', '<a title="</a>">x</a>',
  '<a title="<pre>">  x  </a>', '<a title="<script>">  x  </a>', '<a b="<pre>  x  </pre>">y</a>',
]

// Unclosed, mismatched and malformed tags.
const MALFORMED = [
  '<div>', '<div><p>', '</div>', '</div></div>', '</p><p>', '<div></span>', '<div><span></div></span>', '<</div>', '<<div>>', '<>',
  '< div>', '</ div>', '< /div>', '<div', '<div class="a"', '<div class="a', '<a href=">', '<a>>>', '<<<', '>>>', '<>>>', 'a<b',
  'a<', '<', '<<', '<a<b>', '<a<b>c</b>', '<a b<c>d</c>', 'a < b', '1 < 2 > 3', '<1>', '<-a>', '<_a>', '<:a>', '<a:b>x</a:b>', '<a-b>x</a-b>',
  '<a_b>x</a_b>', '<😀>x</😀>', '</>', '</ >', '<//>', '< / >', '<div/ >x', '<div//>x', '<div /x>y', '</div x>', '</div/>',
  '<p>text</p', '<p>text</', '<p>text<', '<p>text<!', '<p>text<!-', '<p>text<!--', '<p>a</b></i>c', '<b><i>x</b></i>',
  '<div><div><div>', '</div></div></div>', '<div></div></div></div>x', '<br></br>', '<br></br></br>', '<p/>text</p>',
  '<a href="x">y', 'y</a>', '<p>one</p>two</p>three', '<ul><li>a</ul>', '<table><td>x</table>', '<html><body>x',
  '<a>\n<b>\n<c>\n', '\n\n<a>\n\n</a>\n\n', '   <a>   </a>   ', '\t<a>\t</a>\t',
  '<div>\n</div\n>\n', '<a >b</ a >', '<a>b</a\n>', '<a>b</a\t>',
]

// Blank to JavaScript's `trim` or not, and not markup at all.
const ODD = [
  ' ', '\n\t ', '\r\n', '\u00a0\u2003', '\ufeff', '\u0085', '\u2028', '\u200b', '\ufeff<p>x</p>\ufeff',
  '\u0085<p>x</p>\u0085', '<p>a</p>\u2028', '\u00a0<p>x</p>\u00a0', '\u200b<p>x</p>', 'not html at all',
  '{"json": true}', 'body { color: red }', 'a{b:c}', '<p>x</p>\n\n\n\n<p>y</p>\n', '<p>x</p>   <p>y</p>',
]

// Whatever the sentinel logic of the minifier has to survive.
const SENTINELS = [
  '\u0000<pre>  a  </pre>', '\u0001<pre>  a  </pre>', 'a\u0000b  <pre>  a  </pre>  c\u0000d',
  '\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\u0008<pre>  a  </pre>', '<pre>  a  </pre>',
  '\u0000 0 \u0000<pre>  a  </pre>', '\u0001 0 \u0001   <pre>  a  </pre>  \u0001 1 \u0001', ' 0 <pre>  a  </pre>',
  '<script>  a  </script><style>  b  </style>',
  '<pre>  a  </pre>\u0000<pre>  b  </pre>', '<pre>\u0000  a  \u0000</pre>', '<pre>    </pre>', '  \u0000  \u0000  ',
]

// Nested kept tags and kept tags inside others.
const NESTED_KEPT = [
  '<pre><pre>  a  </pre></pre>', '<pre><script>  a  </script>  b  </pre>', '<script><pre>  a  </pre></script>',
  '<style><pre>  a  </pre></style>', '<code><pre>  a  </pre>  b  </code>', '<textarea><code>  a  </code></textarea>',
  '<pre>  a  </pre><pre>  b  </pre><pre>  c  </pre>', '<pre>  a  </pre>  <pre>  b  </pre>', '<pre>a</pre><script>b</script><style>c</style><code>d</code><textarea>e</textarea>',
  '<script>  a  <!-- b -->  c  </script>', '<pre>  a  <!-- b -->  c  </pre>', '<style>  <!-- a -->  </style>',
  '<p>a  <!-- x <pre>  y  </pre> -->  b</p>', '<p>a  <!-- x <pre>  y  --> </pre>  b</p>',
  '<div><!-- a --><pre>  b  </pre><!-- c --></div>', '<pre>  a  </pre><!-- <pre>  b  </pre> -->',
  '<script>  a  </script  >  b', '<script>  a  </script\n>  b', '<script>  a  </ script>  b  </script>',
  '<script>  a  </SCRIPT>  b', '<pre>  a  </PRE  >  b', '<pre>  a  </pre foo>  b  </pre>',
  '<pre>  a  </pre', '<pre>  a  </pre ', '<pre>  a  </pre\n',
]

// A page the way a person writes one, and a few ugly ones.
const PAGES = [
  `<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Test   page</title>
    <link rel="stylesheet" href="style.css">
    <style>
      body { margin: 0; }
    </style>
    <script>
      window.x = 1;
    </script>
  </head>
  <body class="home page">
    <!-- header -->
    <header><nav><a href="/">Home</a> | <a href="/about">About</a></nav></header>
    <main>
      <h1>Title</h1>
      <p>Some <strong>bold</strong> and <em>emphasised</em> text, with a <a href="https://x.example/?a=1&amp;b=2">link</a>.</p>
      <pre>
  preformatted
      text
      </pre>
      <ul>
        <li>One</li>
        <li>Two <ul><li>Nested</li></ul></li>
      </ul>
      <form action="/go" method="post">
        <label for="n">Name</label> <input id="n" name="n" required>
        <textarea name="t">
   keep this
        </textarea>
        <button type="submit" disabled>Send</button>
      </form>
    </main>
    <footer><small>&copy; 2026</small></footer>
  </body>
</html>
`,
  '<div id="a"><div id="b"><div id="c"><p>deep<br>text</p></div></div></div>',
  '<table>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</table>',
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><g><path d="M0 0L1 1"/></g></svg>',
  '<picture><source srcset="a.webp" type="image/webp"><img src="a.png" alt=""></picture>',
  '<video controls><source src="a.mp4" type="video/mp4">Your browser does not support video.</video>',
  '<a href="#"\n   class="btn btn-primary"\n   data-toggle="modal">\n  Open\n</a>',
  '<p>A very long paragraph '.repeat(50) + '</p>',
  '<ul>' + '<li>item</li>'.repeat(60) + '</ul>',
  '<div>\r\n<p>crlf</p>\r\n</div>\r\n', '<div>\r<p>cr</p>\r</div>', '<div>\n\n\n<p>blank lines</p>\n\n\n</div>',
]

// A document of elements and text, drawn from what the Tool is for.
const NAMES = ['div', 'p', 'span', 'a', 'ul', 'li', 'b', 'section', 'h1', 'table', 'tr', 'td', 'custom-x', 'DIV', 'Span']
const VOID_NAMES = ['br', 'img', 'hr', 'input', 'meta', 'BR', 'link']
const KEPT = ['pre', 'script', 'style', 'code', 'textarea']
const TEXTS = ['text', 'Hello world', '  spaced   out  ', 'a & b', '1 < 2', 'x > y', '&amp;', '\n', ' ', '\t', 'é', '😀', ' ', 'line\none']
const ATTRS = ['', '', ' class="a"', ' id=b', " data-x='y z'", ' disabled', ' href="x?a=1&b=2"', ' title="a > b"', ' style="a: b;\n c: d"', ' a="b" c', '\n  class="x"\n']
const GAPS = ['', '', ' ', '\n', '\n  ', '\t']

const node = (depth) => {
  const roll = below(14)
  const gap = () => pick(GAPS)
  if (roll < 4 && depth > 0) {
    const name = pick(NAMES)
    const inner = Array.from({ length: below(4) }, () => node(depth - 1)).join(gap())
    return `<${name}${pick(ATTRS)}>${gap()}${inner}${gap()}</${pick([name, name, name, pick(NAMES)])}>`
  }
  if (roll < 6) return `<${pick(VOID_NAMES)}${pick(ATTRS)}${pick(['', '/', ' /'])}>`
  if (roll < 7) return `<${pick(KEPT)}${pick(ATTRS)}>${pick(TEXTS)}${pick(['', '  x  ', '\n  y\n'])}</${pick(KEPT)}>`
  if (roll < 8) return `<!--${pick(['', ' c ', ' <b> ', ' --', '[if IE]>x<![endif]'])}-->`
  if (roll < 9) return `<${pick(NAMES)}${pick(ATTRS)}/>`
  return pick(TEXTS)
}
const documents = Array.from({ length: 450 }, () => Array.from({ length: 1 + below(4) }, () => node(3)).join(pick(GAPS)))

// Token soup: whatever order the characters HTML cares about come in.
const TOKENS = [
  'a', 'b', 'div', 'pre', 'script', 'style', 'code', 'textarea', 'title', 'br', 'PRE', 'Script', ' ', '  ', '\n', '\t', '<', '>', '</', '/>', '/',
  '<!--', '-->', '--', '!', '?', '<![CDATA[', ']]>', '<!', '=', '"', "'", '&', '&amp;', 'é', ' ', '😀', '\u0000', '', '\u0001',
  '<pre>', '</pre>', '<script>', '</script>', '<style>', '</style>', '<title>', '</title>', '<code>', '</code>', '<textarea>', '</textarea>',
  '<a href="', '<div class=', '<br>', '<p>', '</p>', '<b>', '</b>', '[', ']', '#', '.', ';', ':', '{', '}', '(', ')', 'x', '1',
]
const soup = Array.from({ length: 1300 }, () => Array.from({ length: 1 + below(16) }, () => pick(TOKENS)).join(''))

// Nested as deep as the formatter indents (a line goes in at most 64 levels), and past it in
// the Tool's own tests, since `main` indents without a limit.
const deep = [1, 2, 3, 8, 20, 62, 63].flatMap((depth) => [
  '<a>'.repeat(depth) + 'b' + '</a>'.repeat(depth),
  '<div class="x">'.repeat(depth) + '<br>' + '</div>'.repeat(depth),
  '<a>'.repeat(depth),
  '</a>'.repeat(depth),
  '<!-- '.repeat(depth) + ' -->'.repeat(depth),
  '<pre>'.repeat(depth) + ' x ' + '</pre>'.repeat(depth),
])

const sources = [
  ...SPEC, ...VOIDS, ...WHITESPACE, ...INLINE_BLOCK, ...MARKUP, ...ATTRIBUTES, ...MALFORMED, ...ODD, ...SENTINELS, ...NESTED_KEPT,
  ...PAGES, ...documents, ...soup, ...deep,
]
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
  ['<div><p>a</p></div>', 10000],
  ['<!-- c -->  <a  href="x" >  t  </a>  <br>\n', 4000],
  ['<pre>  a  </pre> <b>x</b> ', 5000],
  ['<script>  a  </script>', 8000],
  ['<', 40000],
  ['<!--', 40000],
  ['<pre>  a  </pre>', 8000],
  ['<a href="', 20000],
  ['<a title=">  </a>', 8000],
  ['<title>  a <!-- b --> c  </title>', 6000],
  ['</', 40000],
  ['<textarea', 20000],
]
const huge = HUGE.map(([unit, times]) => {
  const source = unit.repeat(times)
  const out = (text) => ({ length: text.length, hash: fnv1a(text) })
  return {
    unit,
    times,
    beautify2: out(wasm.format_html(source, 2, false)),
    beautify4: out(wasm.format_html(source, 4, false)),
    beautifyTab: out(wasm.format_html(source, 1, true)),
    minify: out(wasm.minify_html(source)),
  }
})

process.stdout.write(`${JSON.stringify({ cases, huge })}\n`)
