// The editor both CodeMirror bridges mount: `codemirror.ts`, with no language,
// and `codemirror-lang.ts`, with JSON and SQL. Each bridge is built on its own, so
// each ships its own copy (ADR-0033 §3).
import { Annotation, type Extension, StateEffect } from '@codemirror/state'
import { EditorView, placeholder } from '@codemirror/view'

import { setup } from './codemirror-setup.ts'
import { base, compact, field, sizing } from './codemirror-theme.ts'

/** What an editor can highlight. A bridge reads the ones it ships. */
export type Language = 'json' | 'sql'

type Languages = Partial<Record<Language, Extension>>

export type Options = {
  ariaLabel?: string
  ariaLabelledBy?: string
  compact: boolean
  disabled: boolean
  doc: string
  height?: string
  id?: string
  /** Absent for plain text. */
  language?: Language
  minHeight?: string
  placeholder?: string
}

/** What `update` changes on a mounted editor: all of these each time, so no language means plain text. */
export type Changes = Pick<Options, 'disabled' | 'language'>

export type Editor = { destroy: () => void; setValue: (doc: string) => void; update: (changes: Changes) => void }

/** Marks the transaction that sets the document from Rust, which Rust is not told back. */
const fromOutside = Annotation.define<boolean>()

/** Only the attributes that are given: an empty one would still name the textbox. */
const contentAttributes = ({ ariaLabel, ariaLabelledBy, id }: Options) => {
  const attributes: Record<string, string> = {}
  if (id) attributes.id = id
  if (ariaLabel) attributes['aria-label'] = ariaLabel
  if (ariaLabelledBy) attributes['aria-labelledby'] = ariaLabelledBy
  return attributes
}

/** The `mount` of a bridge that ships these languages. */
export const mounter =
  (languages: Languages) =>
  (parentId: string, options: Options, onChange: (doc: string) => void): Editor => {
    const languageNamed = (name: Language | undefined): Extension => {
      if (!name) return []
      // Own keys only: an inherited name such as `constructor` is not a language.
      const language = Object.hasOwn(languages, name) ? languages[name] : undefined
      if (!language) throw new Error(`this CodeMirror bridge has no language "${name}"`)
      return language
    }
    const parent = document.getElementById(parentId)
    if (!parent) throw new Error(`no element has the id "${parentId}"`)
    // An earlier theme wins a rule both set, so a compact editor's theme comes before
    // the base one, as `CodeInput` lists them since #445.
    const size = options.compact ? compact : []
    const extensions = [
      sizing(options),
      options.placeholder ? placeholder(options.placeholder) : [],
      setup,
      field,
      size,
      base,
      EditorView.updateListener.of((update) => {
        if (!update.docChanged || update.transactions.some((tr) => tr.annotation(fromOutside))) return
        onChange(update.state.doc.toString())
      }),
      EditorView.lineWrapping,
      EditorView.contentAttributes.of(contentAttributes(options)),
    ]
    /**
     * The same instances each time, so the history survives a reconfiguration. The
     * language sits where `CodeInput` puts the extensions its callers pass.
     */
    const configuration = ({ disabled, language }: Changes) => [
      extensions,
      languageNamed(language),
      EditorView.editable.of(!disabled),
    ]
    let { disabled, language } = options
    const view = new EditorView({ doc: options.doc, extensions: configuration(options), parent })
    return {
      destroy: () => view.destroy(),
      setValue: (doc) => {
        // Compared as the editor stores it, so that CRLF text it already shows leaves
        // the caret where it is. React compares the strings, but only runs when its
        // value changes; this runs whenever it is called.
        if (view.state.toText(doc).eq(view.state.doc)) return
        view.dispatch({
          annotations: fromOutside.of(true),
          changes: { from: 0, insert: doc, to: view.state.doc.length },
        })
      },
      // As React does when `editable` or its extensions change, and only then: what a
      // command appended is dropped, so an open search panel closes and cannot replace
      // text in a disabled editor. As there, the state is not made read-only.
      update: (changes) => {
        if (changes.disabled === disabled && changes.language === language) return
        // First, since a language this bridge lacks throws and must change nothing.
        const next = configuration(changes)
        ;({ disabled, language } = changes)
        view.dispatch({ effects: StateEffect.reconfigure.of(next) })
      },
    }
  }
