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

// jsonpath-plus returns `undefined` for a falsy root, so such a root is evaluated as this
// stand-in. A primitive has no children: the only thing an expression can match is the root.
const FALSY_ROOT_STAND_IN = true

// Filters and scripts need parentheses; a plain path cannot run code or write to the document.
const canRunCode = (expression: string): boolean => expression.includes('(')

export function evaluateJsonPath(data: unknown, expression: string): JsonPathEvaluation {
  const trimmed = expression.trim()
  if (!trimmed) {
    return { error: 'Empty expression — enter a JSONPath expression', success: false }
  }

  try {
    if (!data) {
      const found = JSONPath({
        json: FALSY_ROOT_STAND_IN,
        path: trimmed,
        resultType: 'all',
      }) as unknown as Array<JsonPathResult>
      return {
        results: found
          .filter((r) => r.path === '$')
          .map((r) => ({ path: r.path, value: r.value === FALSY_ROOT_STAND_IN ? data : r.value })),
        success: true,
      }
    }

    // A filter or script may write to what it reads; keep the parsed document out of its reach.
    const results = JSONPath({
      json: (canRunCode(trimmed) ? structuredClone(data) : data) as object,
      path: trimmed,
      resultType: 'all',
    }) as unknown as Array<JsonPathResult>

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
