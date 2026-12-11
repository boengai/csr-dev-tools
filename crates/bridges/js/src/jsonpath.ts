// The jsonpath-plus bridge (ADR-0033 §2): what React's JSONPath Evaluator
// computes, from the document's text to each match's JSON. `bridges::jsonpath`
// is its facade. Nothing here is tidied: today's syntax and today's failures
// are what saved expressions meet.
import { JSONPath } from 'jsonpath-plus'

type Match = {
  /** Where the value is, as `$['store']['book'][0]`. */
  path: string
  /**
   * The value as JSON, indented by two. Undefined for a value with no JSON, which
   * only a filter that writes into the document leaves there.
   */
  valueJson: string | undefined
}

/**
 * The last document parsed, kept while the text is the same. Nothing writes into it: an expression that
 * can run code works on a copy (`evaluate`), unlike React before #913.
 */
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

// The library returns undefined for a falsy root (0, false, "" or null) before it reads the path,
// although the tracing under it handles them. So a placeholder passes that check and the trace gets
// the real root, which keeps type selectors and scripts exact (#913).
const evaluateFalsyRoot = (root: unknown, path: string): unknown => {
  const placeholder = {}
  const evaluator = JSONPath({ autostart: false, eval: 'safe', path, resultType: 'all' })
  // What a script reads as @root.
  evaluator.json = root as typeof evaluator.json
  const trace = evaluator._trace.bind(evaluator)
  evaluator._trace = (expr, value, ...rest) => trace(expr, value === placeholder ? root : value, ...rest)
  return evaluator.evaluate({ eval: 'safe', json: placeholder, path, resultType: 'all' })
}

// A filter or script needs a parenthesis; a plain path cannot run code or write to the document. A
// quoted key with one costs a copy it did not need, and answers right.
const canRunCode = (expression: string): boolean => expression.includes('(')

// structuredClone runs out of stack on nesting that the parse still accepts; the JSON round trip goes
// at least as deep as that. It comes second because it turns Infinity into null.
const copyOf = (data: unknown): unknown => {
  try {
    return structuredClone(data)
  } catch {
    return JSON.parse(JSON.stringify(data)) as unknown
  }
}

/**
 * Every match of `path` in the document `jsonText` holds. A blank path matches
 * nothing, once the document has parsed. Throws what React shows: for the
 * document, for the path, or for a value too large to write. A falsy root is
 * a document like another. A filter or script runs on a copy, so a write it
 * makes is gone with the evaluation.
 */
export const evaluate = (jsonText: string, path: string): Array<Match> => {
  const data = parse(jsonText)
  const expression = path.trim()
  if (!expression) return []
  const matches = (
    data
      ? JSONPath({
          eval: 'safe',
          json: (canRunCode(expression) ? copyOf(data) : data) as object,
          path: expression,
          resultType: 'all',
        })
      : evaluateFalsyRoot(data, expression)
  ) as Array<{ path: string; value: unknown }>
  return matches.map((match) => ({ path: match.path, valueJson: JSON.stringify(match.value, null, 2) }))
}
