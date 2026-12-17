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

  it("finds the callback through the main module's global initSync, as a release build calls the loader", async () => {
    // dx passes no initIt in a release build: the patch must read the global itself.
    const calls: Array<Call> = []
    const exports = {
      __indirect_function_table: {
        get: (index: number) => (data: unknown, loaded: boolean) => calls.push({ data, index, loaded }),
      },
    }
    const global = globalThis as { __wasm_split_main_initSync?: () => typeof exports }
    global.__wasm_split_main_initSync = () => exports
    try {
      const makeLoad = new Function('fetch', 'console', `${reportFailedLoads(MAKE_LOAD)};return J`)(
        () => Promise.reject(new TypeError('Failed to fetch')),
        { error: () => {} },
      )
      await makeLoad('/assets/module_0_UrlParserEntry.wasm', [], {})(7, 'data')
    } finally {
      delete global.__wasm_split_main_initSync
    }
    expect(calls).toEqual([{ data: 'data', index: 7, loaded: false }])
  })

  it('calls back with false for a module the server answers with an error, which fails to instantiate', async () => {
    // A 404 resolves fetch: the failure comes from instantiateStreaming, which refuses the response.
    // The body is a valid empty module served as wasm, so only the status can fail it.
    const calls: Array<Call> = []
    const exports = {
      __indirect_function_table: {
        get: (index: number) => (data: unknown, loaded: boolean) => calls.push({ data, index, loaded }),
      },
    }
    const emptyModule = new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00])
    const notFound = new Response(emptyModule, { headers: { 'content-type': 'application/wasm' }, status: 404 })
    const makeLoad = new Function('fetch', 'console', `${reportFailedLoads(MAKE_LOAD)};return J`)(
      async () => notFound,
      { error: () => {} },
    )
    await makeLoad('/assets/module_0_UrlParserEntry.wasm', [], {}, () => exports)(7, 'data')
    expect(calls).toEqual([{ data: 'data', index: 7, loaded: false }])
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
  const script = (name = 'app-dxh1.js'): string => readFileSync(join(dist, 'assets', name), 'utf8')
  /** dx's page, loading `scripts` as dx loads its app script. */
  const loads = (...scripts: Array<string>): void =>
    writeFileSync(
      join(dist, 'index.html'),
      scripts.map((name) => `<script type="module" async src="/./assets/${name}"></script>`).join(''),
    )

  beforeEach(() => {
    dist = mkdtempSync(join(tmpdir(), 'split-loader-'))
    mkdirSync(join(dist, 'assets'))
  })

  afterEach(() => rmSync(dist, { force: true, recursive: true }))

  it('patches the script that holds the loader, in place', () => {
    loads('app-dxh1.js')
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), `x;${MAKE_LOAD};y`)
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    patchSplitLoader(dist)
    expect(script()).toBe(`x;${reportFailedLoads(MAKE_LOAD)};y`)
  })

  it("fails a build that emits a Tool's module but holds no loader", () => {
    loads('app-dxh1.js')
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), 'x')
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    expect(() => patchSplitLoader(dist)).toThrow('1 split modules and 0 split loaders')
  })

  it('fails a build with two scripts that hold a loader', () => {
    loads('app-dxh1.js', 'other-dxh3.js')
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'other-dxh3.js'), MAKE_LOAD)
    expect(() => patchSplitLoader(dist)).toThrow('0 split modules and 2 split loaders')
  })

  it('patches the script the page loads and leaves a stale bundle alone', () => {
    // An older build's bundle, which dx left behind and the page no longer loads.
    writeFileSync(join(dist, 'assets', 'app-dxh0.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    loads('app-dxh1.js')
    patchSplitLoader(dist)
    expect(script()).toBe(reportFailedLoads(MAKE_LOAD))
    expect(script('app-dxh0.js')).toBe(MAKE_LOAD)
  })

  it('leaves a bundle the page only preloads alone', () => {
    writeFileSync(join(dist, 'assets', 'app-dxh0.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    writeFileSync(
      join(dist, 'index.html'),
      '<link rel="modulepreload" href="/./assets/app-dxh0.js"><script type="module" async src="/./assets/app-dxh1.js"></script>',
    )
    patchSplitLoader(dist)
    expect(script()).toBe(reportFailedLoads(MAKE_LOAD))
    expect(script('app-dxh0.js')).toBe(MAKE_LOAD)
  })

  it('finds the loader by a relative src, with or without a query', () => {
    for (const src of ['assets/app-dxh1.js', './assets/app-dxh1.js?v=1']) {
      writeFileSync(join(dist, 'assets', 'app-dxh1.js'), MAKE_LOAD)
      writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
      writeFileSync(join(dist, 'index.html'), `<base href="/"><script type="module" src="${src}"></script>`)
      patchSplitLoader(dist)
      expect(script(), src).toBe(reportFailedLoads(MAKE_LOAD))
    }
  })

  it('fails a build whose loaded script has no loader, though a stale bundle has one', () => {
    writeFileSync(join(dist, 'assets', 'app-dxh0.js'), MAKE_LOAD)
    writeFileSync(join(dist, 'assets', 'app-dxh1.js'), 'x')
    writeFileSync(join(dist, 'assets', 'module_0_UrlParserEntry-dxh2.wasm'), '')
    loads('app-dxh1.js')
    expect(() => patchSplitLoader(dist)).toThrow('1 split modules and 0 split loaders')
  })
})
