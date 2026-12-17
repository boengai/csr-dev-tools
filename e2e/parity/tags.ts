/**
 * Tags the parity configs select on (`defineParityConfig`).
 * - `CONTRACT`: the layout contract suite, which every project runs.
 * - `DIOXUS_ONLY`: a check the React build could not pass, added while both
 *   builds ran these specs. The `csp` project selects `csp.spec.ts` by it.
 */
export const CONTRACT = '@contract'
export const DIOXUS_ONLY = '@dioxus-only'
