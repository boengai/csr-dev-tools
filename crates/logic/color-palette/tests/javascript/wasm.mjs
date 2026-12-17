// `main`'s `src/wasm/color.ts`, over a Node build of the wasm module `color`.
import { createRequire } from 'node:module'

const wasm = createRequire(import.meta.url)(process.env.COLOR_WASM)

export const convertColor = async (source, sourceFormat) => wasm.convert_color(source, sourceFormat)
