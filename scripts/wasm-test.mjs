// Runs the Rust tests React's `ci` relies on: every `wasm/crates/*` package
// and every `crates/logic/*` crate a split moved logic into (#277). Packages
// are named `name@version`, since a split wrapper can share its name with a
// crates.io package in the tree (#287).
import { execFileSync, spawnSync } from 'node:child_process'

const metadata = JSON.parse(
  execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  }),
)
const members = new Set(metadata.workspace_members)
const specs = metadata.packages
  .filter((pkg) => members.has(pkg.id))
  .filter((pkg) => /\/(wasm\/crates|crates\/logic)\//.test(pkg.manifest_path))
  .map((pkg) => `${pkg.name}@${pkg.version}`)
  .sort()

if (specs.length === 0) {
  process.stderr.write('wasm:test found no wasm or logic crates\n')
  process.exit(1)
}

const args = ['test', ...specs.flatMap((spec) => ['-p', spec]), ...process.argv.slice(2)]
const result = spawnSync('cargo', args, { stdio: 'inherit' })
process.exit(result.status ?? 1)
