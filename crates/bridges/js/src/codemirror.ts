import { Annotation, StateEffect } from '@codemirror/state'
import { EditorView, placeholder } from '@codemirror/view'

import { setup } from './codemirror-setup.ts'
import { base, compact, field, sizing } from './codemirror-theme.ts'

export type Options = {
  ariaLabel?: string
  ariaLabelledBy?: string
  compact: boolean
  disabled: boolean
  doc: string
  height?: string
  id?: string
  minHeight?: string
  placeholder?: string
}

/** What `update` changes on a mounted editor. */
export type Changes = Pick<Options, 'disabled'>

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

export const mount = (parentId: string, options: Options, onChange: (doc: string) => void): Editor => {
  const parent = document.getElementById(parentId)
  if (!parent) throw new Error(`no element has the id "${parentId}"`)
  const extensions = [
    sizing(options),
    options.placeholder ? placeholder(options.placeholder) : [],
    setup,
    field,
    base,
    EditorView.updateListener.of((update) => {
      if (!update.docChanged || update.transactions.some((tr) => tr.annotation(fromOutside))) return
      onChange(update.state.doc.toString())
    }),
    EditorView.lineWrapping,
    EditorView.contentAttributes.of(contentAttributes(options)),
    options.compact ? compact : [],
  ]
  /** The same instances each time, so the history survives a reconfiguration. */
  const configuration = (disabled: boolean) => [extensions, EditorView.editable.of(!disabled)]
  let { disabled } = options
  const view = new EditorView({ doc: options.doc, extensions: configuration(disabled), parent })
  return {
    destroy: () => view.destroy(),
    setValue: (doc) => {
      // Compared as the editor stores it, so that CRLF text it already shows leaves
      // the caret where it is. React compares the strings, but only runs when its
      // value changes; this runs whenever it is called.
      if (view.state.toText(doc).eq(view.state.doc)) return
      view.dispatch({ annotations: fromOutside.of(true), changes: { from: 0, insert: doc, to: view.state.doc.length } })
    },
    // As React does when `editable` changes, and only then: what a command
    // appended is dropped, so an open search panel closes and cannot replace text
    // in a disabled editor. As there, the state is not made read-only.
    update: (changes) => {
      if (changes.disabled === disabled) return
      disabled = changes.disabled
      view.dispatch({ effects: StateEffect.reconfigure.of(configuration(disabled)) })
    },
  }
}
