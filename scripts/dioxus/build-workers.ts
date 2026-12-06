// Names each worker folder with a hash of its files, and writes the names into
// crates/platform/src/workers/folders.rs, where WorkerPackage's asset!() literals
// are (ADR-0040 §2, #790).
//
// `dx` 0.7.10 puts no hash in a folder asset's name, and `/assets/*` is served
// immutable, so a worker folder whose name did not change with its files would
// serve a returning visitor a stale worker for good. The files inside keep
// their names, so the glue's relative URL for its wasm still resolves.
//
// Every worker is built into crates/platform/assets/workers/worker-<name>/ first
// (the regex worker by `pnpm run dioxus:assets`, which runs before this; a Rust
// worker's build is the first one's to add, ahead of the naming below). This
// renames each to worker-<name>-dxh<hash>, which is what dx then ships and what
// the byte check reads (gates.md → "Byte ceilings"), and replaces
// workers/folders.rs, which CI checks is what is committed.
// Usage: node scripts/dioxus/build-workers.ts [<workers-dir> <workers/folders.rs>]
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const CHECKOUT = join(import.meta.dirname, '../..')
const WORKERS_DIR = join(CHECKOUT, 'crates/platform/assets/workers')
const FOLDERS_FILE = join(CHECKOUT, 'crates/platform/src/workers/folders.rs')
/** Where the asset!() path starts: the root of the `platform` crate. */
const ASSET_ROOT = '/assets/workers'
/** Sixteen hex digits, the 64 bits `dx` keeps of a file's hash in its name. */
const HASH_LENGTH = 16
const identOf = (name: string): string => name.toUpperCase().replaceAll('-', '_')
/** The list the generated file holds beside each worker's static, which a static of that name would redefine. */
const RESERVED_IDENT = 'NAMES'
/** Longer names are laid out by rustfmt in ways `renderWorkerFolders` does not follow. */
const MAX_NAME_LENGTH = 40
const FOLDER = /^worker-([a-z][a-z0-9]*(?:-[a-z0-9]+)*?)(?:-dxh([0-9a-f]+))?$/

export type WorkerFolder = {
  /** The folder's name with its hash, `worker-<name>-dxh<hash>`. */
  folder: string
  /** The worker's name, in kebab-case. */
  name: string
}

/** Every file under `dir`, as paths with `/`, sorted, so the hash does not depend on the platform. */
const filesUnder = (dir: string, prefix = ''): Array<string> =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = `${prefix}${entry.name}`
    if (entry.isDirectory()) return filesUnder(join(dir, entry.name), `${path}/`)
    if (entry.isFile()) return [path]
    throw new Error(`${join(dir, entry.name)} is neither a file nor a folder: a worker folder holds files only`)
  })

/**
 * The hash of a worker folder: its files' paths and bytes, in path order. A
 * change to one byte, or a file added, removed or renamed, changes it. Neither
 * a file's mtime nor the folder's own name does.
 */
export const hashFolder = (dir: string): string => {
  const files = filesUnder(dir).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))
  if (files.length === 0) throw new Error(`${dir} holds no files`)
  const hash = createHash('sha256')
  for (const file of files) {
    const bytes = readFileSync(join(dir, file))
    // Length-prefixed, so the end of one file is never the start of the next.
    hash.update(`${file}\0${bytes.length}\0`)
    hash.update(bytes)
  }
  return hash.digest('hex').slice(0, HASH_LENGTH)
}

/**
 * Renames each worker folder of `dir` to `worker-<name>-dxh<hash>` and returns
 * them by name. A folder a build wrote under its plain name, `worker-<name>`,
 * is the fresh one and replaces any hashed folder of the same worker that an
 * earlier run left; a hashed folder alone is hashed again, since a name that
 * is not its files' hash would ship a stale worker.
 */
export const nameWorkerFolders = (dir: string): Array<WorkerFolder> => {
  const found = new Map<string, Array<{ hash?: string; path: string }>>()
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const match = FOLDER.exec(entry.name)
    if (!entry.isDirectory() || match === null) {
      throw new Error(`${join(dir, entry.name)} is not a worker folder: worker-<name> or worker-<name>-dxh<hash>`)
    }
    const [, name = '', hash] = match
    if (identOf(name) === RESERVED_IDENT) {
      throw new Error(
        `${join(dir, entry.name)}: ${RESERVED_IDENT} is the name of the list in workers/folders.rs, so no worker has the name ${name}`,
      )
    }
    if (name.length > MAX_NAME_LENGTH) {
      throw new Error(`${join(dir, entry.name)}: a worker's name is at most ${MAX_NAME_LENGTH} characters`)
    }
    found.set(name, [...(found.get(name) ?? []), { hash, path: entry.name }])
  }
  // Every folder is read and judged before any is renamed or removed, so a failure
  // on a later one leaves the earlier ones, and `workers/folders.rs`, as they were.
  const plan = [...found.keys()].sort().map((name) => {
    const copies = found.get(name) ?? []
    const fresh = copies.find((copy) => copy.hash === undefined)
    if (fresh === undefined && copies.length > 1) {
      throw new Error(`${dir} holds ${copies.length} builds of worker ${name} and none is the fresh worker-${name}`)
    }
    const source = fresh ?? copies[0]
    if (source === undefined) throw new Error(`no folder for worker ${name}`)
    const folder = `worker-${name}-dxh${hashFolder(join(dir, source.path))}`
    return { copies, folder, name, source }
  })
  for (const { copies, folder, source } of plan) {
    for (const copy of copies) {
      if (copy !== source) rmSync(join(dir, copy.path), { force: true, recursive: true })
    }
    if (source.path !== folder) {
      rmSync(join(dir, folder), { force: true, recursive: true })
      renameSync(join(dir, source.path), join(dir, folder))
    }
  }
  return plan.map(({ folder, name }) => ({ folder, name }))
}

/**
 * The text of workers/folders.rs: one `asset!()` static per worker, named by the
 * worker, formatted as rustfmt writes it (CI formats, then checks for a diff).
 */
export const renderWorkerFolders = (workers: Array<WorkerFolder>): string => {
  const header = [
    '//! Generated by `scripts/dioxus/build-workers.ts` (ADR-0040 §2, #790). Do not',
    '//! edit it: build the workers, then run `pnpm run dioxus:workers`. CI fails if',
    '//! the build writes anything else.',
    '//!',
    "//! `dx` 0.7.10 does not hash a folder asset's name, so the build names each",
    "//! worker's folder `worker-<name>-dxh<hash of its files>`, and `asset!()` takes",
    '//! that name as a string literal. `WorkerPackage` reads the statics it holds.',
    '//!',
    '//! The statics are for the wasm build, which is the one that reads them. `NAMES`',
    '//! is for the tests that check the names, and holds an item while no worker ships,',
    '//! since cargo-shear takes a file with none for an empty one.',
  ]
  const quoted = workers.map(({ folder }) => `"${folder}"`)
  const flat = quoted.join(', ')
  const head = `pub(crate) const NAMES: [&str; ${workers.length}] =`
  // rustfmt's rule for an array of strings: on one line while the elements fit `array_width`, 60
  // columns; a lone element may also fit while the whole line fits `max_width`, 100, or on the line
  // under the `=`; else one element a line.
  const vertical = `[\n${quoted.map((name) => `    ${name},\n`).join('')}]`
  const value =
    workers.length !== 1
      ? flat.length <= 60
        ? ` [${flat}]`
        : ` ${vertical}`
      : head.length + flat.length + 4 <= 100
        ? ` [${flat}]`
        : flat.length + 7 <= 100
          ? `\n    [${flat}]`
          : ` ${vertical}`
  const names = `/// Every worker's folder, in worker-name order.\n#[cfg(test)]\n${head}${value};`
  const statics = workers.map(
    ({ folder, name }) =>
      `/// The \`${name}\` worker's folder.\n#[cfg(target_arch = "wasm32")]\npub(crate) static ${identOf(name)}: Asset = asset!(\n    "${ASSET_ROOT}/${folder}",\n    AssetOptions::folder()\n);`,
  )
  const use = workers.length === 0 ? [] : ['#[cfg(target_arch = "wasm32")]\nuse dioxus::prelude::*;']
  return `${[header.join('\n'), ...use, names, ...statics].join('\n\n')}\n`
}

/** Names the folders of `workersDir`, which may not exist yet, and writes `file`. */
export const buildWorkers = (workersDir: string, file: string): Array<WorkerFolder> => {
  mkdirSync(workersDir, { recursive: true })
  const workers = nameWorkerFolders(workersDir)
  mkdirSync(dirname(file), { recursive: true })
  // Only when it changes: cargo rebuilds `platform`, and the app, when the file's
  // mtime moves, and this runs before every build.
  const text = renderWorkerFolders(workers)
  if (!existsSync(file) || readFileSync(file, 'utf8') !== text) writeFileSync(file, text)
  return workers
}

// `import.meta.main`, not a comparison of paths: a path through a symlink would not match, and the
// script would exit 0 having built nothing.
if (import.meta.main) {
  const [workersDir = WORKERS_DIR, file = FOLDERS_FILE] = process.argv.slice(2)
  for (const { folder } of buildWorkers(workersDir, file)) process.stdout.write(`${folder}\n`)
}
