// The CodeMirror bridge with languages (ADR-0033 §3): the plain bridge's editor,
// with JSON and SQL. It is a whole bundle, not an add-on to the plain one, since
// a second copy of `@codemirror/state` would break CodeMirror's `instanceof`
// checks. db-diagram uses it for all of its editors, so that its pages load one
// CodeMirror.
import { json } from '@codemirror/lang-json'
import { sql } from '@codemirror/lang-sql'

import { mounter } from './codemirror-editor.ts'

export type { Changes, Editor, Language, Options } from './codemirror-editor.ts'

// As `ImportJsonSchemaPanel` and `ImportSqlPanel` call them. The SQL dialect the
// import panel offers goes to its parser, not to the highlighting.
export const mount = mounter({ json: json(), sql: sql() })
