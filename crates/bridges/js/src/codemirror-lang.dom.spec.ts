import { currentCompletions, startCompletion } from '@codemirror/autocomplete'
import { EditorView } from '@codemirror/view'
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'

import { type Editor, mount, type Options } from './codemirror-lang.ts'

const OPTIONS: Options = { compact: false, disabled: false, doc: '' }

const editors: Array<Editor> = []

/** An editor in a fresh element of the page, and that element. */
const open = (options: Partial<Options> = {}) => {
  const parent = document.body.appendChild(document.createElement('div'))
  parent.id = `parent-${editors.length}`
  const editor = mount(parent.id, { ...OPTIONS, ...options }, () => {})
  editors.push(editor)
  return { editor, parent }
}

/** The colour the page gives the token whose text is `token`. */
const colourOf = (parent: Element, token: string) => {
  const span = [...parent.querySelectorAll('.cm-line span')].find((element) => element.textContent === token)
  return span ? getComputedStyle(span).color : 'plain'
}

describe('the CodeMirror bridge with languages', () => {
  beforeAll(() => {
    // CodeMirror measures text ranges; jsdom has no layout.
    Range.prototype.getClientRects ??= () => [] as unknown as DOMRectList
    Range.prototype.getBoundingClientRect ??= () => new DOMRect()
  })

  afterEach(() => {
    editors.splice(0).forEach((editor) => editor.destroy())
    document.body.replaceChildren()
  })

  it('colours JSON as the code field does', () => {
    const { parent } = open({ doc: '{"name": "ada", "age": 36}', language: 'json' })

    expect(colourOf(parent, '"name"')).toBe('var(--color-info)')
    expect(colourOf(parent, '"ada"')).toBe('var(--color-success)')
    expect(colourOf(parent, '36')).toBe('var(--color-warning)')
  })

  it('colours SQL as the code field does', () => {
    const { parent } = open({ doc: "SELECT name FROM users WHERE city = 'Oslo' LIMIT 10 -- first", language: 'sql' })

    expect(colourOf(parent, 'SELECT')).toBe('var(--color-primary-light)')
    expect(colourOf(parent, "'Oslo'")).toBe('var(--color-success)')
    expect(colourOf(parent, '10')).toBe('var(--color-warning)')
    expect(colourOf(parent, '-- first')).toBe('var(--color-gray-600)')
  })

  it('shows plain text when no language is given', () => {
    const { parent } = open({ doc: 'SELECT 10' })

    expect(colourOf(parent, 'SELECT')).toBe('plain')
    expect(colourOf(parent, '10')).toBe('plain')
  })

  it('offers SQL keywords as they are typed', async () => {
    const { parent } = open({ doc: 'sele', language: 'sql' })
    const view = EditorView.findFromDOM(parent.querySelector<HTMLElement>('.cm-content')!)!
    view.dispatch({ selection: { anchor: 4 } })

    startCompletion(view)

    await vi.waitFor(() => expect(currentCompletions(view.state).map(({ label }) => label)).toContain('select'))
  })

  it('changes the language of a mounted editor, and back to plain text', () => {
    const { editor, parent } = open({ doc: 'true' })

    editor.update({ disabled: false, language: 'json' })
    expect(colourOf(parent, 'true')).toBe('var(--color-warning)')

    editor.update({ disabled: false })
    expect(colourOf(parent, 'true')).toBe('plain')
  })

  it('refuses a language it does not ship, before it adds an editor', () => {
    const language = 'dbml' as Options['language']

    expect(() => open({ language })).toThrow('this CodeMirror bridge has no language "dbml"')
    expect(document.querySelector('.cm-editor')).toBeNull()
  })

  // A name the language table only inherits, such as `constructor`, is not a language.
  it('refuses an inherited key as a language', () => {
    for (const name of ['constructor', 'toString', '__proto__']) {
      const language = name as Options['language']

      expect(() => open({ language })).toThrow(`this CodeMirror bridge has no language "${name}"`)
      expect(document.querySelector('.cm-editor')).toBeNull()
    }
  })
})
