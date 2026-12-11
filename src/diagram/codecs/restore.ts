import type { DiagramIndexEntry, DiagramSchema, TableColumn } from '@/types'
import { isRecord, restoreJson } from '@/utils/restore-json'

const EPOCH = new Date(0).toISOString()

// The defaults stored items are laid over. An entry's blank `id` means none was stored.
const INDEX_ENTRY: DiagramIndexEntry = {
  createdAt: EPOCH,
  id: '',
  name: 'Untitled Diagram',
  tableCount: 0,
  updatedAt: EPOCH,
}
const COLUMN: TableColumn = {
  constraints: { isForeignKey: false, isNullable: false, isPrimaryKey: false, isUnique: false },
  id: '',
  name: 'column',
  type: 'VARCHAR',
}
// Unnamed here, `columns` is kept as stored; restoreSchema restores that list.
const TABLE: { columns?: unknown; id: string; name: string; position: { x: number; y: number } } = {
  id: '',
  name: 'table',
  position: { x: 0, y: 0 },
}
const RELATIONSHIP: DiagramSchema['relationships'][number] = {
  id: '',
  relationType: '1:N',
  sourceColumnId: '',
  sourceTableId: '',
  targetColumnId: '',
  targetTableId: '',
}

// A diagram whose entry was lost is listed again, so it can still be opened.
export const restoreIndex = (stored: unknown, diagrams: Record<string, unknown>): Array<DiagramIndexEntry> => {
  const index = restoreJson(stored, [INDEX_ENTRY]).filter(({ id }) => id !== '')
  const listed = new Set(index.map(({ id }) => id))
  const lost = Object.keys(diagrams).filter((id) => !listed.has(id) && isRecord(diagrams[id]))
  return [...index, ...lost.map((id) => ({ ...INDEX_ENTRY, id }))]
}

const recordsOf = (stored: unknown): Array<Record<string, unknown>> =>
  Array.isArray(stored) ? stored.filter(isRecord) : []

// An item stored without an id is kept, under an unused one made from its position.
// So is a later item with an id an earlier one already has: both are kept, the
// first keeps the id (whatever names it keeps pointing at it), and the id made
// for the later one is not one that any item of the list holds, nor one of `named`,
// the ids something else in the diagram points at: a relationship with a missing
// end would otherwise point at the made one.
const restoreList = <T extends { id: string }>(
  stored: unknown,
  item: T,
  idPrefix: string,
  named: ReadonlySet<unknown> = new Set(),
): Array<T> => {
  const items = recordsOf(stored)
  const taken = new Set(items.map(({ id }) => id))
  const used = new Set<string>()
  const unusedId = (i: number): string => {
    let id = `${idPrefix}_${i}`
    while (taken.has(id) || named.has(id)) id += '_'
    taken.add(id)
    return id
  }
  return items.map((value, i) => {
    const restored = restoreJson(value, { ...item, id: '' })
    const id = typeof value.id === 'string' && !used.has(value.id) ? value.id : unusedId(i)
    used.add(id)
    return { ...restored, id }
  })
}

const toCoordinate = (value: unknown): number => (Number.isFinite(value) ? (value as number) : 0)

export const restoreSchema = (stored: Record<string, unknown>): DiagramSchema => {
  const links = recordsOf(stored.relationships)
  const namedTables = new Set(links.flatMap((link) => [link.sourceTableId, link.targetTableId]))
  const namedColumns = new Set(links.flatMap((link) => [link.sourceColumnId, link.targetColumnId]))
  const tables = restoreList(stored.tables, TABLE, 't', namedTables).map((table) => ({
    ...table,
    columns: restoreList(table.columns, COLUMN, 'c', namedColumns),
    position: { x: toCoordinate(table.position.x), y: toCoordinate(table.position.y) },
  }))
  // Of several tables stored with one id, a relationship's end is the first that has its column.
  const ownerOf = new Map<string, string>()
  const endKey = (tableId: string, columnId: string) => JSON.stringify([tableId, columnId])
  recordsOf(stored.tables).forEach(({ id: storedId }, i) => {
    const table = tables[i]
    if (!table || typeof storedId !== 'string') return
    for (const column of table.columns) {
      const key = endKey(storedId, column.id)
      if (!ownerOf.has(key)) ownerOf.set(key, table.id)
    }
  })
  const tableIds = new Set(tables.map(({ id }) => id))
  const relationships = restoreList(stored.relationships, RELATIONSHIP, 'r')
    .map((link) => ({
      ...link,
      sourceTableId: ownerOf.get(endKey(link.sourceTableId, link.sourceColumnId)) ?? link.sourceTableId,
      targetTableId: ownerOf.get(endKey(link.targetTableId, link.targetColumnId)) ?? link.targetTableId,
    }))
    .filter(({ sourceTableId, targetTableId }) => tableIds.has(sourceTableId) && tableIds.has(targetTableId))
  return { relationships, tables }
}
