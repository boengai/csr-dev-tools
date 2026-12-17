import undeclared from 'undeclared'
import type { Erased } from 'type-only'
import held from 'declared/sub'

export * from 'dev-only'
export { outside } from '../../outside'
export const lazy = (): Promise<unknown> => import('lazy-undeclared')
export const both: [Erased, unknown] | undefined = undefined
export default [undeclared, held]

// Each of these puts files into the bridge with no import left to read.
export const globbed = import.meta.glob('../../outside/*.js', { eager: true })
export const spaced = (import . meta).glob<string>('../../spaced/*.js')
export const globbedOld = import.meta.globEager('../../old/*.js')
export const globbedByKey = import.meta['glob']('../../keyed/*.js')
export const urlOutside = new URL('../../outside-url.wasm', import.meta.url)
export const urlTemplate = (n: string): URL => new URL(`../../url-template/${n}.js`, import.meta.url)
export const importTemplate = (n: string): Promise<unknown> => import(`../../import-template/${n}.js`)
export const importEither = (u: boolean, v: string): Promise<unknown> => import(u ? '../../either.js' : v)
export const importJoined = (): Promise<unknown> => import('../../joined/' + 'x.js')
export const required = (): unknown => require('../../required.js')
