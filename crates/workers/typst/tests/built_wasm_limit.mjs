// Compiles the longest document of one script that the worker takes, in the wasm
// that `pnpm run dioxus:workers` built, for `built_wasm_limit.rs`.
// Usage: node built_wasm_limit.mjs <worker folder> <latin|cjk|emoji> <plain|marked> <characters>
// It prints one line: how long the call took in milliseconds, how many bytes of
// memory the wasm holds after it (a wasm memory only grows, so this is its peak),
// the number of pages, and 1 if a PDF follows them.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [folder, script, shape, characters] = process.argv.slice(2)
const length = Number(characters)

/** The characters a script's text is made of: many distinct ones, so no one glyph is cached for all. */
const pools = {
  latin: [...'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'],
  cjk: Array.from({ length: 2000 }, (_, place) => String.fromCodePoint(0x4e00 + place * 7)),
  emoji: Array.from({ length: 200 }, (_, place) => String.fromCodePoint(0x1f300 + place)),
}
const pool = pools[script]
if (!pool || !['plain', 'marked'].includes(shape) || !Number.isInteger(length)) {
  throw new Error('usage: built_wasm_limit.mjs <folder> <latin|cjk|emoji> <plain|marked> <characters>')
}

/**
 * `length` characters of words of 1 to 8 characters. `marked` puts every other word in emphasis, strong
 * text or code, which Typst lays out as runs of their own; paragraphs end every 60 words.
 */
const document = () => {
  let text = ''
  let count = 0
  let seed = 7
  const next = (bound) => {
    seed = (seed * 1103515245 + 12345) % 2147483648
    return seed % bound
  }
  for (let word = 0; count < length; word++) {
    let letters = ''
    for (let size = 1 + next(8); size > 0; size--) letters += pool[next(pool.length)]
    const marks = shape === 'marked' && word % 2 === 0 ? ['*', '**', '`'][next(3)] : ''
    const separator = word % 60 === 59 ? '\n\n' : ' '
    const piece = `${marks}${letters}${marks}${separator}`
    // The last word is cut to the length, so a document is exactly that many characters.
    const rest = length - count
    const characters = [...piece]
    text += characters.slice(0, rest).join('')
    count += Math.min(rest, characters.length)
  }
  return text
}

const { handle, initSync } = await import(pathToFileURL(join(folder, 'typst.js')).href)
const exports = initSync({ module: readFileSync(join(folder, 'typst_bg.wasm')) })
const markdown = document()
if ([...markdown].length !== length) throw new Error(`built ${[...markdown].length} characters, not ${length}`)

const before = performance.now()
const answer = handle(markdown, () => {})
const milliseconds = performance.now() - before
const view = new DataView(answer.buffer, answer.byteOffset)
const pages = view.getUint32(0, true)
// The pages, then the PDF (`src/request.rs` has the layout).
let offset = 4
for (let page = 0; page < pages; page++) offset += 4 + view.getUint32(offset, true)
const pdf = Buffer.from(answer.subarray(offset, offset + 5)).toString('latin1') === '%PDF-' ? 1 : 0
// One line of numbers: milliseconds, memory bytes, pages, whether a PDF follows them.
console.log(`${Math.round(milliseconds)} ${exports.memory.buffer.byteLength} ${pages} ${pdf}`)
