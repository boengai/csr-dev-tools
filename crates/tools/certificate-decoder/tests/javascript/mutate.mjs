// The deterministic draws of corpus.mjs, and the ways it damages a certificate.
import { nul, seq } from './asn1.mjs'

const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}

/** A generator seeded with `seed`, and what it draws. */
export const drawn = (seed) => {
  const rand = mulberry32(seed)
  const below = (n) => Math.floor(rand() * n)
  const pick = (list) => list[below(list.length)]
  /** `count` copies of `der`, each with one byte changed to one of the values that matter. */
  const flips = (der, count) =>
    Array.from({ length: count }, () => {
      const copy = Buffer.from(der)
      copy[below(copy.length)] = pick([0x00, 0x01, 0x7f, 0x80, 0x81, 0x82, 0x84, 0xff, below(256)])
      return copy
    })
  /** A SEQUENCE nested `depth` deep round `leaf`. */
  const deep = (depth, leaf = nul()) => {
    let inner = leaf
    for (let i = 0; i < depth; i += 1) inner = seq(inner)
    return inner
  }
  return { rand, below, pick, flips, deep }
}
