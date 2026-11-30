// The plain CodeMirror bridge (ADR-0033 §3): the code field, with no language.
import { mounter } from './codemirror-editor.ts'

export type { Changes, Editor, Language, Options } from './codemirror-editor.ts'

export const mount = mounter({})
