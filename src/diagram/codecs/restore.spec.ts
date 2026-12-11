import { describe, expect, it } from 'vitest'

import { nth } from '@/test/nth'

import { restoreSchema } from './restore'

const col = (id: string, name: string) => ({
  constraints: { isForeignKey: false, isNullable: false, isPrimaryKey: false, isUnique: false },
  id,
  name,
  type: 'INT',
})
const table = (id: string, name: string, columns: Array<unknown> = [col('c1', 'id')]) => ({
  columns,
  id,
  name,
  position: { x: 0, y: 0 },
})
const rel = (
  id: string,
  sourceTableId: string,
  targetTableId: string,
  sourceColumnId = 'c1',
  targetColumnId = 'c1',
) => ({
  id,
  relationType: '1:N',
  sourceColumnId,
  sourceTableId,
  targetColumnId,
  targetTableId,
})

const unique = (ids: Array<string>) => new Set(ids).size === ids.length

describe('restoreSchema with duplicate ids', () => {
  it('keeps both tables; the first keeps its id and the later one gets a new one', () => {
    const { tables } = restoreSchema({ relationships: [], tables: [table('t1', 'first'), table('t1', 'second')] })
    expect(tables.map(({ name }) => name)).toEqual(['first', 'second'])
    expect(nth(tables, 0).id).toBe('t1')
    expect(unique(tables.map(({ id }) => id))).toBe(true)
  })

  it('keeps a relationship that names the id with the first table', () => {
    const { relationships, tables } = restoreSchema({
      relationships: [rel('r1', 't1', 't2')],
      tables: [table('t1', 'first'), table('t1', 'second'), table('t2', 'other')],
    })
    expect(tables).toHaveLength(3)
    expect(nth(relationships, 0)).toMatchObject({ sourceTableId: 't1', targetTableId: 't2' })
    expect(nth(tables, 0).name).toBe('first')
  })

  it('does not give a duplicate an id that a later item holds', () => {
    // The duplicate is item 1: the id made from its position is `t_1`, which item 2 holds.
    const { tables } = restoreSchema({
      relationships: [],
      tables: [table('a', 'a'), table('a', 'dup'), table('t_1', 'later'), table('t_1_', 'later again')],
    })
    expect(tables).toHaveLength(4)
    expect(unique(tables.map(({ id }) => id))).toBe(true)
    expect(nth(tables, 2).id).toBe('t_1')
    expect(nth(tables, 3).id).toBe('t_1_')
  })

  it('gives each later duplicate of one id its own new id', () => {
    const { tables } = restoreSchema({
      relationships: [],
      tables: [table('x', '0'), table('x', '1'), table('x', '2'), table('x', '3')],
    })
    expect(unique(tables.map(({ id }) => id))).toBe(true)
    expect(nth(tables, 0).id).toBe('x')
  })

  it('does the same for relationships', () => {
    const { relationships } = restoreSchema({
      relationships: [rel('r', 't1', 't2'), rel('r', 't2', 't1')],
      tables: [table('t1', 'a'), table('t2', 'b')],
    })
    expect(relationships).toHaveLength(2)
    expect(nth(relationships, 0)).toMatchObject({ id: 'r', sourceTableId: 't1' })
    expect(unique(relationships.map(({ id }) => id))).toBe(true)
  })

  it('does the same for columns of one table; a relationship keeps the first column', () => {
    const { relationships, tables } = restoreSchema({
      relationships: [rel('r1', 't1', 't2', 'c1', 'c1')],
      tables: [table('t1', 'a', [col('c1', 'first'), col('c1', 'second')]), table('t2', 'b')],
    })
    const columns = nth(tables, 0).columns
    expect(columns.map(({ name }) => name)).toEqual(['first', 'second'])
    expect(nth(columns, 0).id).toBe('c1')
    expect(unique(columns.map(({ id }) => id))).toBe(true)
    expect(nth(relationships, 0)).toMatchObject({ sourceColumnId: 'c1' })
  })

  it('does not give a duplicate the id of a missing table a relationship names', () => {
    // The relationship names `t_1`, which is gone: it is dropped, not moved to the duplicate.
    const { relationships, tables } = restoreSchema({
      relationships: [rel('r1', 't_1', 'p')],
      tables: [table('u', 'users'), table('u', 'users again'), table('p', 'posts')],
    })
    expect(tables.map(({ id }) => id)).not.toContain('t_1')
    expect(relationships).toEqual([])
  })

  it('does not give a duplicate column the id of a missing column a relationship names', () => {
    const { relationships, tables } = restoreSchema({
      relationships: [rel('r1', 'u', 'p', 'c_1')],
      tables: [table('u', 'users', [col('c1', 'id'), col('c1', 'again')]), table('p', 'posts')],
    })
    expect(nth(tables, 0).columns.map(({ id }) => id)).not.toContain('c_1')
    expect(nth(relationships, 0)).toMatchObject({ sourceColumnId: 'c_1', sourceTableId: 'u' })
  })

  it('moves a relationship to the later table when only that one has the column', () => {
    const { relationships, tables } = restoreSchema({
      relationships: [rel('r1', 'p', 'u', 'c1', 'c2'), rel('r2', 'p', 'u', 'c1', 'gone')],
      tables: [table('u', 'first'), table('u', 'second', [col('c2', 'key')]), table('p', 'posts')],
    })
    expect(nth(relationships, 0)).toMatchObject({ sourceTableId: 'p', targetTableId: nth(tables, 1).id })
    expect(nth(relationships, 1)).toMatchObject({ targetColumnId: 'gone', targetTableId: 'u' })
  })

  it('keeps a table whose stored id is not a string, however deep it nests', () => {
    let id: unknown = 'x'
    for (let i = 0; i < 100_000; i++) id = [id]
    const { tables } = restoreSchema({ relationships: [], tables: [{ ...table('t', 'odd'), id }, table('t1', 'a')] })
    expect(tables.map(({ name }) => name)).toEqual(['odd', 'a'])
    expect(unique(tables.map(({ id: restored }) => restored))).toBe(true)
  })

  it('leaves a list without duplicates as it was', () => {
    const stored = { relationships: [rel('r1', 't1', 't2')], tables: [table('t1', 'a'), table('t2', 'b')] }
    expect(restoreSchema(stored).tables.map(({ id }) => id)).toEqual(['t1', 't2'])
  })

  it('restores a large list of one repeated id in one pass', () => {
    const tables = Array.from({ length: 20000 }, (_, i) => table('same', `n${i}`))
    const started = performance.now()
    const restored = restoreSchema({ relationships: [], tables }).tables
    expect(restored).toHaveLength(20000)
    expect(unique(restored.map(({ id }) => id))).toBe(true)
    expect(performance.now() - started).toBeLessThan(2000)
  })
})
