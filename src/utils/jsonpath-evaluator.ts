import { JSONPath } from 'jsonpath-plus'

import type {
  JsonParseCacheEntry,
  JsonPathEvaluation,
  JsonParseResult,
  JsonPathResult,
} from '@/types/utils/jsonpath-evaluator'

export function parseJsonInput(input: string): JsonParseResult {
  const trimmed = input.trim()
  if (!trimmed) {
    return { error: 'Empty input — paste JSON to evaluate', success: false }
  }

  try {
    const data: unknown = JSON.parse(trimmed)
    return { data, formatted: JSON.stringify(data, null, 2), success: true }
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err)
    return { error: message, success: false }
  }
}

/**
 * Returns a `parseJsonInput` that memoizes the most recent input. Lets a
 * caller re-evaluate many expressions against the same document without
 * re-parsing (and re-formatting) it on every keystroke.
 */
export function createCachedJsonParser(): (input: string) => JsonParseResult {
  let last: JsonParseCacheEntry | null = null
  return (input) => {
    if (last?.input !== input) last = { input, result: parseJsonInput(input) }
    return last.result
  }
}

// `evaluate` returns `undefined` for a falsy root before it reads the expression, although the
// tracing under it handles `0`, `false`, `""` and `null`. So a placeholder passes that check and
// the trace gets the real root, which keeps type selectors and scripts exact.
const evaluateFalsyRoot = (root: unknown, path: string): unknown => {
  const placeholder = {}
  const evaluator = JSONPath({ autostart: false, path, resultType: 'all' })
  // What a script sees as `@root`.
  evaluator.json = root as typeof evaluator.json
  const trace = evaluator._trace.bind(evaluator)
  evaluator._trace = (expr, value, ...rest) => trace(expr, value === placeholder ? root : value, ...rest)
  return evaluator.evaluate({ json: placeholder, path, resultType: 'all' })
}

// Filters and scripts need parentheses; a plain path cannot run code or write to the document.
const canRunCode = (expression: string): boolean => expression.includes('(')

// `structuredClone` runs out of stack on nesting that `parseJsonInput` still accepts; the JSON
// round trip goes at least as deep as that. It comes second because it turns Infinity into null.
const cloneDocument = (data: unknown): unknown => {
  try {
    return structuredClone(data)
  } catch {
    return JSON.parse(JSON.stringify(data))
  }
}

export function evaluateJsonPath(data: unknown, expression: string): JsonPathEvaluation {
  const trimmed = expression.trim()
  if (!trimmed) {
    return { error: 'Empty expression — enter a JSONPath expression', success: false }
  }

  try {
    const results = (
      data
        ? JSONPath({
            // A filter or script may write to what it reads; keep the parsed document out of its reach.
            json: (canRunCode(trimmed) ? cloneDocument(data) : data) as object,
            path: trimmed,
            resultType: 'all',
          })
        : evaluateFalsyRoot(data, trimmed)
    ) as Array<JsonPathResult>

    return {
      results: results.map((r) => ({ path: r.path, value: r.value })),
      success: true,
    }
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err)
    return { error: message, success: false }
  }
}

export type { JsonPathResult, JsonPathEvaluation, JsonParseResult } from '@/types/utils/jsonpath-evaluator'
