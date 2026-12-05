/**
 * Structured-clone-friendly shape that crosses the worker boundary
 * (and lands in the tool component). Distinct from the WASM-side
 * `CompileResult` opaque struct, which lives only inside the worker.
 */
export type CompileResultDto = {
  svgs: Array<string>
  pdf: Uint8Array
}

/** Request payload posted to `src/workers/pdf.worker.ts` (the bridge adds `id`). */
export type PdfWorkerRequest = { md: string }

/** Optional second argument of the PDF compiles; `ToolComputeContext` is assignable to it. */
export type PdfCompileOptions = {
  /** Aborted when a newer compile replaces this one, or on unmount. */
  signal?: AbortSignal
}
