import undeclared from 'undeclared'
import type { Erased } from 'type-only'
import held from 'declared/sub'

export * from 'dev-only'
export { outside } from '../../outside'
export const lazy = (): Promise<unknown> => import('lazy-undeclared')
export const both: [Erased, unknown] | undefined = undefined
export default [undeclared, held]
