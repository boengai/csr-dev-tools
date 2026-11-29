import { readFileSync } from 'node:fs'

import { describe, expect, it } from 'vitest'

import { readHomeHead } from './home-head.ts'

const HEAD = `<head>
  <meta name="description"
    content="All the tools &amp; more" />
  <meta property="og:title" content="Home &quot;CSR&quot;" />
  <meta property="og:description"
    content="OG text" />
  <meta property="og:url" content="https://example.test/" />
  <meta name="twitter:title" content="Twitter title" />
  <meta name="twitter:description" content="Twitter &lt;text&gt; &#39;here&#x27;" />
  <link rel="canonical" href="https://example.test/" />
  <title>Home | Tools</title>
</head>`

describe('readHomeHead', () => {
  it('reads the eight tags a Tool page replaces, across lines and with entities decoded', () => {
    expect(readHomeHead(HEAD)).toEqual({
      canonical: 'https://example.test/',
      description: 'All the tools & more',
      ogDescription: 'OG text',
      ogTitle: 'Home "CSR"',
      ogUrl: 'https://example.test/',
      title: 'Home | Tools',
      twitterDescription: "Twitter <text> 'here'",
      twitterTitle: 'Twitter title',
    })
  })

  it('refuses a head with a tag missing', () => {
    expect(() => readHomeHead(HEAD.replace(/<link rel="canonical"[^>]*>/, ''))).toThrow(
      'index.html has 0 canonical tags, not one',
    )
  })

  it('refuses a head with a tag twice', () => {
    const twice = HEAD.replace('</head>', '<meta property="og:url" content="https://other.test/" />\n</head>')
    expect(() => readHomeHead(twice)).toThrow('index.html has 2 og:url tags, not one')
  })

  it('refuses a tag without its value', () => {
    expect(() =>
      readHomeHead(
        HEAD.replace('<meta name="twitter:title" content="Twitter title" />', '<meta name="twitter:title" />'),
      ),
    ).toThrow('the twitter:title tag in index.html has no content')
  })

  it('refuses an entity it would have to guess at', () => {
    expect(() => readHomeHead(HEAD.replace('Home | Tools', 'Home &mdash; Tools'))).toThrow(
      'index.html uses the entity &mdash;',
    )
  })

  it('reads only the head, not a tag in the body', () => {
    const page = `${HEAD}\n<body><template><meta property="og:url" content="https://body.test/" /></template></body>`
    expect(readHomeHead(page).ogUrl).toBe('https://example.test/')
  })

  it('refuses a page with no head', () => {
    expect(() => readHomeHead('<html><body></body></html>')).toThrow('index.html has no <head>')
  })

  it('refuses a blank value', () => {
    expect(() => readHomeHead(HEAD.replace('content="Twitter title"', 'content="  "'))).toThrow(
      'the twitter:title tag in index.html is blank',
    )
  })

  it('refuses an entity without its semicolon', () => {
    for (const text of ['Home &#38 Tools', 'Home &amp Tools', 'Home &#x26 Tools', 'Home &copy 2026', 'R&notice']) {
      expect(() => readHomeHead(HEAD.replace('Home | Tools', text)), text).toThrow('without its semicolon')
    }
  })

  it('names the reference that lacks its semicolon, not an earlier one', () => {
    expect(() => readHomeHead(HEAD.replace('Home | Tools', 'Home &amp; &#38 Tools'))).toThrow(
      'index.html uses &#38 without',
    )
  })

  it('keeps a legacy name in an attribute when = or a letter follows it, as a browser does', () => {
    for (const url of [
      'https://example.test/?a=1&copy=2',
      'https://example.test/?a=1&copyright',
      'https://example.test/?x&amp1',
    ]) {
      expect(readHomeHead(HEAD.replace('href="https://example.test/"', `href="${url}"`)).canonical, url).toBe(url)
    }
  })

  it('refuses the same name where a browser decodes it', () => {
    // In <title> (text) a browser decodes &copy=2 as ©=2; in an attribute it
    // decodes &copy before a space.
    expect(() => readHomeHead(HEAD.replace('Home | Tools', 'Home &copy=2'))).toThrow('&copy without its semicolon')
    expect(() => readHomeHead(HEAD.replace('content="OG text"', 'content="OG &copy text"'))).toThrow(
      '&copy without its semicolon',
    )
  })

  it('keeps an ampersand a browser shows as itself', () => {
    for (const text of ['Home & Tools', 'R&D tools', 'Tools?page=1&view=grid']) {
      expect(readHomeHead(HEAD.replace('Home | Tools', text)).title, text).toBe(text)
    }
  })

  it('refuses a comment opener inside a tag rather than cutting it out', () => {
    expect(() => readHomeHead(HEAD.replace('content="OG text"', 'content="OG <!-- text"'))).toThrow(
      'index.html has <!-- inside a tag',
    )
  })

  it('ignores a tag inside an HTML comment', () => {
    const commented = HEAD.replace(
      '<head>',
      '<head>\n  <!-- <meta property="og:url" content="https://old.test/" /> -->',
    )
    expect(readHomeHead(commented).ogUrl).toBe('https://example.test/')
  })

  it('refuses an entity name an object inherits', () => {
    expect(() => readHomeHead(HEAD.replace('Home | Tools', 'Home &constructor; Tools'))).toThrow(
      'index.html uses the entity &constructor;',
    )
  })

  it('refuses a numeric entity that is not a character', () => {
    // &#128; is the windows-1252 euro to a browser, not U+0080: write it out.
    for (const entity of ['&#0;', '&#x7;', '&#127;', '&#128;', '&#x9F;', '&#xD800;', '&#x110000;']) {
      expect(() => readHomeHead(HEAD.replace('Home | Tools', `Home ${entity}`)), entity).toThrow(
        `index.html uses the entity ${entity}, which is not a character`,
      )
    }
  })

  it('reads the real index.html', () => {
    const head = readHomeHead(readFileSync(new URL('../../index.html', import.meta.url), 'utf8'))
    for (const [tag, value] of Object.entries(head)) expect(value, tag).not.toBe('')
  })
})
