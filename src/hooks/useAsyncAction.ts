import { useCallback, useEffect, useRef, useState } from 'react'

import type { UseAsyncActionOptions, UseAsyncActionResult } from '@/types'

import { useLatestRef } from './useLatestRef'
import { useStaleSafeAsync } from './useStaleSafeAsync'
import { reportPipelineError } from './useToolComputation'

/**
 * Button-fired (or one-shot) async action with stale-safety + unmount-safety.
 *
 * Wraps an async function so the latest invocation always wins and a stale
 * resolution never overwrites a fresh result. Setstate calls after `await` are
 * also guarded against unmount so unmounted-component warnings can't surface.
 *
 * Per-call-site concerns (input state, validation/early returns, success
 * messaging) stay at the call site. The hook owns `pending` and `result`.
 */
export function useAsyncAction<T>(action: () => Promise<T>, options?: UseAsyncActionOptions): UseAsyncActionResult<T> {
  const [pending, setPending] = useState(false)
  const [result, setResult] = useState<T | null>(null)

  const actionRef = useLatestRef(action)
  const optionsRef = useLatestRef(options)

  const newSession = useStaleSafeAsync()
  const mountedRef = useRef(true)
  useEffect(() => {
    mountedRef.current = true
    return () => {
      mountedRef.current = false
    }
  }, [])

  const run = useCallback(async (): Promise<T | undefined> => {
    const session = newSession()
    setPending(true)
    if (!optionsRef.current?.keepPreviousResult) setResult(null)
    try {
      const value = await actionRef.current()
      if (!session.isFresh() || !mountedRef.current) return undefined
      setResult(value)
      return value
    } catch (err) {
      if (!session.isFresh() || !mountedRef.current) return undefined
      // A kept result belongs to a source that has since changed: once the
      // newer run fails, nothing may go on offering it.
      setResult(null)
      reportPipelineError(err, undefined, optionsRef.current ?? {})
      return undefined
    } finally {
      if (session.isFresh() && mountedRef.current) {
        setPending(false)
      }
    }
  }, [actionRef, newSession, optionsRef])

  const reset = useCallback(() => {
    setResult(null)
  }, [])

  return { pending, reset, result, run }
}
