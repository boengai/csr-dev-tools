import { describe, expect, it } from 'vitest'

import { formatCss, formatHtml, formatJs, formatSql, minifyCss, minifyHtml, minifyJs } from './formatter'

describe('formatter wasm bridge', () => {
  describe('formatCss', () => {
    it('should format minified CSS', async () => {
      const result = await formatCss('body{color:red;margin:0}')
      expect(result).toContain('  color: red;')
    })

    it('should format with 4-space indent', async () => {
      const result = await formatCss('body{color:red}', 4)
      expect(result).toContain('    color: red')
    })

    it('should return empty string for empty input', async () => {
      expect(await formatCss('')).toBe('')
    })

    it('should not put a space in pseudo-selectors', async () => {
      expect(await formatCss('a:hover{b:c}')).toBe('a:hover {\n  b: c\n}\n')
      expect(await formatCss('a::before{b:c}')).toBe('a::before {\n  b: c\n}\n')
    })

    it('should not read an unquoted url as a comment', async () => {
      expect(await formatCss('a{background:url(x/*y)}b:hover{c:d}')).toBe(
        'a {\n  background: url(x/*y)\n}\nb:hover {\n  c: d\n}\n',
      )
    })
  })

  describe('formatCss @supports', () => {
    it('should keep pseudo-class colons inside selector()', async () => {
      expect(await formatCss('@supports selector(a:hover){b{c:d}}')).toBe(
        '@supports selector(a:hover) {\n  b {\n    c: d\n  }\n}\n',
      )
    })
  })

  describe('minifyCss', () => {
    it('should minify CSS', async () => {
      const result = await minifyCss('body {\n  color: red;\n  margin: 0;\n}')
      expect(result).toBe('body{color:red;margin:0}')
    })

    it('should remove comments', async () => {
      const result = await minifyCss('/* comment */body { color: red; }')
      expect(result).not.toContain('comment')
    })

    it('should return empty string for empty input', async () => {
      expect(await minifyCss('')).toBe('')
    })

    it('should preserve content inside CSS string literals', async () => {
      const result = await minifyCss('.foo { content: "hello { world }"; }')
      expect(result).toContain('"hello { world }"')
    })

    it('should preserve quoted URLs with special characters', async () => {
      const result = await minifyCss('.bar { background: url("data:image/svg+xml;base64,abc"); }')
      expect(result).toContain('"data:image/svg+xml;base64,abc"')
    })

    it('should not edit a string that holds ;}', async () => {
      expect(await minifyCss('a{content:";}"}')).toBe('a{content:";}"}')
    })
  })

  describe('formatHtml', () => {
    it('should format minified HTML with 2-space indent', async () => {
      const result = await formatHtml('<div><p>hello</p></div>')
      expect(result).toContain('  <p>')
    })

    it('should format with 4-space indent', async () => {
      const result = await formatHtml('<div><p>hello</p></div>', 4)
      expect(result).toContain('    <p>')
    })

    it('should format with tab indent', async () => {
      const result = await formatHtml('<div><p>hello</p></div>', 'tab')
      expect(result).toContain('\t<p>')
    })

    it('should return empty string for empty input', async () => {
      expect(await formatHtml('')).toBe('')
      expect(await formatHtml('   ')).toBe('')
    })
  })

  describe('minifyHtml', () => {
    it('should remove whitespace between tags', async () => {
      const result = await minifyHtml('<div>\n  <p>hello</p>\n</div>')
      expect(result).toBe('<div><p>hello</p></div>')
    })

    it('should remove HTML comments', async () => {
      const result = await minifyHtml('<div><!-- comment --><p>hi</p></div>')
      expect(result).toBe('<div><p>hi</p></div>')
    })

    it('should return empty string for empty input', async () => {
      expect(await minifyHtml('')).toBe('')
    })

    it('should preserve whitespace inside <pre> tags', async () => {
      const result = await minifyHtml('<div>\n  <pre>\n    code here\n  </pre>\n</div>')
      expect(result).toContain('<pre>\n    code here\n  </pre>')
    })

    it('should preserve whitespace inside <script> tags', async () => {
      const result = await minifyHtml('<div>\n  <script>\n    const x = 1;\n  </script>\n</div>')
      expect(result).toContain('<script>\n    const x = 1;\n  </script>')
    })

    it('should preserve whitespace inside <style> tags', async () => {
      const result = await minifyHtml('<div>\n  <style>\n    .foo { color: red; }\n  </style>\n</div>')
      expect(result).toContain('<style>\n    .foo { color: red; }\n  </style>')
    })

    it('should preserve whitespace inside <code> tags', async () => {
      const result = await minifyHtml('<div>\n  <code>  spaced  text  </code>\n</div>')
      expect(result).toContain('<code>  spaced  text  </code>')
    })

    it('should handle self-closing tags', async () => {
      const result = await minifyHtml('<div>\n  <br />\n  <img src="test.png" />\n</div>')
      expect(result).toContain('<br />')
      expect(result).toContain('<img src="test.png" />')
    })

    it('should handle nested attributes with quotes', async () => {
      const result = await minifyHtml('<div class="foo bar"  data-x="hello">\n  <p>hi</p>\n</div>')
      expect(result).toBe('<div class="foo bar" data-x="hello"><p>hi</p></div>')
    })

    it('should not read a comment opener in a textarea or an attribute as a comment', async () => {
      const textarea = '<textarea><!--</textarea><script>const end = "-->";</script>'
      expect(await minifyHtml(textarea)).toBe(textarea)
      const attr = '<a title="<!--">x</a><script>var e = "-->";</script>'
      expect(await minifyHtml(attr)).toBe(attr)
    })

    // #322: these inputs made the old export throw `RuntimeError: unreachable`.
    it('should return tag soup that used to trap unchanged', async () => {
      expect(await minifyHtml('<script></pre><pre></script>')).toBe('<script></pre><pre></script>')
      expect(await minifyHtml('</pre><pre>')).toBe('</pre><pre>')
    })

    it('should keep <pre> whitespace after characters that change length when lowercased', async () => {
      expect(await minifyHtml('İ<pre>  a  </pre>')).toBe('İ<pre>  a  </pre>')
    })

    it('should keep a kept block nested in another whole', async () => {
      expect(await minifyHtml('<code><pre> a </pre></code>')).toBe('<code><pre> a </pre></code>')
    })
  })

  describe('minifyHtml raw-text elements and end tags', () => {
    it('should accept a space before > in an end tag', async () => {
      const input = '<textarea>x</textarea ><script>const s = "</textarea>  x";</script>'
      expect(await minifyHtml(input)).toBe(input)
    })

    it('should treat <title> content as text', async () => {
      const quote = '<title>What does <a href=" mean?</title><pre>first\nsecond</pre>'
      expect(await minifyHtml(quote)).toBe(quote)
      const comment = '<title><!--</title><script>const s = "-->  x";</script>'
      expect(await minifyHtml(comment)).toBe(comment)
    })

    it('should treat a quote in an unquoted attribute value as a character', async () => {
      expect(await minifyHtml('<p data-x=a=">  hi  <pre>  x\n y  </pre>')).toBe(
        '<p data-x=a="> hi <pre>  x\n y  </pre>',
      )
    })
  })

  describe('formatJs', () => {
    it('should format minified JS', async () => {
      const result = await formatJs('function foo(){return 1}')
      expect(result).toContain('  return 1')
    })

    it('should return empty string for empty input', async () => {
      expect(await formatJs('')).toBe('')
    })

    it('should keep a line comment from swallowing the next line', async () => {
      expect(await formatJs('x=1// c\ny=2')).toBe('x=1// c\ny=2')
    })
  })

  describe('minifyJs', () => {
    it('should remove line comments', async () => {
      const result = await minifyJs('var a = 1; // comment\nvar b = 2;')
      expect(result).not.toContain('comment')
    })

    it('should remove block comments', async () => {
      const result = await minifyJs('/* block */var a = 1;')
      expect(result).not.toContain('block')
    })

    it('should return empty string for empty input', async () => {
      expect(await minifyJs('')).toBe('')
    })

    it('should preserve URLs inside string literals', async () => {
      const result = await minifyJs('var url = "http://example.com";')
      expect(result).toContain('"http://example.com"')
    })

    it('should preserve comment-like content inside strings', async () => {
      const result = await minifyJs("var s = '/* not a comment */';")
      expect(result).toContain("'/* not a comment */'")
    })

    it('should replace newlines with spaces to preserve statement separation', async () => {
      const result = await minifyJs('var a = 1;\nvar b = 2;')
      expect(result).toContain('var a = 1; var b = 2;')
    })

    it('should keep spaces inside string literals', async () => {
      expect(await minifyJs('x = "a    b"')).toBe('x = "a    b"')
    })

    it('should not end a template hole at a brace inside a comment', async () => {
      const src = 'u = `${ /* } */ `a  b` }`; v()'
      expect(await minifyJs(src)).toBe(src)
    })

    it('should read a template literal as a string', async () => {
      expect(await minifyJs('u = `http://host`; v()')).toBe('u = `http://host`; v()')
    })
  })

  describe('formatSql', () => {
    it('should format a simple SELECT', async () => {
      const result = await formatSql('select id, name from users where id = 1')
      expect(result).toContain('SELECT')
      expect(result).toContain('FROM')
      expect(result).toContain('WHERE')
    })

    it('should support different dialects', async () => {
      const result = await formatSql('select * from users limit 10', 'mysql')
      expect(result).toContain('SELECT')
    })

    it('should return empty string for empty input', async () => {
      expect(await formatSql('')).toBe('')
    })

    it('should keep a line comment from swallowing the next line', async () => {
      expect(await formatSql('a = 1 -- note\nwhere_x = 2')).toBe('a = 1 -- note\n  where_x = 2')
    })

    it('should keep an unterminated block comment in one piece', async () => {
      expect(await formatSql('select /*abc')).toBe('SELECT\n  /*abc')
    })

    it('should keep a bare carriage return inside a line comment', async () => {
      expect(await formatSql('select 1 -- note\r+ 2')).toBe('SELECT\n  1 -- note\r+ 2')
    })
  })
})
