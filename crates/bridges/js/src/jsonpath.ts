// The jsonpath-plus bridge (ADR-0033 §2): what React's JSONPath Evaluator
// computes, from the document's text to each match's JSON. `bridges::jsonpath`
// is its facade. Nothing here is tidied: today's syntax and today's failures
// are what saved expressions meet.
import { JSONPath } from 'jsonpath-plus'

export type Match = {
  /** Where the value is, as `$['store']['book'][0]`. */
  path: string
  /**
   * The value as JSON, indented by two. Undefined for a value with no JSON, which
   * only a filter that writes into the document leaves there.
   */
  valueJson: string | undefined
}

/** The last document parsed. A filter may write into it, and that stays while the text does, as in React. */
let last: { data: unknown; text: string } | undefined

const parse = (text: string): unknown => {
  if (last?.text === text) return last.data
  last = undefined
  const trimmed = text.trim()
  if (!trimmed) throw new Error('Empty input — paste JSON to evaluate')
  const data: unknown = JSON.parse(trimmed)
  // React formats the whole document as it parses it, so one too deep to
  // format fails whatever the path.
  JSON.stringify(data, null, 2)
  last = { data, text }
  return data
}

/**
 * Every match of `path` in the document `jsonText` holds. A blank path matches
 * nothing, once the document has parsed. Throws what React shows: for the
 * document, for the path, or for a value too large to write.
 */
export const evaluate = (jsonText: string, path: string): Array<Match> => {
  const data = parse(jsonText)
  const expression = path.trim()
  if (!expression) return []
  // For a falsy root (0, false, "" or null) this is undefined, not an array,
  // so `map` throws the TypeError React shows.
  const matches = JSONPath({
    eval: 'safe',
    json: data as object,
    path: expression,
    resultType: 'all',
  }) as Array<{ path: string; value: unknown }>
  return matches.map((match) => ({ path: match.path, valueJson: JSON.stringify(match.value, null, 2) }))
}
