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

import {
  buildWorkers,
  hashFolder,
  lockedWasmBindgen,
  machinePathsIn,
  nameWorkerFolders,
  pinnedBinaryen,
  renderWorkerEntry,
  renderWorkerFolders,
  reproducibleRustFlags,
  rustWorkerNames,
  workerSettings,
} from './build-workers.ts'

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

describe('the Rust workers of crates/workers', () => {
  let crates = ''
  beforeEach(() => {
    crates = join(root, 'crates-workers')
    mkdirSync(crates)
  })

  it('are the folders there, in name order, and not the README beside them', () => {
    for (const name of ['typst', 'bcrypt', 'bg-removal']) mkdirSync(join(crates, name))
    writeFileSync(join(crates, 'README.md'), 'a file')
    expect(rustWorkerNames(crates)).toEqual(['bcrypt', 'bg-removal', 'typst'])
  })

  it('are none where there is no folder', () => {
    expect(rustWorkerNames(join(crates, 'absent'))).toEqual([])
  })

  it('must have a name the folder name takes', () => {
    for (const name of ['Bcrypt', 'bcrypt_x', '1x', 'a'.repeat(41)]) {
      mkdirSync(join(crates, name))
      expect(() => rustWorkerNames(crates), name).toThrow(/kebab-case/)
      rmSync(join(crates, name), { recursive: true })
    }
  })
})

describe('the wasm-bindgen CLI the lockfile names', () => {
  const lock = (...versions: Array<string>) =>
    versions.map((version) => `[[package]]\nname = "wasm-bindgen"\nversion = "${version}"\n`).join('\n')

  it('is the version of the one wasm-bindgen package', () => {
    const others =
      '[[package]]\nname = "wasm-bindgen-shared"\nversion = "0.2.1"\n\n[[package]]\nname = "wasm-bindgen-x"\nversion = "9.9.9"\n'
    expect(lockedWasmBindgen(`${others}\n${lock('0.2.117')}`)).toBe('0.2.117')
  })

  it('is read from a lockfile with CRLF line endings, as a Windows checkout has', () => {
    expect(lockedWasmBindgen(lock('0.2.117').replaceAll('\n', '\r\n'))).toBe('0.2.117')
  })

  it('is refused when the lockfile holds none, or two', () => {
    expect(() => lockedWasmBindgen('')).toThrow(/0 wasm-bindgen packages/)
    expect(() => lockedWasmBindgen(lock('0.2.117', '0.2.118'))).toThrow(/2 wasm-bindgen packages/)
  })

  it('is the one in this checkout', () => {
    expect(lockedWasmBindgen(readFileSync(join(import.meta.dirname, '../../Cargo.lock'), 'utf8'))).toMatch(
      /^0\.2\.\d+$/,
    )
  })
})

describe('the binaryen release', () => {
  it('is the one install-binaryen.sh installs in CI', () => {
    const script = readFileSync(join(import.meta.dirname, '../../crates/gates/scripts/install-binaryen.sh'), 'utf8')
    expect(pinnedBinaryen(script)).toMatch(/^version_\d+$/)
    expect(pinnedBinaryen('x\nVERSION=version_129\nSHA256=abc\n')).toBe('version_129')
  })

  it('is refused when the script names none', () => {
    expect(() => pinnedBinaryen('SHA256=abc')).toThrow(/no VERSION/)
  })
})

describe('the entry of a Rust worker', () => {
  it('imports the glue wasm-bindgen wrote under the worker name', () => {
    const entry = renderWorkerEntry("import init, { handle } from './__WORKER__.js'\n", 'bg-removal')
    expect(entry).toBe("import init, { handle } from './bg-removal.js'\n")
  })

  it('is made from the template in the repository, with nothing left to fill', () => {
    const template = readFileSync(join(import.meta.dirname, 'worker-entry.template.js'), 'utf8')
    const entry = renderWorkerEntry(template, 'bcrypt')
    expect(entry).toContain("from './bcrypt.js'")
    expect(entry).not.toContain('__WORKER__')
  })

  it('is refused from a template with no place for the name', () => {
    expect(() => renderWorkerEntry('onmessage = () => {}', 'bcrypt')).toThrow(/no __WORKER__/)
  })
})

describe('the rustc flags of a worker build', () => {
  const paths = { cargoHome: '/home/a/.cargo', checkout: '/work/csr', rustupHome: '/home/a/.rustup' }
  const flags = (value: string) => value.split('\x1f')

  it('remap the checkout, the rustup home and the cargo home to fixed paths', () => {
    expect(flags(reproducibleRustFlags(paths))).toEqual([
      '--remap-path-prefix=/work/csr=/checkout',
      '--remap-path-prefix=/home/a/.rustup=/rustup-home',
      '--remap-path-prefix=/home/a/.cargo=/cargo-home',
    ])
  })

  it('are the same for two machines whose roots differ, but for the roots', () => {
    const other = { cargoHome: '/runner/.cargo', checkout: '/runner/work', rustupHome: '/runner/.rustup' }
    const strip = (value: string, roots: typeof paths) =>
      Object.values(roots).reduce((text, root) => text.replaceAll(root, '<root>'), value)
    expect(strip(reproducibleRustFlags(other), other)).toBe(strip(reproducibleRustFlags(paths), paths))
  })

  it('remap a root that is a symlink by its own name and by where it leads', () => {
    mkdirSync(join(root, 'real'))
    symlinkSync(join(root, 'real'), join(root, 'link'))
    const remapped = flags(reproducibleRustFlags({ ...paths, checkout: join(root, 'link') }))
    expect(remapped).toContain(`--remap-path-prefix=${join(root, 'link')}=/checkout`)
    expect(remapped).toContain(`--remap-path-prefix=${join(root, 'real')}=/checkout`)
  })
})

describe('[package.metadata.worker]', () => {
  const settings = (table: unknown) => workerSettings(table, 'worker-probe')

  it('is the defaults when the crate has none', () => {
    for (const none of [undefined, null, {}]) {
      expect(settings(none)).toEqual({ cargo: [], rustc: [], wasmOpt: [] })
    }
  })

  it('turns a target feature into the rustc flag and the wasm-opt flag that matches it', () => {
    expect(settings({ 'target-features': ['simd128'] })).toEqual({
      cargo: [],
      rustc: ['-Ctarget-feature=+simd128'],
      wasmOpt: ['--enable-simd'],
    })
  })

  it("overrides the profile for this build alone, through cargo's --config", () => {
    expect(settings({ 'codegen-units': 1, 'opt-level': 3 }).cargo).toEqual([
      '--config',
      'profile.wasm-release.codegen-units=1',
      '--config',
      'profile.wasm-release.opt-level=3',
    ])
    expect(settings({ 'opt-level': 's' }).cargo).toEqual(['--config', 'profile.wasm-release.opt-level="s"'])
  })

  it('refuses what it does not know, and does not skip it', () => {
    for (const table of [
      { 'target-feature': ['simd128'] },
      { 'target-features': 'simd128' },
      { 'target-features': ['atomics'] },
      { 'target-features': ['toString'] },
      { 'target-features': [1] },
      { 'opt-level': 4 },
      { 'opt-level': '3' },
      { 'codegen-units': 0 },
      { 'codegen-units': 1.5 },
      { 'codegen-units': '1' },
      ['simd128'],
      'simd128',
    ]) {
      expect(() => settings(table), JSON.stringify(table)).toThrow('worker-probe: [package.metadata.worker]')
    }
  })
})

describe('the paths of a machine in a wasm', () => {
  const wasm = new TextEncoder().encode('\0asm /home/a/.cargo/registry/src/x/y.rs \0/checkout/z.rs')

  it('are the roots the bytes hold', () => {
    expect(machinePathsIn(wasm, ['/home/a/.cargo', '/work/csr', '/home/a/.cargo'])).toEqual(['/home/a/.cargo'])
  })

  it('are none in a wasm with the fixed paths only', () => {
    expect(machinePathsIn(wasm, ['/work/csr', '/home/b'])).toEqual([])
  })

  it('never take "/" or an empty root, which every path holds', () => {
    expect(machinePathsIn(wasm, ['/', ''])).toEqual([])
  })
})
