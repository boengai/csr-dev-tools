// Shortens the names the main module imports its JavaScript by. wasm-bindgen and wasm-split give
// each import a long name with a hash in it, written once in the module and once in the script,
// and both files are downloaded before the first paint: on slow 4G the names alone held it back
// by about 100 ms. The names mean nothing outside that pair, so both are rewritten together,
// after dx, and a build where the pair is not as expected fails.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

import { nameByContent } from './content-name.ts'
import { mainModule } from './early-fetch.ts'
import { scriptsRun } from './split-loader.ts'

/** The import module of wasm-bindgen's glue, which the script that instantiates the main module holds. */
const GLUE = './app_bg.js'
const IMPORT_SECTION = 2
const FUNCTION_IMPORT = 0
const LETTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'

/** `a` to `Z`, then `aa`, `ab` and on. */
const shortName = (index: number): string =>
  (index < LETTERS.length ? '' : shortName(Math.floor(index / LETTERS.length) - 1)) + LETTERS[index % LETTERS.length]

/** An unsigned LEB128 number, as the binary format writes counts and lengths. */
const unsigned = (value: number): Buffer => {
  const bytes: Array<number> = []
  let rest = value
  do {
    bytes.push((rest % 128) | (rest >= 128 ? 128 : 0))
    rest = Math.floor(rest / 128)
  } while (rest > 0)
  return Buffer.from(bytes)
}

const reader = (bytes: Buffer, start: number) => {
  let at = start
  const byte = (): number => bytes.readUInt8(at++)
  const number = (): number => {
    let value = 0
    let scale = 1
    let next = 0
    do {
      next = byte()
      value += (next % 128) * scale
      scale *= 128
    } while (next >= 128)
    return value
  }
  const slice = (length: number): Buffer => bytes.subarray(at, (at += length))
  return { byte, number, offset: (): number => at, slice }
}

const named = (name: string | Buffer): Buffer => Buffer.concat([unsigned(Buffer.byteLength(name)), Buffer.from(name)])

/** The import section with each name replaced, and what replaced what. */
const renameSection = (body: Buffer): { body: Buffer; names: Map<string, string> } => {
  const read = reader(body, 0)
  const names = new Map<string, string>()
  const count = read.number()
  const entries = Array.from({ length: count }, (_, index) => {
    const module = read.slice(read.number())
    const name = read.slice(read.number()).toString()
    if (read.byte() !== FUNCTION_IMPORT) throw new Error(`[stamp] the main module's import ${name} is not a function`)
    const type = unsigned(read.number())
    const short = shortName(index)
    names.set(name, short)
    return Buffer.concat([named(module), named(short), Buffer.from([FUNCTION_IMPORT]), type])
  })
  return { body: Buffer.concat([unsigned(count), ...entries]), names }
}

const renameImports = (module: Buffer): { bytes: Buffer; names: Map<string, string> } => {
  const read = reader(module, 8)
  const parts = [module.subarray(0, 8)]
  let names = new Map<string, string>()
  while (read.offset() < module.length) {
    const id = read.byte()
    let body = read.slice(read.number())
    if (id === IMPORT_SECTION) ({ body, names } = renameSection(body))
    parts.push(Buffer.from([id]), unsigned(body.length), body)
  }
  return { bytes: Buffer.concat(parts), names }
}

/** The script with each import's key renamed. It must hold each name once, as an object's key. */
const renameKeys = (script: string, names: ReadonlyMap<string, string>): string => {
  const found = [...script.matchAll(/[\w$]+/g)].filter(([word]) => names.has(word))
  const times = new Map<string, number>()
  for (const [word] of found) times.set(word, (times.get(word) ?? 0) + 1)
  for (const name of names.keys()) {
    const count = times.get(name) ?? 0
    if (count !== 1) throw new Error(`[stamp] the script names ${name} ${count} times, not once`)
  }
  let copied = 0
  const parts = found.map(({ 0: word, index }) => {
    if (!/[{,]/.test(script.charAt(index - 1)) || script.charAt(index + word.length) !== ':') {
      throw new Error(`[stamp] ${word} is not an object key in the script`)
    }
    const kept = script.slice(copied, index)
    copied = index + word.length
    return `${kept}${names.get(word)}`
  })
  return `${parts.join('')}${script.slice(copied)}`
}

/** A module wasm-split made for one loader. A build of the app always has them. */
const SPLIT_MODULE = /^module_\d+_.+\.wasm$/

/**
 * Rewrites the main module of the build at `dist` and the script that holds its glue to use
 * short import names, renames both by their new bytes (`_headers` serves `/assets/*` as
 * immutable) and points dx's page at the script. Everything is checked before anything is written.
 * A build with no split module and no glue, as a gate's stand-in for one is, has nothing to shorten.
 */
export const shortenImports = (dist: string): void => {
  const assets = join(dist, 'assets')
  const files = readdirSync(assets)
  const scripts = scriptsRun(dist).filter((file) => readFileSync(join(assets, file), 'utf8').includes(GLUE))
  if (scripts.length === 0 && !files.some((file) => SPLIT_MODULE.test(file))) return
  const main = mainModule(files)
  const [script, ...others] = scripts
  if (!script || others.length > 0) {
    throw new Error(`[stamp] the page runs ${scripts.length} scripts holding the glue, not one`)
  }
  const { bytes, names } = renameImports(readFileSync(join(assets, main)))
  const code = renameKeys(readFileSync(join(assets, script), 'utf8'), names)
  if (!code.includes(main)) throw new Error(`[stamp] ${script} does not name assets/${main}`)

  writeFileSync(join(assets, main), bytes)
  writeFileSync(join(assets, script), code.replaceAll(main, nameByContent(dist, main, [script])))
  const renamed = nameByContent(dist, script)
  const page = join(dist, 'index.html')
  writeFileSync(page, readFileSync(page, 'utf8').replaceAll(script, renamed))
}
