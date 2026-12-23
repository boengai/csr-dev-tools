// A contact sheet from two filmstrip.mjs folders: one cell every <step> ms, the last screencast frame at or before that
// time, base build above and shell build below, written as a PNG.
//   node docs/perf/runs/prerendered-shell/contact-sheet.mjs <base-dir> <shell-dir> <out.png> [--step 100] [--from 0] [--to 4600] [--cols 12] [--scale 0.25]
// The sheet is drawn in a Chromium page (no image library on the machine). A cell shows the frame, its time in ms, and a
// red frame and a * if it is the first cell at or after the hand-over of the shell build (log.json: the first rAF with Dioxus's nodes in).
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    cols: { default: '12', type: 'string' },
    from: { default: '0', type: 'string' },
    scale: { default: '0.25', type: 'string' },
    step: { default: '100', type: 'string' },
    to: { default: '4600', type: 'string' },
  },
})
const [baseDir, shellDir, outPng] = positionals
const load = (dir) =>
  readdirSync(join(dir, 'frames'))
    .sort()
    .map((name) => ({ b64: readFileSync(join(dir, 'frames', name)).toString('base64'), ms: Number(/-(-?\d+)\.jpg$/.exec(name)[1]) }))
const handover = (dir) => JSON.parse(readFileSync(join(dir, 'log.json'), 'utf8')).log.frames.find((f) => / dioxus /.test(f.state))?.time ?? null
const sets = [
  { frames: load(baseDir), handover: handover(baseDir), label: 'base: empty #root until Dioxus renders' },
  { frames: load(shellDir), handover: handover(shellDir), label: 'shell: static markup in #root from the HTML' },
]
const browser = await chromium.launch({ channel: 'chromium' })
try {
  const page = await browser.newPage()
  const png = await page.evaluate(
    async ({ sets, step, from, to, cols, scale }) => {
      const img = (b64) => new Promise((ok) => Object.assign(new Image(), { onload() { ok(this) }, src: `data:image/jpeg;base64,${b64}` }))
      const decoded = await Promise.all(sets.map((s) => Promise.all(s.frames.map((f) => img(f.b64)))))
      const cw = Math.round(412 * scale)
      const ch = Math.round(823 * scale)
      const pad = 4
      const label = 14
      const times = []
      for (let t = from; t <= to; t += step) times.push(t)
      const rows = Math.ceil(times.length / cols)
      const blockH = 26 + rows * (ch + label + pad)
      const canvas = document.createElement('canvas')
      canvas.width = cols * (cw + pad) + pad
      canvas.height = sets.length * blockH + pad
      const g = canvas.getContext('2d')
      g.fillStyle = '#fff'
      g.fillRect(0, 0, canvas.width, canvas.height)
      g.font = '13px sans-serif'
      sets.forEach((set, si) => {
        const top = si * blockH + pad
        g.fillStyle = '#000'
        g.fillText(`${set.label}  (a cell per ${step} ms, ms since navigation start; red * = the first cell at or after Dioxus's first render)`, pad, top + 15)
        let marked = false
        times.forEach((t, i) => {
          const x = pad + (i % cols) * (cw + pad)
          const y = top + 26 + Math.floor(i / cols) * (ch + label + pad)
          let k = -1
          set.frames.forEach((f, j) => { if (f.ms <= t) k = j })
          g.fillStyle = '#222'
          g.fillRect(x, y + label, cw, ch)
          if (k >= 0) g.drawImage(decoded[si][k], x, y + label, cw, ch)
          const handedOver = set.handover !== null && !marked && t >= set.handover
          if (handedOver) marked = true
          g.fillStyle = handedOver ? '#c00' : '#000'
          g.fillText(`${t}${handedOver ? '*' : ''}`, x, y + 11)
          if (handedOver) { g.strokeStyle = '#c00'; g.lineWidth = 2; g.strokeRect(x, y + label, cw, ch) }
        })
      })
      return canvas.toDataURL('image/png').split(',')[1]
    },
    { cols: Number(values.cols), from: Number(values.from), scale: Number(values.scale), sets, step: Number(values.step), to: Number(values.to) },
  )
  writeFileSync(outPng, Buffer.from(png, 'base64'))
} finally {
  await browser.close()
}
