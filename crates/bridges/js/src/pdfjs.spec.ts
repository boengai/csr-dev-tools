// The pdf.js bridge's open and close, over real pdf.js, in node. pdf.js runs its
// worker on the main thread there. The bridge ships pdf.js's modern build, which
// uses `Math.sumPrecise` and `Uint8Array.prototype.toHex`, as React's does, and
// node 24 has neither, so this runs the same code from pdf.js's legacy build,
// which has the polyfills (React's own combine-pdf spec does the same). Drawing
// needs a canvas, so `pdfjs.dom.spec.ts` checks it with pdf.js replaced; pages drawn
// for real need a browser.
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'

import { PDFDocument } from 'pdf-lib'
import { describe, expect, it, vi } from 'vitest'

import { discard, open } from './pdfjs.ts'

vi.mock('pdfjs-dist', () => import('pdfjs-dist/legacy/build/pdf.mjs'))

/** The worker file pdf.js starts: the legacy build's, like the module above. */
const WORKER = pathToFileURL(createRequire(import.meta.url).resolve('pdfjs-dist/legacy/build/pdf.worker.min.mjs')).href

/** A PDF of `pages` pages. */
const pdfOf = async (pages: number): Promise<Uint8Array> => {
  const doc = await PDFDocument.create()
  for (let i = 0; i < pages; i++) doc.addPage([100, 200])
  return doc.save()
}

const fromBase64 = (text: string): Uint8Array => new Uint8Array(Buffer.from(text, 'base64'))

/** `qpdf --encrypt user owner 256`: opens with the password `user` and no other. */
const LOCKED = fromBase64(
  'JVBERi0xLjcKJb/3ov4KMSAwIG9iago8PCAvRXh0ZW5zaW9ucyA8PCAvQURCRSA8PCAvQmFzZVZlcnNpb24gLzEuNyAvRXh0ZW5zaW9uTGV2ZWwgOCA+PiA+PiAvUGFnZXMgMyAwIFIgL1R5cGUgL0NhdGFsb2cgPj4KZW5kb2JqCjIgMCBvYmoKPDwgL0NyZWF0aW9uRGF0ZSA8N2M3Njk1ZjExMDU1NzE4NDc1Y2Q0OWZmZjgyNzA4ZmYwNGM2Y2FkZWFmN2MxODU2YzkyYzFhMmMyZDM1MTA0NWE0Njg0MmEyN2U2NjQ0MDYzYTkyMjkzNjYxZTQ3ZDk4PiAvQ3JlYXRvciA8ZWRhNzk3MzU1ZTY1ZWVmMDEwNDU1NTIwNjhkZjRmNjIzYWMwN2RmYTdhYmJiYmFhNDU4OWFiYjVkYTkyYTcyM2ZiN2MwMjc3ZWI1M2EzYWFlMzhmNWQwMmU0M2ZkMThiMDEyODc1ZTM2NjY2NGZjZGY5Mjg0YzdjNzZjYzNhYWVlOTE1MjE3MGVhNDM5NWExYWQ5NzNmZWI1MDE5YjEyYmY0YWE1NWU1MmM1YzVlZmZhMDVkZDA5Y2I1ODg5ZGE0NDMwNzc5MjU4YjkxNjEyMjhkMjQwOTEyNWEwYmJhYjM+IC9Nb2REYXRlIDxmZWVkMjRiOTlhOTMxYmZmZGJmMTY4MmY1M2I2MTE5OWYxYTRlMjc0MWIyMmZkYjViMGNlZWMzNzA0MWRhNDIyZDM3ZTAxNDg2OTYxZGRkMDNjZGExYmE5NzgyYmY4OTU+IC9Qcm9kdWNlciA8YTI5NGIzMDM1MzQzNzA4N2M5YTdmZTU3NDk3MjExNTRmNDM5ODE4NGEwZWFmZGQxYmY0ZDAzOWViZTkzNzNjNzMzNzI5NTdjY2E1OTdkM2JmODExYzViMWUwMjlhODk4ZWEyZDkyN2RkMWY1NjQ2MjQ2MmQ2N2I3YjI3MDQ0NzgxMGU1OGUyODdlYzRkMGE4MTNiYWVjOTFiNGZiOTgwZGFkOWU5ZWIyNGMyNjE4Yzc5ODFjZTUxNGYwYzdlMTVjMzNhM2NiNTkyNmIzZGY2MjRhMGRiYWFjNmZkZGY5YjE+ID4+CmVuZG9iagozIDAgb2JqCjw8IC9Db3VudCAyIC9LaWRzIFsgNCAwIFIgNSAwIFIgXSAvVHlwZSAvUGFnZXMgPj4KZW5kb2JqCjQgMCBvYmoKPDwgL0Fubm90cyBbIF0gL0NvbnRlbnRzIFsgNiAwIFIgXSAvTWVkaWFCb3ggWyAwIDAgMzAwIDIwMCBdIC9QYXJlbnQgMyAwIFIgL1Jlc291cmNlcyA8PCAvRXh0R1N0YXRlIDw8ID4+IC9Gb250IDw8IC9IZWx2ZXRpY2EtNzA5ODQ4MDc4OSA3IDAgUiA+PiAvWE9iamVjdCA8PCA+PiA+PiAvVHlwZSAvUGFnZSA+PgplbmRvYmoKNSAwIG9iago8PCAvQW5ub3RzIFsgXSAvQ29udGVudHMgWyA4IDAgUiBdIC9NZWRpYUJveCBbIDAgMCAzMDAgMjAwIF0gL1BhcmVudCAzIDAgUiAvUmVzb3VyY2VzIDw8IC9FeHRHU3RhdGUgPDwgPj4gL0ZvbnQgPDwgL0hlbHZldGljYS05NzQyNjgyNTY4IDcgMCBSID4+IC9YT2JqZWN0IDw8ID4+ID4+IC9UeXBlIC9QYWdlID4+CmVuZG9iago2IDAgb2JqCjw8IC9GaWx0ZXIgL0ZsYXRlRGVjb2RlIC9MZW5ndGggMTQ0ID4+CnN0cmVhbQp3GLtQjwFYUf9AgvpKjvWSGzqy6J+pIoIzqmp2y4keQi7Wr5tSqzZxRn4CItYyDLJeDqxrIMVtCgVNAdx4s5DVFlu4Zu/2NI+sTAfvSiBQQrpmz+LGL0LOzRKWNYrOhl/5fm4R1uh2eGGeDYHFN0QLgbmz5AHScObt+NLnri3+K0VrTqpsQ7qURyimAtAghbRlbmRzdHJlYW0KZW5kb2JqCjcgMCBvYmoKPDwgL0Jhc2VGb250IC9IZWx2ZXRpY2EgL0VuY29kaW5nIC9XaW5BbnNpRW5jb2RpbmcgL1N1YnR5cGUgL1R5cGUxIC9UeXBlIC9Gb250ID4+CmVuZG9iago4IDAgb2JqCjw8IC9GaWx0ZXIgL0ZsYXRlRGVjb2RlIC9MZW5ndGggMTQ0ID4+CnN0cmVhbQoW9rlJKDMcSITalmlAtBYrCzQ15uvP2nYvVbi5dkE2DXt6Afje7Z3koHBYDZJCOFve6wV+gxCmpgPTuDaGuW7ttTxG2ZK6fcq5y1EqCkddNCxhvdWXmsfQ/mUCbllk+vYYE2aE4FGTRLqBG0kX4/wyPfw/wRHHf0ywdYeJh07dGUXBoFxBjhviDdfyaBUNDW9lbmRzdHJlYW0KZW5kb2JqCjkgMCBvYmoKPDwgL0NGIDw8IC9TdGRDRiA8PCAvQXV0aEV2ZW50IC9Eb2NPcGVuIC9DRk0gL0FFU1YzIC9MZW5ndGggMzIgPj4gPj4gL0ZpbHRlciAvU3RhbmRhcmQgL0xlbmd0aCAyNTYgL08gPDRkMzhiMTlhM2ExZmEyYzBmY2ZkOWY5ZjZkODZjN2UyZTBkNTBkYjE0ZDU0MmY2M2ZjZDgxZjIxYzg2ZjhhMzFiOTM4MjZiYTY0N2VjNzFkZmVlMjNhYzA4MmZmMGU1Nz4gL09FIDw5MDVjMDZmY2U4ODhhZDdlZWUxYjdkOTBiNGZhYTBiODk4Yzk3MThkMmJkOTQxYTk3MmZjNjliZGNkYTFjYjk0PiAvUCAtNCAvUGVybXMgPDE1Mzg5ZDFmZWZiOGU4OTllNTZkMWQwNzdlNDc0MDY0PiAvUiA2IC9TdG1GIC9TdGRDRiAvU3RyRiAvU3RkQ0YgL1UgPDU5NmY4NGExNjM1ZmNmYjZmYmU1N2U3NzY4ZGY3M2JmMTRmNTI0YmIwNjU1NjhkZGI4ODQ3OGRiZDNjZjBlM2NiYjRmYjY1YTA3MGQxNjc2NDQ5ZTI0NzI2MDY5MDNkND4gL1VFIDxkMmZlMWRmNWIyNDJjYmFhMzY0NTY2OGY1MmYyMGQ4MTg2NzdlM2RlNjllMDlmOGYzODIyNmFhZTFjYTQwOGFmPiAvViA1ID4+CmVuZG9iagp4cmVmCjAgMTAKMDAwMDAwMDAwMCA2NTUzNSBmIAowMDAwMDAwMDE1IDAwMDAwIG4gCjAwMDAwMDAxMzAgMDAwMDAgbiAKMDAwMDAwMDg0NSAwMDAwMCBuIAowMDAwMDAwOTEwIDAwMDAwIG4gCjAwMDAwMDExMDQgMDAwMDAgbiAKMDAwMDAwMTI5OCAwMDAwMCBuIAowMDAwMDAxNTEzIDAwMDAwIG4gCjAwMDAwMDE2MTAgMDAwMDAgbiAKMDAwMDAwMTgyNSAwMDAwMCBuIAp0cmFpbGVyIDw8IC9JbmZvIDIgMCBSIC9Sb290IDEgMCBSIC9TaXplIDEwIC9JRCBbPGQ1OGY0YTdiNWI2NzFmNWMxNGZmMGZhODRlNWY5NTFlPjxkNThmNGE3YjViNjcxZjVjMTRmZjBmYTg0ZTVmOTUxZT5dIC9FbmNyeXB0IDkgMCBSID4+CnN0YXJ0eHJlZgoyMzcyCiUlRU9GCg==',
)

/** `qpdf --encrypt "" owner 128 --use-aes=y`: a user password that is empty, so any reader opens it. */
const EMPTY_USER_PASSWORD = fromBase64(
  'JVBERi0xLjcKJb/3ov4KMSAwIG9iago8PCAvUGFnZXMgMyAwIFIgL1R5cGUgL0NhdGFsb2cgPj4KZW5kb2JqCjIgMCBvYmoKPDwgL0NyZWF0aW9uRGF0ZSA8ODc4NWVjNjk0MWJkNzI2MDRiZmU5MmQzNDJjYWFkMjc5ZWZjYzkxY2E5ZDZmMzBkZTQ2NGY3MzE3NGQwODM0NDJlZTMyNWZlODk2MTAwMWIxZjQ5ODUyNzU0YjgzYzAyPiAvQ3JlYXRvciA8N2FjZGZjODEyYWM0N2YyZDA0MWRjNThjNWRmMmI0NWU5N2FiZDNiMWZlZjg2Yzg3M2VlODMwNjAzOTAyOTc3NzEyNzZkMmI3NzNlMDg2NWMzZmNmOGYyY2FkZmM0OTE2ODY0YzA4Mjk1ZTNmMjg1ZTJlNWI4OWE3OTY3NmU2MjlhZWUxNDlkZjZiMWI2OWY3M2FhZDU5NDg3ZTRkNzQwZDI0NzEyNzNmZDhmYzQ2NDEwNTI5NjUwZmU0ZmFkMWVhM2I2NTI1NWI0Y2E2ODI0YjJkMDc2ZjFhODU0ZjhhNmY+IC9Nb2REYXRlIDw4NjAxZTJkMTNjOTFlYzVkYWU1ZDlkNzM3Zjc1ODExMjliNTE1YWVkMzIyOWUyNTY2NThhM2M1ZmQxMDE5MWNiOWUzMjUxYzdmMjIzZGEwYTNmY2MyZTk3MmQwYjdmMGY+IC9Qcm9kdWNlciA8NjgzMjE3MzlhYTY4YjQxN2Y3ZTdiMzljNjVmZTcyNTJmNjRlYWM5YjlkNjdiMjM4MTRmMGJmMjUwZDdjODIzMzc1MmI3YzhiODI1NjJmN2Y0M2JiZmU2ZTUwZmQ0MmNhNjM5OWZkMDRkMjVjZmQzYmYxYTlmYzM3NzIzNGYzYWNmNDkyMGMxNzIwOGEwNDU5M2NlMWNiYmM4OWQ4ZDc4Y2I0YmQxNjk2YzNmZjA3MjliZjA5ZjI5NTg3N2M4YjdkYzMxN2Y5ZjJiNzZkYTFjODZmNDUxZjFlNjAzMzVhNjY+ID4+CmVuZG9iagozIDAgb2JqCjw8IC9Db3VudCAyIC9LaWRzIFsgNCAwIFIgNSAwIFIgXSAvVHlwZSAvUGFnZXMgPj4KZW5kb2JqCjQgMCBvYmoKPDwgL0Fubm90cyBbIF0gL0NvbnRlbnRzIFsgNiAwIFIgXSAvTWVkaWFCb3ggWyAwIDAgMzAwIDIwMCBdIC9QYXJlbnQgMyAwIFIgL1Jlc291cmNlcyA8PCAvRXh0R1N0YXRlIDw8ID4+IC9Gb250IDw8IC9IZWx2ZXRpY2EtNzA5ODQ4MDc4OSA3IDAgUiA+PiAvWE9iamVjdCA8PCA+PiA+PiAvVHlwZSAvUGFnZSA+PgplbmRvYmoKNSAwIG9iago8PCAvQW5ub3RzIFsgXSAvQ29udGVudHMgWyA4IDAgUiBdIC9NZWRpYUJveCBbIDAgMCAzMDAgMjAwIF0gL1BhcmVudCAzIDAgUiAvUmVzb3VyY2VzIDw8IC9FeHRHU3RhdGUgPDwgPj4gL0ZvbnQgPDwgL0hlbHZldGljYS05NzQyNjgyNTY4IDcgMCBSID4+IC9YT2JqZWN0IDw8ID4+ID4+IC9UeXBlIC9QYWdlID4+CmVuZG9iago2IDAgb2JqCjw8IC9GaWx0ZXIgL0ZsYXRlRGVjb2RlIC9MZW5ndGggMTQ0ID4+CnN0cmVhbQp9NQzKBMS2CmDduZ2ix17BsdFWlLN+NJG8OWTViGU1e6O5tSxzdf2LGDjITQxow8eaqOQ4cx5T8sVK1LO6s4g7TD+mb9fnWZF4yF945/E8tjYOqmsrv2EHNEC+lifrT16ejX4pWtRs9BD1L2I7lrmeG0eN6m5CUJ7zdnYFwh9OQvLr2xuWxMmyMyexW8ut9VRlbmRzdHJlYW0KZW5kb2JqCjcgMCBvYmoKPDwgL0Jhc2VGb250IC9IZWx2ZXRpY2EgL0VuY29kaW5nIC9XaW5BbnNpRW5jb2RpbmcgL1N1YnR5cGUgL1R5cGUxIC9UeXBlIC9Gb250ID4+CmVuZG9iago4IDAgb2JqCjw8IC9GaWx0ZXIgL0ZsYXRlRGVjb2RlIC9MZW5ndGggMTQ0ID4+CnN0cmVhbQr5rqEvgXhjl68KT0FSex31orXquxIfBkcSO81NdRTBpl+9Ep9LVXmR8brWMQPskWykvfPlzCKkaqIoS4ig7KVETUiVLmnhHeDdUF5Qudhggarl1oYpyD7L0fAcHlAeJHmXA3QCZNAZO7tU+PLyw7L5d+RXBsIl1G42kM4y/YuqviJ/bKnyCE7ecjGi/GghwHJlbmRzdHJlYW0KZW5kb2JqCjkgMCBvYmoKPDwgL0NGIDw8IC9TdGRDRiA8PCAvQXV0aEV2ZW50IC9Eb2NPcGVuIC9DRk0gL0FFU1YyIC9MZW5ndGggMTYgPj4gPj4gL0ZpbHRlciAvU3RhbmRhcmQgL0xlbmd0aCAxMjggL08gPDU2NmZhODczZWUzM2M3OTdjZDNiOTA0ZmRhZGY4MTRhZmEzNGRmOWEzOGY2ZWQ0MWI5ODRlMmM2ZGEyYWE2ZjU+IC9PRSA8PiAvUCAtNCAvUiA0IC9TdG1GIC9TdGRDRiAvU3RyRiAvU3RkQ0YgL1UgPGQ5M2IxYjg1MjhjNGMyZTkyYzgyZjBmMDNmYjQ1OGMzMDAyMTQ0Njk5MGI5ZTQxMTQwNzFhNGQ5MTA0OTg0YzE+IC9VRSA8PiAvViA0ID4+CmVuZG9iagp4cmVmCjAgMTAKMDAwMDAwMDAwMCA2NTUzNSBmIAowMDAwMDAwMDE1IDAwMDAwIG4gCjAwMDAwMDAwNjQgMDAwMDAgbiAKMDAwMDAwMDc3OSAwMDAwMCBuIAowMDAwMDAwODQ0IDAwMDAwIG4gCjAwMDAwMDEwMzggMDAwMDAgbiAKMDAwMDAwMTIzMiAwMDAwMCBuIAowMDAwMDAxNDQ3IDAwMDAwIG4gCjAwMDAwMDE1NDQgMDAwMDAgbiAKMDAwMDAwMTc1OSAwMDAwMCBuIAp0cmFpbGVyIDw8IC9JbmZvIDIgMCBSIC9Sb290IDEgMCBSIC9TaXplIDEwIC9JRCBbPDU4ZjhmMjQ1NWZiZjRjMDIyYjIxYWY1MTdjODI4MzdmPjw1OGY4ZjI0NTVmYmY0YzAyMmIyMWFmNTE3YzgyODM3Zj5dIC9FbmNyeXB0IDkgMCBSID4+CnN0YXJ0eHJlZgoyMDcyCiUlRU9GCg==',
)

describe('the pdf.js bridge', () => {
  it('opens a file and counts its pages', async () => {
    const doc = await open(WORKER, await pdfOf(3))
    expect(doc.pageCount).toBe(3)
    await doc.close()
  })

  it('opens a file that is encrypted with an empty user password, as pdf.js does for React', async () => {
    const doc = await open(WORKER, EMPTY_USER_PASSWORD)
    expect(doc.pageCount).toBe(2)
    await doc.close()
  })

  it("rejects a file that needs a password with pdf.js's own message", async () => {
    await expect(open(WORKER, LOCKED)).rejects.toThrow('No password given')
  })

  it("rejects a file that is not a PDF, or damaged, with pdf.js's own message", async () => {
    await expect(open(WORKER, new TextEncoder().encode('not a pdf at all'))).rejects.toThrow('Invalid PDF structure')
    const damaged = (await pdfOf(2)).slice(0, 120)
    await expect(open(WORKER, damaged)).rejects.toThrow()
  })

  it('rejects an empty file', async () => {
    await expect(open(WORKER, new Uint8Array(0))).rejects.toThrow()
  })

  it('closes twice with no error, and draws nothing from a closed document', async () => {
    const doc = await open(WORKER, await pdfOf(1))
    await doc.close()
    await doc.close()
    await expect(doc.renderPage(0, 1)).rejects.toThrow('The PDF document is closed.')
  })

  it('asks for a page the file has and a scale above zero, before it draws', async () => {
    const doc = await open(WORKER, await pdfOf(2))
    for (const index of [2, -1, 0.5, Number.NaN]) {
      await expect(doc.renderPage(index, 1)).rejects.toThrow('is not in a document of 2 pages')
    }
    for (const scale of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
      await expect(doc.renderPage(0, scale)).rejects.toThrow('The scale must be a number above zero.')
    }
    await doc.close()
  })

  it('discard stops a load at once, so the open rejects, and closes a document it is given', async () => {
    const opening = open(WORKER, await pdfOf(1))
    discard(opening)
    await expect(opening).rejects.toThrow()

    const doc = await open(WORKER, await pdfOf(1))
    discard(doc)
    await expect(doc.renderPage(0, 1)).rejects.toThrow('The PDF document is closed.')

    discard(open(WORKER, new TextEncoder().encode('not a pdf')))
    // Nothing is left unhandled for vitest to report.
    await new Promise((resolve) => setTimeout(resolve, 50))
  })
})
