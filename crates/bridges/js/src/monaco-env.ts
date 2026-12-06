// Sets `MonacoEnvironment`. It must be the first module of the bridge to run:
// Monaco reads `globalAPI` (which puts `window.monaco` where the e2e finds it)
// and the worker hook while its own modules evaluate, and a hook set later is
// not read. ES modules run in the order they are imported, so `monaco.ts` imports
// this one first. `getWorker` only reads the URLs when a worker is wanted.
import { getWorker } from './monaco-workers.ts'

;(globalThis as { MonacoEnvironment?: object }).MonacoEnvironment = { getWorker, globalAPI: true }
