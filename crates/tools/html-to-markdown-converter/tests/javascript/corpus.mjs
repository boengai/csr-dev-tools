// The answers of `main`'s HTML ↔ Markdown Tool that tool-html-to-markdown-converter is held to
// (tests/javascript.rs). `main` runs both conversions in the `markdown` wasm package
// (src/wasm/markdown.ts: `markdownToHtml` and `htmlToMarkdown`, over `markdown_to_html` and
// `html_to_markdown`), so this loads that package as `wasm-pack build wasm/crates/markdown
// --target nodejs` makes it, and asks it what `HtmlToMarkdownConverter.tsx` asks (`compute`).
// The output of Markdown → HTML is shown as text in a code block, never inserted into the page.
// Regenerate the corpus with Node, from a checkout of `main`:
//   wasm-pack build wasm/crates/markdown --target nodejs --out-dir /tmp/pkg-markdown
//   node crates/tools/html-to-markdown-converter/tests/javascript/corpus.mjs /tmp/pkg-markdown \
//     > crates/tools/html-to-markdown-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const require = createRequire(import.meta.url)
const markdown = require(resolve(process.argv[2], 'markdown.js'))

// `HtmlToMarkdownConverter.tsx`'s `compute`, behind `CodecShell`'s `isEmpty`: a blank source is
// not converted. A conversion that throws would be a trap of the wasm module, which poisons it
// for every later call, so the corpus holds none.
const answer = (mode, source) => {
  if (source.trim().length === 0) return { blank: true }
  const text = mode === 'html-to-markdown' ? markdown.html_to_markdown(source) : markdown.markdown_to_html(source)
  return { ok: true, text }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261209
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// ---- Markdown → HTML

const MD_CASES = [
  // headings
  '# Hello', '## Hello', '### Hello', '#### Hello', '##### Hello', '###### Hello', '####### Seven', '#Hello', '# Hello #', '## Hello ##', '# Hello ### x', '#', '##', '# ', '#\tTab', '  # Indented', '   # Three', '    # Four', '# **bold** heading', '# `code` heading', '# [link](u) heading', '# a\n# b\n# c', '# a\nb', 'a\n# b\nc', 'Setext\n======', 'Setext\n------',
  // paragraphs and line breaks
  'This is a paragraph.', 'one\ntwo', 'one\n\ntwo', 'one\n\n\n\ntwo', 'one  \ntwo', 'one\\\ntwo', 'one   \ntwo', ' leading space', 'trailing space ', '\ttab', 'a\tb', '  two\n  lines  ', 'line one\r\nline two', 'line one\rline two', 'a\n\n\nb\n\n\n\nc', 'x\n\n',
  // emphasis
  '**bold**', '__bold__', '*italic*', '_italic_', '***both***', '___both___', '**bold *nested* bold**', '*italic **nested** italic*', '~~strike~~', '~~~~', '**unclosed', '*unclosed', '_unclosed', '~~unclosed', '**', '*', '_', '~~', '****', '**a**b**c**', 'a**b**c', 'a*b*c', 'a_b_c', 'snake_case_name', '2 * 3 * 4', '2*3*4', 'a ** b ** c', '**bold**text**bold**', '*a*b*c*', '_a_b_c_', '*a **b** c*', '**a *b* c**', '\\*escaped\\*', '\\_escaped\\_', '\\\\', 'a \\ b', '*a\nb*', '**a\nb**', '**a**\n**b**',
  // code
  '`code`', '`` code ``', '`` ` ``', '``` code ```', '` a `', '`  a  `', '`a', 'a`', '``a`', '`a``', '`a` and `b`', '`<b>bold</b>`', '`&amp;`', '`<script>alert(1)</script>`', '`` a`b ``', '`a\nb`',
  '```\ncode\n```', '```js\nconst a = 1\n```', '```rust\nfn main() {}\n```', '```js x\ncode\n```', '```\n<script>alert(1)</script>\n```', '```\n&amp; < >\n```', '```<b>\nx\n```', '```js"><script>alert(1)</script>\nx\n```', '~~~\ncode\n~~~', '~~~py\nx\n~~~', '````\n```\nx\n```\n````', '```\nunclosed', '```\n', '```', '``', '```\n\n\n```', '```\n  indented\n```', '```\na\n\nb\n```', '   ```\n   x\n   ```', '    ```\n    x', 'text\n```\ncode\n```\ntext', '```\n```', '```js\n```',
  '    indented code', '    a\n    b', '    a\n\n    b', '\tcode', '    <b>x</b>', '    a\nb', 'para\n    not code', '    code\n\npara',
  // blockquotes
  '> quote', '> a\n> b', '> a\n\n> b', '> a\nlazy', '>no space', '>', '> ', '> > nested', '> > > deep', '> # heading', '> - item', '> `code`', '> **bold**', '> a\n>\n> b', '> ```\n> code\n> ```', '>\n> a', '  > indented', '> a\n> # b', '> 1. one\n> 2. two',
  // lists
  '- a', '- a\n- b', '* a\n* b', '+ a\n+ b', '- a\n* b', '- a\n\n- b', '-', '- ', '-a', '- [ ] todo', '- [x] done', '- [X] done', '- [ ] a\n- [x] b', '- [] no', '- [ ]no', '* [ ] a', '1. a', '1. a\n2. b', '3. a\n4. b', '0. zero', '10. ten', '1) paren', '1.no space', '1. a\n1. b\n1. c', '2. a\n1. b', '99999999999. big', '4294967295. max', '4294967296. over', '- a\n  - b', '- a\n    - b', '1. a\n   - b', '- a\n  b', '- a\n\n  b', '- **bold** item', '- `code` item', '- [link](u) item', '- a\n- b\n\npara', 'para\n- a', 'para\n1. a', 'para\n2. a', '- a\nlazy', '* * *', '- - -', '1. a\n\n2. b', '- a\n---', '  - indented', '   - three', '    - four',
  // thematic breaks
  '---', '***', '___', '- - -', '* * *', '_ _ _', '--', '----------', '---\ntext', 'text\n---', '***bold***', '--- x', ' ---', '    ---',
  // links
  '[text](https://example.com)', '[text](https://example.com "title")', '[text]()', '[](u)', '[]()', '[text]', '[text] (u)', '[text](u', '[text(u)', '[a [b] c](u)', '[a](u(v))', '[a](u(v)w)', '[a](<u v>)', '[a](u v)', '[a](  u  )', '[a]( u )', '[**bold**](u)', '[`code`](u)', '[a](u) [b](v)', '[a](u)[b](v)', '[a]\n(u)', '[a](u\nv)', '[a](relative/path)', '[a](../up)', '[a](/abs)', '[a](#anchor)', '[a](?q=1&r=2)', '[a](u?x=<>"\')', '[a](&amp;)', '[a](a&b)', '[a](a"b)', "[a](a'b)", '<https://example.com>', '<http://a.b/c?d=e&f=g>', '<a@b.co>', '<not a link>', '<a b>', '<>', '< >', '<http://a b>', '<a@b', 'https://example.com', 'a https://example.com b', '[a](javascript:alert(1))', '[a](JavaScript:alert(1))', '[a]( javascript:alert(1))', '[a](java\tscript:alert(1))', '[a](java\nscript:alert(1))', '[a](&#106;avascript:alert(1))', '[a](&#x6A;avascript:alert(1))', '[a](javascript&colon;alert(1))', '[a](vbscript:x)', '[a](data:text/html,<script>alert(1)</script>)', '[a](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)', '[a](DATA:x)', '[a](\u0001javascript:x)', '[a]( javascript:x)', '[a](jav&#x09;ascript:x)', '[a](javascript&#58;x)', '[a](" onclick="alert(1))', '[a](x" onmouseover="alert(1))', '[a](x\'onclick=\'y)', '<javascript:alert(1)>', '<javascript://x%0aalert(1)>', '[a](https://a.test/path_(x)_y)', '[a](https://a.test/ "t \\" q")',
  // images
  '![alt](src.png)', '![alt](src.png "title")', '![](src.png)', '![alt]()', '![alt]', '![alt](src', '!', '![a](u)![b](v)', '![**bold**](u)', '![a [b] c](u)', '![alt](https://example.com/a b.png)', '![alt](relative/img.png)', '![alt](javascript:alert(1))', '![alt](JAVASCRIPT:alert(1))', '![alt](data:image/svg+xml,<svg onload=alert(1)>)', '![alt](data:image/png;base64,AAAA)', '![alt](x" onerror="alert(1))', '![x" onerror="alert(1)](u)', '![alt](&#106;avascript:x)', '![a](u) text ![b](v)', '[![a](u)](v)', '[![a](u)](javascript:alert(1))',
  // tables
  '| a | b |\n| - | - |\n| 1 | 2 |', '| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |', 'a | b\n- | -\n1 | 2', '|a|b|\n|-|-|\n|1|2|', '| a |\n| - |\n| 1 |', '| a | b |\n| - | - |', '| a | b |\n| :- | -: |\n| 1 | 2 |', '| a | b |\n| :-: | --- |\n| 1 | 2 |', '| a | b |\n| - | - |\n| 1 |', '| a | b |\n| - | - |\n| 1 | 2 | 3 |', '| a | b |\n| - | - |\n| **x** | `y` |', '| a | b |\n| - | - |\n| [l](u) | ![i](v) |', '| a | b |\n| - | - |\n| <b> | </b> |', '| a | b |\n| - | - |\n\ntext', '| a | b |\n| - | - |\n| 1 | 2 |\ntext', '| a | b |\n| x | y |', '|a|\n|-|', 'a|b\n-|-', '| a | b |\n| - |', '| | |\n| - | - |\n| | |', '| a \\| b | c |\n| - | - |\n| 1 | 2 |', '| a | b |\n| - | - |\n| 1 | 2 |\n\n| c | d |\n| - | - |\n| 3 | 4 |',
  // raw HTML blocks and inline HTML
  '<div>x</div>', '<div>\nx\n</div>', '<div>\n\nx\n\n</div>', '<div class="a" id="b">x</div>', '<div>a<b>b</b></div>', '<p>para</p>', '<p>a</p>\n<p>b</p>', '<span>inline</span>', 'text <b>bold</b> text', 'text <i>it</i>', '<b>bold</b>', '<br>', 'a<br>b', 'a <br/> b', '<hr>', '<img src="a.png">', '<img src="a.png" alt="x">', '<a href="u">l</a>', '<table><tr><td>x</td></tr></table>', '<pre>\n  x\n</pre>', '<pre><code>x</code></pre>', '<textarea>a</textarea>', '<textarea>a<b>b</textarea>', '<title>t</title>', '<!-- comment -->', '<!-- a\nb -->', 'a <!-- c --> b', '<!-->', '<!--->', '<!-- unclosed', '<![CDATA[x]]>', '<?php echo 1 ?>', '<!DOCTYPE html>', '<html><body><p>x</p></body></html>', '<div>x', '<div', '<', '<>', '< div>', '<div >x</div >', '<DIV>x</DIV>', '<Div>x</dIv>', '<div/>x', '<div/ >x', '</div>', '</div>x', '</div>\n*foo*', '<div><div><div>deep</div></div></div>', '<ul><li>a</li><li>b</li></ul>', '<ol><li>a</li></ol>', '<custom-element>x</custom-element>', '<x-y a="1">z</x-y>', '<my:tag>x</my:tag>', '<div>&amp; &lt; &gt; &quot; &#39; &nbsp;</div>', '<div>é日本🎉</div>',
  // entities and escaping of markup characters
  '&amp;', '&lt;', '&gt;', '&quot;', '&#39;', '&#x27;', '&nbsp;', '&copy;', '&unknown;', '&', 'a & b', 'a && b', 'a &amp b', '&#65;', '&#x41;', '&#0;', '&#xD800;', '<', '>', 'a < b', 'a > b', 'a < b > c', '"quoted"', "it's", '1 < 2 && 3 > 2', '<3', '</3', 'a<b', 'a<b>c', 'x<y', 'if (a < b) { c() }', '\\<b\\>', '\\<script\\>', '\\[a\\](u)', '\\`a\\`', '\\# a', '\\- a', '\\> a', '\\1. a', '\\!\\[a\\](u)', '\\&amp;', 'a\\*b\\*c', 'a\\_b\\_c', '\\~~a\\~~',
  // unicode and whitespace
  'é', '日本語', '🎉', '🎉🎉🎉', 'İstanbul', 'ß', 'ǅ', 'İ', 'K', ' ', 'a b', 'a b', 'a​b', '​', 'á', '‮', '﻿# bom', '# é', '**é**', '[é](ü)', '`日本`', '> 日本', '- 🎉', '| é |\n| - |\n| ü |', '\u0000', 'a\u0000b', '\u000b', '\u000c', 'a\u000cb', ' ', 'a b', '\u0085', '\r', '\r\n', '\n', '\t', '   ',
  // mixed documents
  '# Title\n\nSome **bold** and *italic* text with `code`.\n\n- one\n- two\n  - nested\n\n1. first\n2. second\n\n> quote\n\n```js\nconst a = 1\n```\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n[link](https://example.com) ![img](a.png)\n\n---\n\nEnd.',
  '# Hello\n\nThis is **bold** text.', '# Heading\n\nParagraph with [a link](https://a.test).\n\n## Sub\n\n- [ ] one\n- [x] two\n',
  'Intro\n\n<div class="note">\n\n**Markdown** inside\n\n</div>\n\nOutro',
  'Line one\nLine two  \nLine three\\\nLine four',
]

// ---- HTML → Markdown

const HTML_CASES = [
  // headings and paragraphs
  '<h1>Hello</h1>', '<h2>Hello</h2>', '<h3>Hello</h3>', '<h4>Hello</h4>', '<h5>Hello</h5>', '<h6>Hello</h6>', '<h7>Seven</h7>', '<H1>Upper</H1>', '<h1></h1>', '<h1> </h1>', '<h1>a</h1><h2>b</h2>', '<h1>a <b>b</b> c</h1>', '<h1 id="x" class="y">a</h1>', '<h1>a\nb</h1>', '<h1>a<br>b</h1>', '<h1>a</h2>', '<h1>unclosed', '<p>para</p>', '<p>a</p><p>b</p>', '<p>a</p>\n<p>b</p>', '<p>a\nb</p>', '<p>a   b</p>', '<p>  a  </p>', '<p></p>', '<p>a<p>b', '<p>a<b>b</b>c</p>', '<p>é日本🎉</p>', 'plain text', '  plain  text  ', 'a\nb', 'a\n\n\nb', 'text <b>bold</b> text',
  // inline
  '<strong>bold</strong>', '<b>bold</b>', '<em>italic</em>', '<i>italic</i>', '<del>gone</del>', '<s>gone</s>', '<strike>gone</strike>', '<u>under</u>', '<mark>marked</mark>', '<small>s</small>', '<sup>1</sup>', '<sub>2</sub>', '<span>span</span>', '<b>a</b><i>b</i>', '<b><i>both</i></b>', '<i><b>both</b></i>', '<b>a <i>b</i> c</b>', '<b></b>', '<b> </b>', '<b>a</b> <b>b</b>', '<strong><em>x</em></strong>', '<b>unclosed', '<b>a<b>b</b>c', '<code>code</code>', '<code>a <b>b</b></code>', '<code>a&lt;b</code>', '<code> a </code>', '<code></code>', '<code>a`b</code>', '<kbd>k</kbd>', '<samp>s</samp>', '<tt>t</tt>',
  '<br>', '<br/>', '<br />', 'a<br>b', 'a<br/>b<br>c', '<p>a<br>b</p>', '<BR>', 'a <br> b',
  // links and images
  '<a href="https://example.com">link</a>', '<a href="https://example.com" title="t">link</a>', '<a href="">x</a>', '<a>no href</a>', '<a href>bare</a>', "<a href='u'>single</a>", '<a href=u>unquoted</a>', '<a href=u v>unquoted space</a>', '<a href="u v">space</a>', '<a href="u(v)">paren</a>', '<a href="u)">close paren</a>', '<a href="a&amp;b">amp</a>', '<a href="a&b">raw amp</a>', '<a href="a&quot;b">quot</a>', '<a href="/abs">a</a>', '<a href="rel/path">a</a>', '<a href="#x">a</a>', '<a href="?q=1">a</a>', '<a href="u"><b>bold</b></a>', '<a href="u"><img src="i.png" alt="x"></a>', '<a href="u">a</a><a href="v">b</a>', '<a href="u">a <a href="v">b</a></a>', '<a href="u">unclosed', '<A HREF="u">Upper</A>', '<a href="u" href="v">dup</a>', '<a href="javascript:alert(1)">x</a>', '<a href="JavaScript:alert(1)">x</a>', '<a href="  javascript:alert(1)">x</a>', '<a href="java&#x09;script:alert(1)">x</a>', '<a href="&#106;avascript:alert(1)">x</a>', '<a href="vbscript:x">x</a>', '<a href="data:text/html,<script>alert(1)</script>">x</a>', '<a href="x" onclick="alert(1)">x</a>', '<a href="x" onmouseover=alert(1)>x</a>',
  '<img src="a.png">', '<img src="a.png" alt="alt">', '<img alt="alt">', '<img src="a.png" alt="">', '<img src="a.png" title="t">', '<img src=a.png alt=b>', "<img src='a.png' alt='b'>", '<img src="a b.png">', '<img src="a(b).png">', '<img/>', '<img>', '<img src="a.png" alt="a&amp;b">', '<img src="a.png" alt="a]b">', '<img src="javascript:alert(1)">', '<img src="data:image/png;base64,AAAA" alt="x">', '<img src="x" onerror="alert(1)">', '<img src=x onerror=alert(1)>', '<IMG SRC="a.png" ALT="b">', '<img src="a.png" alt="x" src="b.png">',
  // code blocks
  '<pre>code</pre>', '<pre>a\n  b\n    c</pre>', '<pre><code>code</code></pre>', '<pre><code class="language-js">const a = 1</code></pre>', '<pre><code class="language-rust x">fn main() {}</code></pre>', '<pre><code class="lang-js">x</code></pre>', '<pre><code class="hljs language-py">x</code></pre>', '<pre><code>a\nb</code></pre>', '<pre><code>a &lt;b&gt; &amp; c</code></pre>', '<pre>a &lt;b&gt;</pre>', '<pre></pre>', '<pre><code></code></pre>', '<pre>\n\n</pre>', '<pre><b>bold</b> text</pre>', '<pre><code>a</code><code>b</code></pre>', '<pre>unclosed', '<pre><code>x</pre>', '<p>before</p><pre>code</pre><p>after</p>', 'before<pre>code</pre>after', '<pre>a\n\n\nb</pre>', '<pre>trailing   \n  </pre>',
  // lists
  '<ul><li>a</li><li>b</li></ul>', '<ul>\n<li>a</li>\n<li>b</li>\n</ul>', '<ol><li>a</li><li>b</li></ol>', '<ol>\n<li>a</li>\n<li>b</li>\n</ol>', '<ol><li>a</li></ol>', '<ol start="3"><li>a</li></ol>', '<ul><li>a<ul><li>b</li></ul></li></ul>', '<ul><li>a<ul><li>b<ul><li>c</li></ul></li></ul></li></ul>', '<ol><li>a<ol><li>b</li></ol></li></ol>', '<ul><li>a<ol><li>b</li></ol></li></ul>', '<ol><li>a<ul><li>b</li></ul></li></ol>', '<ul><li><p>a</p></li><li><p>b</p></li></ul>', '<ul><li>a<p>b</p></li></ul>', '<ul><li><b>a</b></li></ul>', '<ul><li><a href="u">l</a></li></ul>', '<ul><li><code>c</code></li></ul>', '<ul><li></li></ul>', '<ul></ul>', '<ol></ol>', '<ul><li>a</ul>', '<ul><li>a<li>b</ul>', '<li>orphan</li>', '<li>a</li><li>b</li>', '<ul>text<li>a</li></ul>', '<ul><li>a</li>text</ul>', '<ol>text<li>a</li></ol>', '<ol><li>a</li> <li>b</li></ol>', '<ol> <li>a</li> <li>b</li> </ol>', '<ul><li><input type="checkbox"> todo</li></ul>', '<ul><li><input type="checkbox" checked> done</li></ul>', '<ul><li><input type="checkbox" checked="checked"> done</li><li><input type="checkbox"> todo</li></ul>', '<ul><li><input type="text"> x</li></ul>', '<input type="checkbox">', '<input type="checkbox" checked>', '<input>', '<ul><li>a<br>b</li></ul>', '<ul><li>a\nb</li></ul>', '<ul><li><pre>code</pre></li></ul>', '<ul><li><blockquote>q</blockquote></li></ul>', '<ul><li><h2>h</h2></li></ul>', '<dl><dt>t</dt><dd>d</dd></dl>',
  // blockquotes
  '<blockquote>quote</blockquote>', '<blockquote><p>quote</p></blockquote>', '<blockquote><p>a</p><p>b</p></blockquote>', '<blockquote>a<br>b</blockquote>', '<blockquote><blockquote>nested</blockquote></blockquote>', '<blockquote><ul><li>a</li></ul></blockquote>', '<blockquote><pre>code</pre></blockquote>', '<blockquote><h1>h</h1></blockquote>', '<blockquote></blockquote>', '<blockquote> </blockquote>', '<blockquote>unclosed', '<blockquote>a</blockquote><blockquote>b</blockquote>', '<p>a</p><blockquote>q</blockquote><p>b</p>', '<blockquote><b>bold</b> text</blockquote>', '<blockquote>line1\nline2</blockquote>',
  // tables
  '<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>John</td><td>30</td></tr></tbody></table>', '<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>', '<table><tr><td>a</td><td>b</td></tr><tr><td>1</td><td>2</td></tr></table>', '<table><tbody><tr><td>a</td></tr></tbody></table>', '<table><thead><tr><th>a</th></tr></thead></table>', '<table><thead><tr><th>a</th></tr><tr><th>b</th></tr></thead><tbody><tr><td>1</td></tr></tbody></table>', '<table><tfoot><tr><td>f</td></tr></tfoot></table>', '<table><thead><tr><th>h</th></tr></thead><tbody><tr><td>b</td></tr></tbody><tfoot><tr><td>f</td></tr></tfoot></table>', '<table></table>', '<table><tr></tr></table>', '<table><tr><td></td></tr></table>', '<table><tr><td>a<br>b</td></tr></table>', '<table><tr><td><b>a</b></td><td><a href="u">l</a></td></tr></table>', '<table><tr><td>a|b</td></tr></table>', '<table><caption>c</caption><tr><td>a</td></tr></table>', '<table><tr><th>a</th></tr><tr><td>1</td><td>2</td></tr></table>', '<table><tr><td>a</td></tr><tr><th>b</th></tr></table>', '<table><tr><td>x', '<table><tr><td>a</td></tr></table><p>after</p>', '<p>before</p><table><tr><td>a</td></tr></table>', '<table><tr><td>a</td><td>b</td></tr><tr><td>c</td></tr></table>', '<table><colgroup><col></colgroup><tr><td>a</td></tr></table>', '<table><tr><td colspan="2">a</td></tr></table>', '<table><tr><td><table><tr><td>in</td></tr></table></td></tr></table>', '<table><tr><td>\n  spaced\n</td></tr></table>',
  // hr and misc block
  '<hr>', '<hr/>', '<hr />', 'a<hr>b', '<p>a</p><hr><p>b</p>', '<div>div</div>', '<div>a</div><div>b</div>', '<div><p>a</p></div>', '<section><h1>t</h1><p>p</p></section>', '<article>a</article>', '<header>h</header>', '<footer>f</footer>', '<nav><a href="u">n</a></nav>', '<main>m</main>', '<figure><img src="a.png" alt="x"><figcaption>c</figcaption></figure>', '<details><summary>s</summary>d</details>', '<center>c</center>', '<font color="red">f</font>', '<center><font>x</font></center>', '<body><p>x</p></body>', '<html><head><title>T</title></head><body><h1>H</h1></body></html>', '<!DOCTYPE html><html><body>x</body></html>', '<head><title>t</title><meta charset="utf-8"></head>', '<link rel="stylesheet" href="a.css">', '<meta name="x" content="y">', '<base href="/">', '<embed src="x">', '<iframe src="x">frame</iframe>', '<object data="x">obj</object>', '<video src="v"></video>', '<audio src="a"></audio>', '<canvas>c</canvas>', '<form><input name="a"><button>b</button></form>', '<select><option>o</option></select>', '<button>b</button>', '<label>l</label>', '<svg><circle r="1"/></svg>', '<math><mi>x</mi></math>',
  // entities and whitespace
  '&amp;', '&lt;', '&gt;', '&quot;', '&apos;', '&nbsp;', '&copy;', '&#65;', '&#x41;', '&#0;', '&unknown;', '&amp', '&lt', '&', 'a & b', 'a &amp; b', '&amp;amp;', '&amp;lt;', '&lt;b&gt;', '&lt;script&gt;alert(1)&lt;/script&gt;', '<p>&amp; &lt; &gt; &quot; &apos; &nbsp;</p>', '<p>a&nbsp;&nbsp;b</p>', '<p>a&nbsp;b</p>', '&;', '&#;', '&#x;', '&amp;;', '&ampamp;', '&thisisaveryveryverylongentityname;', '<p title="a&amp;b">t</p>', '<p>1 < 2</p>', '<p>a < b > c</p>', '<p>a<b</p>', '<', '<>', '< >', '<3', 'a<3b', '</', '</>', '<//>', '<a<b>', '<<b>>',
  '<p>a   b</p>', '<p>a\tb</p>', '<p>a\nb</p>', '<p>a\r\nb</p>', '<p>a b</p>', '<p>a b</p>', '<p>  lead</p>', '<p>trail  </p>', '<b> a </b>', '<b>a </b>b', 'a<b> b</b>', '<span> </span>', '<p>a</p> <p>b</p>', '<p>a</p>\n\n\n<p>b</p>', '   ', '\n', '<p> </p>',
  // unicode
  '<p>é</p>', '<p>日本語</p>', '<p>🎉</p>', '<p>İ</p>', '<p>ß</p>', '<p>K</p>', '<h1>日本</h1>', '<a href="é">ü</a>', '<img alt="🎉" src="日本.png">', '<ul><li>日本</li></ul>', '<pre>日本\n🎉</pre>', '<p>\u0000</p>', '<p>a\u0000b</p>', '<p>‮</p>', '<p>﻿</p>', '﻿<h1>bom</h1>',
  // xss payloads read as HTML (converted as text, never run)
  '<script>alert(1)</script>', '<SCRIPT>alert(1)</SCRIPT>', '<script src="x"></script>', '<script>', '<script/>', 'a<script>alert(1)</script>b', '<p>a</p><script>alert(1)</script><p>b</p>', '<style>body{display:none}</style>', '<noscript>x</noscript>', '<style>a</style>text', '<img src=x onerror=alert(1)>', '<img src="x" onerror="alert(1)">', '<body onload=alert(1)>', '<svg onload=alert(1)>', '<svg/onload=alert(1)>', '<svg><script>alert(1)</script></svg>', '<math><mtext><script>alert(1)</script></mtext></math>', '<iframe src="javascript:alert(1)"></iframe>', '<iframe srcdoc="<script>alert(1)</script>"></iframe>', '<object data="javascript:alert(1)"></object>', '<embed src="javascript:alert(1)">', '<a href="javascript:alert(1)">x</a>', '<a href=javascript:alert(1)>x</a>', '<a href=" javascript:alert(1)">x</a>', '<form action="javascript:alert(1)"><button>x</button></form>', '<div onclick="alert(1)">x</div>', '<div onmouseover="alert(1)" style="x">x</div>', '<p onclick=alert(1)>x</p>', '<input onfocus=alert(1) autofocus>', '<details open ontoggle=alert(1)>', '<marquee onstart=alert(1)>', '<video><source onerror=alert(1)>', '<scr<script>ipt>alert(1)</scr</script>ipt>', '<<script>script>alert(1)<</script>/script>', '<scr\u0000ipt>alert(1)</scr\u0000ipt>', '<img src="x" alt="<script>alert(1)</script>">', '<a href="x" title="<script>alert(1)</script>">t</a>', '<p title=">"><script>alert(1)</script></p>', '<p title=\'">\'><img src=x onerror=alert(1)></p>', '<!--<script>alert(1)</script>-->', '<!-- --><script>alert(1)</script>', '<![CDATA[<script>alert(1)</script>]]>', '<?xml ?><script>alert(1)</script>', '<textarea></textarea><script>alert(1)</script>', '<title></title><script>alert(1)</script>', '<xmp><script>alert(1)</script></xmp>', '<plaintext><script>alert(1)</script>', '<base href="javascript:alert(1)//">', '<meta http-equiv="refresh" content="0;url=javascript:alert(1)">', '<link rel="import" href="x">', '<b <script>alert(1)</script>>x</b>', '<b/onclick=alert(1)>x</b>', '<a href="x"onclick="alert(1)">x</a>', '<img src=x:x onerror=alert(1)//>',
  // nested and malformed
  '<div><div><div>x</div></div></div>', '<div><p>a<div>b</div></p></div>', '<b><i>a</b></i>', '<b><i>a</i>', '<i>a</b>', '</b>x', 'x</b>', '</p>', '<p>a</p></p>', '<ul><ul><li>a</li></ul></ul>', '<ul><li>a</ul></li>', '<table><td>a</td></table>', '<div><span>a</div></span>', '<a href="u"><div>block in inline</div></a>', '<p><p><p>x', '<b><b><b>x</b></b></b>', '<x><y><z>deep</z></y></x>', '<a b="c" d>t</a>', '<a b=">">t</a>', '<a b=\'"\'>t</a>', '<a b="unclosed>t</a>', '<a b=\'unclosed>t</a>', '<a = b>t</a>', '<a ==>t</a>', '<a b=c=d>t</a>', '<a b= c>t</a>', '<a b =c>t</a>', '<a\nb="c"\n>t</a>', '<a\tb="c">t</a>', '<a/b>t</a>', '<a b/>t', '<br/ >', '<br class="x"/>', '<input/>', '<p/>text', '<div/>text', '<b/>text',
  // large but bounded
  '<ul>' + '<li>item</li>'.repeat(200) + '</ul>', '<ol>' + '<li>item</li>'.repeat(200) + '</ol>', '<p>' + 'word '.repeat(500) + '</p>', '<table>' + '<tr><td>a</td><td>b</td></tr>'.repeat(100) + '</table>', '<div>'.repeat(60) + 'deep' + '</div>'.repeat(60), '<blockquote>'.repeat(40) + 'deep' + '</blockquote>'.repeat(40), '<ul><li>'.repeat(40) + 'deep' + '</li></ul>'.repeat(40), '<b>'.repeat(60) + 'x' + '</b>'.repeat(60), '<p>x</p>'.repeat(300), 'text '.repeat(1000), '<a href="u">'.repeat(30) + 'x' + '</a>'.repeat(30),
]

const MD_BOUNDED = [
  '> '.repeat(40) + 'deep', '> '.repeat(100) + 'deep', '- a\n'.repeat(300), '1. a\n'.repeat(300), 'line\n'.repeat(500), 'word '.repeat(2000), '# h\n\n'.repeat(200), '**a** '.repeat(500), '`a` '.repeat(500), '[a](u) '.repeat(300), '![a](u) '.repeat(300), '*'.repeat(200), '**'.repeat(200), '_'.repeat(200), '`'.repeat(200), '['.repeat(200), ']'.repeat(200), '('.repeat(200), '<'.repeat(200), '>'.repeat(200), '['.repeat(100) + 'x' + '](u)'.repeat(100), '*a '.repeat(200), '**a '.repeat(200), '*'.repeat(50) + 'x' + '*'.repeat(50), '_'.repeat(50) + 'x' + '_'.repeat(50), '**_'.repeat(30) + 'x' + '_**'.repeat(30), '~~a '.repeat(100), '<div>\n'.repeat(100), '<div>'.repeat(100), '<script>'.repeat(100), '<!--'.repeat(100), '<a '.repeat(100), 'a'.repeat(20000), ' '.repeat(2000) + 'x', 'x' + ' '.repeat(2000) + 'y', 'x  \n'.repeat(500), '| a |\n| - |\n'.repeat(50) + '| x |\n'.repeat(200), '| a | b |\n| - | - |\n' + '| 1 | 2 |\n'.repeat(300), '```\n' + 'code\n'.repeat(500) + '```', '    code\n'.repeat(300), '<div>' + 'x'.repeat(10000) + '</div>', '<p>' + 'x'.repeat(10000) + '</p>',
]

const HTML_BOUNDED_RAW = [
  '<'.repeat(200), '>'.repeat(200), '&'.repeat(200), '&amp;'.repeat(200), '</'.repeat(200), '<a'.repeat(200), '<a>'.repeat(100), '</a>'.repeat(100), '<br>'.repeat(300), '<p>x'.repeat(100), '<li>x'.repeat(100), '<td>x'.repeat(100), '<!--'.repeat(100), '-->'.repeat(100), '<![CDATA['.repeat(50), 'x'.repeat(20000), '<p>' + 'x'.repeat(10000) + '</p>', '<pre>' + 'x\n'.repeat(1000) + '</pre>', '<a href="' + 'x'.repeat(10000) + '">l</a>', '<img alt="' + 'x'.repeat(10000) + '">', '<b ' + 'a="1" '.repeat(2000) + '>x</b>', '<b ' + 'a '.repeat(2000) + '>x</b>', '&' + 'x'.repeat(1000) + ';',
]

// ---- generated mixtures

const MD_PIECES = ['# ', '## ', '- ', '* ', '1. ', '> ', '- [ ] ', '- [x] ', '**', '*', '_', '__', '~~', '`', '```', '```js\n', '[', ']', '(', ')', '![', '](', 'text', 'word', ' ', '  ', '\n', '\n\n', '    ', '\t', '|', '| - |', '---', '***', '<', '>', '<div>', '</div>', '<b>', '</b>', '<br>', '<!-- ', ' -->', '&amp;', '&lt;', '&', '\\', 'é', '日本', '🎉', 'https://a.test', 'javascript:alert(1)', '<script>', 'onclick=x', '<a href="u">', '<img src=x onerror=y>', '"', "'", '=']
const HTML_PIECES = ['<p>', '</p>', '<div>', '</div>', '<span>', '</span>', '<b>', '</b>', '<i>', '</i>', '<code>', '</code>', '<pre>', '</pre>', '<a href="u">', '<a href=javascript:x>', '</a>', '<img src="a.png" alt="x">', '<br>', '<hr>', '<h1>', '</h1>', '<h2>', '</h2>', '<ul>', '</ul>', '<ol>', '</ol>', '<li>', '</li>', '<blockquote>', '</blockquote>', '<table>', '</table>', '<tr>', '</tr>', '<td>', '</td>', '<th>', '</th>', '<thead>', '</thead>', '<tbody>', '</tbody>', '<input type="checkbox">', '<input type="checkbox" checked>', '<script>', '</script>', '<style>', '</style>', '<svg onload=x>', '<!-- ', ' -->', 'text', 'word', ' ', '\n', '\t', '&amp;', '&lt;', '&gt;', '&nbsp;', '&', '<', '>', '/', '=', '"', "'", 'é', '日本', '🎉', ' onclick="x"', ' class="c"', ' id=a']

const generate = (pieces, count) =>
  Array.from({ length: count }, () => Array.from({ length: 1 + next(14) }, () => pick(pieces)).join(''))

const cases = []
const add = (mode, input) => cases.push({ mode, input, ...answer(mode, input) })

for (const input of MD_CASES) add('markdown-to-html', input)
for (const input of MD_BOUNDED) add('markdown-to-html', input)
for (const input of generate(MD_PIECES, 700)) add('markdown-to-html', input)
for (const input of HTML_CASES) add('html-to-markdown', input)
for (const input of HTML_BOUNDED_RAW) add('html-to-markdown', input)
for (const input of generate(HTML_PIECES, 700)) add('html-to-markdown', input)
// Each side's inputs are also the other side's: Markdown is read as HTML, and HTML as Markdown.
for (const input of MD_CASES.slice(0, 250)) add('html-to-markdown', input)
for (const input of HTML_CASES.slice(0, 250)) add('markdown-to-html', input)
// The XSS payloads of both lists, wrapped in a raw HTML block.
const PAYLOADS = HTML_CASES.filter((input) => /script|onerror|onload|onclick|javascript|svg|iframe/i.test(input) && !input.includes('\n'))
for (const input of PAYLOADS) {
  add('markdown-to-html', `<div>${input}</div>`)
  add('markdown-to-html', `text\n\n${input}\n\nmore`)
  add('markdown-to-html', `> ${input}`)
  add('markdown-to-html', `- ${input}`)
  add('markdown-to-html', `[${input}](u)`)
  add('markdown-to-html', `| a |\n| - |\n| ${input} |`)
}

const seen = new Set()
const unique = cases.filter((entry) => {
  const key = `${entry.mode}\u0000${entry.input}`
  if (seen.has(key)) return false
  seen.add(key)
  return true
})
process.stdout.write(`${JSON.stringify(unique, null, 1)}\n`)
