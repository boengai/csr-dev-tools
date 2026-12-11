import { describe, expect, it, vi } from 'vitest'

import { nth } from '@/test/nth'
import type { DiagramIndexEntry, DiagramSchema } from '@/types'

import { DiagramEditor } from './editor'
import { documentToSchema } from './operations/export'
import { schemaToDocument } from './operations/lifecycle'
import { createInitialDocument } from './state'
import { createInMemoryDiagramStorage } from './storage'

const column = (id: string, name: string) => ({
  constraints: { isForeignKey: false, isNullable: false, isPrimaryKey: id === 'c1', isUnique: false },
  id,
  name,
  type: 'INT' as const,
})

// What a newer or older build may have stored: fields the types do not name.
const storedWithExtras = (): DiagramSchema =>
  ({
    relationships: [
      {
        id: 'r1',
        label: 'owns',
        note: { pinned: true },
        relationType: '1:N',
        sourceColumnId: 'c1',
        sourceTableId: 't1',
        targetColumnId: 'c2',
        targetTableId: 't2',
      },
    ],
    tables: [
      {
        color: 'red',
        columns: [column('c1', 'id')],
        id: 't1',
        meta: { tags: ['a'] },
        name: 'users',
        position: { x: 0, y: 0 },
      },
      { columns: [column('c2', 'user_id')], id: 't2', name: 'posts', position: { x: 300, y: 0 } },
    ],
  }) as unknown as DiagramSchema

const entryOf = (id: string, updatedAt: string): DiagramIndexEntry => ({
  createdAt: '2026-01-01T00:00:00Z',
  id,
  name: id,
  tableCount: 1,
  updatedAt,
})

const openWithExtras = () => {
  const storage = createInMemoryDiagramStorage()
  storage.saveDiagram('d1', storedWithExtras())
  storage.saveIndex([entryOf('d1', '2026-05-01T00:00:00Z')])
  const editor = new DiagramEditor({ clock: () => '2026-06-01T00:00:00Z', storage })
  editor.bootstrap()
  return { editor, storage }
}

describe('fields the types do not name, on tables and relationships', () => {
  it('survive load -> save without an edit to them', () => {
    const { editor, storage } = openWithExtras()
    editor.setDiagramName('Renamed')
    editor.flush()
    const saved = storage.loadDiagram('d1')
    expect(nth(saved?.tables ?? [], 0)).toMatchObject({ color: 'red', meta: { tags: ['a'] } })
    expect(nth(saved?.relationships ?? [], 0)).toMatchObject({ label: 'owns', note: { pinned: true } })
  })

  it('survive renaming and moving a table and editing a relationship, with the named fields new', () => {
    const { editor, storage } = openWithExtras()
    editor.renameTable('t1', 'people')
    editor.moveTable('t1', { x: 40, y: 50 })
    const columnId = editor.addColumn('t2', { constraints: column('c3', 'x').constraints, name: 'extra', type: 'TEXT' })
    editor.updateRelation('r1', {
      kind: 'N:M',
      source: { columnId: 'c1', tableId: 't1' },
      target: { columnId: columnId ?? '', tableId: 't2' },
    })
    editor.flush()
    const saved = storage.loadDiagram('d1')
    expect(nth(saved?.tables ?? [], 0)).toMatchObject({
      color: 'red',
      meta: { tags: ['a'] },
      name: 'people',
      position: { x: 40, y: 50 },
    })
    expect(nth(saved?.relationships ?? [], 0)).toMatchObject({
      label: 'owns',
      note: { pinned: true },
      relationType: 'N:M',
      sourceColumnId: 'c1',
      sourceTableId: 't1',
      targetColumnId: columnId,
      targetTableId: 't2',
    })
  })

  it('are not kept under the names the editor uses for a relationship, and no old copy of a named field stays', () => {
    const { editor } = openWithExtras()
    const relation = editor.getDocument().relations.r1
    // The stored copies of named fields are not carried next to the editor's own.
    expect(relation).not.toHaveProperty('relationType')
    expect(relation).not.toHaveProperty('sourceTableId')
    expect(relation).not.toHaveProperty('targetColumnId')
    expect(relation).toMatchObject({ kind: '1:N', label: 'owns' })
  })

  it('survive a JSON file export and import of the same diagram', () => {
    const { editor } = openWithExtras()
    const file: unknown = JSON.parse(JSON.stringify(documentToSchema(editor.getDocument())))
    const other = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    expect(other.loadFromExportedJson(file, 'Imported')).toBe(true)
    const again = documentToSchema(other.getDocument())
    expect(nth(again.tables, 0)).toMatchObject({ color: 'red' })
    expect(nth(again.relationships, 0)).toMatchObject({ label: 'owns' })
  })

  it('do not change DBML, SQL, Mermaid or TypeScript output', () => {
    const { editor } = openWithExtras()
    const plain = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    const bare = storedWithExtras()
    for (const t of bare.tables) {
      delete (t as Record<string, unknown>).color
      delete (t as Record<string, unknown>).meta
    }
    for (const r of bare.relationships) {
      delete (r as Record<string, unknown>).label
      delete (r as Record<string, unknown>).note
    }
    plain.loadFromExportedJson(bare, 'x')
    editor.loadFromExportedJson(storedWithExtras(), 'x')
    expect(editor.toDbml()).toBe(plain.toDbml())
    for (const dialect of ['mysql', 'postgresql', 'sqlite'] as const) {
      expect(editor.toSql(dialect)).toBe(plain.toSql(dialect))
    }
    expect(editor.toMermaid()).toBe(plain.toMermaid())
    expect(editor.toTypeScript()).toBe(plain.toTypeScript())
  })

  it('do not appear on tables built by "Sync to Diagram", an import or a merge', () => {
    const { editor } = openWithExtras()
    editor.setDbmlText('Table fresh {\n  id int [pk]\n}')
    editor.applyDbmlNow()
    for (const id of editor.getDocument().tableOrder) {
      expect(editor.getDocument().tables[id]).not.toHaveProperty('color')
    }
    expect(editor.getDocument().relationOrder).toHaveLength(0)

    const { editor: merging } = openWithExtras()
    merging.importFromSql('CREATE TABLE extra (id INT PRIMARY KEY);', 'postgresql', { merge: true })
    const merged = merging.getDocument()
    const added = merged.tableOrder.filter((id) => id !== 't1' && id !== 't2')
    expect(added).toHaveLength(1)
    expect(merged.tables[added[0] ?? '']).not.toHaveProperty('color')
    expect(merged.tables.t1).toMatchObject({ color: 'red' })
  })

  it('schemaToDocument keeps them on both and documentToSchema writes them back', () => {
    const doc = schemaToDocument(storedWithExtras(), createInitialDocument())
    expect(doc.tables.t1).toMatchObject({ color: 'red', meta: { tags: ['a'] } })
    expect(doc.relations.r1).toMatchObject({ label: 'owns' })
    const back = documentToSchema(doc)
    expect(back).toEqual(storedWithExtras())
  })
})

describe('DiagramEditor.syncDbmlFromDiagram after a draft with errors', () => {
  it('clears the old errors', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    editor.addTable({ name: 'users' })
    editor.setDbmlText('not dbml')
    editor.applyDbmlNow()
    expect(editor.getDocument().dbmlErrors.length).toBeGreaterThan(0)

    editor.syncDbmlFromDiagram()
    expect(editor.getDocument().dbmlErrors).toEqual([])
    expect(editor.getDocument().dbmlText).toMatch(/users/)
  })

  it('keeps them cleared when the pending parse of the draft runs afterwards', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    editor.addTable({ name: 'users' })
    editor.setDbmlText('not dbml')
    editor.syncDbmlFromDiagram()
    // The panel's debounce fires after the sync and parses what the text is now.
    editor.applyDbmlNow()
    expect(editor.getDocument().dbmlErrors).toEqual([])
  })
})

describe('DiagramEditor.bootstrap with an entry whose diagram is gone', () => {
  const setup = () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('old', storedWithExtras())
    storage.saveIndex([entryOf('old', '2026-05-01T00:00:00Z'), entryOf('gone', '2026-05-10T00:00:00Z')])
    return storage
  }

  it('opens the newest entry that has a diagram, and changes nothing in storage', () => {
    const storage = setup()
    const index = storage.loadIndex()
    const saves = storage.saves
    const editor = new DiagramEditor({ clock: () => '2030-01-01T00:00:00Z', storage })
    editor.bootstrap()
    expect(editor.getDocument().diagramId).toBe('old')
    expect(editor.getDocument().tableOrder).toEqual(['t1', 't2'])
    editor.flush()
    expect(storage.saves).toBe(saves)
    expect(storage.deletes).toBe(0)
    expect(storage.loadIndex()).toEqual(index)
  })

  it('does not save later either: opening it was not an edit', () => {
    vi.useFakeTimers()
    try {
      const storage = setup()
      const saves = storage.saves
      const editor = new DiagramEditor({ autosaveMs: 1000, storage })
      editor.bootstrap()
      vi.advanceTimersByTime(5000)
      expect(storage.saves).toBe(saves)
    } finally {
      vi.useRealTimers()
    }
  })

  it('tries the entries from newest to oldest', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('a', storedWithExtras())
    storage.saveDiagram('b', storedWithExtras())
    storage.saveIndex([
      entryOf('a', '2026-05-01T00:00:00Z'),
      entryOf('gone2', '2026-05-09T00:00:00Z'),
      entryOf('b', '2026-05-02T00:00:00Z'),
      entryOf('gone1', '2026-05-10T00:00:00Z'),
    ])
    const editor = new DiagramEditor({ storage })
    editor.bootstrap()
    expect(editor.getDocument().diagramId).toBe('b')
  })

  it('behaves as with an empty store when no entry has a diagram', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([entryOf('gone', '2026-05-10T00:00:00Z')])
    const editor = new DiagramEditor({ storage })
    const listener = vi.fn()
    editor.subscribe(listener)
    editor.bootstrap()
    expect(listener).not.toHaveBeenCalled()
    expect(editor.getDocument()).toEqual(createInitialDocument())
    expect(storage.loadIndex()).toEqual([entryOf('gone', '2026-05-10T00:00:00Z')])
  })

  it('still lists both entries', () => {
    const storage = setup()
    const editor = new DiagramEditor({ storage })
    editor.bootstrap()
    expect(editor.listDiagrams().map(({ id }) => id)).toEqual(['old', 'gone'])
  })
})
