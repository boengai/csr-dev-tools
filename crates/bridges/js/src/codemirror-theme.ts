// The look of React's code field (src/components/common/input/CodeInput.tsx):
// its `@uiw/codemirror-themes` theme, written out, and its two `EditorView`
// themes. An earlier theme wins a rule both set, so `field` keeps React's
// order, in which `base` comes before `compact`.
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import type { Extension } from '@codemirror/state'
import { EditorView } from '@codemirror/view'
import { tags } from '@lezer/highlight'

const FONT = "'Space Mono', monospace"
const SELECTION = 'oklch(0.55 0.22 310 / 0.5)'
const ACTIVE_LINE = 'oklch(0.15 0.008 270 / 0.5)'

const colours = EditorView.theme(
  {
    '&': { backgroundColor: 'var(--color-gray-950)', color: 'var(--color-gray-200)' },
    '&.cm-editor .cm-scroller': { fontFamily: FONT },
    '.cm-gutters': {
      backgroundColor: 'var(--color-gray-950)',
      borderRightColor: 'var(--color-gray-800)',
      color: 'var(--color-gray-600)',
    },
    '.cm-content': { caretColor: 'var(--color-primary-light)' },
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: 'var(--color-primary-light)' },
    '.cm-activeLine': { backgroundColor: ACTIVE_LINE },
    '.cm-activeLineGutter': { backgroundColor: ACTIVE_LINE, color: 'var(--color-gray-300)' },
    '&.cm-focused .cm-selectionBackground, & .cm-line::selection, & .cm-selectionLayer .cm-selectionBackground, .cm-content ::selection':
      { background: `${SELECTION} !important` },
    '& .cm-selectionMatch': { backgroundColor: 'oklch(0.55 0.22 310 / 0.1)' },
  },
  { dark: true },
)

const highlighting = HighlightStyle.define([
  { color: 'var(--color-gray-600)', tag: tags.comment },
  { color: 'var(--color-success)', tag: tags.string },
  { color: 'var(--color-warning)', tag: tags.number },
  { color: 'var(--color-primary-light)', tag: tags.keyword },
  { color: 'var(--color-info)', tag: tags.propertyName },
  { color: 'oklch(0.7 0.15 310)', tag: tags.typeName },
  { color: 'var(--color-warning)', tag: tags.bool },
  { color: 'var(--color-gray-500)', tag: tags.null },
  { color: 'var(--color-gray-400)', tag: tags.operator },
  { color: 'var(--color-gray-400)', tag: tags.bracket },
  { color: 'var(--color-gray-400)', tag: tags.punctuation },
])

export const base = EditorView.theme({
  '&': {
    border: '1px solid var(--color-gray-700)',
    borderRadius: 'var(--radius-sm)',
    fontSize: '0.875rem',
    transition: 'border-color 0.15s, box-shadow 0.15s',
  },
  '&.cm-focused': {
    borderColor: 'var(--color-primary)',
    boxShadow: '0 0 0 2px oklch(0.55 0.22 310 / 0.15)',
    outline: 'none',
  },
  '.cm-scroller': { fontFamily: FONT, lineHeight: '1.625' },
  '.cm-content': { padding: '8px 0' },
  '.cm-line': { padding: '1.5px 16px 0 12px' },
  '.cm-gutters': { borderRight: '1px solid var(--color-gray-800)' },
  '.cm-placeholder': { color: 'var(--color-gray-500)', fontFamily: FONT },
})

export const compact = EditorView.theme({
  '&': { fontSize: '0.75rem' },
  '.cm-line': { padding: '0 8px' },
})

/** The editor's own box. */
type Box = { height?: string; minHeight?: string }

/** The box first, as `@uiw/react-codemirror` places it: the scroller fills the height given. */
export const sizing = ({ height, minHeight }: Box): Extension => [
  height || minHeight ? EditorView.theme({ '&': { height: height ?? null, minHeight: minHeight ?? null } }) : [],
  EditorView.theme({ '& .cm-scroller': { height: '100% !important' } }),
]

export const field: Extension = [colours, syntaxHighlighting(highlighting)]
