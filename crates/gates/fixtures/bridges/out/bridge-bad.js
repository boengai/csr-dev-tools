import left from './static-import.js'
export * from './star-reexport.js'
export { held } from './named-reexport.js'
export const lazy = () => import('./fixed-import.js')
export const templated = () => import(`./templated-import.js`)
export const worker = () => new URL('./meta-url.js', import.meta.url)
export const spawn = () => new globalThis.URL(`./global-meta-url.js`, import.meta['url'])
// How Vite writes the base in a library build.
export const rebased = () => new URL(`data:text/plain,rebased`, ``+import.meta.url)
export const computed = (name) => import(`./computed-${name}.js`)
export default left
