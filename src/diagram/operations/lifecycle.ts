import type { DiagramDocument, DiagramSchema, EditorRelation, EditorTable } from '@/types'

import { createInitialDocument } from '../state'

export const newDiagram = (): DiagramDocument => createInitialDocument()

export const setDiagramName = (doc: DiagramDocument, name: string): DiagramDocument => ({
  ...doc,
  diagramName: name,
})

// A stored table or relationship may carry fields the types do not name (a
// newer build wrote them; ADR-0032 decision 1). They stay on the editor's item
// and documentToSchema writes them back. The named fields are always set from
// the stored ones last, so an old copy never wins over them. The editor names a
// relationship's ends and kind differently, so the stored copies of those are
// not kept next to them.
const toEditorTable = (t: DiagramSchema['tables'][number]): EditorTable => ({
  ...t,
  id: t.id,
  name: t.name,
  columns: t.columns.map((c) => ({ ...c, constraints: { ...c.constraints } })),
  position: { ...t.position },
})

const toEditorRelation = (r: DiagramSchema['relationships'][number]): EditorRelation => {
  const { relationType, sourceColumnId, sourceTableId, targetColumnId, targetTableId, ...unnamed } = r
  return {
    ...unnamed,
    id: r.id,
    source: { tableId: sourceTableId, columnId: sourceColumnId },
    target: { tableId: targetTableId, columnId: targetColumnId },
    kind: relationType,
  }
}

export const schemaToDocument = (schema: DiagramSchema, base: DiagramDocument): DiagramDocument => {
  const tables: Record<string, EditorTable> = {}
  const tableOrder: Array<string> = []
  for (const t of schema.tables) {
    tables[t.id] = toEditorTable(t)
    tableOrder.push(t.id)
  }
  const relations: Record<string, EditorRelation> = {}
  const relationOrder: Array<string> = []
  for (const r of schema.relationships) {
    relations[r.id] = toEditorRelation(r)
    relationOrder.push(r.id)
  }
  return {
    ...base,
    tables,
    tableOrder,
    relations,
    relationOrder,
  }
}

export const mergeSchemaIntoDocument = (schema: DiagramSchema, base: DiagramDocument): DiagramDocument => {
  const tables: Record<string, EditorTable> = { ...base.tables }
  const tableOrder: Array<string> = [...base.tableOrder]
  for (const t of schema.tables) {
    if (!tables[t.id]) tableOrder.push(t.id)
    tables[t.id] = toEditorTable(t)
  }
  const relations: Record<string, EditorRelation> = { ...base.relations }
  const relationOrder: Array<string> = [...base.relationOrder]
  for (const r of schema.relationships) {
    if (!relations[r.id]) relationOrder.push(r.id)
    relations[r.id] = toEditorRelation(r)
  }
  return {
    ...base,
    tables,
    tableOrder,
    relations,
    relationOrder,
  }
}
