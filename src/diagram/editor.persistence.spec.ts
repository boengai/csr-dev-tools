import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { entry, nth } from '@/test/nth'
import type { DiagramSchema, DiagramStore, RelationshipType, TableColumn } from '@/types'
import { isRecord } from '@/utils/restore-json'

import { DiagramStorageError } from './codecs/storage'
import { DiagramEditor } from './editor'
import { documentToSchema } from './operations/export'
import { createInitialDocument } from './state'
import { createInMemoryDiagramStorage, localStorageDiagramStorage } from './storage'

const createTestDoc = () => createInitialDocument()

const usersSchema = (): DiagramSchema => ({
  tables: [
    {
      id: 't1',
      name: 'users',
      columns: [
        {
          id: 'c1',
          name: 'id',
          type: 'UUID',
          constraints: { isForeignKey: false, isNullable: false, isPrimaryKey: true, isUnique: true },
        },
      ],
      position: { x: 0, y: 0 },
    },
  ],
  relationships: [],
})

describe('DiagramEditor.listDiagrams', () => {
  it('returns the storage index', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([
      { id: 'a', name: 'A', tableCount: 0, createdAt: '2026-05-13T00:00:00Z', updatedAt: '2026-05-13T00:00:00Z' },
    ])
    const editor = new DiagramEditor({ storage })
    expect(editor.listDiagrams()).toEqual([
      { id: 'a', name: 'A', tableCount: 0, createdAt: '2026-05-13T00:00:00Z', updatedAt: '2026-05-13T00:00:00Z' },
    ])
  })
})

describe('DiagramEditor.newDiagram', () => {
  it('picks "Untitled Diagram" when the index is empty', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    editor.newDiagram()
    expect(editor.getDocument().diagramName).toBe('Untitled Diagram')
  })

  it('appends an increment when "Untitled Diagram" is taken', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([
      { id: 'a', name: 'Untitled Diagram', tableCount: 0, createdAt: '', updatedAt: '' },
      { id: 'b', name: 'Untitled Diagram 2', tableCount: 0, createdAt: '', updatedAt: '' },
    ])
    const editor = new DiagramEditor({ storage })
    editor.newDiagram()
    expect(editor.getDocument().diagramName).toBe('Untitled Diagram 3')
  })

  it('resets the diagramId so the next save mints a fresh one', () => {
    const editor = new DiagramEditor({
      storage: createInMemoryDiagramStorage(),
      document: { ...createTestDoc(), diagramId: 'pre-existing' },
    })
    editor.newDiagram()
    expect(editor.getDocument().diagramId).toBe(null)
  })
})

describe('DiagramEditor.deleteDiagram', () => {
  it('removes the entry from storage', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 1, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    editor.deleteDiagram('d1')
    expect(storage.loadIndex()).toEqual([])
    expect(storage.loadDiagram('d1')).toBe(null)
  })

  it('resets the active document when the deleted id was the active one', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 1, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    editor.loadDiagram('d1')
    expect(editor.getDocument().diagramId).toBe('d1')

    editor.deleteDiagram('d1')
    expect(editor.getDocument().diagramId).toBe(null)
    expect(editor.getDocument().tableOrder).toEqual([])
  })

  it('leaves the active document alone when deleting a non-active id', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveDiagram('d2', usersSchema())
    storage.saveIndex([
      { id: 'd1', name: 'A', tableCount: 1, createdAt: '', updatedAt: '' },
      { id: 'd2', name: 'B', tableCount: 1, createdAt: '', updatedAt: '' },
    ])
    const editor = new DiagramEditor({ storage })
    editor.loadDiagram('d1')

    editor.deleteDiagram('d2')
    expect(editor.getDocument().diagramId).toBe('d1')
    expect(storage.loadDiagram('d2')).toBe(null)
  })
})

describe('DiagramEditor.renameDiagram', () => {
  it('updates the index entry name', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([{ id: 'd1', name: 'Old', tableCount: 0, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    editor.renameDiagram('d1', 'New')
    expect(nth(storage.loadIndex(), 0).name).toBe('New')
  })

  it('updates the active document name when the renamed id is active', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'Old', tableCount: 1, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    editor.loadDiagram('d1')
    editor.renameDiagram('d1', 'Renamed')
    expect(editor.getDocument().diagramName).toBe('Renamed')
  })

  it('ignores empty/whitespace names', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([{ id: 'd1', name: 'Old', tableCount: 0, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    editor.renameDiagram('d1', '   ')
    expect(nth(storage.loadIndex(), 0).name).toBe('Old')
  })
})

describe('DiagramEditor.subscribeToIndex', () => {
  it('fires the listener after deleteDiagram and renameDiagram', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 1, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    const listener = vi.fn()
    editor.subscribeToIndex(listener)
    editor.renameDiagram('d1', 'Y')
    expect(listener).toHaveBeenCalledTimes(1)
    editor.deleteDiagram('d1')
    expect(listener).toHaveBeenCalledTimes(2)
  })

  it('unsubscribes correctly', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 0, createdAt: '', updatedAt: '' }])
    const editor = new DiagramEditor({ storage })
    const listener = vi.fn()
    const off = editor.subscribeToIndex(listener)
    off()
    editor.renameDiagram('d1', 'Y')
    expect(listener).not.toHaveBeenCalled()
  })
})

describe('DiagramEditor autosave', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('schedules a save after a user mutation', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    expect(storage.saves).toBe(0)
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(1)
  })

  it('coalesces rapid mutations into one save', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(500)
    editor.addTable({ name: 'orders' })
    vi.advanceTimersByTime(500)
    expect(storage.saves).toBe(0)
    vi.advanceTimersByTime(500)
    expect(storage.saves).toBe(1)
  })

  it('mints a diagramId on first save and reuses it', () => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'minted' })
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(editor.getDocument().diagramId).toBe('minted')
    expect(storage.loadDiagram('minted')).not.toBe(null)

    editor.renameTable(nth(editor.getDocument().tableOrder, 0), 'people')
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(2)
    expect(editor.getDocument().diagramId).toBe('minted')
  })

  it('writes an index entry on save with tableCount and timestamps from clock()', () => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'd1' })
    const editor = new DiagramEditor({
      storage,
      autosaveMs: 1000,
      clock: () => '2026-05-14T00:00:00Z',
    })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    const idx = storage.loadIndex()
    expect(idx).toHaveLength(1)
    expect(idx[0]).toMatchObject({
      id: 'd1',
      tableCount: 1,
      createdAt: '2026-05-14T00:00:00Z',
      updatedAt: '2026-05-14T00:00:00Z',
    })
  })

  it('preserves createdAt and bumps updatedAt on subsequent saves', () => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'd1' })
    let now = '2026-05-14T00:00:00Z'
    const editor = new DiagramEditor({ storage, autosaveMs: 1000, clock: () => now })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)

    now = '2026-05-15T00:00:00Z'
    editor.addTable({ name: 'orders' })
    vi.advanceTimersByTime(1000)
    expect(nth(storage.loadIndex(), 0).createdAt).toBe('2026-05-14T00:00:00Z')
    expect(nth(storage.loadIndex(), 0).updatedAt).toBe('2026-05-15T00:00:00Z')
  })

  it('skips empty unsaved diagrams (no id, no tables)', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.setDiagramName('Something')
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(0)
  })

  it('does not schedule a save on loadDiagram', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 1, createdAt: '', updatedAt: '' }])
    const before = storage.saves
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.loadDiagram('d1')
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(before)
  })

  it('does not schedule a save on bootstrap', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 1, createdAt: '', updatedAt: '' }])
    const before = storage.saves
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.bootstrap()
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(before)
  })

  it('flush() forces pending save immediately', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    expect(storage.saves).toBe(0)
    editor.flush()
    expect(storage.saves).toBe(1)
  })

  it('dispose() cancels pending save', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    editor.dispose()
    vi.advanceTimersByTime(1000)
    expect(storage.saves).toBe(0)
  })

  it('emits index-changed signal after a save', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    const listener = vi.fn()
    editor.subscribeToIndex(listener)
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(listener).toHaveBeenCalledTimes(1)
  })
})

describe('DiagramEditor.syncDbmlFromDiagram', () => {
  it('writes the generated DBML into dbmlText regardless of dbmlSource', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    editor.addTable({ name: 'users' })
    editor.setDbmlText('user draft work in progress')
    expect(editor.getDocument().dbmlText).toBe('user draft work in progress')

    editor.syncDbmlFromDiagram()
    expect(editor.getDocument().dbmlText).toMatch(/users/)
  })
})

describe('DiagramEditor.loadFromExportedJson', () => {
  it('returns true and loads the schema with the given name on valid input', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    const ok = editor.loadFromExportedJson(usersSchema(), 'Imported')
    expect(ok).toBe(true)
    expect(editor.getDocument().diagramId).toBe(null)
    expect(editor.getDocument().diagramName).toBe('Imported')
    expect(editor.getDocument().tableOrder).toEqual(['t1'])
  })

  it('returns false and leaves the document untouched on invalid input', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    editor.addTable({ name: 'users' })
    const before = editor.getDocument()
    const ok = editor.loadFromExportedJson({ garbage: true }, 'X')
    expect(ok).toBe(false)
    expect(editor.getDocument()).toEqual(before)
  })

  it('schedules an autosave that mints a fresh diagramId', () => {
    vi.useFakeTimers()
    try {
      const storage = createInMemoryDiagramStorage({ idGenerator: () => 'fresh' })
      const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
      editor.loadFromExportedJson(usersSchema(), 'Imported')
      vi.advanceTimersByTime(1000)
      expect(editor.getDocument().diagramId).toBe('fresh')
      expect(storage.loadDiagram('fresh')).not.toBe(null)
    } finally {
      vi.useRealTimers()
    }
  })
})

describe('DiagramEditor.bootstrap', () => {
  it('loads the most-recently-updated diagram', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveDiagram('d2', usersSchema())
    storage.saveIndex([
      { id: 'd1', name: 'Old One', tableCount: 1, createdAt: '', updatedAt: '2026-05-01T00:00:00Z' },
      { id: 'd2', name: 'Recent', tableCount: 1, createdAt: '', updatedAt: '2026-05-10T00:00:00Z' },
    ])
    const editor = new DiagramEditor({ storage })
    editor.bootstrap()
    expect(editor.getDocument().diagramId).toBe('d2')
    expect(editor.getDocument().diagramName).toBe('Recent')
  })

  it('is a no-op when the index is empty', () => {
    const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage() })
    const listener = vi.fn()
    editor.subscribe(listener)
    editor.bootstrap()
    expect(listener).not.toHaveBeenCalled()
  })
})

describe('DiagramEditor.loadDiagram', () => {
  it('replaces the document with the stored schema and threads id+name from the index', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([
      {
        id: 'd1',
        name: 'My Schema',
        tableCount: 1,
        createdAt: '2026-05-13T00:00:00Z',
        updatedAt: '2026-05-13T00:00:00Z',
      },
    ])
    const editor = new DiagramEditor({ storage })
    editor.loadDiagram('d1')
    const doc = editor.getDocument()
    expect(doc.diagramId).toBe('d1')
    expect(doc.diagramName).toBe('My Schema')
    expect(doc.tableOrder).toEqual(['t1'])
    expect(entry(doc.tables, 't1').name).toBe('users')
  })

  it('is a no-op when the id is not in storage', () => {
    const storage = createInMemoryDiagramStorage()
    const editor = new DiagramEditor({ storage })
    const listener = vi.fn()
    editor.subscribe(listener)
    editor.loadDiagram('missing')
    expect(listener).not.toHaveBeenCalled()
    expect(editor.getDocument().diagramId).toBe(null)
  })
})

describe('DiagramEditor storage failures', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  const failingStorage = (reason: 'full' | 'unavailable') => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'd1' })
    let fail = true
    const save = storage.saveDiagramWithIndex
    storage.saveDiagramWithIndex = (...args) => {
      if (fail) throw new DiagramStorageError(reason)
      return save(...args)
    }
    return {
      recover: () => {
        fail = false
      },
      storage,
    }
  }

  it('does not throw out of the autosave timer when the write fails', () => {
    const { storage } = failingStorage('full')
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    expect(() => vi.advanceTimersByTime(1000)).not.toThrow()
    expect(editor.getDocument().tableOrder).toHaveLength(1)
  })

  it('reports the failure reason through getStorageStatus and the index listeners', () => {
    const { storage } = failingStorage('full')
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    const listener = vi.fn()
    editor.subscribeToIndex(listener)
    expect(editor.getStorageStatus()).toBe('ok')
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(editor.getStorageStatus()).toBe('full')
    expect(listener).toHaveBeenCalled()
  })

  it('maps unknown errors to "unavailable"', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagramWithIndex = () => {
      throw new Error('boom')
    }
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(editor.getStorageStatus()).toBe('unavailable')
  })

  it('clears the status on the next successful save', () => {
    const { recover, storage } = failingStorage('unavailable')
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(editor.getStorageStatus()).toBe('unavailable')

    recover()
    editor.addTable({ name: 'orders' })
    vi.advanceTimersByTime(1000)
    expect(editor.getStorageStatus()).toBe('ok')
    expect(storage.loadIndex()).toHaveLength(1)
    expect(nth(storage.loadIndex(), 0).tableCount).toBe(2)
  })

  it('reports failures from renameDiagram and deleteDiagram instead of throwing', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([{ id: 'd1', name: 'X', tableCount: 0, createdAt: '', updatedAt: '' }])
    storage.saveIndex = () => {
      throw new DiagramStorageError('full')
    }
    storage.deleteDiagram = () => {
      throw new DiagramStorageError('unavailable')
    }
    const editor = new DiagramEditor({ storage })
    expect(() => editor.renameDiagram('d1', 'Y')).not.toThrow()
    expect(editor.getStorageStatus()).toBe('full')
    expect(() => editor.deleteDiagram('d1')).not.toThrow()
    expect(editor.getStorageStatus()).toBe('unavailable')
  })

  it('saves schema and index in a single storage call', () => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'd1' })
    const saveIndex = vi.spyOn(storage, 'saveIndex')
    const editor = new DiagramEditor({ storage, autosaveMs: 1000 })
    editor.addTable({ name: 'users' })
    vi.advanceTimersByTime(1000)
    expect(saveIndex).not.toHaveBeenCalled()
    expect(storage.loadDiagram('d1')).not.toBe(null)
    expect(storage.loadIndex()).toHaveLength(1)
  })
})

describe('DiagramEditor keeps a pending edit across lifecycle calls', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  const stamp = { createdAt: '2026-05-01T00:00:00Z', updatedAt: '2026-05-02T00:00:00Z' }
  const seeded = () => {
    const storage = createInMemoryDiagramStorage({ idGenerator: () => 'minted' })
    storage.saveDiagram('d1', usersSchema())
    storage.saveDiagram('d2', usersSchema())
    storage.saveIndex([
      { id: 'd1', name: 'One', tableCount: 1, ...stamp },
      { id: 'd2', name: 'Two', tableCount: 1, ...stamp },
    ])
    const editor = new DiagramEditor({ autosaveMs: 3000, clock: () => '2026-06-01T00:00:00Z', storage })
    return { editor, storage }
  }
  const tableCountOf = (storage: ReturnType<typeof seeded>['storage'], id: string) =>
    storage.loadDiagram(id)?.tables.length

  it('loadDiagram saves the edit of the diagram it leaves', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.loadDiagram('d2')
    expect(editor.getDocument().diagramId).toBe('d2')
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(tableCountOf(storage, 'd2')).toBe(1)
    const saves = storage.saves
    vi.advanceTimersByTime(10_000)
    expect(storage.saves).toBe(saves)
  })

  it('loadDiagram of the open diagram keeps the pending edit and shows no older copy', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.loadDiagram('d1')
    expect(editor.getDocument().tableOrder).toHaveLength(2)
    expect(tableCountOf(storage, 'd1')).toBe(2)
  })

  it('newDiagram saves the edit first and names the new diagram after it', () => {
    const { editor, storage } = seeded()
    editor.newDiagram()
    editor.addTable({ name: 'orders' })
    editor.newDiagram()
    expect(storage.loadIndex().map((e) => e.id)).toEqual(['d1', 'd2', 'minted'])
    expect(tableCountOf(storage, 'minted')).toBe(1)
    expect(editor.getDocument().diagramId).toBe(null)
    expect(editor.getDocument().tableOrder).toEqual([])
    // "Untitled Diagram" now belongs to the saved diagram.
    expect(editor.getDocument().diagramName).toBe('Untitled Diagram 2')
    vi.advanceTimersByTime(10_000)
    expect(storage.loadIndex()).toHaveLength(3)
  })

  it('newDiagram does not save an untouched empty diagram', () => {
    const { editor, storage } = seeded()
    const saves = storage.saves
    editor.newDiagram()
    editor.newDiagram()
    expect(storage.saves).toBe(saves)
    expect(storage.loadIndex()).toHaveLength(2)
  })

  it('deleteDiagram of another diagram saves the pending edit', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.deleteDiagram('d2')
    expect(storage.loadDiagram('d2')).toBe(null)
    expect(tableCountOf(storage, 'd1')).toBe(2)
  })

  it('deleteDiagram of the open diagram drops its pending edit instead of writing it back', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.deleteDiagram('d1')
    vi.advanceTimersByTime(10_000)
    expect(storage.loadDiagram('d1')).toBe(null)
    expect(storage.loadIndex().map((e) => e.id)).toEqual(['d2'])
    expect(editor.getDocument().diagramId).toBe(null)
    editor.flush()
    expect(storage.loadIndex().map((e) => e.id)).toEqual(['d2'])
  })

  it('renameDiagram of the open diagram keeps both the pending edit and the new name', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.renameDiagram('d1', 'Renamed')
    expect(editor.getDocument().tableOrder).toHaveLength(2)
    vi.advanceTimersByTime(3000)
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(nth(storage.loadIndex(), 0).name).toBe('Renamed')
    expect(editor.getDocument().diagramName).toBe('Renamed')
  })

  it('renameDiagram of another diagram leaves the pending edit and its later save alone', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.renameDiagram('d2', 'Renamed')
    vi.advanceTimersByTime(3000)
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(storage.loadIndex().map((e) => e.name)).toEqual(['One', 'Renamed'])
  })

  it('replaceDocument saves the edit of the document it replaces', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.replaceDocument({ ...createTestDoc(), diagramName: 'Other' })
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(editor.getDocument().diagramName).toBe('Other')
  })

  it('a JSON import saves the edit of the document it replaces, then saves itself as a new diagram', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    expect(editor.loadFromExportedJson(usersSchema(), 'Imported')).toBe(true)
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(editor.getDocument().diagramId).toBe(null)
    vi.advanceTimersByTime(3000)
    expect(editor.getDocument().diagramId).toBe('minted')
    expect(tableCountOf(storage, 'd1')).toBe(2)
  })

  it('an invalid JSON import saves nothing early and loses nothing', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    expect(editor.loadFromExportedJson({ garbage: true }, 'X')).toBe(false)
    expect(tableCountOf(storage, 'd1')).toBe(1)
    vi.advanceTimersByTime(3000)
    expect(tableCountOf(storage, 'd1')).toBe(2)
  })

  it('calls that do nothing leave the pending edit to its timer', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    editor.loadDiagram('missing')
    editor.renameDiagram('missing', 'X')
    editor.renameDiagram('d1', '   ')
    expect(editor.getDocument().tableOrder).toHaveLength(2)
    expect(editor.getDocument().diagramId).toBe('d1')
    vi.advanceTimersByTime(3000)
    expect(tableCountOf(storage, 'd1')).toBe(2)
    expect(nth(storage.loadIndex(), 0).name).toBe('One')
  })

  it('does not touch updatedAt of a diagram without a pending edit', () => {
    const { editor, storage } = seeded()
    editor.loadDiagram('d1')
    editor.loadDiagram('d2')
    editor.newDiagram()
    editor.flush()
    editor.deleteDiagram('d1')
    expect(storage.loadIndex()).toEqual([{ id: 'd2', name: 'Two', tableCount: 1, ...stamp }])
  })

  it('shows listeners the saved index before the new document, and the new document once', () => {
    const { editor, storage } = seeded()
    editor.newDiagram()
    editor.addTable({ name: 'orders' })
    const events: Array<string> = []
    editor.subscribeToIndex((index) => events.push(`index:${index.map((e) => e.id).join(',')}`))
    editor.subscribe((doc) => events.push(`document:${doc.diagramId}:${doc.tableOrder.length}`))
    editor.loadDiagram('d2')
    expect(events).toEqual(['index:d1,d2,minted', 'document:d2:1'])
    expect(storage.loadIndex()).toHaveLength(3)
  })
})

describe('DiagramEditor index entries', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  const extra = { createdAt: '2026-05-01T00:00:00Z', id: 'd1', name: 'One', tableCount: 1, updatedAt: '', star: true }

  it('keeps fields the types do not name when an autosave rewrites the entry', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveIndex([extra])
    const editor = new DiagramEditor({ autosaveMs: 1000, clock: () => '2026-06-01T00:00:00Z', storage })
    editor.loadDiagram('d1')
    editor.addTable({ name: 'orders' })
    vi.advanceTimersByTime(1000)
    expect(nth(storage.loadIndex(), 0)).toEqual({
      ...extra,
      tableCount: 2,
      updatedAt: '2026-06-01T00:00:00Z',
    })
  })

  it('keeps those fields through the localStorage store as well', () => {
    const stored = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
    })
    try {
      localStorageDiagramStorage.saveDiagram('d1', usersSchema())
      localStorageDiagramStorage.saveIndex([extra])
      const editor = new DiagramEditor({ autosaveMs: 1000, storage: localStorageDiagramStorage })
      editor.loadDiagram('d1')
      editor.addTable({ name: 'orders' })
      vi.advanceTimersByTime(1000)
      expect(nth(localStorageDiagramStorage.loadIndex(), 0)).toMatchObject({ star: true, tableCount: 2 })
    } finally {
      vi.unstubAllGlobals()
    }
  })

  it('keeps those fields when a diagram is renamed', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([extra])
    const editor = new DiagramEditor({ storage })
    editor.renameDiagram('d1', 'Two')
    expect(nth(storage.loadIndex(), 0)).toEqual({ ...extra, name: 'Two' })
  })

  it('does not change the stored index when the rename write fails', () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveIndex([extra])
    storage.saveIndex = () => {
      throw new DiagramStorageError('full')
    }
    const editor = new DiagramEditor({ storage })
    editor.renameDiagram('d1', 'Two')
    expect(nth(storage.loadIndex(), 0).name).toBe('One')
  })
})

describe('DiagramEditor remembers a failed autosave', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  const stamp = { createdAt: '2026-05-01T00:00:00Z', updatedAt: '2026-05-02T00:00:00Z' }
  const setup = () => {
    const storage = createInMemoryDiagramStorage()
    storage.saveDiagram('d1', usersSchema())
    storage.saveDiagram('d2', usersSchema())
    storage.saveIndex([
      { id: 'd1', name: 'One', tableCount: 1, ...stamp },
      { id: 'd2', name: 'Two', tableCount: 1, ...stamp },
    ])
    let failing = false
    const attempts = vi.fn()
    const save = storage.saveDiagramWithIndex
    storage.saveDiagramWithIndex = (...args) => {
      attempts()
      if (failing) throw new DiagramStorageError('full')
      return save(...args)
    }
    const editor = new DiagramEditor({ autosaveMs: 1000, storage })
    editor.loadDiagram('d1')
    failing = true
    editor.addTable({ name: 'orders' })
    vi.advanceTimersByTime(1000)
    return {
      attempts,
      editor,
      recover: () => {
        failing = false
      },
      storage,
    }
  }

  it('does not report ok after a later successful write of something else', () => {
    const { editor, storage } = setup()
    expect(editor.getStorageStatus()).toBe('full')
    editor.renameDiagram('d2', 'Renamed')
    expect(nth(storage.loadIndex(), 1).name).toBe('Renamed')
    expect(editor.getStorageStatus()).toBe('full')
  })

  it('does not retry in a loop', () => {
    const { attempts, editor } = setup()
    const before = attempts.mock.calls.length
    vi.advanceTimersByTime(60_000)
    expect(attempts.mock.calls.length).toBe(before)
    expect(editor.getStorageStatus()).toBe('full')
  })

  it('retries at the next edit', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.addTable({ name: 'items' })
    vi.advanceTimersByTime(1000)
    expect(storage.loadDiagram('d1')?.tables).toHaveLength(3)
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('retries at flush', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.flush()
    expect(storage.loadDiagram('d1')?.tables).toHaveLength(2)
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('retries at the next lifecycle call, before the document is replaced', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.loadDiagram('d2')
    expect(storage.loadDiagram('d1')?.tables).toHaveLength(2)
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('retries after the next successful write of something else', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.renameDiagram('d2', 'Renamed')
    expect(storage.loadDiagram('d1')?.tables).toHaveLength(2)
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('retries after deleting another diagram frees room', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.deleteDiagram('d2')
    expect(storage.loadDiagram('d1')?.tables).toHaveLength(2)
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('keeps the open diagram, with its edit, when the same diagram is loaded again', () => {
    const { editor } = setup()
    editor.loadDiagram('d1')
    expect(editor.getDocument().tableOrder).toHaveLength(2)
    expect(editor.getStorageStatus()).toBe('full')
  })

  it('still tells the user when a failed save is dropped by navigation', () => {
    const { editor } = setup()
    const listener = vi.fn()
    editor.subscribeToIndex(listener)
    editor.loadDiagram('d2')
    expect(editor.getDocument().diagramId).toBe('d2')
    expect(editor.getStorageStatus()).toBe('full')
    expect(listener).toHaveBeenCalled()
  })

  it('does not carry a failed save over to a JSON import', () => {
    const { editor, recover } = setup()
    expect(editor.loadFromExportedJson(usersSchema(), 'Imported')).toBe(true)
    recover()
    editor.renameDiagram('d2', 'Renamed')
    expect(editor.getStorageStatus()).toBe('ok')
  })

  it('does not write a deleted diagram back after a failed save', () => {
    const { editor, recover, storage } = setup()
    recover()
    editor.deleteDiagram('d1')
    editor.flush()
    vi.advanceTimersByTime(10_000)
    expect(storage.loadDiagram('d1')).toBe(null)
    expect(editor.getStorageStatus()).toBe('ok')
  })
})

describe('DiagramEditor on a damaged store', () => {
  const STORAGE_KEY = 'csr-dev-tools-db-diagrams'
  const BACKUP_KEY = 'csr-dev-tools-db-diagrams-corrupt-backup'
  // `undefined` deletes what it replaces.
  const JUNK: Array<unknown> = [null, 42, 'junk', 'toString', [], [null, 7, {}], {}, { toString: 1 }, true, undefined]

  const column = (id: string, type: TableColumn['type']): TableColumn => ({
    constraints: { isForeignKey: false, isNullable: false, isPrimaryKey: true, isUnique: true },
    id,
    name: `column ${id}`,
    type,
  })
  const relationship = (id: string, relationType: RelationshipType): DiagramSchema['relationships'][number] => ({
    id,
    relationType,
    sourceColumnId: 'c_1',
    sourceTableId: 't_1',
    targetColumnId: 'c_0',
    targetTableId: 't_0',
  })
  // Each list holds ids the restore would make for its other items, as a
  // diagram saved after an earlier restore does.
  const SHOP: DiagramSchema = {
    relationships: [relationship('r_1', '1:N'), relationship('r_0', 'N:M')],
    tables: [
      { columns: [column('c_1', 'UUID'), column('c_0', 'SERIAL')], id: 't_1', name: 'users', position: { x: 0, y: 0 } },
      { columns: [column('c_0', 'INT')], id: 't_0', name: 'orders', position: { x: 300, y: 0 } },
    ],
  }
  const STORE: DiagramStore = {
    diagrams: { blog: usersSchema(), shop: SHOP },
    index: ['blog', 'shop'].map((id, i) => ({
      createdAt: '2026-05-01T00:00:00Z',
      id,
      name: id,
      tableCount: 2,
      updatedAt: `2026-05-0${i + 1}T00:00:00Z`,
    })),
  }

  const pathsIn = (value: unknown): Array<Array<string>> =>
    typeof value === 'object' && value !== null
      ? [[], ...Object.entries(value).flatMap(([key, child]) => pathsIn(child).map((path) => [key, ...path]))]
      : [[]]

  const damage = (value: unknown, [key, ...rest]: Array<string>, junk: unknown): unknown => {
    if (key === undefined) return junk
    const next = Object.entries(value as object).map(([k, child]) => [k, k === key ? damage(child, rest, junk) : child])
    return Array.isArray(value)
      ? next.map(([, child]) => child).filter((child) => child !== undefined)
      : Object.fromEntries(next)
  }

  const stored = new Map<string, string>()
  const setItem = vi.fn((key: string, value: string) => stored.set(key, value))

  const seed = (raw: string | undefined): void => {
    stored.clear()
    if (raw !== undefined) stored.set(STORAGE_KEY, raw)
    setItem.mockClear()
  }
  const parse = (raw: string | undefined): unknown => (raw === undefined ? null : JSON.parse(raw))
  const diagramsIn = (raw: string | undefined): unknown => {
    const store = parse(raw)
    return isRecord(store) ? store.diagrams : undefined
  }

  const openEditor = () =>
    new DiagramEditor({ storage: { ...localStorageDiagramStorage, generateId: () => 'new-diagram' } })

  const expectUniqueIds = (items: Array<{ id: string }>) => {
    expect(new Set(items.map(({ id }) => id)).size).toBe(items.length)
  }

  const exportEverything = (editor: DiagramEditor) => {
    const exported = documentToSchema(editor.getDocument())
    expectUniqueIds(exported.tables)
    expectUniqueIds(exported.relationships)
    for (const { columns } of exported.tables) expectUniqueIds(columns)
    editor.toDbml()
    for (const dialect of ['mysql', 'postgresql', 'sqlite'] as const) editor.toSql(dialect)
    editor.toMermaid()
    editor.toTypeScript()
  }

  const readEverything = (raw: string | undefined): Array<string> => {
    seed(raw)
    const editor = openEditor()
    editor.bootstrap()
    exportEverything(editor)
    const ids = editor.listDiagrams().map(({ id }) => id)
    for (const id of ids) {
      editor.loadDiagram(id)
      exportEverything(editor)
    }
    expect(setItem).not.toHaveBeenCalled()
    return ids
  }

  const editDiagram = (raw: string | undefined, id: string) => {
    seed(raw)
    const editor = openEditor()
    editor.loadDiagram(id)
    const tablesBefore = editor.getDocument().tableOrder
    const added = editor.addTable({ name: 'added' })
    editor.flush()
    expect(editor.getStorageStatus()).toBe('ok')
    expect(tablesBefore).not.toContain(added)

    const savedId = editor.getDocument().diagramId ?? ''
    editor.renameDiagram(savedId, 'Renamed')
    expect(editor.getStorageStatus()).toBe('ok')

    const reopened = openEditor()
    reopened.loadDiagram(savedId)
    expect(reopened.getDocument()).toMatchObject({
      diagramId: savedId,
      diagramName: 'Renamed',
      tableOrder: [...tablesBefore, added],
    })

    const before = diagramsIn(raw)
    if (isRecord(before)) {
      expect(diagramsIn(stored.get(STORAGE_KEY))).toEqual({ ...before, [savedId]: expect.anything() })
    } else {
      expect(stored.get(BACKUP_KEY)).toBe(raw)
    }
  }

  beforeEach(() => {
    vi.useFakeTimers({ now: new Date('2026-06-01T00:00:00Z') })
    vi.stubGlobal('localStorage', { getItem: (key: string) => stored.get(key) ?? null, setItem })
  })
  afterEach(() => {
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it.each(pathsIn(STORE).map((path) => ({ path, where: path.join('.') || 'the whole store' })))(
    'reads without writing, then saves an edit, whatever is stored at $where',
    ({ path }) => {
      for (const junk of JUNK) {
        const raw = JSON.stringify(damage(STORE, path, junk)) as string | undefined
        expect(
          () => {
            const ids = readEverything(raw)
            for (const id of [...ids, 'not-listed']) editDiagram(raw, id)
          },
          `stored: ${JSON.stringify(junk) ?? 'nothing'}`,
        ).not.toThrow()
      }
    },
  )
})
