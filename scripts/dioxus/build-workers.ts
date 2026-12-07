// Names each worker folder with a hash of its files, and writes the names into
// crates/platform/src/workers/folders.rs, where WorkerPackage's asset!() literals
// are (ADR-0040 §2, #790).
//
// `dx` 0.7.10 puts no hash in a folder asset's name, and `/assets/*` is served
// immutable, so a worker folder whose name did not change with its files would
// serve a returning visitor a stale worker for good. The files inside keep
// their names, so the glue's relative URL for its wasm still resolves.
//
// Every worker is built into crates/platform/assets/workers/worker-<name>/ first:
// the regex worker by `pnpm run dioxus:assets`, which runs before this, and each
// Rust worker, crates/workers/<name>, by this script (ADR-0040 §1): cargo,
// wasm-bindgen, wasm-opt, and the entry module from worker-entry.template.js. A
// crate's `[package.metadata.worker]` holds the settings of its build alone.
// Then this renames each folder to worker-<name>-dxh<hash>, which is what dx
// ships and what the byte check reads (gates.md → "Byte ceilings"), and replaces
// workers/folders.rs, which CI checks is what is committed.
//
// That check holds only if the wasm comes out the same on every machine, since its
// bytes are in the hash. The build sets its own rustc flags, remapping the paths
// of the checkout and of the cargo and rustup homes, which rustc writes into a
// wasm (panic locations of the code of crates.io); it pins the wasm-bindgen CLI
// to Cargo.lock and wasm-opt to the binaryen CI installs; and it reads the
// wasm it made for any path of this machine, and fails with it named.
// Usage: node scripts/dioxus/build-workers.ts [<workers-dir> <workers/folders.rs>]
// With no arguments it builds the Rust workers first; with them, it only names
// the folders of <workers-dir>.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { dirname, join } from 'node:path'

const CHECKOUT = join(import.meta.dirname, '../..')
/** The Rust workers: one folder each, `crates/workers/<name>`, package `worker-<name>`. */
const RUST_WORKERS_DIR = join(CHECKOUT, 'crates/workers')
const ENTRY_TEMPLATE = join(import.meta.dirname, 'worker-entry.template.js')
const INSTALL_BINARYEN = join(CHECKOUT, 'crates/gates/scripts/install-binaryen.sh')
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

/** What the entry template calls the glue module: the name `wasm-bindgen` gives `<name>.js`. */
const ENTRY_PLACEHOLDER = '__WORKER__'
const WORKER_NAME = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/
/** rustc's separator between flags in `CARGO_ENCODED_RUSTFLAGS`. */
const FLAG_SEPARATOR = '\x1f'

/** The crates of `dir`, a folder each, by name. `crates/workers` also holds a README. */
export const rustWorkerNames = (dir: string): Array<string> =>
  existsSync(dir)
    ? readdirSync(dir, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((entry) => {
          if (!WORKER_NAME.test(entry.name) || entry.name.length > MAX_NAME_LENGTH) {
            throw new Error(
              `${join(dir, entry.name)}: a worker's name is kebab-case, at most ${MAX_NAME_LENGTH} characters`,
            )
          }
          return entry.name
        })
        .sort()
    : []

/** The `wasm-bindgen` crate's version in a Cargo.lock: the version the CLI has to be (ADR-0040 §1). */
export const lockedWasmBindgen = (lock: string): string => {
  const versions = [...lock.matchAll(/^name = "wasm-bindgen"\r?\nversion = "([^"]+)"\r?$/gm)].map((match) => match[1])
  const [version, ...others] = versions
  if (version === undefined || others.length > 0) {
    throw new Error(`Cargo.lock holds ${versions.length} wasm-bindgen packages, and the worker build needs one`)
  }
  return version
}

/** The binaryen release CI installs, from the script that installs it, so the two cannot differ. */
export const pinnedBinaryen = (installScript: string): string => {
  const version = /^VERSION=(\S+)$/m.exec(installScript)?.[1]
  if (version === undefined) throw new Error('install-binaryen.sh names no VERSION')
  return version
}

/** The entry module of the worker whose glue is `<name>.js`. */
export const renderWorkerEntry = (template: string, name: string): string => {
  if (!template.includes(ENTRY_PLACEHOLDER)) throw new Error(`the entry template has no ${ENTRY_PLACEHOLDER}`)
  return template.replaceAll(ENTRY_PLACEHOLDER, name)
}

/** The places rustc writes into a wasm: where the build runs and what it reads. */
export type BuildPaths = { cargoHome: string; checkout: string; rustupHome: string }

const withRealPath = (path: string): Array<string> => {
  const real = existsSync(path) ? realpathSync(path) : path
  return real === path ? [path] : [path, real]
}

/**
 * The rustc flags of a worker's build: each root of this machine that rustc would write into
 * the wasm becomes a fixed one (`/checkout`, `/cargo-home`, `/rustup-home`). Without them the
 * wasm holds the path of a crates.io crate's source on the machine that built it, so the
 * folder's hash, and the committed name, would differ from one machine to the next. Where one
 * root is inside another, the later flag, which rustc takes first, is the inner one's.
 */
export const reproducibleRustFlags = ({ cargoHome, checkout, rustupHome }: BuildPaths): string =>
  [
    ...withRealPath(checkout).map((path) => [path, '/checkout']),
    ...withRealPath(rustupHome).map((path) => [path, '/rustup-home']),
    ...withRealPath(cargoHome).map((path) => [path, '/cargo-home']),
  ]
    .map(([from, to]) => `--remap-path-prefix=${from}=${to}`)
    .join(FLAG_SEPARATOR)

/** The roots in `roots` that `wasm` holds the text of: a path of this machine that got through the flags. */
export const machinePathsIn = (wasm: Uint8Array, roots: Array<string>): Array<string> => {
  const bytes = Buffer.from(wasm)
  // A root of "/" or "" is in every path there is.
  return [...new Set(roots)].filter((root) => root.length > 1 && bytes.includes(root))
}

/** What a crate's `[package.metadata.worker]` adds to its own build. */
export type WorkerSettings = {
  /** Cargo's `--config` for the build: the profile's settings the crate overrides. */
  cargo: Array<string>
  /** rustc's flags, after the reproducibility ones. */
  rustc: Array<string>
  /** wasm-opt's flags, before `-o`. */
  wasmOpt: Array<string>
}

/** The target features a worker may ask for, each with the wasm-opt flag that matches it. */
const TARGET_FEATURES: Record<string, string> = { simd128: '--enable-simd' }
const OPT_LEVELS: Array<unknown> = [0, 1, 2, 3, 's', 'z']
const PROFILE = 'profile.wasm-release'

/**
 * The settings of a worker's build, from `metadata.worker` of its package in `cargo metadata`
 * (ADR-0040 §1). `undefined` or an empty table is the defaults. A key or a value this does not
 * know is an error, not skipped: a misspelt setting would build a worker without it.
 */
export const workerSettings = (table: unknown, crate: string): WorkerSettings => {
  const settings: WorkerSettings = { cargo: [], rustc: [], wasmOpt: [] }
  if (table === undefined || table === null) return settings
  const bad = (what: string): Error => new Error(`${crate}: [package.metadata.worker] ${what}`)
  if (typeof table !== 'object' || Array.isArray(table)) throw bad('is not a table')
  for (const [key, value] of Object.entries(table)) {
    if (key === 'target-features') {
      if (!Array.isArray(value)) throw bad('target-features is not a list')
      for (const feature of value) {
        const flag = typeof feature === 'string' && Object.hasOwn(TARGET_FEATURES, feature) && TARGET_FEATURES[feature]
        if (!flag) throw bad(`target-features names ${String(feature)}, which the build does not know`)
        settings.rustc.push(`-Ctarget-feature=+${String(feature)}`)
        settings.wasmOpt.push(flag)
      }
    } else if (key === 'opt-level') {
      if (!OPT_LEVELS.includes(value)) throw bad(`opt-level is ${JSON.stringify(value)}, not 0 to 3, "s" or "z"`)
      settings.cargo.push('--config', `${PROFILE}.opt-level=${JSON.stringify(value)}`)
    } else if (key === 'codegen-units') {
      if (typeof value !== 'number' || !Number.isInteger(value) || value < 1) {
        throw bad(`codegen-units is ${JSON.stringify(value)}, not a positive whole number`)
      }
      settings.cargo.push('--config', `${PROFILE}.codegen-units=${value}`)
    } else {
      throw bad(`has ${key}, which the build does not know`)
    }
  }
  return settings
}

const run = (command: string, args: Array<string>, env: NodeJS.ProcessEnv = process.env): string => {
  try {
    return execFileSync(command, args, {
      cwd: CHECKOUT,
      encoding: 'utf8',
      env,
      maxBuffer: 1 << 28,
      stdio: ['ignore', 'pipe', 'inherit'],
    })
  } catch (error) {
    throw new Error(
      `\`${[command, ...args].join(' ')}\` failed: ${error instanceof Error ? error.message : String(error)}`,
      { cause: error },
    )
  }
}

/** The wasm `cargo build` wrote for the package, from its own report of it. */
const builtWasm = (cargoOutput: string, name: string): string => {
  for (const line of cargoOutput.split('\n')) {
    if (!line.startsWith('{')) continue
    const message: { filenames?: Array<string>; reason?: string; target?: { name?: string } } = JSON.parse(line)
    if (message.reason !== 'compiler-artifact' || message.target?.name !== `worker_${name.replaceAll('-', '_')}`)
      continue
    const wasm = message.filenames?.find((file) => file.endsWith('.wasm'))
    if (wasm !== undefined) return wasm
  }
  throw new Error(`cargo built no wasm for worker-${name}: its crate type is cdylib`)
}

/**
 * Builds crates/workers/<name> into `<workersDir>/worker-<name>/`: `cargo build`, `wasm-bindgen
 * --target web`, `wasm-opt -Oz`, and `entry.js` from the template (ADR-0040 §1, §3). The folder
 * holds `entry.js`, `<name>.js` and `<name>_bg.wasm`, and no `.d.ts`, which the byte check wants
 * exactly (ADR-0040 §6).
 */
export const buildRustWorker = (name: string, workersDir: string): void => {
  const metadata: { packages: Array<{ metadata?: { worker?: unknown } | null; name: string }> } = JSON.parse(
    run('cargo', ['metadata', '--format-version', '1', '--no-deps', '--locked']),
  )
  const crate = metadata.packages.find((member) => member.name === `worker-${name}`)
  if (crate === undefined) {
    throw new Error(`${join(RUST_WORKERS_DIR, name)} holds no package worker-${name} of the workspace`)
  }
  const settings = workerSettings(crate.metadata?.worker, `worker-${name}`)
  const wanted = lockedWasmBindgen(readFileSync(join(CHECKOUT, 'Cargo.lock'), 'utf8'))
  const installed = run('wasm-bindgen', ['--version']).trim()
  if (installed !== `wasm-bindgen ${wanted}`) {
    throw new Error(
      `the wasm-bindgen CLI is "${installed}", and Cargo.lock names ${wanted}: the CLI has to match the crate (ADR-0040 §1)`,
    )
  }
  const binaryen = pinnedBinaryen(readFileSync(INSTALL_BINARYEN, 'utf8'))
  const wasmOpt = run('wasm-opt', ['--version']).trim()
  if (!wasmOpt.includes(binaryen)) {
    throw new Error(
      `wasm-opt is "${wasmOpt}", and CI installs binaryen ${binaryen} (crates/gates/scripts/install-binaryen.sh): another release writes other bytes, and the folder's name would differ from CI's`,
    )
  }

  const paths: BuildPaths = {
    cargoHome: process.env.CARGO_HOME ?? join(homedir(), '.cargo'),
    checkout: CHECKOUT,
    rustupHome: process.env.RUSTUP_HOME ?? join(homedir(), '.rustup'),
  }
  // The flags are this build's alone: `dx`'s build of the app does not see them. An encoded list
  // outranks `RUSTFLAGS` and the config files, so nothing on the machine adds to it.
  const env = {
    ...process.env,
    CARGO_ENCODED_RUSTFLAGS: [reproducibleRustFlags(paths), ...settings.rustc].join(FLAG_SEPARATOR),
  }
  const cargo = run(
    'cargo',
    [
      'build',
      '--package',
      `worker-${name}`,
      '--target',
      'wasm32-unknown-unknown',
      '--profile',
      'wasm-release',
      '--locked',
      ...settings.cargo,
      '--message-format=json-render-diagnostics',
    ],
    env,
  )
  const staged = mkdtempSync(join(tmpdir(), `worker-${name}-`))
  try {
    run('wasm-bindgen', [
      '--target',
      'web',
      '--no-typescript',
      '--out-dir',
      staged,
      '--out-name',
      name,
      builtWasm(cargo, name),
    ])
    const folder = join(workersDir, `worker-${name}`)
    rmSync(folder, { force: true, recursive: true })
    mkdirSync(folder, { recursive: true })
    copyFileSync(join(staged, `${name}.js`), join(folder, `${name}.js`))
    run('wasm-opt', [
      '-Oz',
      ...settings.wasmOpt,
      join(staged, `${name}_bg.wasm`),
      '-o',
      join(folder, `${name}_bg.wasm`),
    ])
    writeFileSync(join(folder, 'entry.js'), renderWorkerEntry(readFileSync(ENTRY_TEMPLATE, 'utf8'), name))
    const leaked = machinePathsIn(readFileSync(join(folder, `${name}_bg.wasm`)), [
      ...withRealPath(paths.checkout),
      ...withRealPath(paths.cargoHome),
      ...withRealPath(paths.rustupHome),
      homedir(),
    ])
    if (leaked.length > 0) {
      rmSync(folder, { force: true, recursive: true })
      throw new Error(
        `worker-${name}'s wasm holds the path ${leaked.join(', ')} of this machine: the hash of its folder would differ from another machine's. Remap it in reproducibleRustFlags`,
      )
    }
  } finally {
    rmSync(staged, { force: true, recursive: true })
  }
}

/** Builds every Rust worker of crates/workers into `workersDir`. */
export const buildRustWorkers = (workersDir: string): Array<string> => {
  const names = rustWorkerNames(RUST_WORKERS_DIR)
  mkdirSync(workersDir, { recursive: true })
  for (const name of names) buildRustWorker(name, workersDir)
  return names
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
  if (process.argv.length <= 2) buildRustWorkers(workersDir)
  for (const { folder } of buildWorkers(workersDir, file)) process.stdout.write(`${folder}\n`)
}
