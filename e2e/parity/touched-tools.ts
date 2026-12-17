/**
 * Prints the Tool keys (comma-separated) whose own crate a change touches: the
 * files under `crates/tools/<key>/`. A change to a shared shell or component
 * names no Tool; set `SCREENSHOT_TOOLS` by hand for those.
 *
 *   node e2e/parity/touched-tools.ts <base-ref>     # e.g. origin/main
 */
import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'

const base = process.argv[2]
if (!base) throw new Error('usage: node e2e/parity/touched-tools.ts <base-ref>')

const changed = execFileSync('git', ['diff', '--name-only', `${base}...HEAD`], { encoding: 'utf8' })
  .split('\n')
  .filter(Boolean)

const keys = changed.flatMap((file) => /^crates\/tools\/([a-z0-9-]+)\//.exec(file)?.[1] ?? [])
// A Tool the change removes has no page to shoot.
const touched = [...new Set(keys)].filter((key) =>
  existsSync(new URL(`../../crates/tools/${key}/Cargo.toml`, import.meta.url)),
)

process.stdout.write(`${touched.sort().join(',')}\n`)
