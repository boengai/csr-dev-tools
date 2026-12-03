// Lets Node import `main`'s own `src/utils/color-palette.ts` as it is: the
// `@/wasm/color` it calls becomes `wasm.mjs` (the Node build of the same wasm
// module), and an import written without an extension finds its `.ts`.
export const resolve = (specifier, context, next) => {
  if (specifier === '@/wasm/color') return { shortCircuit: true, url: new URL('./wasm.mjs', import.meta.url).href }
  if (specifier.startsWith('./') && !/\.\w+$/.test(specifier)) return next(`${specifier}.ts`, context)
  return next(specifier, context)
}
