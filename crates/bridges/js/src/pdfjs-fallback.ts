// The built-ins that pdfjs-dist 6.4.299's default build calls with no fallback, and
// that Safari on iOS 18 (up to 18.6) lacks: `Map.prototype.getOrInsert`,
// `Map.prototype.getOrInsertComputed`, the same two on `WeakMap`, and
// `Math.sumPrecise`. Safari 26.2 ships all of them. pdf.js's own `legacy/build` brings
// polyfills, but it is 7.7% heavier in brotli (+31.8 KB), where this is +1.4 KB for the
// page's file and the worker's together.
//
// Each one is defined only when the engine has none, so a browser that has them runs
// its own, and as the platform defines them: not enumerable, writable and
// configurable. The file has no import and no export, so it also stands alone: the
// build puts a copy of it at the head of `bridge-pdfjs.worker.mjs` (`prepends` in
// bridges.json), which pdf.js runs in a worker of its own, with the globals of its
// own. `pdfjs.ts` imports it first, so it runs before pdf.js on the page.
//
// The semantics are the ECMAScript upsert proposal's and the sum is the Math.sumPrecise
// proposal's; the proposals' spec text is what each function below follows.

type Keyed = {
  get: (key: unknown) => unknown
  has: (key: unknown) => boolean
  set: (key: unknown, value: unknown) => void
}

/** The platform's own attributes for a built-in method. */
const define = (target: object, name: string, value: unknown): void => {
  if (typeof (target as Record<string, unknown>)[name] === 'function') return
  Object.defineProperty(target, name, { configurable: true, enumerable: false, value, writable: true })
}

/** What a `WeakMap` may hold as a key: an object, or a symbol that is not in the global registry. */
const canBeHeldWeakly = (key: unknown): boolean =>
  (typeof key === 'object' && key !== null) ||
  typeof key === 'function' ||
  (typeof key === 'symbol' && Symbol.keyFor(key) === undefined)

/**
 * `getOrInsert` and `getOrInsertComputed` for one collection. The collection's own
 * `get`, `has` and `set` are kept, so a `this` that is not that kind of collection
 * throws a `TypeError`, as the platform's does, and a page that replaces `Map.prototype.get`
 * later changes nothing here. `valid` says which keys the collection takes.
 */
const upsert = (collection: Keyed, valid: (key: unknown) => boolean) => {
  const { get, has, set } = collection
  return {
    getOrInsert(this: Keyed, key: unknown, value: unknown): unknown {
      if (!valid(key)) throw new TypeError('Invalid value used as a weak map key')
      if (has.call(this, key)) return get.call(this, key)
      set.call(this, key, value)
      return value
    },
    getOrInsertComputed(this: Keyed, key: unknown, callback: unknown): unknown {
      if (!valid(key)) throw new TypeError('Invalid value used as a weak map key')
      if (typeof callback !== 'function') throw new TypeError(`${String(callback)} is not a function`)
      if (has.call(this, key)) return get.call(this, key)
      // The callback is given the key as the collection keeps it: -0 is 0. It may have put the key
      // in itself, and what it returns then replaces that, as `set` does.
      const kept = key === 0 ? 0 : key
      const value = callback(kept)
      set.call(this, kept, value)
      return value
    },
  }
}

const maps = upsert(Map.prototype as unknown as Keyed, () => true)
define(Map.prototype, 'getOrInsert', maps.getOrInsert)
define(Map.prototype, 'getOrInsertComputed', maps.getOrInsertComputed)
const weakMaps = upsert(WeakMap.prototype as unknown as Keyed, canBeHeldWeakly)
define(WeakMap.prototype, 'getOrInsert', weakMaps.getOrInsert)
define(WeakMap.prototype, 'getOrInsertComputed', weakMaps.getOrInsertComputed)

const doubles = new DataView(new ArrayBuffer(8))

/** The exact value of a finite number, times 2^1074, as a whole number: every finite double is one. */
const scaled = (x: number): bigint => {
  doubles.setFloat64(0, x)
  const bits = doubles.getBigUint64(0)
  const exponent = Number((bits >> 52n) & 0x7ffn)
  const fraction = bits & 0xfffffffffffffn
  const magnitude = exponent === 0 ? fraction : (fraction | (1n << 52n)) << BigInt(exponent - 1)
  return bits >> 63n === 1n ? -magnitude : magnitude
}

/** 2^`exponent`, made from its bits, since `**` may be off by a rounding: Infinity past 2^1023, and 0 below 2^-1074. */
const powerOfTwo = (exponent: number): number => {
  if (exponent > 1023) return Infinity
  if (exponent < -1074) return 0
  doubles.setBigUint64(0, exponent >= -1022 ? BigInt(exponent + 1023) << 52n : 1n << BigInt(exponent + 1074))
  return doubles.getFloat64(0)
}

/** The number nearest to `whole` / 2^1074, a tie going to the even one, and an infinity past what a double holds. */
const nearest = (whole: bigint): number => {
  const magnitude = whole < 0n ? -whole : whole
  const length = magnitude.toString(2).length
  let result: number
  if (length <= 53) {
    // Exact: at most 53 bits, and a multiple of the smallest subnormal.
    result = Number(magnitude) * powerOfTwo(-1074)
  } else {
    const drop = BigInt(length - 53)
    let kept = magnitude >> drop
    const rest = magnitude - (kept << drop)
    const half = 1n << (drop - 1n)
    if (rest > half || (rest === half && (kept & 1n) === 1n)) kept += 1n
    result = Number(kept) * powerOfTwo(length - 53 - 1074)
  }
  return whole < 0n ? -result : result
}

define(Math, 'sumPrecise', function sumPrecise(items: Iterable<unknown>): number {
  const numbers: Array<number> = []
  for (const item of items) {
    if (typeof item !== 'number') throw new TypeError(`${String(item)} is not a number`)
    numbers.push(item)
  }
  let minusZero = true
  let nan = false
  let up = false
  let down = false
  // Whole numbers whose running sum stays in the safe range add with no rounding, which is all pdf.js sums.
  let exact = true
  let partial = 0
  for (const x of numbers) {
    if (!Object.is(x, -0)) minusZero = false
    if (x !== x) nan = true
    else if (x === Infinity) up = true
    else if (x === -Infinity) down = true
    partial += x
    if (!Number.isInteger(x) || !Number.isSafeInteger(partial)) exact = false
  }
  if (nan || (up && down)) return NaN
  if (up) return Infinity
  if (down) return -Infinity
  if (exact) return minusZero ? -0 : partial
  if (minusZero) return -0
  let total = 0n
  for (const x of numbers) total += scaled(x)
  return total === 0n ? 0 : nearest(total)
})
