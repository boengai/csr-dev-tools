// Calls `handle` of the worker folder that `pnpm run dioxus:workers` built, for
// `built_wasm.rs`. Usage: node built_wasm.mjs <worker folder> < markdown
// The answer's bytes go to stdout and the number of progress calls to stderr; a
// refusal goes to stderr with exit code 3.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [folder] = process.argv.slice(2)
const { handle, initSync } = await import(pathToFileURL(join(folder, 'typst.js')).href)
initSync({ module: readFileSync(join(folder, 'typst_bg.wasm')) })

let progress = 0
try {
  const answer = handle(readFileSync(0, 'utf8'), () => progress++)
  process.stdout.write(answer)
  process.stderr.write(`${progress}`)
} catch (error) {
  // A trap is a failure of the run, not a refusal.
  if (error instanceof WebAssembly.RuntimeError) throw error
  process.stderr.write(error.message)
  process.exitCode = 3
}
