import { EditorView } from '@codemirror/view'
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'

import { type Editor, mount, type Options } from './codemirror.ts'

const OPTIONS: Options = { compact: false, disabled: false, doc: '' }

const editors: Array<Editor> = []

/** An editor in a fresh element of the page, and that element. */
const open = (options: Partial<Options> = {}) => {
  const parent = document.body.appendChild(document.createElement('div'))
  parent.id = `parent-${editors.length}`
  const onChange = vi.fn<(doc: string) => void>()
  const editor = mount(parent.id, { ...OPTIONS, ...options }, onChange)
  editors.push(editor)
  return { editor, onChange, parent }
}

/** The editable element: the textbox a label and the journeys point at. */
const textbox = (parent: Element) => parent.querySelector<HTMLElement>('.cm-content')!

/** Edits as a person does: a transaction on the view, since jsdom types nothing into contenteditable. */
const type = (parent: Element, text: string) => {
  const view = EditorView.findFromDOM(textbox(parent))!
  view.dispatch({ changes: { from: view.state.doc.length, insert: text }, userEvent: 'input.type' })
}

/** A key press on the textbox, where CodeMirror listens for its keymap. jsdom is no Mac, so Mod is Ctrl. */
const press = (parent: Element, key: string, keyCode: number, modifiers: KeyboardEventInit = {}) =>
  textbox(parent).dispatchEvent(
    new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key, keyCode, ...modifiers }),
  )

/** The document as the page shows it, one `.cm-line` per line. */
const shown = (parent: Element) => [...parent.querySelectorAll('.cm-line')].map((line) => line.textContent)

describe('the CodeMirror bridge', () => {
  beforeAll(() => {
    // CodeMirror measures text ranges; jsdom has no layout.
    Range.prototype.getClientRects ??= () => [] as unknown as DOMRectList
    Range.prototype.getBoundingClientRect ??= () => new DOMRect()
  })

  afterEach(() => {
    editors.splice(0).forEach((editor) => editor.destroy())
    document.body.replaceChildren()
  })

  it('shows the document inside the element with the given id', () => {
    const { parent } = open({ doc: 'first\nsecond' })

    expect(shown(parent)).toEqual(['first', 'second'])
  })

  it('puts the id and the accessible name on the textbox', () => {
    const { parent } = open({ ariaLabel: 'DBML schema', ariaLabelledBy: 'source-label', id: 'dialog-source' })

    expect(textbox(parent).id).toBe('dialog-source')
    expect(textbox(parent).getAttribute('aria-label')).toBe('DBML schema')
    expect(textbox(parent).getAttribute('aria-labelledby')).toBe('source-label')
  })

  it('leaves out each content attribute that is not given', () => {
    const { parent } = open()

    expect(textbox(parent).hasAttribute('id')).toBe(false)
    expect(textbox(parent).hasAttribute('aria-label')).toBe(false)
    expect(textbox(parent).hasAttribute('aria-labelledby')).toBe(false)
  })

  it('wraps long lines', () => {
    const { parent } = open()

    expect(textbox(parent).classList.contains('cm-lineWrapping')).toBe(true)
  })

  it('tells the whole document after each edit', () => {
    const { onChange, parent } = open({ doc: 'a' })

    type(parent, 'b')
    type(parent, 'c')

    expect(onChange.mock.calls).toEqual([['ab'], ['abc']])
  })

  it('tells nothing when only the selection moves', () => {
    const { onChange, parent } = open({ doc: 'abc' })

    EditorView.findFromDOM(textbox(parent))!.dispatch({ selection: { anchor: 2 } })

    expect(onChange).not.toHaveBeenCalled()
  })

  it('takes a new document from outside without telling it back', () => {
    const { editor, onChange, parent } = open({ doc: 'old' })

    editor.setValue('new\ntext')

    expect(shown(parent)).toEqual(['new', 'text'])
    expect(onChange).not.toHaveBeenCalled()
  })

  it('tells the edits made after a document set from outside', () => {
    const { editor, onChange, parent } = open()

    editor.setValue('set')
    type(parent, '!')

    expect(onChange.mock.calls).toEqual([['set!']])
  })

  it('keeps the caret when the document set from outside is the one shown', () => {
    const { editor, parent } = open({ doc: 'abc' })
    const view = EditorView.findFromDOM(textbox(parent))!
    view.dispatch({ selection: { anchor: 2 } })

    editor.setValue('abc')

    expect(view.state.selection.main.anchor).toBe(2)
  })

  it('keeps the caret when the CRLF document set from outside is the one shown', () => {
    const { editor, parent } = open({ doc: 'one\r\ntwo' })
    const view = EditorView.findFromDOM(textbox(parent))!
    view.dispatch({ selection: { anchor: 5 } })

    editor.setValue('one\r\ntwo')

    expect(view.state.selection.main.anchor).toBe(5)
  })

  it('takes no typing while disabled, and takes it again once enabled', () => {
    const { editor, parent } = open({ disabled: true })
    expect(textbox(parent).getAttribute('contenteditable')).toBe('false')

    editor.update({ disabled: false })
    expect(textbox(parent).getAttribute('contenteditable')).toBe('true')

    editor.update({ disabled: true })
    expect(textbox(parent).getAttribute('contenteditable')).toBe('false')
  })

  // React reconfigures the whole editor when `editable` changes, which drops
  // what a command appended: an open search panel closes, either way.
  it.each([false, true])('closes an open search panel when disabled changes from %s', (disabled) => {
    const { editor, parent } = open({ disabled })
    press(parent, 'f', 70, { ctrlKey: true })
    expect(parent.querySelector('.cm-search')).not.toBeNull()

    editor.update({ disabled: !disabled })

    expect(parent.querySelector('.cm-search')).toBeNull()
  })

  it('keeps an open search panel when disabled does not change', () => {
    const { editor, parent } = open()
    press(parent, 'f', 70, { ctrlKey: true })

    editor.update({ disabled: false })

    expect(parent.querySelector('.cm-search')).not.toBeNull()
  })

  it('keeps the undo history across a disable and an enable', () => {
    const { editor, onChange, parent } = open({ doc: 'a' })
    type(parent, 'b')

    editor.update({ disabled: true })
    editor.update({ disabled: false })
    press(parent, 'z', 90, { ctrlKey: true })

    expect(onChange).toHaveBeenLastCalledWith('a')
  })

  it('shows the placeholder over an empty document', () => {
    const { parent } = open({ placeholder: 'Paste JSON Schema...' })

    expect(parent.querySelector('.cm-placeholder')?.textContent).toBe('Paste JSON Schema...')
  })

  it('shows no placeholder when none is given', () => {
    const { parent } = open()

    expect(parent.querySelector('.cm-placeholder')).toBeNull()
  })

  it('throws, naming the id, when the page has no element with it', () => {
    expect(() => mount('gone', OPTIONS, () => {})).toThrow('no element has the id "gone"')
  })

  it('removes itself from the page when destroyed', () => {
    const { editor, parent } = open({ doc: 'bye' })

    editor.destroy()

    expect(parent.childElementCount).toBe(0)
  })

  // React's `basicSetup` options and @uiw/react-codemirror's defaults.
  it('numbers the lines, with no fold gutter', () => {
    const { parent } = open({ doc: '{\n}' })

    expect(parent.querySelector('.cm-lineNumbers')).not.toBeNull()
    expect(parent.querySelector('.cm-foldGutter')).toBeNull()
  })

  it('indents the line on Tab', () => {
    const { onChange, parent } = open({ doc: 'a' })

    press(parent, 'Tab', 9)

    expect(onChange).toHaveBeenLastCalledWith('  a')
  })

  it('undoes an edit on Mod-z', () => {
    const { onChange, parent } = open({ doc: 'a' })
    type(parent, 'b')

    press(parent, 'z', 90, { ctrlKey: true })

    expect(onChange).toHaveBeenLastCalledWith('a')
  })

  it('opens the search panel on Mod-f', () => {
    const { parent } = open()

    press(parent, 'f', 70, { ctrlKey: true })

    expect(parent.querySelector('.cm-search')).not.toBeNull()
  })

  it('closes a bracket as it is typed', () => {
    const { parent } = open()
    const view = EditorView.findFromDOM(textbox(parent))!

    // What CodeMirror calls for text typed into the page.
    view.state.facet(EditorView.inputHandler).some((handle) => handle(view, 0, 0, '(', () => view.state.update({})))

    expect(shown(parent)).toEqual(['()'])
  })

  const box = (parent: Element) => getComputedStyle(parent.querySelector('.cm-editor')!)

  it('takes the height and the least height it is given', () => {
    const { parent } = open({ height: '192px', minHeight: '96px' })

    expect(box(parent).height).toBe('192px')
    expect(box(parent).minHeight).toBe('96px')
  })

  it('sets no height of its own', () => {
    const { parent } = open()

    expect(box(parent).height).toBe('auto')
    expect(box(parent).minHeight).toBe('auto')
  })

  it('draws the code field in its colours', () => {
    const { parent } = open()

    expect(box(parent).backgroundColor).toBe('var(--color-gray-950)')
    expect(box(parent).fontSize).toBe('14px')
  })

  // React lists its compact theme after its base theme, and CodeMirror gives the
  // earlier one precedence, so `size="compact"` draws as the default does there.
  it('draws a compact editor as React does, with the base theme winning', () => {
    const { parent } = open({ compact: true, doc: 'x' })
    const line = getComputedStyle(parent.querySelector('.cm-line')!)

    expect(box(parent).fontSize).toBe('14px')
    expect([line.paddingTop, line.paddingLeft]).toEqual(['1.5px', '12px'])
  })

  // A page that wants a language loads `codemirror-lang`. Plain text in its place
  // would pass for a highlighter that does nothing.
  it('refuses a language at mount, and adds no editor', () => {
    expect(() => open({ language: 'json' })).toThrow('this CodeMirror bridge has no language "json"')
    expect(document.querySelector('.cm-editor')).toBeNull()
  })

  it('refuses a language on a mounted editor, and changes nothing', () => {
    const { editor, parent } = open()

    expect(() => editor.update({ disabled: true, language: 'sql' })).toThrow('has no language "sql"')
    // Not recorded as applied: the same change is refused again.
    expect(() => editor.update({ disabled: true, language: 'sql' })).toThrow('has no language "sql"')
    expect(textbox(parent).getAttribute('contenteditable')).toBe('true')

    editor.update({ disabled: true })
    expect(textbox(parent).getAttribute('contenteditable')).toBe('false')
  })
})
