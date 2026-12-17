// The answers of WHATWG `URL` that logic-url is held to
// (tests/whatwg.rs, ADR-0033 §5). Regenerate the corpus with Node:
//   node crates/logic/url/tests/whatwg/corpus.mjs > crates/logic/url/tests/whatwg/corpus.json
// `answers` is self-contained, so the same function can be run in a browser to check
// that Node and the browser agree on every input. On 2026-12-01 Playwright's WebKit agreed on
// all but two: `file:///a/../C|/x` and `file://host/C|/x`, where it keeps `C|` as written once
// the path is emptied or a host given. Chromium differed on 25, where Chrome departs from the
// standard:
// - it accepts `https://exa mple.com` (host `exa%20mple.com`) and escapes `|` in a path;
// - as the url crate does, it drops a `file:` path's leading empty segments and keeps an opaque
//   path's last space before `?` or `#` (logic-url corrects both);
// - it keeps `localhost` as a `file:` host, refuses `file://C:/x`, and lets `..` pop a drive letter.
// The standard's answer is kept (ADR-0033 §5 names the `url` crate for WHATWG `URL`).
export const INPUTS = [
  'https://example.com:8080/path?key=value#section',
  'https://example.com/path',
  'https://example.com?a=1&b=2&c=3',
  'https://example.com?name=hello%20world',
  'not a url',
  '',
  'https://example.com',
  'https://example.com:443/',
  'http://example.com:80',
  'http://example.com:0',
  'ftp://example.com:21/x',
  'https://example.com/?',
  'https://example.com/#',
  'https://example.com/?#',
  'https://example.com/??a=b',
  'https://example.com/?a=1&a=2&b',
  'https://example.com/?a+b=c+d&e=%2B',
  'https://example.com/?&&x=&=y&',
  'https://example.com/?q=%E2%9C%93&bad=%zz&half=%E2',
  'https://example.com/?emoji=😀#frag ment',
  'HTTPS://EXAMPLE.COM/Path',
  'https://user:pa%20ss@example.com:8443/a/../b/./c',
  'https://[::1]:8080/x',
  'http://[2001:db8::7334]/',
  'https://münchen.de/straße',
  'https://xn--mnchen-3ya.de/',
  'http://0x7f.1/',
  'http://192.168.0.1.',
  'http://1.2.3.4.5/',
  'mailto:someone@example.com?subject=hi',
  'data:text/plain,hello?x#y',
  'javascript:alert(1)',
  'file:///etc/hosts',
  'file://server/share',
  'blob:https://example.com/uuid',
  'urn:isbn:0451450523',
  'foo://host:99/p?q#h',
  'git+ssh://git@github.com/a/b.git',
  'http:\\\\example.com\\a\\b',
  'https://exa mple.com',
  'https://example.com/a b?c d#e f',
  'https://ex\tam\nple.com/p\ta',
  'http://',
  'https://',
  'https://:80',
  '//example.com/x',
  '/relative',
  'example.com',
  'localhost:3000',
  'a:',
  'https://example.com:99999',
  'https://example.com:-1',
  'https://example.com:8o',
  'https://exa%41mple.com',
  'https://ex%00ample.com',
  'https://example..com',
  'http://-x-.com/',
  'https://example.com/%7Euser/%2F',
  'https://example.com/<>"`{}|^',
  'https://example.com/?<>"`',
  'https://example.com/#<>"`{}',
  '  https://example.com  ',
  '\u0000https://example.com\u001f',
  'https://example.com/path;params',
  'https://EXAMPLE.com.',
  'https://例え.テスト/パス?キー=値',
  'ws://example.com',
  'wss://example.com:443',
  'http://example.com:8080:',
  'https://a.b.c.d.e.f/g/h/i/',
  'https://example.com/?a=%26&b=%3D',
  'sc://ñ',
  'sc://%/',
  'non-special://test:@test/x',
  'https://example.com/ ',
  'https://­example.com',
  // A file: path keeps its leading empty segments, which the url crate drops.
  'file:////server/share',
  'file://server///',
  'file://localhost////x',
  'file:////../x',
  'file:///C:/..//x',
  'file:////C|/x',
  'file:\\\\\\\\server\\share',
  'file:.//x',
  'file:/.//x',
  ' FILE:\t////a',
  'file:////',
  'file://',
  'file:',
  'file://C:/x',
  'file:////server/share?a#b',
  // `..` removes a drive-letter segment except a file: path's lone first one, which the url crate
  // keeps from `..` in every scheme and place; and file:///C| is written C:.
  'https://example.com/a/C:/../b',
  'https://example.com/a/C|/../b',
  'https://example.com/a/C:/..',
  'https://example.com/a/C:/.%2E/b',
  'http://example.com/a\\C:\\..\\b',
  'sc:/a/C:/../b',
  'sc:a/C:/../b',
  'file:///a/C:/../b',
  'file:////a/C:/../b',
  'file:///C|/Users',
  'file:///C|/../..//x',
  'file:///C:/../x',
  'file:///C:/..',
  'file:///a/../C|/x',
  'file://host/C|/x',
  'https://example.com/%EE%80%80/../b',
  'https://example.com/a/%EE%80%80/b',
  'https://example.com/a/%ee%80%80/../b',
  'https://example.com/a/%EE%8\t0%80/b',
  'https://example.com/a/\uE000/b',
  'https://example.com/a/C:/..?q',
  'https://example.com/a/C:/.\t./b',
  'https://example.com/a/../..\u0000',
  'https://example.com/a/C:/..\u001f ',
  'https://example.com/a/C:/..#f',
  'sc:/a/C:\\..\\b',
  'https://../a/C:/../b',
  'file:///a|b/x',
  'file:///ab:/../x',
  // An opaque path's last space before a query or fragment is written %20.
  'sc:abc ?x',
  'sc:abc #x',
  'sc:abc ?',
  'sc: ?x',
  'mailto:a b  ?q',
  'javascript:alert(1) #x',
]
export const answers = (inputs) => {
  const parse = (input) => {
    try {
      const url = new URL(input)
      const params = []
      url.searchParams.forEach((value, key) => params.push([key, value]))
      const { hash, hostname, pathname, port, protocol, search } = url
      return { hash, hostname, input, params, pathname, port, protocol, search }
    } catch {
      return { error: true, input }
    }
  }
  return inputs.map(parse)
}

// One entry per line, so a regenerated corpus diffs line by line, with the invisible
// characters escaped so a reader can see them.
const INVISIBLE = /[\u007f-\u00a0\u00ad\u1680\u180e\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff]/gu
const escape = (json) => json.replace(INVISIBLE, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`)
const urls = answers(INPUTS)
const lines = (entries) => entries.map((entry) => `  ${escape(JSON.stringify(entry))}`).join(',\n')
process.stdout.write(`{\n "urls": [\n${lines(urls)}\n ]\n}\n`)
