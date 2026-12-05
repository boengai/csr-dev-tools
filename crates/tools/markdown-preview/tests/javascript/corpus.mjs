// The answers of `main`'s Markdown Preview that tool-markdown-preview is held to (src/tests/javascript.rs).
// `main`'s `MarkdownPreview.tsx` computes `renderMarkdown(source)` (src/wasm/markdown.ts), which is
// `markdown_to_html` of the `markdown` wasm package for a source that is not blank. The shell then
// sanitises the HTML with DOMPurify before it shows or copies it, and that pass is the shell's (the
// browser journeys cover it), so this corpus is the HTML `compute` returns: before any sanitising.
// Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/markdown --target nodejs --release --out-dir /tmp/pkg-markdown
//   curl -sSfLo /tmp/commonmark.json https://spec.commonmark.org/0.31.2/spec.json
//   curl -sSfLo /tmp/gfm-spec.txt https://raw.githubusercontent.com/github/cmark-gfm/master/test/spec.txt
//   node crates/tools/markdown-preview/tests/javascript/corpus.mjs /tmp/pkg-markdown /tmp/commonmark.json \
//     /tmp/gfm-spec.txt > crates/tools/markdown-preview/tests/javascript/corpus.json
// The sources are: the cases of `src/utils/markdown.spec.ts` and the browser journey; every example of
// the CommonMark 0.31.2 spec and of the GFM spec (their Markdown only: `main` is a subset parser, so
// its answer is the expected one, not the spec's); cases for headings, emphasis, strikethrough, code,
// fences, quotes, lists, task lists, tables, links, autolinks, images, raw HTML, entities, Unicode and
// malformed text; XSS payloads in every context; inputs of the sizes and depths `main` bounds; and
// mixtures built at random from the pieces that make them differ, with a fixed seed, so the corpus is
// the same on every run.
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const markdown = require(resolve(process.argv[2], 'markdown.js'))
const commonmark = JSON.parse(readFileSync(process.argv[3], 'utf8'))
const gfm = readFileSync(process.argv[4], 'utf8')

// `renderMarkdown`: a blank source is not rendered. JS `trim()` is what decides, so U+FEFF is blank
// and U+0085 is not.
const answer = (source) =>
  source.trim().length === 0 ? { blank: true } : { html: markdown.markdown_to_html(source) }

let seed = 131
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// ---- the spec examples

const COMMONMARK = commonmark.map((example) => example.markdown)
const GFM = [...gfm.matchAll(/^`{32} example[^\n]*\n([\s\S]*?)^\.\n/gm)].map((match) =>
  match[1].replaceAll('→', '\t'),
)

// ---- the React spec, the journey and the placeholder

const SPEC = [
  '# Hello', '**bold**', '[link](https://example.com)', '<script>alert("xss")</script>',
  '<div onload="alert(1)">test</div>', '<svg/onload=alert(1)>', '<img src="javascript:alert(1)">',
  '<form action="https://evil.com"><input></form>', '<base href="https://evil.com">', '', '   ',
  '# Hello\n\nThis is **bold** and *italic*.', '# Hello World\n\nWrite **markdown** here...',
]

// ---- hand-written cases

const BLOCKS = [
  '# h1', '## h2', '### h3', '#### h4', '##### h5', '###### h6', '####### h7', '#nospace', '# ', '#', '# a #', '# a ##  ', '# a \\#', '  # indented', '    # code',
  '# **bold** `code` [l](u)', '# a\n# b', 'a\n# b', '# a\nb', 'Setext\n===', 'Setext\n---', 'a\nb\n---', '===', '---', '***', '___', '- - -', '* * *', '-- -', '--', '----------',
  'para', 'two\nlines', 'two  \nlines', 'two\\\nlines', 'a\n\nb', 'a\n\n\n\nb', ' lead', 'trail ', '\ttab', 'a\tb', 'x\n\n', '\n\nx', 'a\r\nb', 'a\rb', 'a\r\n\r\nb',
  '> q', '> a\n> b', '> a\nlazy', '>nospace', '>', '> > n', '> > > d', '> # h', '> - i', '> ```\n> c\n> ```', '> a\n\n> b', '> a\n>\n> b', '  > indented', '    > code',
  '- a', '- a\n- b', '* a', '+ a', '- a\n* b', '- a\n\n- b', '-', '- ', '-a', '- a\n  - b', '- a\n    - b', '- a\n  b', '- a\n\n  b', '1. a', '1. a\n2. b', '3. a\n4. b', '0. a', '1) a', '10. a', '1.a', '2. a\n1. b', '1. a\n   - b', '- a\nlazy', '999999999. a', '1000000000. a', 'para\n- a', 'para\n1. a', 'para\n2. a',
  '- [ ] todo', '- [x] done', '- [X] done', '- [ ] a\n- [x] b', '- [] no', '- [ ]no', '* [ ] a', '1. [ ] a', '- [x]', '- [ ]', '- [ ] **b**', '- [x] [l](u)', '- [ ] a\n  - [x] b', '- [ ] a\n\n- [x] b',
  '```\ncode\n```', '```js\nlet a = 1\n```', '```js x\nc\n```', '~~~\nc\n~~~', '~~~py\nc\n~~~', '````\n```\nc\n```\n````', '```\nunclosed', '```', '``', '```\n```', '```\n\n\n```', '```\n  indented\n```', '   ```\n   c\n   ```', '    ```\n    c', 'a\n```\nc\n```\nb',
  '```\n<script>alert(1)</script>\n```', '```\n& < > " \'\n```', '```<b>\nx\n```', '```js"><script>alert(1)</script>\nx\n```', '```"onclick="x\ny\n```',
  '    code', '    a\n    b', '    a\n\n    b', '\tcode', '    <b>x</b>', '    a\nb', 'p\n    c', '    c\n\np',
  '| a | b |\n| - | - |\n| 1 | 2 |', '| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |', 'a | b\n- | -\n1 | 2', '|a|b|\n|-|-|\n|1|2|', '| a |\n| - |\n| 1 |', '| a | b |\n| - | - |', '| a | b |\n| :- | -: |\n| 1 | 2 |', '| a | b |\n| :-: | --- |\n| 1 | 2 |',
  '| a | b |\n| - | - |\n| 1 |', '| a | b |\n| - | - |\n| 1 | 2 | 3 |', '| a | b |\n| - | - |\n| **x** | `y` |', '| a | b |\n| - | - |\n| [l](u) | ![i](v) |', '| a | b |\n| - | - |\n| <b> | </b> |', '| a | b |\n| - | - |\n\ntext',
  '| a | b |\n| - | - |\n| 1 | 2 |\ntext', '| a | b |\n| x | y |', '|a|\n|-|', '| a | b |\n| - |', '| | |\n| - | - |\n| | |', '| a \\| b | c |\n| - | - |\n| 1 | 2 |', '| a | b |\n| - | - |\n| 1 | 2 |\n\n| c | d |\n| - | - |\n| 3 | 4 |',
  '| a |\n| - |\n| <script>alert(1)</script> |', '| <img src=x onerror=alert(1)> |\n| - |\n| x |', '| a |\n| - |\n| [x](javascript:alert(1)) |', '- | a |\n- | - |', '> | a |\n> | - |\n> | 1 |',
  '<div>x</div>', '<div>\nx\n</div>', '<div>\n\nx\n\n</div>', '<div class="a" id="b">x</div>', '<p>p</p>', '<p>a</p>\n<p>b</p>', '<span>s</span>', 'a <b>b</b> c', '<br>', 'a<br>b', '<hr>', '<img src="a.png">', '<a href="u">l</a>', '<table><tr><td>x</td></tr></table>', '<pre>\n  x\n</pre>', '<!-- c -->', 'a <!-- c --> b', '<!-- unclosed', '<![CDATA[x]]>', '<?php x ?>', '<!DOCTYPE html>', '<div>x', '<div', '<', '<>', '< div>', '</div>', '<DIV>x</DIV>', '<custom-el>x</custom-el>', '<div>&amp; &lt; &nbsp;</div>', '<details><summary>s</summary>\n\nbody\n\n</details>', '<div><div><div>deep</div></div></div>', '<ul><li>a</li></ul>',
]

const INLINES = [
  '**b**', '__b__', '*i*', '_i_', '***bi***', '___bi___', '**a *b* c**', '*a **b** c*', '~~s~~', '~s~', '~~~s~~~', '~~ s ~~', '~~a~~b~~c~~', '~~~~', '**unclosed', '*unclosed', '_unclosed', '~~unclosed', '**', '*', '_', '~~', '****', '**a**b**c**', 'a**b**c', 'a*b*c', 'a_b_c', 'snake_case_name', '2 * 3 * 4', '2*3*4', 'a ** b ** c', '*a*b*c*', '_a_b_c_', '\\*e\\*', '\\_e\\_', '\\\\', 'a \\ b', '\\a', '\\', '*a\nb*', '**a\nb**', '**a**\n**b**', '*a*\n*b*', '**a** **b**', '**a**__b__', '*_a_*', '_*a*_', '**`c`**', '`**c**`', '*[l](u)*', '[*l*](u)',
  '`c`', '`` c ``', '`` ` ``', '``` c ```', '` a `', '`  a  `', '`a', 'a`', '``a`', '`a``', '`a` and `b`', '`<b>x</b>`', '`&amp;`', '`<script>x</script>`', '`` a`b ``', '`a\nb`', '`\n`', '` `', '`` ``',
  '[t](https://example.com)', '[t](https://example.com "title")', "[t](u 'title')", '[t](u (title))', '[t]()', '[](u)', '[]()', '[t]', '[t] (u)', '[t](u', '[t(u)', '[a [b] c](u)', '[a](u(v))', '[a](u(v)w)', '[a](<u v>)', '[a](u v)', '[a](  u  )', '[**b**](u)', '[`c`](u)', '[a](u) [b](v)', '[a](u)[b](v)', '[a]\n(u)', '[a](u\nv)', '[a](rel/path)', '[a](../up)', '[a](/abs)', '[a](#anchor)', '[a](?q=1&r=2)', '[a](u?x=<>"\')', '[a](&amp;)', '[a](a&b)', '[a](a"b)', "[a](a'b)", '[a]: u', '[a]: u\n\n[a]', '[a][b]\n\n[b]: u', '[a][]\n\n[a]: u', '[a]\n\n[a]: <u> "t"',
  '<https://example.com>', '<http://a.b/c?d=e&f=g>', '<a@b.co>', '<not a link>', '<a b>', '<>', '< >', '<http://a b>', '<a@b', 'https://example.com', 'a https://example.com b', 'http://a.test/p?q=1#f', 'www.example.com', 'www.a.test/p', 'a@b.co', 'mailto:a@b.co', 'https://a.test.', 'https://a.test,', '(https://a.test)', 'https://a.test/a_(b)', 'https://a.test/a)', '<https://a.test/a b>', 'ftp://a.test', 'https://', 'https://a', 'x https://a.test/*b*', '**https://a.test**', '_https://a.test_', '[https://a.test](https://a.test)',
  '[a](javascript:alert(1))', '[a](JavaScript:alert(1))', '[a]( javascript:alert(1))', '[a](java\tscript:alert(1))', '[a](java\nscript:alert(1))', '[a](&#106;avascript:alert(1))', '[a](&#x6A;avascript:alert(1))', '[a](javascript&colon;alert(1))', '[a](vbscript:x)', '[a](data:text/html,<script>alert(1)</script>)', '[a](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)', '[a](DATA:x)', '[a](\u0001javascript:x)', '[a](jav&#x09;ascript:x)', '[a](javascript&#58;x)', '[a](" onclick="alert(1))', '[a](x" onmouseover="alert(1))', "[a](x'onclick='y)", '<javascript:alert(1)>', '<javascript://x%0aalert(1)>', '[a](https://a.test/path_(x)_y)', '[a](https://a.test/ "t \\" q")', '[a](\u00a0javascript:x)', '[a](\u2028javascript:x)', '[a](javascript\u200b:x)', '[a](file:///etc/passwd)', '[a](//evil.test)', '[a](blob:x)', '[a](about:blank)', '[a](tel:123)', '[a](mailto:x@y.z)',
  '![a](s.png)', '![a](s.png "t")', '![](s.png)', '![a]()', '![a]', '![a](s', '!', '![a](u)![b](v)', '![**b**](u)', '![a [b] c](u)', '![a](https://example.com/a b.png)', '![a](rel/i.png)', '![a](javascript:alert(1))', '![a](JAVASCRIPT:alert(1))', '![a](data:image/svg+xml,<svg onload=alert(1)>)', '![a](data:image/png;base64,AAAA)', '![a](x" onerror="alert(1))', '![x" onerror="alert(1)](u)', '![a](&#106;avascript:x)', '[![a](u)](v)', '[![a](u)](javascript:alert(1))', '![a](https://tracker.test/p.gif)', '![a](http://tracker.test/p.gif)', '![a](//tracker.test/p.gif)', '![a](file:///etc/passwd)', '![a][b]\n\n[b]: u.png',
  '&amp;', '&lt;', '&gt;', '&quot;', '&#39;', '&#x27;', '&nbsp;', '&copy;', '&unknown;', '&', 'a & b', 'a && b', 'a &amp b', '&#65;', '&#x41;', '&#0;', '&#xD800;', '&#1114112;', '&#x110000;', '&#99999999999;', '&#x;', '&#;', '&;', '<', '>', 'a < b', 'a > b', 'a < b > c', '"q"', "it's", '1 < 2 && 3 > 2', '<3', '</3', 'a<b', 'a<b>c', 'x<y', 'if (a < b) { c() }', '\\<b\\>', '\\<script\\>', '\\[a\\](u)', '\\`a\\`', '\\# a', '\\- a', '\\> a', '\\1. a', '\\!\\[a\\](u)', '\\&amp;', 'a\\*b\\*c', 'a\\_b\\_c', '\\~~a\\~~',
  'é', '日本語', '🎉', '🎉🎉🎉', 'İstanbul', '\u0130', '\u0130<script>alert(1)</script>', '\u0130<div onclick=x>y</div>', '<div>\u0130<script>alert(1)</script></div>', '<div>\u0130\u0130\u0130<iframe src=javascript:x></iframe></div>', '<div>\u1E9E<script>x</script></div>', '<div>\u023A<script>x</script></div>', '<div>\u212A<script>x</script></div>', '<div>\u0131<script>x</script></div>', '<div>\u03A3<SCRIPT>x</SCRIPT></div>', '<div>\u0130<img src=x onerror=y></div>', '<div>\u0130<a href="javascript:x">l</a></div>', '<div>ǅ<style>*{display:none}</style></div>', '\u0130\u0130\u0130\u0130<script>x</script>', 'ß', 'ǅ', '\u212A', 'ﬃ', '\u0149', '\u1F80', 'Σ', 'a\u0307', '\u0307', ' ', 'a b', 'a\u00a0b', 'a\u200bb', '\u200b', 'á', '\u202e', '\ufeff# bom', '# é', '**é**', '[é](ü)', '`日本`', '> 日本', '- 🎉', '| é |\n| - |\n| ü |', '\u0000', 'a\u0000b', '\u000b', '\u000c', 'a\u000cb', '\u2028', '\u2029', 'a\u2028b', '\u0085', '\r', '\r\n', '\n', '\t', '   ', '\ufeff', '\ufeff\ufeff', ' \ufeff ', '\u0085x', '\u00a0', '\u00a0x', '\u3000', '\u180e', '\u180ex',
  '\ud83d\ude00', '😀'.repeat(50), '\u{10FFFF}', '\u{1F468}\u200d\u{1F469}\u200d\u{1F467}', 'e\u0301'.repeat(20),
]

const MIXED = [
  '# Title\n\nSome **bold** and *italic* text with `code`.\n\n- one\n- two\n  - nested\n\n1. first\n2. second\n\n> quote\n\n```js\nconst a = 1\n```\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n[link](https://example.com) ![img](a.png)\n\n---\n\nEnd.',
  'Intro\n\n<div class="note">\n\n**Markdown** inside\n\n</div>\n\nOutro', 'Line one\nLine two  \nLine three\\\nLine four',
  '# README\n\n## Install\n\n```sh\nnpm i x\n```\n\n## Usage\n\n1. Do a\n2. Do b\n   - detail\n   - more\n3. Done\n\n- [x] shipped\n- [ ] next\n\n~~old~~ new\n\nSee https://example.com and <https://example.org>.\n\n| Name | Value |\n| :-- | --: |\n| a | 1 |\n| b | 2 |\n',
  '> **Note**\n> quoted *text* with `code`\n>\n> - a\n> - b\n\nafter', '1. a\n\n   para\n\n   ```\n   code\n   ```\n2. b', '- a\n\n      code\n- b', 'Term\n: def', 'a[^1]\n\n[^1]: note', '<details>\n<summary>S</summary>\n\n- a\n\n</details>',
  '<style>*{display:none}</style>\n\n# Visible', '<style>body{background:red}</style>', 'text<style>@import url(https://evil.test/a.css)</style>', '<link rel="stylesheet" href="https://evil.test/a.css">', '<style>:host{display:none !important}</style>x',
  '<img src="https://tracker.test/p.gif">', '<img src="https://tracker.test/p.gif" onerror="alert(1)">', '<img src=x onerror=alert(1)>', '<picture><source srcset="https://tracker.test/a.gif"><img src="b"></picture>', '<video src="https://tracker.test/v.mp4" controls></video>', '<audio src="x" controls onerror=y></audio>', '<iframe src="https://evil.test"></iframe>', '<object data="x"></object>', '<embed src="x">', '<meta http-equiv="refresh" content="0;url=https://evil.test">', '<base href="https://evil.test/">', '<form action="https://evil.test"><button>go</button></form>', '<input autofocus onfocus=alert(1)>', '<button onclick=alert(1)>b</button>', '<a href="javascript:alert(1)">x</a>', '<a href=" javascript:alert(1)">x</a>', '<a href="JaVaScRiPt:alert(1)">x</a>', '<a href="java\nscript:alert(1)">x</a>', '<a href="&#106;avascript:alert(1)">x</a>', '<a href="data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==">x</a>', '<a href="x" onclick="alert(1)">x</a>', '<a href="x"onclick="alert(1)">x</a>', '<a href=x onclick=alert(1)>x</a>',
  '<svg onload=alert(1)>', '<svg/onload=alert(1)>', '<svg><script>alert(1)</script></svg>', '<svg><a xlink:href="javascript:alert(1)"><text>x</text></a></svg>', '<svg><use href="data:image/svg+xml,x#a"></use></svg>', '<svg><foreignObject><iframe src=x></iframe></foreignObject></svg>', '<math><mtext><script>alert(1)</script></mtext></math>', '<math href="javascript:alert(1)">x</math>',
  '<script>alert(1)</script>', '<SCRIPT>alert(1)</SCRIPT>', '<script src="https://evil.test/a.js"></script>', '<script>', '<script/>', 'a<script>alert(1)</script>b', '<scr<script>ipt>alert(1)</scr</script>ipt>', '<<script>script>alert(1)<</script>/script>', '<scr\u0000ipt>alert(1)</scr\u0000ipt>', '<script\u000b>alert(1)</script>', '<script\u000c>alert(1)</script>', '<script\u00a0>alert(1)</script>', '<script\t>alert(1)</script>', '<script\n>alert(1)</script>', '<script/x>alert(1)</script>', '<script x=">">alert(1)</script>', "<script x='>'>alert(1)</script>", '<script>alert(1)', '</script><script>alert(1)</script>', '<noscript><p title="</noscript><script>alert(1)</script>">', '<noscript>x</noscript>', '<template><script>alert(1)</script></template>', '<textarea></textarea><script>alert(1)</script>', '<title></title><script>alert(1)</script>', '<xmp><script>alert(1)</script></xmp>', '<plaintext><script>alert(1)</script>', '<!--<script>alert(1)</script>-->', '<!-- --><script>alert(1)</script>', '<!--><script>alert(1)</script>', '<!---><script>alert(1)</script>', '<![CDATA[<script>alert(1)</script>]]>', '<?xml ?><script>alert(1)</script>', '<img src="x" alt="<script>alert(1)</script>">', '<a href="x" title="<script>alert(1)</script>">t</a>', '<p title=">"><script>alert(1)</script></p>', "<p title='\">'><img src=x onerror=alert(1)></p>", '<b <script>alert(1)</script>>x</b>', '<b/onclick=alert(1)>x</b>', '<img src=x:x onerror=alert(1)//>', '<img src=`x` onerror=alert(1)>', '<img """><script>alert(1)</script>">', '<div onclick="alert(1)">x</div>', '<div ONCLICK="alert(1)">x</div>', '<div onclick = "alert(1)">x</div>', "<div onclick='alert(1)'>x</div>", '<div onclick=alert(1)>x</div>', '<div onclick\n=\nalert(1)>x</div>', '<div/onclick=alert(1)>x</div>', '<div\u000conclick=alert(1)>x</div>', '<div ononclick=alert(1)>x</div>', '<div on\u0000click=alert(1)>x</div>', '<div data-x="onclick=alert(1)">x</div>', '<div title="a" onmouseover="alert(1)" style="x">x</div>', '<p style="background:url(javascript:alert(1))">x</p>', '<p style="behavior:url(x)">x</p>', '<p style="position:fixed;inset:0;z-index:9999">x</p>', '<div style="position:fixed;top:0;left:0;width:100vw;height:100vh;background:red">cover</div>', '<details open ontoggle=alert(1)>', '<marquee onstart=alert(1)>', '<video><source onerror=alert(1)></video>', '<body onload=alert(1)>', '<html><body onload=alert(1)>',
  '[x](<javascript:alert(1)>)', '[x](<data:text/html,x>)', '[x]( <javascript:alert(1)> )', '- <script>alert(1)</script>', '> <script>alert(1)</script>', '1. <img src=x onerror=alert(1)>', '**<script>alert(1)</script>**', '*<img src=x onerror=alert(1)>*', '# <script>alert(1)</script>', '# <img src=x onerror=alert(1)>', '`<script>alert(1)</script>`', '[<script>alert(1)</script>](u)', '![<script>alert(1)</script>](u)', '![a](<script>alert(1)</script>)', '[a](u "<script>alert(1)</script>")', '[a](u "\\"><script>alert(1)</script>")', '| a |\n| - |\n| <img src=x onerror=alert(1)> |', 'a\n<script>alert(1)</script>\nb', 'a\n\n<script>alert(1)</script>\n\nb', '<div>\n<script>alert(1)</script>\n</div>', '<div>\n\n<script>alert(1)</script>\n\n</div>', '<p>a</p><script>alert(1)</script><p>b</p>',
  '<script><script>alert(1)</script></script>', '<scrip<script>t>alert(1)</script>', '<div><div><div><script>alert(1)</script></div></div></div>', '<iframe srcdoc="<script>alert(1)</script>"></iframe>', '<div><iframe src="javascript:alert(1)"></iframe></div>',
]

// ---- sizes and depths `main` bounds

const BIG = [
  '> '.repeat(40) + 'deep', '> '.repeat(255) + 'deep', '> '.repeat(256) + 'deep', '> '.repeat(257) + 'deep', '> '.repeat(300) + 'deep', '> '.repeat(5000) + 'deep',
  '- '.repeat(40) + 'deep', '- '.repeat(256) + 'deep', '- '.repeat(257) + 'deep', '- '.repeat(5000) + 'deep', '1. '.repeat(300) + 'deep',
  '  - a\n'.repeat(1) + [...Array(300).keys()].map((i) => ' '.repeat(i * 2) + '- n').join('\n'),
  '**'.repeat(10) + 'x' + '**'.repeat(10), '*'.repeat(255) + 'x' + '*'.repeat(255), '*'.repeat(257) + 'x' + '*'.repeat(257), '_'.repeat(300) + 'x' + '_'.repeat(300), '~~'.repeat(200) + 'x' + '~~'.repeat(200),
  '**_'.repeat(30) + 'x' + '_**'.repeat(30), '*a **b '.repeat(100), '[' .repeat(100) + 'x' + '](u)'.repeat(100), '['.repeat(300) + 'x' + ']'.repeat(300), '['.repeat(300), ']'.repeat(300), '('.repeat(300), '![['.repeat(100), '[a](' + '('.repeat(200) + ')'.repeat(200) + ')',
  '`'.repeat(200), '``a'.repeat(100), '`a'.repeat(1000), '*a '.repeat(2000), '**a '.repeat(2000), '_a '.repeat(2000), '~~a '.repeat(2000), '[a '.repeat(2000), '![a '.repeat(2000), '<'.repeat(500), '>'.repeat(500), '&'.repeat(500), '&amp;'.repeat(500), '&#'.repeat(500), '\\'.repeat(500),
  '<div>\n'.repeat(100), '<div>'.repeat(100), '<div>'.repeat(300) + 'x' + '</div>'.repeat(300), '<script>'.repeat(100), '<!--'.repeat(100), '<a '.repeat(100), '<a>'.repeat(300), '<p>'.repeat(500), '<b>'.repeat(500) + 'x', '<a href="'.repeat(200), '<img '.repeat(300), '<scr'.repeat(300) + 'ipt>', '<script'.repeat(300), '</script>'.repeat(300), '<style>'.repeat(200), '<div onclick='.repeat(200),
  '<div>' + '<script>x</script>'.repeat(200) + '</div>', '<div>' + '<img src=x onerror=y>'.repeat(200) + '</div>', '<div>' + '<a href="javascript:x">l</a>'.repeat(200) + '</div>', '<div>' + '\u0130'.repeat(500) + '<script>x</script></div>', '<div>' + '<!-- -->'.repeat(300) + '<script>x</script></div>',
  'word '.repeat(2000), 'line\n'.repeat(500), 'a'.repeat(20000), ' '.repeat(2000) + 'x', 'x' + ' '.repeat(2000) + 'y', 'x  \n'.repeat(500), '# h\n\n'.repeat(300), '- a\n'.repeat(500), '1. a\n'.repeat(500), '- [ ] a\n'.repeat(300), '**a** '.repeat(500), '`a` '.repeat(500), '[a](u) '.repeat(500), '![a](u) '.repeat(300), '> a\n'.repeat(300),
  '| a |\n| - |\n'.repeat(50) + '| x |\n'.repeat(200), '| a | b |\n| - | - |\n' + '| 1 | 2 |\n'.repeat(500), '|' + ' a |'.repeat(200) + '\n|' + ' - |'.repeat(200) + '\n|' + ' x |'.repeat(200), '| a |\n| - |\n' + '| x |\n'.repeat(2000),
  '```\n' + 'code\n'.repeat(1000) + '```', '```\n'.repeat(500), '~~~\n'.repeat(500), '    code\n'.repeat(500), '<div>' + 'x'.repeat(12000) + '</div>', '<p>' + 'x'.repeat(20000) + '</p>', 'https://a.test/' + 'x'.repeat(20000), 'www.' + 'a.'.repeat(5000) + 'test', 'a@'.repeat(2000), '😀'.repeat(5000), '\u0130'.repeat(5000), 'é'.repeat(8000),
  '# ' + 'x'.repeat(5000), '> ' + 'x'.repeat(5000), '- ' + 'x'.repeat(5000), '---\n'.repeat(300), '***\n'.repeat(300), '\n'.repeat(5000) + 'x', 'x' + '\n'.repeat(5000) + 'y', '\r\n'.repeat(2000), '\t'.repeat(3000) + 'x',
]

// ---- mixtures

const PIECES = [
  '# ', '## ', '- ', '* ', '+ ', '1. ', '2) ', '> ', '- [ ] ', '- [x] ', '**', '*', '_', '__', '~~', '~', '`', '``', '```', '```js\n', '~~~', '[', ']', '(', ')', '![', '](', ']: ', '<', '>', '</', '/>', '=', '"', "'", '\\', '&', '&amp;', '&lt;', '&#106;', '&#x6A;', '&colon;', ';', ':', '#', '!',
  'text', 'word', 'a', 'b', ' ', '  ', '   ', '    ', '\t', '\n', '\n\n', '\r\n', '\u00a0', '\u0130', '\u212a', 'é', '日本', '🎉', '\u200b', '\ufeff',
  '|', '| - |', '| a | b |', '|---|---|', ':-:', '---', '***', '___', '===',
  '<div>', '</div>', '<p>', '</p>', '<span>', '</span>', '<b>', '</b>', '<br>', '<hr>', '<a href="u">', '</a>', '<a href=javascript:x>', '<img src=x onerror=y>', '<img src="a.png">', '<script>', '</script>', '<style>', '</style>', '<svg>', '</svg>', '<svg onload=x>', '<iframe src=x>', '</iframe>', '<form>', '</form>', '<object>', '<embed>', '<base>', '<meta>', '<!-- ', ' -->', '<![CDATA[', ']]>', '<?', '?>', ' onclick=x', ' onerror="y"', ' href="javascript:x"', ' src="data:x"', ' style="x"',
  'https://a.test', 'http://a.test/p', 'www.a.test', 'a@b.co', 'javascript:alert(1)', 'data:text/html,x', 'vbscript:x',
]
const generate = (count, max) => Array.from({ length: count }, () => Array.from({ length: 1 + next(max) }, () => pick(PIECES)).join(''))

// ---- the corpus

const cases = []
const seen = new Set()
const add = (input) => {
  if (seen.has(input)) return
  seen.add(input)
  cases.push({ input, ...answer(input) })
}

for (const input of [...SPEC, ...COMMONMARK, ...GFM, ...BLOCKS, ...INLINES, ...MIXED, ...BIG]) add(input)
for (const input of generate(2200, 14)) add(input)
for (const input of generate(500, 40)) add(input)
// Each piece of the lists in the context of the others: in a paragraph, a quote, a list item, a table cell, a heading, a link.
const CONTEXTS = [(s) => `text ${s} text`, (s) => `> ${s}`, (s) => `- ${s}`, (s) => `1. ${s}`, (s) => `| a |\n| - |\n| ${s} |`, (s) => `# ${s}`, (s) => `[${s}](u)`, (s) => `**${s}**`, (s) => `<div>${s}</div>`, (s) => `a\n\n${s}\n\nb`]
for (const input of [...MIXED, ...INLINES].filter((s) => s.length < 200 && !s.includes('\n')))
  add(CONTEXTS[next(CONTEXTS.length)](input))

const lines = cases.map((entry) => JSON.stringify(entry))
process.stdout.write(`[\n${lines.join(',\n')}\n]\n`)
