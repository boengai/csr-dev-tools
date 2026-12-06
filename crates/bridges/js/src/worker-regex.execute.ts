// What the regex worker computes (ADR-0033 §4, ADR-0040 §4): React's `executeRegex`,
// from a request in JSON to a result in JSON, since the worker bridge carries text.
//
// Request: `{ pattern, flags, text }`. Result: `{ capped, error, matches }`, a match
// being `{ fullMatch, groups, index, namedGroups }`:
// - `index` is in UTF-16 units, as `RegExp` counts;
// - a group that took no part is null;
// - `namedGroups` is null when the pattern names none, else `[name, value]` pairs
//   in the pattern's order, which a JSON object would not keep for every reader;
// - a lone surrogate, which a match without the `u` flag can cut out of a pair, is
//   U+FFFD, since Rust's `String` can hold no lone surrogate. The length in UTF-16
//   units stays the same, so `index` plus length is still where the match ends.

/** The most matches a result holds. `capped` says there were more. */
export const MAX_MATCHES = 5000

type Request = { flags: string; pattern: string; text: string }

export type Match = {
  fullMatch: string
  groups: Array<string | null>
  index: number
  namedGroups: Array<[string, string | null]> | null
}

export type Result = { capped: boolean; error: string | null; matches: Array<Match> }

const wellFormed = (text: string | undefined): string | null =>
  text === undefined ? null : text.replace(/\p{Surrogate}/gu, '\ufffd')

const toMatch = (match: RegExpExecArray): Match => ({
  fullMatch: wellFormed(match[0]) ?? '',
  groups: match.slice(1).map(wellFormed),
  index: match.index,
  namedGroups:
    match.groups === undefined ? null : Object.entries(match.groups).map(([name, value]) => [name, wellFormed(value)]),
})

/** Every match with the `g` flag, else the first. An invalid pattern or flag is in `error`. */
export const executeRegex = (pattern: string, flags: string, text: string): Result => {
  let regex: RegExp
  try {
    regex = new RegExp(pattern, flags)
  } catch (error) {
    return { capped: false, error: (error as SyntaxError).message, matches: [] }
  }

  const matches: Array<Match> = []
  let capped = false

  if (flags.includes('g')) {
    for (const match of text.matchAll(regex)) {
      if (matches.length >= MAX_MATCHES) {
        capped = true
        break
      }
      matches.push(toMatch(match))
    }
  } else {
    const match = regex.exec(text)
    if (match !== null) matches.push(toMatch(match))
  }

  return { capped, error: null, matches }
}

/** The result, in JSON, of the request that `payload` holds in JSON. */
export const answer = (payload: string): string => {
  const { flags, pattern, text } = JSON.parse(payload) as Request
  return JSON.stringify(executeRegex(pattern, flags, text))
}
