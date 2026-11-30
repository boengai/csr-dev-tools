import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { DX_MAKE_LOAD as MAKE_LOAD } from './dx-make-load.fixture.ts'
import { patchSplitLoader, reportFailedLoads } from './split-loader.ts'

type Call = { data: unknown; index: number; loaded: boolean }

/** Runs `source`'s `J` for one module whose download fails, and returns the callback's calls. */
const loadFailing = async (source: string): Promise<Array<Call>> => {
  const calls: Array<Call> = []
  const exports = {
    __indirect_function_table: {
      get: (index: number) => (data: unknown, loaded: boolean) => calls.push({ data, index, loaded }),
    },
  }
  const quiet = { error: () => {} }
  const fetch = () => Promise.reject(new TypeError('Failed to fetch'))
  const makeLoad = new Function('fetch', 'console', `${source};return J`)(fetch, quiet)
  await makeLoad('/assets/module_0_UrlParserEntry.wasm', [], {}, () => exports)(7, 'data')
  return calls
}

describe('reportFailedLoads', () => {
  it("makes a failed download call the loader's callback with false", async () => {
    expect(await loadFailing(MAKE_LOAD)).toEqual([])
    expect(await loadFailing(reportFailedLoads(MAKE_LOAD))).toEqual([{ data: 'data', index: 7, loaded: false }])
  })

  it('does not call back again for a module that loaded, whose callback then threw', async () => {
    const calls: Array<boolean> = []
    const exports = {
      __indirect_function_table: {
        get: () => (_: unknown, loaded: boolean) => {
          calls.push(loaded)
          throw new Error('the callback trapped')
        },
      },
    }
    const instantiateStreaming = async () => ({ instance: { exports: {} } })
    const source = reportFailedLoads(MAKE_LOAD)
    const makeLoad = new Function('fetch', 'console', 'WebAssembly', `${source};return J`)(
      async () => ({}),
      { error: () => {} },
      { instantiateStreaming },
    )
    await makeLoad('/m.wasm', [], {}, () => exports)(7, 'data')
    expect(calls).toEqual([true])
  })

  it('changes nothing but the catch', () => {
    const patched = reportFailedLoads(MAKE_LOAD)
    const tail = '}catch(m){console.error("Failed to load wasm-split module",m,i,t,e);return}}}'
    expect(patched.startsWith(MAKE_LOAD.slice(0, -tail.length))).toBe(true)
    expect(patched.endsWith('return}}}')).toBe(true)
  })

  it('patches every loader in the script, whatever the minifier named things', () => {
    const renamed = MAKE_LOAD.replaceAll('(u,o)', '(a$,b_)')
      .replace('let r=!1', 'let q=!1')
      .replace(',!r)try', ',!q)try')
      .replace('r=!0;', 'q=!0;')
      .replaceAll('get(u)(o,', 'get(a$)(b_,')
      .replace('u!==void 0', 'a$!==void 0')
    const patched = reportFailedLoads(`${MAKE_LOAD};${renamed}`)
    expect(patched.match(/,!1\)\}catch\{\}return\}/g)).toHaveLength(2)
    expect(patched).toContain('try{!q&&a$!==void 0')
  })

  it("calls back even when the catch's error is named as the loader's own names", async () => {
    // A minifier may reuse any outer name the catch does not read: the module's initSync (n),
    // the loaded flag (r), the callback index (u) or its data (o).
    for (const name of ['n', 'r', 'u', 'o']) {
      const shadowing = MAKE_LOAD.replace(
        'catch(m){console.error("Failed to load wasm-split module",m,',
        `catch(${name}){console.error("Failed to load wasm-split module",${name},`,
      )
      expect(await loadFailing(reportFailedLoads(shadowing)), name).toEqual([{ data: 'data', index: 7, loaded: false }])
    }
  })

  it('refuses a loader it does not know, rather than ship it unpatched', () => {
    const changed = MAKE_LOAD.replace('await fetch(i)', 'await fetch(i,{cache:"no-store"})')
    expect(() => reportFailedLoads(changed)).toThrow("dx's split loader is not the one this patch knows")
  })

  it('leaves a script it has patched already as it is', () => {
    const once = reportFailedLoads(MAKE_LOAD)
    expect(reportFailedLoads(once)).toBe(once)
  })

  it('leaves a script with no split loader as it is', () => {
    expect(reportFailedLoads('console.log(1)')).toBe('console.log(1)')
  })
})

describe('patchSplitLoader', () => {
  let dist: string
  const script = (): string => readFileSync(join(dist, 'assets', 'app-dxh1.js'), 'utf8')

  beforeEach(() => {
    dist = mkdtempSync(join(tmpdir(), 'split-loader-'))
    mkdirSync(join(dist, 'assets'))
  })

  afterEach(() => rmSync(dist, { force: true, recursive: true }))

  it('patches the script that holds the loader, in place', () => {
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), `x;${MAKE_LOAD};y`)
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    patchSplitLoader(dist)
    expect(script()).toBe(`x;${reportFailedLoads(MAKE_LOAD)};y`)
  })

  it("fails a build that emits a Tool's module but holds no loader", () => {
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), 'x')
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    expect(() => patchSplitLoader(dist)).toThrow('1 split modules and 0 split loaders')
  })

  it('fails a build with two scripts that hold a loader', () => {
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'other-dxh3.js'), MAKE_LOAD)
    expect(() => patchSplitLoader(dist)).toThrow('0 split modules and 2 split loaders')
  })
})
