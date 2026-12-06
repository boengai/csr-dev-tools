import { execFileSync, spawnSync } from 'node:child_process'
import {
  existsSync,
  statSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { buildWorkers, hashFolder, nameWorkerFolders, renderWorkerFolders } from './build-workers.ts'

let root = ''
let workers = ''
let file = ''

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), 'build-workers-'))
  workers = join(root, 'assets/workers')
  file = join(root, 'src/workers/folders.rs')
  mkdirSync(workers, { recursive: true })
})
afterEach(() => rmSync(root, { force: true, recursive: true }))

/** Writes a worker's files the way a build leaves them, under its plain name. */
const build = (name: string, files: Record<string, string | Uint8Array> = {}, folder = `worker-${name}`) => {
  const contents = { 'entry.js': 'onmessage = () => {}', ...files }
  for (const [path, bytes] of Object.entries(contents)) {
    const target = join(workers, folder, path)
    mkdirSync(join(target, '..'), { recursive: true })
    writeFileSync(target, bytes)
  }
  return join(workers, folder)
}
const folders = () => readdirSync(workers).sort()
const hashOf = (folder: string) => /-dxh([0-9a-f]+)$/.exec(folder)?.[1]

describe('the hash of a worker folder', () => {
  it('is 16 hex digits of what the folder holds', () => {
    expect(hashFolder(build('regex'))).toMatch(/^[0-9a-f]{16}$/)
  })

  it('is the same for the same files, wherever they are and whenever they were written', () => {
    const files = { 'bcrypt.js': 'glue', 'bcrypt_bg.wasm': new Uint8Array([0, 97, 115, 109]) }
    const one = hashFolder(build('bcrypt', files))
    const other = build('bcrypt', files, 'elsewhere')
    utimesSync(join(other, 'entry.js'), new Date(0), new Date(0))
    expect(hashFolder(other)).toBe(one)
  })

  it('changes with one byte of any file', () => {
    const before = hashFolder(build('bcrypt', { 'bcrypt.js': 'glue', 'bcrypt_bg.wasm': new Uint8Array([0, 1, 2]) }))
    const entry = hashFolder(build('bcrypt', { 'bcrypt.js': 'glue', 'bcrypt_bg.wasm': new Uint8Array([0, 1, 2]) }, 'a'))
    expect(entry).toBe(before)
    writeFileSync(join(workers, 'a/entry.js'), 'onmessage = () => { }')
    expect(hashFolder(join(workers, 'a'))).not.toBe(before)
    // The wasm alone is what a Rust fix ships (ADR-0040 §2).
    const wasm = build('bcrypt', { 'bcrypt.js': 'glue', 'bcrypt_bg.wasm': new Uint8Array([0, 1, 3]) }, 'b')
    expect(hashFolder(wasm)).not.toBe(before)
  })

  it('changes with a file added, removed, renamed or moved into a folder', () => {
    const base = hashFolder(build('x', { 'a.js': 'same' }))
    expect(hashFolder(build('x', { 'a.js': 'same', 'b.js': '' }, 'added'))).not.toBe(base)
    expect(hashFolder(build('x', { 'a.js': 'same' }, 'plain'))).toBe(base)
    rmSync(join(workers, 'plain/a.js'))
    expect(hashFolder(join(workers, 'plain'))).not.toBe(base)
    expect(hashFolder(build('x', { 'c.js': 'same' }, 'renamed'))).not.toBe(base)
    expect(hashFolder(build('x', { 'sub/a.js': 'same' }, 'nested'))).not.toBe(base)
  })

  it('does not run one file into the next', () => {
    const joined = hashFolder(build('x', { 'a.js': 'ab' }, 'one'))
    const split = hashFolder(build('x', { 'a.js': 'a', b: 'b' }, 'two'))
    expect(split).not.toBe(joined)
  })

  it('refuses an empty folder and a symlink', () => {
    mkdirSync(join(workers, 'empty'))
    expect(() => hashFolder(join(workers, 'empty'))).toThrow('holds no files')
    const folder = build('x', {}, 'linked')
    symlinkSync(join(folder, 'entry.js'), join(folder, 'link.js'))
    expect(() => hashFolder(folder)).toThrow('neither a file nor a folder')
  })
})

describe('naming the worker folders', () => {
  it('renames worker-<name> to worker-<name>-dxh<hash> and keeps its files', () => {
    const files = { 'bcrypt.js': 'glue', 'bcrypt_bg.wasm': new Uint8Array([0, 97, 115, 109]) }
    const folder = build('bcrypt', files)
    const hash = hashFolder(folder)
    expect(nameWorkerFolders(workers)).toEqual([{ folder: `worker-bcrypt-dxh${hash}`, name: 'bcrypt' }])
    expect(folders()).toEqual([`worker-bcrypt-dxh${hash}`])
    expect(readdirSync(join(workers, `worker-bcrypt-dxh${hash}`)).sort()).toEqual([
      'bcrypt.js',
      'bcrypt_bg.wasm',
      'entry.js',
    ])
  })

  it('names every worker, in name order, hyphenated names included', () => {
    build('typst')
    build('bg-removal', { 'a.js': 'x' })
    build('bcrypt')
    expect(nameWorkerFolders(workers).map(({ name }) => name)).toEqual(['bcrypt', 'bg-removal', 'typst'])
  })

  it('is idempotent: a run over named folders changes nothing', () => {
    build('regex')
    const first = nameWorkerFolders(workers)
    expect(nameWorkerFolders(workers)).toEqual(first)
    expect(folders()).toEqual(first.map(({ folder }) => folder))
  })

  it('names a rebuilt worker anew and drops the folder of the last build', () => {
    build('regex')
    const [before] = nameWorkerFolders(workers)
    build('regex', { 'entry.js': 'onmessage = () => { throw 1 }' })
    const [after] = nameWorkerFolders(workers)
    expect(after?.folder).not.toBe(before?.folder)
    // One folder of the worker is left, so the byte check sees no second build.
    expect(folders()).toEqual([after?.folder])
  })

  it('names a rebuild of the same bytes as the build before it', () => {
    build('regex')
    const [before] = nameWorkerFolders(workers)
    build('regex')
    expect(nameWorkerFolders(workers)).toEqual([before])
    expect(folders()).toEqual([before?.folder])
  })

  it("does not trust a hashed folder whose name is not its files' hash", () => {
    build('regex', {}, 'worker-regex-dxh0123456789abcdef')
    const [named] = nameWorkerFolders(workers)
    expect(hashOf(named?.folder ?? '')).toBe(hashFolder(join(workers, named?.folder ?? '')))
    expect(hashOf(named?.folder ?? '')).not.toBe('0123456789abcdef')
  })

  it('refuses two builds of a worker and neither fresh, and anything that is not a worker folder', () => {
    build('regex', {}, 'worker-regex-dxh0123456789abcdef')
    build('regex', { 'a.js': 'x' }, 'worker-regex-dxhfedcba9876543210')
    expect(() => nameWorkerFolders(workers)).toThrow('2 builds of worker regex')
    rmSync(workers, { force: true, recursive: true })
    mkdirSync(workers)
    writeFileSync(join(workers, 'stray.js'), '')
    expect(() => nameWorkerFolders(workers)).toThrow('is not a worker folder')
    rmSync(join(workers, 'stray.js'))
    mkdirSync(join(workers, 'Worker-Upper'))
    expect(() => nameWorkerFolders(workers)).toThrow('is not a worker folder')
  })
})

describe('a run that fails', () => {
  it('leaves every folder and the file as they were, whichever worker fails', () => {
    build('bcrypt', { 'entry.js': 'new' })
    build('bcrypt', {}, 'worker-bcrypt-dxh0123456789abcdef')
    mkdirSync(join(workers, 'worker-typst'))
    mkdirSync(join(file, '..'), { recursive: true })
    writeFileSync(file, 'committed')
    expect(() => buildWorkers(workers, file)).toThrow('holds no files')
    expect(folders()).toEqual(['worker-bcrypt', 'worker-bcrypt-dxh0123456789abcdef', 'worker-typst'])
    expect(readFileSync(file, 'utf8')).toBe('committed')
  })
})

describe('the file, when nothing changed', () => {
  it('is not written again, so cargo does not rebuild what reads it', () => {
    build('regex')
    buildWorkers(workers, file)
    const old = new Date(1_000_000)
    utimesSync(file, old, old)
    buildWorkers(workers, file)
    expect(statSync(file).mtimeMs).toBe(old.getTime())
    writeFileSync(join(workers, readdirSync(workers)[0] ?? '', 'entry.js'), 'changed')
    buildWorkers(workers, file)
    expect(statSync(file).mtimeMs).not.toBe(old.getTime())
  })
})

describe('workers/folders.rs', () => {
  it('holds one asset!() static per worker, with the hashed folder as its literal', () => {
    build('regex')
    build('bg-removal')
    const named = buildWorkers(workers, file)
    const text = readFileSync(file, 'utf8')
    for (const { folder, name } of named) {
      const ident = name.toUpperCase().replaceAll('-', '_')
      expect(text).toContain(
        `pub(crate) static ${ident}: Asset = asset!(\n    "/assets/workers/${folder}",\n    AssetOptions::folder()\n);`,
      )
    }
    expect(text.indexOf('BG_REMOVAL')).toBeLessThan(text.indexOf('REGEX'))
  })

  it('has no import, and so no unused one, while there is no worker', () => {
    expect(renderWorkerFolders([])).not.toContain('use dioxus')
    expect(renderWorkerFolders([])).not.toContain('pub(crate) static')
    // It still holds an item, or cargo-shear takes the file for an empty one.
    expect(renderWorkerFolders([])).toContain('pub(crate) const NAMES: [&str; 0] = [];')
    expect(buildWorkers(workers, file)).toEqual([])
    expect(readFileSync(file, 'utf8')).toBe(renderWorkerFolders([]))
  })

  it('is rustfmt-canonical for any worker name the script takes', () => {
    // The lengths where the layout of NAMES changes, with one, two and three workers: the
    // generated file is checked by CI after `cargo fmt`, so a layout it does not follow would fail.
    // rustfmt is the repository's toolchain, which `ci` has and a bare checkout may not.
    const rustfmt = spawnSync('rustfmt', ['--version'])
    if (rustfmt.status !== 0) return
    for (const count of [1, 2, 3]) {
      for (const length of [1, 10, 29, 30, 31, 32, 33, 34, 40]) {
        const named = Array.from({ length: count }, (_, i) => `${'abc'[i]}${'x'.repeat(length - 1)}`)
        const text = renderWorkerFolders(named.map((name) => ({ folder: `worker-${name}-dxh0123456789abcdef`, name })))
        const written = join(root, 'check.rs')
        writeFileSync(written, text)
        // A file, not stdin: `--check` over stdin reports no diff in its status.
        const checked = spawnSync(
          'rustfmt',
          ['--edition', '2024', '--check', '--config', 'style_edition=2024', written],
          {
            encoding: 'utf8',
          },
        )
        expect(checked.status, `${count} workers named of ${length}: ${checked.stdout}`).toBe(0)
      }
    }
  })

  it('refuses a worker named for the list beside the statics', () => {
    build('names')
    expect(() => nameWorkerFolders(workers)).toThrow('so no worker has the name names')
  })

  it('refuses a name rustfmt would lay out differently', () => {
    build('x'.repeat(41))
    expect(() => nameWorkerFolders(workers)).toThrow('at most 40 characters')
  })

  it('lists every folder in NAMES, one line while rustfmt keeps it on one, and a line each after', () => {
    const one = renderWorkerFolders([{ folder: 'worker-a-dxh0123456789abcdef', name: 'a' }])
    expect(one).toContain('[&str; 1] = ["worker-a-dxh0123456789abcdef"];')
    const two = renderWorkerFolders([
      { folder: 'worker-a-dxh0123456789abcdef', name: 'a' },
      { folder: 'worker-b-dxh0123456789abcdef', name: 'b' },
    ])
    expect(two).toContain('[&str; 2] = [\n    "worker-a-dxh0123456789abcdef",\n    "worker-b-dxh0123456789abcdef",\n];')
  })

  it('creates the workers folder and the file when neither exists', () => {
    const fresh = join(root, 'nothing/yet')
    expect(buildWorkers(fresh, join(root, 'deeper/workers/folders.rs'))).toEqual([])
    expect(existsSync(join(root, 'deeper/workers/folders.rs'))).toBe(true)
  })
})

/**
 * The drift check (`dioxus.yml`): a committed workers/folders.rs is what the build
 * writes now, or CI fails. This is that comparison, run on a worker whose file
 * changes after the file was committed.
 */
describe('drift', () => {
  it('shows in workers/folders.rs when any file of a worker changes, so a stale copy differs', () => {
    build('regex', { 'entry.js': 'one' })
    buildWorkers(workers, file)
    const committed = readFileSync(file, 'utf8')

    // Nothing changed: the build writes what is committed.
    buildWorkers(workers, file)
    expect(readFileSync(file, 'utf8')).toBe(committed)

    // One byte of `entry.js` changed and the file was not regenerated and committed.
    const folder = readdirSync(workers)[0] ?? ''
    writeFileSync(join(workers, folder, 'entry.js'), 'two')
    buildWorkers(workers, file)
    expect(readFileSync(file, 'utf8')).not.toBe(committed)
    expect(readFileSync(file, 'utf8')).not.toContain(folder)
  })

  it('writes the same bytes on every run', () => {
    build('regex')
    buildWorkers(workers, file)
    const once = readFileSync(file)
    buildWorkers(workers, file)
    expect(readFileSync(file).equals(once)).toBe(true)
  })
})

describe('the script', () => {
  it('builds when it is run through a symlink, and not nothing', () => {
    build('regex')
    const link = join(root, 'linked-build-workers.ts')
    symlinkSync(join(import.meta.dirname, 'build-workers.ts'), link)
    const out = execFileSync(process.execPath, [link, workers, file], { encoding: 'utf8' })
    expect(out).toMatch(/^worker-regex-dxh[0-9a-f]{16}\n$/)
    expect(existsSync(file)).toBe(true)
  })

  it('names the folders it is given, and prints each', () => {
    build('regex')
    const out = execFileSync(process.execPath, [join(import.meta.dirname, 'build-workers.ts'), workers, file], {
      encoding: 'utf8',
    })
    expect(out.trim()).toBe(folders().join('\n'))
    expect(out).toMatch(/^worker-regex-dxh[0-9a-f]{16}\n$/)
    expect(readFileSync(file, 'utf8')).toContain(out.trim())
  })
})
