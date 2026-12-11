import { DndContext } from '@dnd-kit/core'
import { SortableContext } from '@dnd-kit/sortable'
import { Fragment, useCallback, useEffect, useState } from 'react'

import { useSortableItems, useToolComputation } from '@/hooks'
import type { BytesPdfResult, SortablePdfShellProps } from '@/types'

import { ToolStatus } from '../banner'
import { ToolDialogFrame } from '../dialog/ToolDialogFrame'
import { UploadInput } from '../input/UploadInput'
import { Pane, SplitPanel } from '../layout'
import { DownloadPdfButton } from './DownloadPdfButton'
import { PdfBytesPreview } from './PdfBytesPreview'

// `BytesPdfResult`'s empty shape is paired with `isEmpty: items.length === 0`
// below. Both must move together — either side alone would flash stale output
// during the empty-bypass window. See CONTEXT.md → "Sortable PDF shell".
const EMPTY_RESULT: BytesPdfResult = { pdf: new Uint8Array(0), pageCount: 0, skipped: [] }

export const SortablePdfShell = <TItem extends { id: string }, TExtras extends object = Record<string, never>>({
  accept,
  autoOpen,
  compute,
  description,
  extensionRe,
  filenameSlug,
  initialExtras,
  onAcceptedFiles,
  onAfterClose,
  onReset,
  renderCard,
  renderControls,
  renderEmptyState,
  renderExtraCards,
  title,
  triggers,
  uploadButtonLabel,
  uploadInputName,
}: SortablePdfShellProps<TItem, TExtras>) => {
  const {
    addItems,
    dndContextProps,
    items,
    rejectFiles,
    removeItem,
    reset: resetItems,
    skipped,
    sortableContextProps,
    updateItem,
  } = useSortableItems<TItem>()

  // Captured once (lazy initializer) so handleReset's deps don't re-fire on every render.
  const [defaultExtras] = useState<TExtras>(() => initialExtras ?? ({} as TExtras))
  const [extras, setExtrasState] = useState<TExtras>(defaultExtras)

  const setExtras = useCallback((partial: Partial<TExtras>) => {
    setExtrasState((prev) => ({ ...prev, ...partial }))
  }, [])

  // No error handler is passed — the pipeline populates `error` without
  // toasting. The shell renders it in the [[Tool status slot]]. Mirrors
  // MarkupToPdfShell's discipline (see CONTEXT.md → "Toast channel").
  //
  // Each result is tagged with the `items` + `extras` it was compiled from, so
  // the shell can tell a result that no longer matches the screen without
  // waiting for the pipeline: `isPending` only turns true once the effect below
  // has handed the pipeline the edit, one committed frame after it.
  const [sources] = useState(() => new WeakMap<BytesPdfResult, { items: Array<TItem>; extras: TExtras }>())
  const { error, result, setInput } = useToolComputation<{ items: Array<TItem>; extras: TExtras }, BytesPdfResult>(
    async (input) => {
      const output = await compute(input.items, input.extras)
      sources.set(output, input)
      return output
    },
    {
      debounceMs: 150,
      initial: EMPTY_RESULT,
      isEmpty: (input) => input.items.length === 0,
    },
  )

  // Pipeline input is rebuilt per change from internal `items` + Tool-owned
  // `extras` — the shell uses the unwrapped `useToolComputation` per the
  // doctrine for shells that bridge state on every call. See CONTEXT.md →
  // "Tool input".
  useEffect(() => {
    setInput({ items, extras })
  }, [items, extras, setInput])

  const handleUpload = useCallback(
    (files: Array<File>) => {
      const accepted: Array<File> = []
      const skippedNames: Array<string> = []
      for (const file of files) {
        if (extensionRe.test(file.name)) accepted.push(file)
        else skippedNames.push(file.name)
      }
      if (skippedNames.length > 0) rejectFiles(skippedNames)
      if (accepted.length > 0) onAcceptedFiles(accepted, { addItems, rejectFiles })
    },
    [extensionRe, addItems, rejectFiles, onAcceptedFiles],
  )

  const handleReset = useCallback(() => {
    resetItems()
    setExtrasState(defaultExtras)
    onReset?.()
  }, [defaultExtras, resetItems, onReset])

  // Stale output is suppressed on error: when `error != null`, the shell hides
  // both <PdfBytesPreview> and <DownloadPdfButton> and surfaces err.message in
  // the [[Tool status slot]]. Prevents downloading bytes that don't match the
  // displayed source. See CONTEXT.md → "Sortable PDF shell" invariant 3.
  const hasError = error !== null
  // Two sources: files the upload rejected, and files the pipeline could not
  // put in the output (a PDF that needs a password, an image that won't
  // decode). Without the second, such a file just goes missing from the
  // download. A stale result's list is dropped along with its bytes. A file the
  // upload rejected never reaches the pipeline, so the two lists never share a
  // file; names are not deduplicated, since two files can share one.
  const allSkipped = [...skipped, ...(hasError ? [] : result.skipped)]
  const skippedNotice =
    allSkipped.length > 0
      ? [`Skipped ${allSkipped.length} unsupported file${allSkipped.length === 1 ? '' : 's'}: ${allSkipped.join(', ')}`]
      : undefined

  // Both download and preview are gated on non-empty bytes. renderControls is
  // gated on !hasError (suppressed during pipeline error, along with the rest
  // of the output pane) but NOT gated on hasResult — callers receive the slot
  // even before any items are added (e.g. to reflect stats or options).
  const hasResult = result.pdf.byteLength > 0

  // The result is out of date from the commit of an edit until the compile of
  // that edit (or of a newer one) lands. Compared by identity: every edit makes
  // a new `items` array or `extras` object. The preview stays, so the pane does
  // not flicker; Download is held back. A result the shell did not compile
  // (the empty initial one) has no source and is never out of date.
  const source = sources.get(result)
  const outOfDate = source !== undefined && (source.items !== items || source.extras !== extras)

  const extraCardsNode = renderExtraCards?.()
  const hasExtraCards =
    extraCardsNode != null && (!Array.isArray(extraCardsNode) || (extraCardsNode as Array<unknown>).length > 0)
  const hasGridContent = items.length > 0 || hasExtraCards
  const gridContent = hasGridContent ? (
    <DndContext {...dndContextProps}>
      <SortableContext {...sortableContextProps}>
        <div className="flex flex-wrap gap-3">
          {items.map((item, idx) => (
            <Fragment key={item.id}>
              {renderCard(item, {
                position: idx + 1,
                onRemove: () => removeItem(item.id),
                update: (partial) => updateItem(item.id, partial),
              })}
            </Fragment>
          ))}
          {extraCardsNode}
        </div>
      </SortableContext>
    </DndContext>
  ) : (
    (renderEmptyState?.() ?? null)
  )

  return (
    <ToolDialogFrame
      autoOpen={autoOpen}
      description={description}
      onAfterClose={onAfterClose}
      onReset={handleReset}
      title={title}
      triggers={triggers}
    >
      <div className="flex min-h-0 w-full grow flex-col gap-4">
        <ToolStatus error={error} errorFallback="Failed to generate PDF" notices={skippedNotice} />
        <SplitPanel>
          <Pane>
            <UploadInput
              accept={accept}
              aria-label={uploadButtonLabel}
              button={{ block: true, children: uploadButtonLabel }}
              multiple
              name={uploadInputName}
              onChange={handleUpload}
            />

            {gridContent}
          </Pane>

          <Pane live>
            {!hasError && (
              <>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex-1">{renderControls?.({ extras, setExtras, result })}</div>
                  {hasResult && (
                    <DownloadPdfButton bytes={result.pdf} filenameSlug={filenameSlug} outOfDate={outOfDate} />
                  )}
                </div>
                {hasResult && <PdfBytesPreview bytes={result.pdf} />}
              </>
            )}
          </Pane>
        </SplitPanel>
      </div>
    </ToolDialogFrame>
  )
}
