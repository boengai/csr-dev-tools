/** Types for the spec and the typecheck; wasm-bindgen reads only loader.js. */
export declare const load: (url: string) => Promise<object>
/** Starts the downloads of a bridge and of its other files, for one that will be used soon. */
export declare const warm: (url: string, ...files: Array<string>) => void
