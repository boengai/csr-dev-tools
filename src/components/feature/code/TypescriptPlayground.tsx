import type { EditorProps, Monaco } from '@monaco-editor/react'
import type { ComponentType } from 'react'
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from 'react'

import { CopyButton } from '@/components/common'
import { ToolDialogFrame } from '@/components/common/dialog/ToolDialogFrame'
import { TOOL_REGISTRY_MAP } from '@/constants'
import { useAsyncAction, useDebounceCallback } from '@/hooks'
import type { DiagnosticError, EditorInstance, MarkerData, MonacoLoadWatcherProps, ToolComponentProps } from '@/types'
import { tv } from '@/utils'

// One import promise for the editor component and the load watcher, so a failed
// chunk fetch is seen by both. Nothing imports it until the dialog body renders.
let monacoModule: Promise<typeof import('@monaco-editor/react')> | undefined
const loadMonacoModule = () => (monacoModule ??= import('@monaco-editor/react'))

// The app has no error boundary: a rejected lazy import would throw out of
// render and unmount the page. `MonacoLoadWatcher` reports the failure, so the
// stand-in just renders nothing.
const EditorUnavailable = () => null
const Editor = lazy((): Promise<{ default: ComponentType<EditorProps> }> =>
  loadMonacoModule().then(
    (module) => ({ default: module.default }),
    () => ({ default: EditorUnavailable }),
  ),
)
const toolEntry = TOOL_REGISTRY_MAP['typescript-playground']

const SAMPLE_CODE = `type User = {
  name: string
  age: number
  email: string
}

const greet = (user: User): string => {
  return \`Hello, \${user.name}! You are \${user.age} years old.\`
}

const users: Array<User> = [
  { name: 'Alice', age: 30, email: 'alice@example.com' },
  { name: 'Bob', age: 25, email: 'bob@example.com' },
]

const messages = users.map(greet)
console.log(messages)
`

const EDITOR_OPTIONS: EditorProps['options'] = {
  automaticLayout: true,
  fontSize: 14,
  minimap: { enabled: false },
  scrollBeyondLastLine: false,
  tabSize: 2,
}

const READONLY_EDITOR_OPTIONS: EditorProps['options'] = {
  ...EDITOR_OPTIONS,
  domReadOnly: true,
  readOnly: true,
}
const severityStyles = tv({
  base: 'shrink-0',
  variants: {
    severity: {
      error: 'text-error',
      warning: 'text-warning',
    },
  },
})

const EditorSkeleton = () => (
  <div className="flex h-full w-full animate-pulse items-center justify-center rounded bg-gray-800">
    <span className="text-body-xs text-gray-500">Loading editor...</span>
  </div>
)

/**
 * Renders nothing; reports `onFailure` when Monaco cannot be loaded. The React
 * wrapper only logs `loader.init()` rejections (a blocked or offline
 * cdn.jsdelivr.net, a CSP, a failed chunk), so the editor would sit on
 * "Loading editor..." for ever. Mounted with the dialog body, so a closed tool
 * does not start the CDN fetch.
 */
const MonacoLoadWatcher = ({ onFailure }: MonacoLoadWatcherProps) => {
  useEffect(() => {
    let active = true
    loadMonacoModule()
      .then(({ loader }) => (active ? loader.init() : undefined))
      .catch((reason: unknown) => {
        const cancelled =
          typeof reason === 'object' && reason !== null && 'type' in reason && reason.type === 'cancelation'
        if (active && !cancelled) onFailure()
      })
    return () => {
      active = false
    }
  }, [onFailure])
  return null
}

export const TypescriptPlayground = ({ autoOpen, onAfterClose }: ToolComponentProps) => {
  const [errors, setErrors] = useState<Array<DiagnosticError>>([])
  const [editorMounted, setEditorMounted] = useState(false)
  const [monacoFailed, setMonacoFailed] = useState(false)
  // True from a keystroke until the debounced recompute starts: the JS shown
  // no longer matches the source, though nothing is pending yet.
  const [sourceChanged, setSourceChanged] = useState(false)
  const editorRef = useRef<EditorInstance | null>(null)
  const monacoRef = useRef<Monaco | null>(null)
  const {
    pending: transpiling,
    reset: clearOutput,
    result: transpiledJs,
    run: transpile,
  } = useAsyncAction<string>(
    async () => {
      const editor = editorRef.current
      const monaco = monacoRef.current
      if (!editor || !monaco) return ''
      const model = editor.getModel()
      if (!model) return ''
      const worker = await monaco.languages.typescript.getTypeScriptWorker()
      const client = await worker(model.uri)
      const out = await client.getEmitOutput(model.uri.toString())
      return out.outputFiles[0]?.text ?? ''
    },
    { errorLabel: 'Failed to transpile TypeScript', keepPreviousResult: true },
  )

  const debouncedTranspile = useDebounceCallback(() => {
    setSourceChanged(false)
    transpile()
  }, 500)

  const handleBeforeMount = (monaco: Monaco) => {
    monaco.languages.typescript.typescriptDefaults.setCompilerOptions({
      allowNonTsExtensions: true,
      esModuleInterop: true,
      forceConsistentCasingInFileNames: true,
      jsx: monaco.languages.typescript.JsxEmit.ReactJSX,
      module: monaco.languages.typescript.ModuleKind.ESNext,
      moduleResolution: monaco.languages.typescript.ModuleResolutionKind.NodeJs,
      noEmit: false,
      skipLibCheck: true,
      strict: true,
      target: monaco.languages.typescript.ScriptTarget.ESNext,
    })
  }

  const handleMonacoFailure = useCallback(() => setMonacoFailed(true), [])
  // The dialog body (and its editors) unmounts on close; the next open mounts fresh editors.
  const handleReset = useCallback(() => {
    setEditorMounted(false)
    clearOutput()
  }, [clearOutput])

  const handleEditorMount = (editorInstance: EditorInstance, monaco: Monaco) => {
    editorRef.current = editorInstance
    monacoRef.current = monaco
    setEditorMounted(true)
    // A fresh editor holds the sample: output kept from the last opening (or
    // from a run that landed after it closed) is not this source's.
    clearOutput()
    transpile()
  }

  const handleEditorChange = () => {
    setSourceChanged(true)
    debouncedTranspile()
  }

  const handleValidation = (markers: Array<MarkerData>) => {
    if (!monacoRef.current) return
    const severity = monacoRef.current.MarkerSeverity
    setErrors(
      markers
        .filter((m) => m.severity === severity.Error || m.severity === severity.Warning)
        .map((m) => ({
          column: m.startColumn,
          line: m.startLineNumber,
          message: m.message,
          severity: m.severity === severity.Error ? 'error' : 'warning',
        })),
    )
  }

  // Copy is disabled (an empty value) while the shown JS may not match the source.
  const copyableJs = transpiling || sourceChanged ? '' : (transpiledJs ?? '')

  const errorCount = errors.filter((e) => e.severity === 'error').length
  const warningCount = errors.filter((e) => e.severity === 'warning').length

  return (
    <ToolDialogFrame
      autoOpen={autoOpen}
      description={toolEntry?.description}
      onAfterClose={onAfterClose}
      onReset={handleReset}
      title="TypeScript Playground"
      triggers={[{ label: 'Open' }]}
    >
      <div className="flex w-full grow flex-col gap-4">
        <MonacoLoadWatcher onFailure={handleMonacoFailure} />
        {monacoFailed ? (
          <div className="rounded border border-error/40 bg-error/10 p-3 text-body-sm text-error" role="alert">
            The code editor could not be loaded. Check your connection (the editor is fetched from cdn.jsdelivr.net) and
            reload the page.
          </div>
        ) : (
          <div className="flex flex-col gap-4 tablet:flex-row">
            <div aria-label="TypeScript code editor" className="flex min-w-0 flex-1 flex-col gap-1">
              <h3 className="text-body-sm font-semibold text-gray-100">TypeScript</h3>
              <div className="h-[300px] overflow-hidden rounded border border-gray-800 tablet:h-[400px]">
                <Suspense fallback={<EditorSkeleton />}>
                  <Editor
                    beforeMount={handleBeforeMount}
                    defaultLanguage="typescript"
                    defaultValue={SAMPLE_CODE}
                    height="100%"
                    loading={<EditorSkeleton />}
                    onChange={handleEditorChange}
                    onMount={handleEditorMount}
                    onValidate={handleValidation}
                    options={EDITOR_OPTIONS}
                    theme="vs-dark"
                  />
                </Suspense>
              </div>
            </div>

            <div aria-label="JavaScript output (read-only)" className="flex min-w-0 flex-1 flex-col gap-1">
              <div className="flex items-center justify-between">
                <h3 className="text-body-sm font-semibold text-gray-100">JavaScript</h3>
                <CopyButton label="JS" value={copyableJs} />
              </div>
              <div className="h-[300px] overflow-hidden rounded border border-gray-800 tablet:h-[400px]">
                <Suspense fallback={<EditorSkeleton />}>
                  <Editor
                    defaultLanguage="javascript"
                    height="100%"
                    loading={<EditorSkeleton />}
                    options={READONLY_EDITOR_OPTIONS}
                    theme="vs-dark"
                    value={transpiledJs ?? ''}
                  />
                </Suspense>
              </div>
            </div>
          </div>
        )}

        <div aria-live="polite" className="flex flex-col gap-2" role="status">
          {monacoFailed || !editorMounted ? null : errors.length > 0 ? (
            <>
              <p className="text-body-xs font-semibold text-gray-300">
                {errorCount > 0 && `${errorCount} error${errorCount !== 1 ? 's' : ''}`}
                {errorCount > 0 && warningCount > 0 && ', '}
                {warningCount > 0 && `${warningCount} warning${warningCount !== 1 ? 's' : ''}`}
              </p>
              <ul className="max-h-40 overflow-y-auto rounded border border-gray-800 bg-gray-950 p-2">
                {errors.map((error) => (
                  <li
                    aria-label={`${error.severity === 'error' ? 'Error' : 'Warning'} on line ${error.line}: ${error.message}`}
                    className="flex items-start gap-2 px-1 py-0.5 font-mono text-body-xs"
                    key={`${error.line}-${error.column}-${error.message}`}
                  >
                    <span className={severityStyles({ severity: error.severity })}>
                      {error.severity === 'error' ? '●' : '▲'}
                    </span>
                    <span className="shrink-0 text-gray-500">
                      Line {error.line}:{error.column}
                    </span>
                    <span className="text-gray-300">{error.message}</span>
                  </li>
                ))}
              </ul>
            </>
          ) : (
            <p className="text-body-xs text-success">No errors</p>
          )}
        </div>
      </div>
    </ToolDialogFrame>
  )
}
