// Safari on iOS 18 lacks `Map.prototype.getOrInsert`, `getOrInsertComputed` (and the
// two on `WeakMap`) and `Math.sumPrecise`, which pdf.js 6's default build calls with
// no fallback: every file is a failed `open`, so Combine PDF skips them all (#1120).
// This builds the bridges as they ship and runs the built files in a fresh `node`,
// each with those built-ins removed first, as the page and the worker see them in
// that Safari: the page module (`bridge-pdfjs.js`), the worker file
// (`bridge-pdfjs.worker.mjs`, a pdf.js file with the fallback at its head), and the
// two together, opening a file whose worker needs them. Without the fallback each
// of these fails. The pages drawn in a real browser are the journey that this cannot
// run: `docs/quality/gates.md` has no PR kind that may add one to `e2e/` today.
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

import { afterAll, beforeAll, describe, expect, it } from 'vitest'

import { EMPTY_USER_PASSWORD } from './pdfjs-fixtures.ts'

/** What Safari 18.6 has none of, and pdf.js calls. */
const REMOVE = `
for (const kind of [Map, WeakMap]) { delete kind.prototype.getOrInsert; delete kind.prototype.getOrInsertComputed }
delete Math.sumPrecise
// Safari 18.2 has this one, and node 24 does not, so a node that stands in for Safari 18.6 needs it.
Uint8Array.prototype.toHex ??= function () { return Array.from(this, (byte) => byte.toString(16).padStart(2, '0')).join('') }
const names = () => [
  typeof Map.prototype.getOrInsert, typeof Map.prototype.getOrInsertComputed,
  typeof WeakMap.prototype.getOrInsert, typeof WeakMap.prototype.getOrInsertComputed,
  typeof Math.sumPrecise,
]
`

let built = ''
let page = ''
let worker = ''
let locked = ''

beforeAll(() => {
  built = mkdtempSync(join(tmpdir(), 'bridges-pdfjs-'))
  // The outputs directory is named `bridges`, and its sibling is where the build puts the workers.
  const outputs = join(built, 'bridges')
  mkdirSync(outputs)
  execFileSync(process.execPath, ['build.ts', '.', outputs], { cwd: join(import.meta.dirname, '..'), stdio: 'pipe' })
  page = pathToFileURL(join(outputs, 'bridge-pdfjs.js')).href
  worker = pathToFileURL(join(outputs, 'bridge-pdfjs.worker.mjs')).href
  locked = join(built, 'locked.pdf')
  writeFileSync(locked, EMPTY_USER_PASSWORD)
}, 120_000)

afterAll(() => rmSync(built, { force: true, recursive: true }))

/** Runs `body` in a fresh node whose built-ins are removed, and returns what it printed last, as JSON. */
const run = (body: string, env: Record<string, string> = {}): unknown => {
  const done = spawnSync(process.execPath, ['--input-type=module', '-e', `${REMOVE}\n${body}`], {
    encoding: 'utf8',
    env: { ...process.env, ...env, PAGE: page, WORKER: worker, LOCKED: locked },
    timeout: 60_000,
  })
  if (done.status !== 0) throw new Error(`node exited with ${done.status}:\n${done.stderr}`)
  return JSON.parse(done.stdout.trim().split('\n').at(-1) ?? 'null')
}

const FUNCTION = ['function', 'function', 'function', 'function', 'function']

describe('pdf.js with the built-ins of Safari 26.2 removed', () => {
  it('has the page module define them', () => {
    expect(run(`await import(process.env.PAGE); console.log(JSON.stringify(names()))`)).toEqual(FUNCTION)
  })

  it('has the worker file define them, before pdf.js runs', () => {
    // A worker's globals are its own: it cannot count on the page having run first.
    expect(
      run(`
        await import(process.env.WORKER)
        console.log(JSON.stringify({ names: names(), handler: typeof globalThis.pdfjsWorker?.WorkerMessageHandler }))
      `),
    ).toEqual({ handler: 'function', names: FUNCTION })
  })

  it('opens a file whose worker needs them (an encrypted one, which pdf.js reads through a cache)', () => {
    expect(
      run(`
        const { open } = await import(process.env.PAGE)
        const { readFileSync } = await import('node:fs')
        const doc = await open(process.env.WORKER, new Uint8Array(readFileSync(process.env.LOCKED)))
        const pages = doc.pageCount
        await doc.close()
        console.log(JSON.stringify(pages))
      `),
    ).toBe(2)
  })

  it('leaves a built-in the browser has as it is', () => {
    const own = `
      const own = () => 'the browser'
      Map.prototype.getOrInsert = own
      Math.sumPrecise = own
      await import(process.env.WORKER)
      console.log(JSON.stringify([Map.prototype.getOrInsert === own, Math.sumPrecise === own, typeof Map.prototype.getOrInsertComputed]))
    `
    expect(run(own)).toEqual([true, true, 'function'])
  })

  it('defines them as the platform does: methods that are not enumerable', () => {
    expect(
      run(`
        await import(process.env.WORKER)
        const flags = ([object, name]) => {
          const { configurable, enumerable, value, writable } = Object.getOwnPropertyDescriptor(object, name)
          return [configurable, enumerable, typeof value, writable]
        }
        console.log(JSON.stringify([
          [Map.prototype, 'getOrInsert'], [Map.prototype, 'getOrInsertComputed'],
          [WeakMap.prototype, 'getOrInsert'], [WeakMap.prototype, 'getOrInsertComputed'], [Math, 'sumPrecise'],
        ].map(flags)))
      `),
    ).toEqual(Array.from({ length: 5 }, () => [true, false, 'function', true]))
  })
})

describe('the fallback functions', () => {
  // Each runs in the worker file's copy, so the shipped code is what is judged.
  const results = (): Record<string, unknown> =>
    run(`
      await import(process.env.WORKER)
      const out = {}
      const attempt = (name, fn) => { try { out[name] = fn() } catch (error) { out[name] = error.constructor.name } }
      const map = new Map([[1, 'one']])
      out.map = [map.getOrInsert(2, 'two'), map.getOrInsert(1, 'ONE'), [...map]]
      const seen = []
      out.computed = [map.getOrInsertComputed(3, (key) => (seen.push(key), 'three')), map.getOrInsertComputed(3, () => { throw new Error('not asked') }), seen]
      const zero = new Map()
      let given
      zero.getOrInsertComputed(-0, (key) => { given = key; return 1 })
      out.zeroKey = [Object.is(given, 0), Object.is([...zero.keys()][0], 0)]
      const again = new Map()
      out.putInside = [again.getOrInsertComputed('k', () => (again.set('k', 'inner'), 'outer')), again.get('k'), again.size]
      attempt('notCallable', () => new Map().getOrInsertComputed(1, 'no'))
      attempt('throws', () => { const m = new Map(); try { m.getOrInsertComputed(1, () => { throw new RangeError('x') }) } catch {} return m.size })
      attempt('wrongThis', () => Map.prototype.getOrInsert.call({}, 1, 1))
      attempt('weakMapOnMap', () => Map.prototype.getOrInsert.call(new WeakMap(), {}, 1))
      const weak = new WeakMap()
      const object = {}
      out.weak = [weak.getOrInsert(object, 'a'), weak.getOrInsert(object, 'b'), weak.getOrInsertComputed({}, () => 'c')]
      let called = false
      attempt('weakPrimitive', () => weak.getOrInsert(1, 1))
      attempt('weakComputedPrimitive', () => weak.getOrInsertComputed('s', () => { called = true; return 1 }))
      attempt('weakRegistered', () => weak.getOrInsert(Symbol.for('registered'), 1))
      out.weakSymbol = weak.getOrInsert(Symbol('own'), 'ok')
      out.called = called
      console.log(JSON.stringify(out))
    `) as Record<string, unknown>

  it('insert what is missing and return what is there, as the proposal says', () => {
    const got = results()
    expect(got.map).toEqual([
      'two',
      'one',
      [
        [1, 'one'],
        [2, 'two'],
      ],
    ])
    expect(got.computed).toEqual(['three', 'three', [3]])
    expect(got.zeroKey).toEqual([true, true])
    expect(got.putInside).toEqual(['outer', 'outer', 1])
    expect(got.weak).toEqual(['a', 'a', 'c'])
    expect(got.weakSymbol).toBe('ok')
  })

  it('refuse what the proposal refuses', () => {
    const got = results()
    expect(got.notCallable).toBe('TypeError')
    expect(got.throws).toBe(0)
    expect(got.wrongThis).toBe('TypeError')
    expect(got.weakMapOnMap).toBe('TypeError')
    expect(got.weakPrimitive).toBe('TypeError')
    expect(got.weakComputedPrimitive).toBe('TypeError')
    expect(got.weakRegistered).toBe('TypeError')
    // The callback is not run for a key the collection cannot hold.
    expect(got.called).toBe(false)
  })

  it('sum exactly, to the nearest number, as Math.sumPrecise does', () => {
    const sums = run(`
      await import(process.env.WORKER)
      const biggest = Number.MAX_VALUE
      const cases = {
        empty: [], minusZero: [-0], minusZeros: [-0, -0], zeros: [0, -0], cancelled: [1, -1],
        integers: [1, 2, 3], tenth: [0.1, 0.2], far: [1e20, 0.1, -1e20], past: [2 ** 53, 1, 1],
        tie: [0.5, 2 ** 53, 0.5], tiny: [5e-324, 5e-324], tenths: new Array(10).fill(0.1), cancel: [1e16, 1, 1, -1e16],
        overflowing: [1e308, 1e308, -1e308], overflow: [1e308, 1e308], edge: [biggest, 2 ** 970], below: [biggest, 2 ** 969],
        nan: [NaN, 1], both: [Infinity, -Infinity], up: [Infinity, 1], down: [-Infinity, 1], roundUp: [1, 2 ** -53, 2 ** -80],
        halfway: [1, 2 ** -53], subnormal: [3 * 5e-324, -5e-324],
      }
      const out = {}
      for (const [name, items] of Object.entries(cases)) {
        const sum = Math.sumPrecise(items)
        out[name] = Object.is(sum, -0) ? '-0' : Number.isNaN(sum) ? 'NaN' : sum === Infinity ? 'Infinity' : sum === -Infinity ? '-Infinity' : String(sum)
      }
      out.iterable = String(Math.sumPrecise((function* () { yield 1; yield 2 })()))
      for (const [name, items] of Object.entries({ text: [1, '2'], nothing: undefined, bigint: [1n] })) {
        try { Math.sumPrecise(items); out[name] = 'no error' } catch (error) { out[name] = error.constructor.name }
      }
      console.log(JSON.stringify(out))
    `)
    expect(sums).toEqual({
      empty: '-0',
      minusZero: '-0',
      minusZeros: '-0',
      zeros: '0',
      cancelled: '0',
      integers: '6',
      tenth: '0.30000000000000004',
      far: '0.1',
      past: '9007199254740994',
      tie: '9007199254740992',
      tiny: '1e-323',
      tenths: '1',
      cancel: '2',
      overflowing: '1e+308',
      overflow: 'Infinity',
      edge: 'Infinity',
      below: '1.7976931348623157e+308',
      nan: 'NaN',
      both: 'NaN',
      up: 'Infinity',
      down: '-Infinity',
      roundUp: '1.0000000000000002',
      halfway: '1',
      subnormal: '1e-323',
      iterable: '3',
      text: 'TypeError',
      nothing: 'TypeError',
      bigint: 'TypeError',
    })
  })
})
