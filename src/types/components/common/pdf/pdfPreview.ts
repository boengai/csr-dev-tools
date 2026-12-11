export type DownloadPdfButtonProps = {
  bytes: Uint8Array
  /**
   * Slug interpolated into the download filename at click time:
   * `csr-dev-tools_<filenameSlug>_<timestamp>.pdf`. The timestamp is minted
   * in the click handler, not during render.
   */
  filenameSlug: string
  /**
   * `bytes` no longer matches what the user sees (an edit is still compiling).
   * The button stays on screen and focusable, is marked `aria-disabled`, and
   * hands out nothing. `disabled` would drop keyboard focus, so it is not used.
   */
  outOfDate?: boolean
}

export type PdfBytesPreviewProps = { bytes: Uint8Array }

/** Render output tagged with the buffer it came from, so `isRendering` derives as `rendered.bytes !== bytes`. */
export type PdfBytesPreviewRendered = {
  bytes: Uint8Array
  error: string | null
  pages: Array<string>
}

export type PdfSvgPreviewProps = { pages: Array<string> }
