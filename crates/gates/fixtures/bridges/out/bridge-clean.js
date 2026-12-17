// Not loads: text that a grep would take for them, and URLs with another base.
export const grammar = "import x from './in-a-string.js'; import('./also-in-a-string.js')"
export const relative = (base) => new URL('./other-base.js', base)
export const literal = () => new URL('./literal-base.js', 'https://example.com/import.meta/')
export const handed = (url) => new URL(url, import.meta.url)
