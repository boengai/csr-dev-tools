import { describe, expect, it } from 'vitest'

import type { RegistrySite } from './registry.ts'
import { renderRegistry } from './registry.ts'
import type { ToolRoute } from './tool-types.ts'

const route = (overrides: Partial<ToolRoute> & Pick<ToolRoute, 'key'>): ToolRoute => ({
  category: 'Encoding',
  description: 'Encode and decode Base64',
  emoji: '🔤',
  layout: 'codec',
  name: 'Base64 Codec',
  canonicalPath: `/tools/${overrides.key}/`,
  routePath: `/tools/${overrides.key}`,
  seo: { description: 'Base64 online', title: 'Base64 Codec - CSR Dev Tools' },
  ...overrides,
})

const HOME_HEAD = {
  canonical: 'https://example.test/',
  description: 'Home description',
  ogDescription: 'OG description',
  ogTitle: 'OG title',
  ogUrl: 'https://example.test/',
  title: 'Home | "Tools"',
  twitterDescription: 'Twitter description',
  twitterTitle: 'Twitter title',
}

const site = (overrides: Partial<RegistrySite> = {}): RegistrySite => ({
  categoryOrder: ['Encoding', 'CSS'],
  homeHead: HOME_HEAD,
  renamedKeys: new Map(),
  siteOrigin: 'https://example.test',
  ...overrides,
})

describe('renderRegistry', () => {
  it('writes the Tool keys, the table in file order and the opt-out ADR', () => {
    const text = renderRegistry(
      [
        route({ key: 'base64-codec' }),
        route({
          category: 'CSS',
          description: 'Say "hi" \\ back',
          emoji: '✂️',
          key: 'css-grid-playground',
          layout: 'custom',
          layoutOptOutAdr: 'ADR-0027',
          name: 'CSS Grid',
          seo: { description: 'Grid', title: 'Grid Playground' },
        }),
      ],
      site(),
    )

    expect(text).toContain(
      [
        'pub enum ToolKey {',
        '    Base64Codec,',
        '    CssGridPlayground,',
        '}',
        '',
        'pub(crate) const KEYS: [&str; 2] = [',
        '    "base64-codec",',
        '    "css-grid-playground",',
        '];',
      ].join('\n'),
    )
    expect(text).toContain(
      [
        'pub const TOOLS: [Tool; 2] = [',
        '    Tool {',
        '        key: ToolKey::Base64Codec,',
        '        name: "Base64 Codec",',
        '        category: Category::Encoding,',
        '        emoji: "🔤",',
        '        description: "Encode and decode Base64",',
        '        seo: Seo {',
        '            title: "Base64 Codec - CSR Dev Tools",',
        '            description: "Base64 online",',
        '        },',
        '        layout: Layout::Codec,',
        '        layout_opt_out_adr: None,',
        '    },',
        '    Tool {',
        '        key: ToolKey::CssGridPlayground,',
        '        name: "CSS Grid",',
        '        category: Category::Css,',
        '        emoji: "✂️",',
        '        description: "Say \\"hi\\" \\\\ back",',
        '        seo: Seo {',
        '            title: "Grid Playground",',
        '            description: "Grid",',
        '        },',
        '        layout: Layout::Custom,',
        '        layout_opt_out_adr: Some("ADR-0027"),',
        '    },',
        '];',
      ].join('\n'),
    )
  })

  it('refuses a key that is not lower-case words joined by hyphens', () => {
    for (const key of ['Base64', '9-lives', 'json--diff', 'json_diff', '']) {
      expect(() => renderRegistry([route({ key: key as ToolRoute['key'] })], site()), key).toThrow(
        /is not lower-case words/,
      )
    }
  })

  it('refuses a key whose variant is the Rust keyword Self', () => {
    expect(() => renderRegistry([route({ key: 'self' as ToolRoute['key'] })], site())).toThrow(
      'ToolKey::Self is a Rust keyword',
    )
  })

  it('refuses two keys that make the same variant', () => {
    expect(() =>
      renderRegistry([route({ key: 'base64-codec' }), route({ key: 'base64-codec' as ToolRoute['key'] })], site()),
    ).toThrow('Two Tool keys make the variant ToolKey::Base64Codec')
  })

  it('writes the category order, the renamed keys, the site origin and the home head', () => {
    const text = renderRegistry(
      [route({ key: 'base64-codec' }), route({ category: 'CSS', key: 'css-formatter' })],
      site({ renamedKeys: new Map([['BASE64_ENCODER', 'base64-codec']]) }),
    )

    expect(text).toContain(
      [
        '/// Categories in the order the home page and sidebar list them.',
        'pub const CATEGORY_ORDER: [Category; 2] = [',
        '    Category::Encoding,',
        '    Category::Css,',
        '];',
      ].join('\n'),
    )
    expect(text).toContain(
      ['pub const RENAMED_KEYS: [(&str, ToolKey); 1] = [', '    ("BASE64_ENCODER", ToolKey::Base64Codec),', '];'].join(
        '\n',
      ),
    )
    expect(text).toContain('pub const SITE_ORIGIN: &str = "https://example.test";')
    expect(text).toContain(
      [
        'pub const HOME_HEAD: HomeHead = HomeHead {',
        '    title: "Home | \\"Tools\\"",',
        '    description: "Home description",',
        '    og_title: "OG title",',
        '    og_description: "OG description",',
        '    og_url: "https://example.test/",',
        '    twitter_title: "Twitter title",',
        '    twitter_description: "Twitter description",',
        '    canonical: "https://example.test/",',
        '};',
      ].join('\n'),
    )
  })

  it('writes an empty rename table', () => {
    expect(renderRegistry([route({ key: 'base64-codec' })], site())).toContain(
      'pub const RENAMED_KEYS: [(&str, ToolKey); 0] = [];',
    )
  })

  it('refuses a rename to a key that is not a Tool', () => {
    expect(() =>
      renderRegistry([route({ key: 'base64-codec' })], site({ renamedKeys: new Map([['old-key', 'json-formatter']]) })),
    ).toThrow('RENAMED_KEYS maps "old-key" to "json-formatter", which is not a Tool key')
  })

  it('refuses a category listed twice', () => {
    expect(() =>
      renderRegistry([route({ key: 'base64-codec' })], site({ categoryOrder: ['Encoding', 'CSS', 'Encoding'] })),
    ).toThrow('CATEGORY_ORDER lists Encoding twice')
  })

  it('refuses a rename from a key that is still a Tool', () => {
    expect(() =>
      renderRegistry(
        [route({ key: 'base64-codec' })],
        site({ renamedKeys: new Map([['base64-codec', 'base64-codec']]) }),
      ),
    ).toThrow('RENAMED_KEYS renames "base64-codec", which is still a Tool key')
  })

  it('refuses a site origin with a path, a trailing slash, a default port or no scheme', () => {
    for (const siteOrigin of [
      'https://example.test/',
      'https://example.test/app',
      'https://example.test:443',
      'example.test',
    ]) {
      expect(() => renderRegistry([route({ key: 'base64-codec' })], site({ siteOrigin })), siteOrigin).toThrow(
        'is not a canonical origin',
      )
    }
  })

  it('refuses a category order that misses a category a Tool uses', () => {
    expect(() => renderRegistry([route({ category: 'Image', key: 'image-resizer' })], site())).toThrow(
      'CATEGORY_ORDER leaves out Image, which image-resizer uses',
    )
  })
})
