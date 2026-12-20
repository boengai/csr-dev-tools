import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { runInNewContext } from 'node:vm'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { shortenImports } from './short-imports'
import { FIRST, GLUE, gluedScript, LOAD, moduleBytes, SECOND, SPLIT } from './short-imports.fixture.ts'

const SCRIPT = gluedScript('app_bg-dxh1.wasm')

const PAGE =
  '<head><link rel="preload" as="script" href="/./assets/app-dxh2.js"></head>' +
  '<body><script type="module" src="/./assets/app-dxh2.js"></script></body>'

let dist: string

const asset = (name: string, content: Buffer | string): void => writeFileSync(join(dist, 'assets', name), content)
const only = (pattern: RegExp): string => {
  const [file, ...others] = readdirSync(join(dist, 'assets')).filter((name) => pattern.test(name))
  expect(others).toEqual([])
  return file ?? ''
}
const read = (file: string): Buffer => readFileSync(join(dist, 'assets', file))
const hashOf = (bytes: Buffer): string => createHash('sha256').update(bytes).digest('hex').slice(0, 16)

beforeEach(() => {
  dist = mkdtempSync(join(tmpdir(), 'short-imports-'))
  mkdirSync(join(dist, 'assets'))
  asset('app_bg-dxh1.wasm', moduleBytes())
  asset('app-dxh2.js', SCRIPT)
  writeFileSync(join(dist, 'index.html'), PAGE)
})

afterEach(() => {
  rmSync(dist, { force: true, recursive: true })
})

describe('shortening the main module’s import names', () => {
  it('leaves a module and a script that still fit each other', () => {
    shortenImports(dist)

    // Run apart from this process: the script's text, then the module against what it defines.
    const main = runInNewContext(
      `${read(only(/\.js$/))};new WebAssembly.Instance(new WebAssembly.Module(bytes), imports).exports.main()`,
      { bytes: read(only(/\.wasm$/)) },
    )
    expect(main).toBe(7)
  })

  it('gives each import a name of one or two letters, in its own module', () => {
    shortenImports(dist)

    const found = runInNewContext(
      'WebAssembly.Module.imports(new WebAssembly.Module(bytes)).map((entry) => `${entry.module} ${entry.name}`)',
      { bytes: read(only(/\.wasm$/)) },
    )
    expect([...found]).toEqual([`${GLUE} a`, `${GLUE} b`, `${SPLIT} c`])
  })

  // `_headers` serves `/assets/*` as immutable, so changed bytes need a new name.
  it('renames both files by their new bytes, and the script and the page name them', () => {
    shortenImports(dist)

    const main = only(/\.wasm$/)
    const script = only(/\.js$/)
    expect(main).toBe(`app_bg-dxh${hashOf(read(main))}.wasm`)
    expect(script).toBe(`app-dxh${hashOf(read(script))}.js`)
    expect(read(script).toString()).toContain(`main="/./assets/${main}"`)
    expect(readFileSync(join(dist, 'index.html'), 'utf8')).toBe(PAGE.replaceAll('app-dxh2.js', script))
  })

  it.each([
    ['does not name an import', SCRIPT.replace(SECOND, 'other'), `names ${SECOND} 0 times`],
    ['names an import twice', `${SCRIPT};used.${FIRST}()`, `names ${FIRST} 2 times`],
    ['names an import as no object key', SCRIPT.replace(`${LOAD}:`, `${LOAD}=`), `${LOAD} is not an object key`],
    ['does not name the main module', SCRIPT.replace('app_bg-dxh1', 'other'), 'does not name assets/app_bg-dxh1.wasm'],
  ])('fails, and writes nothing, when the script %s', (_, script, message) => {
    asset('app-dxh2.js', script)

    expect(() => shortenImports(dist)).toThrow(message)

    expect(readdirSync(join(dist, 'assets')).sort()).toEqual(['app-dxh2.js', 'app_bg-dxh1.wasm'])
    expect(read('app_bg-dxh1.wasm')).toEqual(moduleBytes())
    expect(read('app-dxh2.js').toString()).toBe(script)
  })

  it('fails on an import that is not a function, which it does not know how to skip', () => {
    asset('app_bg-dxh1.wasm', moduleBytes(3))

    expect(() => shortenImports(dist)).toThrow('is not a function')
  })

  it('leaves a build with no split module and no glue as it is', () => {
    writeFileSync(join(dist, 'index.html'), '<body></body>')

    shortenImports(dist)

    expect(readdirSync(join(dist, 'assets')).sort()).toEqual(['app-dxh2.js', 'app_bg-dxh1.wasm'])
    expect(read('app_bg-dxh1.wasm')).toEqual(moduleBytes())
  })

  it.each([
    ['a build with split modules runs no script holding the glue', '<body></body>'],
    ['the page runs two scripts holding it', `${PAGE}<script src="/assets/more-dxh3.js"></script>`],
  ])('fails when %s', (_, page) => {
    asset('module_0_ToolEntry-dxh4.wasm', '')
    asset('more-dxh3.js', SCRIPT)
    writeFileSync(join(dist, 'index.html'), page)

    expect(() => shortenImports(dist)).toThrow('scripts holding the glue, not one')
  })
})
