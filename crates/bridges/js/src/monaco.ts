// The Monaco bridge (ADR-0033 §3): the TypeScript Playground's two editors, the
// compiler options, the markers and the emit call, behind one handle. It is what
// React's `TypescriptPlayground` does with `@monaco-editor/react`:
// - a TypeScript editor, with the sample code the Tool passes, `vs-dark`, and
//   React's `EDITOR_OPTIONS` (automatic layout, 14px, no minimap, no scrolling
//   past the last line, two-space tabs);
// - a read-only JavaScript editor under the same options, for the emitted code;
// - the compiler options `beforeMount` sets, with `target` ESNext: `ES2022` is no
//   target in Monaco, which is why `main` fixed it;
// - the markers of the TypeScript model (`onValidate`), and the emit of its file
//   (`getEmitOutput`).
// Monaco is self-hosted from the bridge's files. Its two workers come from
// `monaco-workers.ts`, and `MonacoEnvironment` is set before Monaco runs.
import './monaco-env.ts'
import 'monaco-editor/esm/vs/editor/edcore.main.js'
import 'monaco-editor/esm/vs/basic-languages/javascript/javascript.contribution.js'
import 'monaco-editor/esm/vs/basic-languages/typescript/typescript.contribution.js'
import { editor, type Uri } from 'monaco-editor/esm/vs/editor/editor.api.js'
import type { typescript as TypeScriptApi } from 'monaco-editor/esm/vs/editor/editor.main.js'
import * as languageService from 'monaco-editor/esm/vs/language/typescript/monaco.contribution.js'

import { onWorkerFailure, setWorkerUrls, type WorkerUrls } from './monaco-workers.ts'

// The language service module has no types of its own: Monaco's `editor.main.d.ts`
// declares what it exports as the `typescript` namespace.
const typescript = languageService as unknown as typeof TypeScriptApi

export type Theme = 'dark' | 'light'

/** Where the files of the bridge are: the two workers, and the stylesheet to link. */
export type Urls = WorkerUrls & { stylesheet: string }

export type Options = {
  /** The TypeScript editor opens with this. */
  doc: string
  /** The id of the element the read-only JavaScript editor goes in. */
  jsParentId: string
  theme: Theme
  /** The id of the element the TypeScript editor goes in. */
  tsParentId: string
}

/** One marker of the TypeScript model, as Monaco has it: 1-based lines and columns. */
export type Marker = {
  column: number
  endColumn: number
  endLine: number
  line: number
  message: string
  /** Monaco's `MarkerSeverity`: 1 hint, 2 info, 4 warning, 8 error. */
  severity: number
}

/** What a caller sets to `cancelled` to take back a `mount` that has not made its editors yet. */
export type Cancel = { cancelled: boolean }

/** React's `EDITOR_OPTIONS`. */
const EDITOR_OPTIONS = {
  automaticLayout: true,
  fontSize: 14,
  minimap: { enabled: false },
  scrollBeyondLastLine: false,
  tabSize: 2,
} as const

/** What `beforeMount` sets in React, with the names Monaco's enums give. */
const COMPILER_OPTIONS = {
  allowNonTsExtensions: true,
  esModuleInterop: true,
  forceConsistentCasingInFileNames: true,
  jsx: typescript.JsxEmit.ReactJSX,
  module: typescript.ModuleKind.ESNext,
  moduleResolution: typescript.ModuleResolutionKind.NodeJs,
  noEmit: false,
  skipLibCheck: true,
  strict: true,
  target: typescript.ScriptTarget.ESNext,
} satisfies TypeScriptApi.CompilerOptions

const THEMES = { dark: 'vs-dark', light: 'vs' } as const

/**
 * Turns the JavaScript language service off. The output pane colours its text
 * and offers no more: a service would start a second `ts.worker` for the
 * `javascript` language, and the pane has nothing to ask it (ADR-0033 §3).
 */
const quietJavascript = () => {
  typescript.javascriptDefaults.setModeConfiguration({
    codeActions: false,
    completionItems: false,
    definitions: false,
    diagnostics: false,
    documentHighlights: false,
    documentRangeFormattingEdits: false,
    documentSymbols: false,
    hovers: false,
    inlayHints: false,
    onTypeFormattingEdits: false,
    references: false,
    rename: false,
    signatureHelp: false,
  })
}

/** How many playgrounds are mounted: the workers stop with the last. */
let mounted = 0

/**
 * The models made while a playground is mounted, whoever made them: the language
 * service makes some of its own, such as the library file a definition peek opens.
 * The last playground to close takes those down, unless an editor still shows one.
 */
const madeWhileMounted = new Set<editor.ITextModel>()
let watchingModels: { dispose: () => void } | undefined

/** What the editors that are left show: a model one of them has is not ours to dispose. */
const shownModels = (): Set<editor.ITextModel | null> => {
  const shown = new Set<editor.ITextModel | null>()
  for (const shownEditor of editor.getEditors()) shown.add(shownEditor.getModel())
  for (const diff of editor.getDiffEditors()) {
    const pair = diff.getModel()
    shown.add(pair?.original ?? null)
    shown.add(pair?.modified ?? null)
  }
  return shown
}

/** The stylesheets asked for, by URL, each a promise of its load. */
const stylesheets = new Map<string, Promise<void>>()

/**
 * Links the stylesheet once, and waits for it: Monaco measures its fonts when
 * an editor is made, and the editor would measure before its rules apply.
 * A failed load is forgotten, so the next mount asks again.
 */
const link = (href: string): Promise<void> => {
  const known = stylesheets.get(href)
  if (known !== undefined) return known
  const loaded = new Promise<void>((resolve, reject) => {
    const element = document.createElement('link')
    element.rel = 'stylesheet'
    element.href = href
    element.addEventListener('load', () => resolve())
    element.addEventListener('error', () => {
      element.remove()
      reject(new Error(`Monaco's stylesheet did not load from ${href}`))
    })
    document.head.append(element)
  })
  stylesheets.set(href, loaded)
  loaded.catch(() => stylesheets.delete(href))
  return loaded
}

const parentOf = (id: string): HTMLElement => {
  const parent = document.getElementById(id)
  if (parent === null) throw new Error(`No element with the id "${id}" to put an editor in`)
  return parent
}

export class Playground {
  #closed = false
  readonly #disposables: Array<{ dispose: () => void }> = []
  /** The `emit`s that wait for the worker: each fails with the playground's end or the worker's. */
  readonly #pending = new Set<(error: Error) => void>()
  readonly #jsEditor: editor.IStandaloneCodeEditor
  readonly #jsModel: editor.ITextModel
  readonly #tsEditor: editor.IStandaloneCodeEditor
  readonly #tsModel: editor.ITextModel

  constructor(options: Options, onChange: () => void, onMarkers: (markers: Array<Marker>) => void) {
    const tsParent = parentOf(options.tsParentId)
    const jsParent = parentOf(options.jsParentId)
    const made: Array<{ dispose: () => void }> = []
    try {
      // The TypeScript model is made first: the e2e reads it as `getModels()[0]`.
      this.#tsModel = editor.createModel(options.doc, 'typescript')
      made.push(this.#tsModel)
      this.#jsModel = editor.createModel('', 'javascript')
      made.push(this.#jsModel)
      editor.setTheme(THEMES[options.theme])
      this.#tsEditor = editor.create(tsParent, { ...EDITOR_OPTIONS, model: this.#tsModel })
      made.push(this.#tsEditor)
      this.#jsEditor = editor.create(jsParent, {
        ...EDITOR_OPTIONS,
        domReadOnly: true,
        model: this.#jsModel,
        readOnly: true,
      })
      made.push(this.#jsEditor)
    } catch (error) {
      // What was made goes, so a failed mount leaves no model for the next one to find first.
      for (const disposable of made.reverse()) disposable.dispose()
      throw error
    }
    mounted += 1
    if (mounted === 1) watchingModels = editor.onDidCreateModel((model) => madeWhileMounted.add(model))
    this.#disposables.push(
      {
        // `emit` asks the TypeScript worker only: the editor worker failing does not end it.
        dispose: onWorkerFailure((label) => {
          if (label !== 'typescript' && label !== 'javascript') return
          this.#failPending(new Error(`Monaco's ${label} worker failed`))
        }),
      },
      // Any change of the document, a `setValue` included, as React's `onChange` has it.
      this.#tsModel.onDidChangeContent(() => onChange()),
      editor.onDidChangeMarkers((resources) => {
        if (!resources.some((resource) => resource.toString() === this.#tsModel.uri.toString())) return
        onMarkers(
          editor.getModelMarkers({ resource: this.#tsModel.uri }).map((marker) => ({
            column: marker.startColumn,
            endColumn: marker.endColumn,
            endLine: marker.endLineNumber,
            line: marker.startLineNumber,
            message: marker.message,
            severity: marker.severity,
          })),
        )
      }),
    )
  }

  /** The TypeScript document. */
  get value(): string {
    return this.#tsModel.getValue()
  }

  /** Replaces the TypeScript document. `onChange` hears it, as it hears an edit. */
  setValue(doc: string): void {
    this.#tsModel.setValue(doc)
  }

  /** Shows `text` in the JavaScript editor, unless it shows it already. */
  setOutput(text: string): void {
    if (this.#jsModel.getValue() !== text) this.#jsEditor.setValue(text)
  }

  /**
   * The JavaScript the TypeScript file emits, or an empty string when it emits none.
   * It fails, and does not wait for ever, when the playground closes or the worker fails.
   */
  async emit(): Promise<string> {
    if (this.#closed) throw new Error('The playground is closed')
    let fail: (error: Error) => void = () => undefined
    const failed = new Promise<never>((_resolve, reject) => {
      fail = reject
    })
    this.#pending.add(fail)
    try {
      return await Promise.race([this.#emit(), failed])
    } finally {
      this.#pending.delete(fail)
    }
  }

  async #emit(): Promise<string> {
    const uri: Uri = this.#tsModel.uri
    const worker = await typescript.getTypeScriptWorker()
    // Asking a stopped language service for its worker starts a new one, which nothing would stop.
    if (this.#closed) throw new Error('The playground is closed')
    const client = await worker(uri)
    const out = await client.getEmitOutput(uri.toString())
    return out.outputFiles[0]?.text ?? ''
  }

  #failPending(error: Error): void {
    for (const fail of this.#pending) fail(error)
    this.#pending.clear()
  }

  setTheme(theme: Theme): void {
    editor.setTheme(THEMES[theme])
  }

  /** Lays both editors out again, for when their elements change size. */
  layout(): void {
    this.#tsEditor.layout()
    this.#jsEditor.layout()
  }

  /**
   * Takes both editors and their models down. With the last playground, Monaco's
   * workers stop too: Monaco stops its editor worker when no model is left, and
   * the language service's worker when its options change, so it makes a new
   * one if a playground is mounted again. Closing twice does nothing.
   */
  dispose(): void {
    if (this.#closed) return
    this.#closed = true
    this.#failPending(new Error('The playground is closed'))
    for (const disposable of this.#disposables) disposable.dispose()
    this.#tsEditor.dispose()
    this.#jsEditor.dispose()
    this.#tsModel.dispose()
    this.#jsModel.dispose()
    mounted -= 1
    if (mounted === 0) {
      // A model the language service made, such as the library file a definition peek opens,
      // would keep the editor worker running. Models made before the first playground, and
      // those an editor of someone else still shows, are theirs and stay.
      watchingModels?.dispose()
      watchingModels = undefined
      const shown = shownModels()
      for (const model of madeWhileMounted) if (!model.isDisposed() && !shown.has(model)) model.dispose()
      madeWhileMounted.clear()
      typescript.typescriptDefaults.setCompilerOptions(COMPILER_OPTIONS)
    }
  }
}

/**
 * Links the stylesheet, hands the workers' URLs to Monaco, sets the compiler
 * options, and mounts the two editors. `onChange` hears each change of the
 * TypeScript document, and `onMarkers` the markers of its model after each change
 * of them, all of them, whatever their severity. A `cancel` set before the stylesheet
 * is linked ends the mount with an error and makes no editor.
 */
export const mount = async (
  urls: Urls,
  options: Options,
  onChange: () => void,
  onMarkers: (markers: Array<Marker>) => void,
  cancel: Cancel = { cancelled: false },
): Promise<Playground> => {
  await link(urls.stylesheet)
  // A dropped mount makes nothing: the editors would take the page's theme before it could take them down.
  if (cancel.cancelled) throw new Error('The mount was cancelled')
  setWorkerUrls(urls)
  // Setting the options stops the language service's worker, so a second playground leaves them be.
  if (mounted === 0) {
    typescript.typescriptDefaults.setCompilerOptions(COMPILER_OPTIONS)
    quietJavascript()
  }
  return new Playground(options, onChange, onMarkers)
}

/**
 * Disposes the playground a pending `mount` gives, or one it is given: what a
 * dropped Rust future needs, since a promise cannot be stopped.
 */
export const discard = (playground: Playground | Promise<Playground>): void => {
  if (playground instanceof Playground) playground.dispose()
  else
    playground.then(
      (made) => made.dispose(),
      () => undefined,
    )
}
