// The answers of `main`'s DB Diagram domain that logic-diagram is held to
// (tests/javascript/main.rs). They are not copied: the script loads `main`'s own
// TypeScript from `src/diagram/` through Vite and records what it does. It
// needs the repository's `node_modules` (`pnpm install`) and a checkout of `main`
// (or of any branch that still has `src/diagram/`). Regenerate the corpus with Node:
//   node crates/logic/diagram/tests/javascript/corpus.mjs > crates/logic/diagram/tests/javascript/corpus.json
//
// What it records, and the part of `main` it comes from:
//   restore   `loadDiagramIndex` and `loadDiagram` (codecs/storage.ts, restore.ts) over stored texts
//   writes    each write of codecs/storage.ts over a store, with the failures of `localStorage`
//   validate  `validateDiagramSchema` (codecs/persistence.ts)
//   scripts   `DiagramEditor`'s edits (editor.ts and operations/*.ts) as a script of steps
//   handles   `columnHandleId` and `parseColumnHandleId` (projections.ts)
//   grid      `gridLayoutPositions` (layout.ts)
// Strings are made well-formed first, since the Rust build reads half an emoji as
// U+FFFD (ADR-0032 decision 4).

import path from 'node:path'
import { createServer } from 'vite'

const root = path.resolve(import.meta.dirname, '../../../../..')
const server = await createServer({
  appType: 'custom',
  configFile: false,
  logLevel: 'silent',
  optimizeDeps: { include: [], noDiscovery: true },
  resolve: { alias: { '@': path.join(root, 'src') } },
  root,
  server: { middlewareMode: true },
})
const load = (file) => server.ssrLoadModule(`/src/diagram/${file}`)
const storage = await load('codecs/storage.ts')
const persistence = await load('codecs/persistence.ts')
const { DiagramEditor } = await load('editor.ts')
const { createSequentialIdMinters } = await load('id-minters.ts')
const { createDefaultColumn, COLUMN_TYPES } = await load('defaults.ts')
const { createInMemoryDiagramStorage } = await load('storage.ts')
const { columnHandleId, parseColumnHandleId } = await load('projections.ts')
const { gridLayoutPositions } = await load('layout.ts')
const { documentToSchema } = await load('operations/export.ts')

const KEY = 'csr-dev-tools-db-diagrams'

// Seeded, so the corpus is the same on every run.
const random = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const wellFormed = (value) => {
  if (typeof value === 'string') return value.toWellFormed()
  if (Array.isArray(value)) return value.map(wellFormed)
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k.toWellFormed(), wellFormed(v)]))
  return value
}

// `localStorage`, with the failures a browser has: reads that throw, and writes that are full or blocked.
const install = (entries) => {
  const map = new Map(entries)
  const state = { map, read: false, write: null, writes: 0 }
  globalThis.localStorage = {
    getItem: (key) => {
      if (state.read) throw new DOMException('denied', 'SecurityError')
      return map.has(key) ? map.get(key) : null
    },
    setItem: (key, value) => {
      if (state.write === 'full') throw new DOMException('quota', 'QuotaExceededError')
      if (state.write === 'blocked') throw new DOMException('denied', 'SecurityError')
      state.writes++
      map.set(key, value)
    },
  }
  return state
}

// A schema is recorded whole: the fields its tables and relationships have that the types do not name are kept (#835).
const normalize = (schema) => schema

// ---- The store, and each place of it damaged ----
const flags = (key) => ({ isForeignKey: false, isNullable: false, isPrimaryKey: key, isUnique: key })
const column = (id, type, key = true) => ({ constraints: flags(key), id, name: `column ${id}`, type })
const relationship = (id, kind) => ({ id, relationType: kind, sourceColumnId: 'c_1', sourceTableId: 't_1', targetColumnId: 'c_0', targetTableId: 't_0' })
const STORE = {
  diagrams: {
    blog: { tables: [{ columns: [column('c1', 'UUID')], id: 't1', name: 'users', position: { x: 0, y: 0 } }], relationships: [] },
    shop: {
      relationships: [relationship('r_1', '1:N'), relationship('r_0', 'N:M')],
      tables: [
        { columns: [column('c_1', 'UUID'), column('c_0', 'SERIAL', false)], id: 't_1', name: 'users', position: { x: 0, y: 0 } },
        { columns: [column('c_0', 'INT')], id: 't_0', name: 'orders', position: { x: 300.5, y: -20 } },
      ],
    },
  },
  index: ['blog', 'shop'].map((id, i) => ({ createdAt: '2026-05-01T00:00:00Z', id, name: id, tableCount: 2, updatedAt: `2026-05-0${i + 1}T00:00:00Z` })),
}
const JUNK = [null, 42, 'junk', 'toString', [], [null, 7, {}], {}, { toString: 1 }, true, undefined, -1.5, 'half \ud83d emoji', { id: 'x' }]
const pathsIn = (value) =>
  typeof value === 'object' && value !== null
    ? [[], ...Object.entries(value).flatMap(([key, child]) => pathsIn(child).map((p) => [key, ...p]))]
    : [[]]
const damage = (value, [key, ...rest], junk) => {
  if (key === undefined) return junk
  const next = Object.entries(value).map(([k, child]) => [k, k === key ? damage(child, rest, junk) : child])
  return Array.isArray(value) ? next.map(([, child]) => child).filter((child) => child !== undefined) : Object.fromEntries(next)
}

const texts = [null, '', '{bad', 'null', '[]', '"text"', '{}', '{"index":[]}', '{"diagrams":[],"index":[]}', '{"diagrams":null}']
// Each place is damaged with four of the kinds of junk, not all of them.
const sample = random(38)
for (const p of pathsIn(STORE)) {
  for (const junk of [...JUNK].sort(() => sample() - 0.5).slice(0, 4)) texts.push(JSON.stringify(damage(STORE, p, junk)) ?? null)
}
texts.push(
  JSON.stringify(STORE),
  JSON.stringify({ ...STORE, later: [1, { a: 2 }] }),
  // Keys that sort as numbers in `Object.keys`, and ones that look like numbers but do not.
  '{"diagrams":{"b":{},"10":{},"a":{},"9":{},"01":{},"-1":{},"0":{},"4294967295":{},"4294967294":{}},"index":[]}',
  '{"diagrams":{"a":{},"b":{}},"index":[{"id":"b","name":"A"},{"id":"b","name":"B"}]}',
  '{"diagrams":{"d":{"tables":[{"id":"t","columns":[{"name":"half \\ud83d x","type":"CHAR"},{"id":"c","constraints":{"isUnique":true,"extra":[1]},"extra":{"a":1}}]}]}},"index":[{"id":"d","name":"pair \\ud83d\\ude00 and \\\\ud83d lone \\ude00","tableCount":3}]}',
  '{"diagrams":{"d":{"tables":[{"id":"t","name":"n","position":{"x":-0,"y":1e21},"columns":[]},{"id":"u","name":"n","position":{"x":0.1,"y":"5"},"columns":[]}],"relationships":[{"id":"r","sourceTableId":"t","targetTableId":"u","relationType":"weird"}]}},"index":[]}',
  '{"diagrams":{"__proto__":{"tables":[{"id":"t"}]},"constructor":{}},"index":[{"id":"__proto__","name":"p"}]}',
  '{"diagrams":{"d":{"tables":[{"id":"t","id":"u"}]}},"index":[{"id":"d","id":"e"}]}',
  // Fields the types do not name (#835), on a table and on a relationship, and the stored names `source`, `target` and `kind`.
  JSON.stringify({ diagrams: { extras: { relationships: [{ ...relationship('r1', '1:N'), label: 'owns', note: { pinned: [1] }, kind: 'old', source: 1 }], tables: [{ color: 'red', columns: [column('c_1', 'UUID'), column('c_0', 'INT', false)], id: 't_1', meta: { tags: ['a'] }, name: 'users', position: { x: 1, y: 2 } }, { columns: [], id: 't_0', name: 'orders', position: { x: 0, y: 0 }, toString: 2 }] } }, index: [] }),
  // Ids that repeat (#835): tables, columns of one table and relationships; a relationship goes to the table that has its column.
  JSON.stringify({ diagrams: { dups: { relationships: [relationship('r', 'x', 'y'), relationship('r', 'x', 'y'), { ...relationship('q', 'x', 'y'), sourceTableId: 'u', sourceColumnId: 'c9', targetTableId: 'gone_t' }], tables: [{ columns: [column('c_1', 'INT'), column('c_1', 'INT', false)], id: 'x', name: 'first', position: { x: 0, y: 0 } }, { columns: [column('c_0', 'INT'), column('c9', 'INT')], id: 'x', name: 'second', position: { x: 0, y: 0 } }, { columns: [], id: 't_2', name: 'holds', position: { x: 0, y: 0 } }, { columns: [], id: 'u', name: 'u', position: { x: 0, y: 0 } }, { columns: [], id: 'u', name: 'u again', position: { x: 0, y: 0 } }, { columns: [], id: 5, name: 'numeric', position: { x: 0, y: 0 } }] } }, index: [] }),
)
// The diagrams tried on every store, as well as the ones its index lists. One that does not open is left out.
const PROBES = ['extras', 'dups', 'not-listed', 'toString', '__proto__', 'a', 'b', 'c', 'd', 'blog', 'shop', '0', '10']
const restoreRow = (text) => {
  const state = install(text === null ? [] : [[KEY, text]])
  const index = storage.loadDiagramIndex()
  const ids = [...new Set([...index.map((e) => e.id), ...PROBES])]
  const opened = ids.map((id) => [id, normalize(storage.loadDiagram(id))]).filter(([, schema]) => schema !== null)
  if (state.writes !== 0) throw new Error('reading wrote')
  return { diagrams: wellFormed(opened), index: wellFormed(index), text }
}
const restore = [...new Set(texts)].map(restoreRow)

// ---- Writes ----
const rand = random(244)
const pick = (list) => list[Math.floor(rand() * list.length)]
const schemaOf = (n) => ({
  relationships: [],
  tables: Array.from({ length: n }, (_, i) => ({ columns: [column(`c${i}`, 'INT')], id: `t${i}`, name: `table ${i}`, position: { x: i * 40, y: 40.25 } })),
})
const IDS = ['a', 'b', 'blog', 'shop', 'new', 'c']
const makeStep = () => {
  const id = pick(IDS)
  const fault = pick([null, null, null, null, 'full', 'blocked', 'unreadable'])
  const step = { fault, id }
  switch (pick(['saveDiagram', 'saveDiagramIndex', 'deleteDiagram', 'saveDiagramWithIndex', 'saveDiagramWithIndex'])) {
    case 'saveDiagram':
      return { ...step, op: 'saveDiagram', schema: schemaOf(Math.floor(rand() * 3)) }
    case 'saveDiagramIndex':
      return { ...step, op: 'saveDiagramIndex', index: IDS.slice(0, Math.floor(rand() * 4)).map((e, i) => ({ createdAt: 'c', id: e, name: e, tableCount: i, updatedAt: 'u' })) }
    case 'deleteDiagram':
      return { ...step, op: 'deleteDiagram' }
    default:
      return { ...step, op: 'saveDiagramWithIndex', now: `2026-12-0${1 + Math.floor(rand() * 8)}T00:00:00.000Z`, schema: schemaOf(Math.floor(rand() * 4)) }
  }
}
const runStep = (state, step) => {
  state.read = step.fault === 'unreadable'
  state.write = step.fault === 'full' || step.fault === 'blocked' ? step.fault : null
  try {
    if (step.op === 'saveDiagram') storage.saveDiagram(step.id, step.schema)
    else if (step.op === 'saveDiagramIndex') storage.saveDiagramIndex(step.index)
    else if (step.op === 'deleteDiagram') storage.deleteDiagram(step.id)
    else {
      const entry = (previous) => ({ createdAt: previous?.createdAt ?? step.now, id: step.id, name: step.id, tableCount: step.schema.tables.length, updatedAt: step.now })
      storage.saveDiagramWithIndex(step.id, step.schema, entry)
    }
    return null
  } catch (error) {
    if (!(error instanceof storage.DiagramStorageError)) throw error
    return error.reason
  }
}
const writes = []
const starts = [null, '{bad', JSON.stringify(STORE), JSON.stringify({ diagrams: {}, index: [] }), '{"index":[]}', ...texts.slice(10, 60).filter((_, i) => i % 3 === 0)]
for (const start of starts) {
  for (let run = 0; run < 3; run++) {
    const state = install(start === null ? [] : [[KEY, start]])
    const steps = Array.from({ length: 1 + Math.floor(rand() * 6) }, makeStep)
    const results = steps.map((step) => {
      const failed = runStep(state, step)
      return { failed, storage: wellFormed(Object.fromEntries(state.map)) }
    })
    writes.push({ results, start, steps })
  }
}

// ---- Validation ----
const valid = {
  relationships: [{ id: 'r1', relationType: '1:N', sourceColumnId: 'c1', sourceTableId: 't1', targetColumnId: 'c3', targetTableId: 't2' }],
  tables: [
    { columns: [column('c1', 'SERIAL'), column('c2', 'VARCHAR', false)], id: 't1', name: 'users', position: { x: 100, y: 200 } },
    { columns: [column('c4', 'SERIAL'), column('c3', 'INT', false)], id: 't2', name: 'posts', position: { x: 400, y: 200 } },
  ],
}
const inputs = [valid, null, 'string', 3, [], {}, { relationships: [] }, { tables: [] }, { relationships: [], tables: [] }, { relationships: {}, tables: [] }]
const mutate = (value, p, replacement) => {
  if (p.length === 0) return replacement
  const [key, ...rest] = p
  const copy = Array.isArray(value) ? [...value] : { ...value }
  if (rest.length === 0 && replacement === undefined) delete copy[key]
  else copy[key] = mutate(value[key], rest, replacement)
  return copy
}
for (const p of pathsIn(valid)) for (const junk of [undefined, null, 1, 'x', [], {}, 'nonexistent']) inputs.push(mutate(valid, p, junk))
inputs.push({ ...valid, tables: [...valid.tables, { ...valid.tables[1], columns: [] }] })
inputs.push({ relationships: [{ ...valid.relationships[0], label: 'owns', note: { a: [1] }, kind: 'old' }], tables: [{ ...valid.tables[0], color: 'red', meta: { tags: [1] } }, valid.tables[1]] })
inputs.push({ ...valid, tables: [{ ...valid.tables[0], columns: [{ ...valid.tables[0].columns[0], constraints: [], type: 'CHAR', extra: 1 }] }, valid.tables[1]] })
const validate = inputs.map((input) => {
  const ok = persistence.validateDiagramSchema(input)
  return { input: wellFormed(input), schema: ok ? wellFormed(normalize(input)) : null, valid: ok }
})

// ---- Edit scripts ----
const edits = []
const NAMES = ['users', 'posts', 'a b', 'ünï', '😀', '']
for (let script = 0; script < 20; script++) {
  const rnd = random(1000 + script)
  const choose = (list) => list[Math.floor(rnd() * list.length)]
  const editor = new DiagramEditor({ storage: createInMemoryDiagramStorage(), idMinters: createSequentialIdMinters(), clock: () => 't' })
  let changed = 0
  editor.subscribe(() => changed++)
  const steps = []
  for (let n = 0; n < 30; n++) {
    const doc = editor.getDocument()
    const tables = doc.tableOrder
    const table = rnd() < 0.85 && tables.length ? choose(tables) : 'missing'
    const columns = doc.tables[table]?.columns ?? []
    const col = rnd() < 0.85 && columns.length ? choose(columns).id : 'missing'
    const ref = () => {
      const t = rnd() < 0.9 && tables.length ? choose(tables) : 'missing'
      const cs = doc.tables[t]?.columns ?? []
      return { columnId: rnd() < 0.9 && cs.length ? choose(cs).id : 'missing', tableId: t }
    }
    const kind = choose(['addTable', 'addTable', 'renameTable', 'moveTable', 'deleteTable', 'addColumn', 'addColumn', 'updateColumn', 'deleteColumn', 'addRelation', 'addRelation', 'updateRelation', 'deleteRelation', 'setDiagramName', 'newDiagram'])
    const before = changed
    let step = { op: kind }
    let returned = null
    if (kind === 'addTable') {
      step = { name: choose(NAMES), op: kind, ...(rnd() < 0.4 ? { position: { x: Math.floor(rnd() * 900) / 4, y: -Math.floor(rnd() * 500) } } : {}) }
      returned = editor.addTable({ name: step.name, position: step.position })
    } else if (kind === 'renameTable') {
      step = { id: table, name: choose(NAMES), op: kind }
      editor.renameTable(step.id, step.name)
    } else if (kind === 'moveTable') {
      step = { id: table, op: kind, position: { x: Math.floor(rnd() * 100), y: Math.floor(rnd() * 100) } }
      editor.moveTable(step.id, step.position)
    } else if (kind === 'deleteTable') {
      step = { id: table, op: kind }
      editor.deleteTable(step.id)
    } else if (kind === 'addColumn') {
      const draft = createDefaultColumn(choose(NAMES), rnd() < 0.3, createSequentialIdMinters().column)
      draft.type = choose(COLUMN_TYPES)
      const { id: _id, ...rest } = draft
      step = { column: rest, op: kind, table }
      returned = editor.addColumn(table, rest)
    } else if (kind === 'updateColumn') {
      const patch = {}
      if (rnd() < 0.5) patch.name = choose(NAMES)
      if (rnd() < 0.5) patch.type = choose([...COLUMN_TYPES, 'CHAR'])
      if (rnd() < 0.5) patch.constraints = { ...(rnd() < 0.5 ? { isUnique: rnd() < 0.5 } : {}), ...(rnd() < 0.5 ? { isNullable: rnd() < 0.5 } : {}), ...(rnd() < 0.3 ? { isForeignKey: true, isPrimaryKey: false } : {}) }
      if (rnd() < 0.1) patch.id = `renamed_${n}`
      step = { column: col, op: kind, patch, table }
      editor.updateColumn(table, col, patch)
    } else if (kind === 'deleteColumn') {
      step = { column: col, op: kind, table }
      editor.deleteColumn(table, col)
    } else if (kind === 'addRelation') {
      step = { from: ref(), kind: choose(['1:1', '1:N', 'N:M']), op: kind, to: ref() }
      returned = editor.addRelation(step)
    } else if (kind === 'updateRelation') {
      const id = rnd() < 0.85 && doc.relationOrder.length ? choose(doc.relationOrder) : 'missing'
      const patch = { ...(rnd() < 0.7 ? { kind: choose(['1:1', '1:N', 'N:M']) } : {}), ...(rnd() < 0.3 ? { source: ref() } : {}), ...(rnd() < 0.3 ? { target: ref() } : {}) }
      step = { id, op: kind, patch }
      editor.updateRelation(id, patch)
    } else if (kind === 'deleteRelation') {
      const id = rnd() < 0.85 && doc.relationOrder.length ? choose(doc.relationOrder) : 'missing'
      step = { id, op: kind }
      editor.deleteRelation(id)
    } else if (kind === 'setDiagramName') {
      step = { name: choose(NAMES), op: kind }
      editor.setDiagramName(step.name)
    } else {
      editor.newDiagram()
    }
    const now = editor.getDocument()
    steps.push({
      ...step,
      changed: changed > before,
      diagramName: now.diagramName,
      relationOrder: now.relationOrder,
      returned,
      schema: wellFormed(documentToSchema(now)),
      tableOrder: now.tableOrder,
    })
  }
  edits.push({ steps })
}

// ---- Handles and the grid ----
const parts = ['t', 't-1', 'c', 'c-2', '', 'a-b', 'source', 'target', '-', 'x-source', 't-source', '😀']
const handles = []
for (const table of parts) for (const columnId of parts) for (const kind of ['source', 'target']) handles.push({ columnId, handle: columnHandleId(table, columnId, kind), kind, table })
const reads = []
for (const handle of [...new Set(handles.map((h) => h.handle)), 't-source', 't--source', 'source', '-source', 't-', 'x-target', 't-c-source-source']) {
  for (const table of ['t', 't-1', 'x', '']) for (const kind of ['source', 'target']) reads.push({ column: parseColumnHandleId(handle, table, kind), handle, kind, table })
}
const grid = Array.from({ length: 40 }, (_, n) => gridLayoutPositions(n))

await server.close()
// One row to a line, so that a change to the corpus reads as a diff.
const rows = (list) => `[\n${list.map((row) => JSON.stringify(row)).join(',\n')}\n]`
// What the tests of this crate read: a later part of the crate adds the sections it reads to this list.
const EMITTED = ['edits', 'grid', 'handles', 'probes', 'reads', 'restore', 'validate', 'writes']
const sections = { edits: rows(edits), grid: JSON.stringify(grid), handles: rows(handles), probes: JSON.stringify(PROBES), reads: rows(reads), restore: rows(restore), validate: rows(validate), writes: rows(writes) }
console.log(`{\n${EMITTED.map((key) => `"${key}": ${sections[key]}`).join(',\n')}\n}`)
