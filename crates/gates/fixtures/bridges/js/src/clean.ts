export const clean = (): string => 'clean'
// A URL that Rust hands in, and text that only spells a glob.
export const handed = (url: string, urls: { diff: string }): Array<Promise<unknown>> => [
  import(url),
  import(urls.diff as string),
]
export const resolved = (name: string, base: string): URL => new URL(name, base)
export const mention = "import.meta.glob('../../in-a-string/*.js')"
