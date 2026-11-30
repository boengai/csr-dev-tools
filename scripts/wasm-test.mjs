// Runs the Rust tests React's `ci` relies on: every `wasm/crates/*` package
// and every `crates/logic/*` crate a split moved logic into (#277). Packages
// are named `name@version`, since a split wrapper can share its name with a
// crates.io package in the tree (#287).
import { execFileSync, spawnSync } from 'node:child_process'
import { relative, sep } from 'node:path'

const metadata = JSON.parse(
  execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  }),
)
const members = new Set(metadata.workspace_members)
const specs = metadata.packages
  .filter((pkg) => members.has(pkg.id))
  // Judged by the path inside the workspace, so the checkout's own location
  // (or a Windows separator) cannot match.
  .filter((pkg) => {
    const inside = relative(metadata.workspace_root, pkg.manifest_path).split(sep).join('/')
    return inside.startsWith('wasm/crates/') || inside.startsWith('crates/logic/')
  })
  .map((pkg) => `${pkg.name}@${pkg.version}`)
  .sort()

// Both kinds must be there: losing every logic crate would silently drop the
// tests the splits moved, which is what this script exists to run.
const wrappers = specs.filter((spec) => !spec.startsWith('logic-'))
const logic = specs.filter((spec) => spec.startsWith('logic-'))
if (wrappers.length === 0 || logic.length === 0) {
  process.stderr.write(`wasm:test found ${wrappers.length} wasm and ${logic.length} logic crates\n`)
  process.exit(1)
}

const args = ['test', ...specs.flatMap((spec) => ['-p', spec]), ...process.argv.slice(2)]
const result = spawnSync('cargo', args, { stdio: 'inherit' })
process.exit(result.status ?? 1)
