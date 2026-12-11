import { generateDbml } from '@/diagram/codecs/dbml'
import { generateMermaidER } from '@/diagram/codecs/mermaid'
import { generateSql } from '@/diagram/codecs/sql'
import { generateTypeScript } from '@/diagram/codecs/typescript'
import type { DiagramDocument, DiagramSchema, SqlDialect } from '@/types'

// Fields the types do not name were kept on the table or relationship when it
// was loaded (see lifecycle.ts); they are written back, and the named fields
// are set last. The DBML, SQL, Mermaid and TypeScript writers read named
// fields only, so the extras reach the stored diagram and the JSON file, which
// have room for them, and nothing else.
export const documentToSchema = (doc: DiagramDocument): DiagramSchema => ({
  tables: doc.tableOrder
    .map((id) => doc.tables[id])
    .filter((t): t is NonNullable<typeof t> => Boolean(t))
    .map((t) => ({ ...t, id: t.id, name: t.name, columns: t.columns, position: t.position })),
  relationships: doc.relationOrder
    .map((id) => doc.relations[id])
    .filter((r): r is NonNullable<typeof r> => Boolean(r))
    .map(({ kind, source, target, ...unnamed }) => ({
      ...unnamed,
      id: unnamed.id,
      relationType: kind,
      sourceColumnId: source.columnId,
      sourceTableId: source.tableId,
      targetColumnId: target.columnId,
      targetTableId: target.tableId,
    })),
})

export const toDbml = (doc: DiagramDocument): string => generateDbml(documentToSchema(doc))
export const toSql = (doc: DiagramDocument, dialect: SqlDialect): string => generateSql(documentToSchema(doc), dialect)
export const toMermaid = (doc: DiagramDocument): string => generateMermaidER(documentToSchema(doc))
export const toTypeScript = (doc: DiagramDocument): string => generateTypeScript(documentToSchema(doc))
