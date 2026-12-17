// The answers of `@xyflow/system` 0.0.83 and `@xyflow/react` 12.12.0 (the versions `main` pins) that the
// `geometry` module is held to (tests/geometry/main.rs). Nothing is derived by hand: the script calls the
// libraries' own functions, and records what they answered. It needs the repository's `node_modules`
// (`pnpm install`). Regenerate the corpus with Node:
//   node crates/logic/diagram/tests/geometry/corpus.mjs > crates/logic/diagram/tests/geometry/corpus.json
//
// What it records, and the function it comes from:
//   numbers   `Number#toString`, which writes the numbers of an edge path
//   autopan   `calcAutoPan`
//   points    `pointToRendererPoint` and `rendererPointToPoint`
//   zoom      `XYPanZoom`'s `scaleBy` and `scaleTo` (the toolbar's zoom), and d3-zoom's `scaleTo` about a point,
//             configured as `XYPanZoom` configures it (scale extent 0.5 to 2, no translate extent)
//   bounds    `getViewportForBounds`
//   fit       `fitViewport`, as `fitView` of the pane calls it
//   path      `getSmoothStepPath`
//   bends     `getBend`, which the package does not export: its source text is read from the dist file and run
//   handles   `getHandleBounds` and `getHandlePosition`, over a DOM whose boxes are given
//   minimap   the `svg` that `MiniMap` renders, read from its `viewBox`

import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import { pathToFileURL } from 'node:url'

const root = path.resolve(import.meta.dirname, '../../../../..')
const require = createRequire(path.join(root, 'package.json'))
const pnpm = path.join(root, 'node_modules/.pnpm')
const load = (file) => import(pathToFileURL(path.join(pnpm, file)).href)

const { JSDOM } = require('jsdom')
const dom = new JSDOM('<!doctype html><body></body>')
globalThis.window = dom.window
globalThis.document = dom.window.document
const sys = await load('@xyflow+system@0.0.83/node_modules/@xyflow/system/dist/esm/index.js')
const { zoom: d3zoom, zoomIdentity } = await load('d3-zoom@3.0.0/node_modules/d3-zoom/src/index.js')
const { select } = await load('d3-selection@3.0.0/node_modules/d3-selection/src/index.js')
const React = require('react')
const { renderToString } = require('react-dom/server')
const flow = require('@xyflow/react')

const random = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rnd = random(244)
const pick = (list) => list[Math.floor(rnd() * list.length)]
// Numbers a canvas has: whole, with a fraction, negative, and a few awkward ones.
const num = () => pick([0, 1, -1, 7, 40, 100.5, -250.25, 333.333333333, 1234.5678, Math.floor(rnd() * 2000) - 1000, rnd() * 1000 - 500, Math.round((rnd() * 2000 - 1000) * 4) / 4])
const INFINITE = [[-Infinity, -Infinity], [Infinity, Infinity]]

// ---- numbers ----
const numbers = []
for (const value of [0, -0, 1, -1, 0.1, 0.5, 1.5, 100, 1e5, 123456789, 1e20, 1e21, 1.5e21, 123456789012345680000, 1e-6, 1.5e-6, 1e-7, 1.5e-7, 123e-9, 5e-324, 1.7976931348623157e308, 0.30000000000000004, 2 ** 53, -(2 ** 40) / 3, 4.35, 1 / 3, 100.00000000000001]) numbers.push({ value, text: String(value) })
// Up to 1e13: a number of 15 digits with a fraction that is a tie at the last digit is written by JavaScript with the even digit and by Rust with the nearer (see DIFFERENCES).
for (let i = 0; i < 300; i++) {
  const value = (rnd() - 0.5) * 10 ** Math.floor(rnd() * 25 - 12)
  numbers.push({ value, text: String(value) })
}

// ---- autopan ----
const autopan = []
for (const [width, height] of [[800, 600], [1024, 768], [200, 100], [100, 100], [80, 80], [79, 79], [60, 60], [333.5, 421.25]]) {
  const xs = [-500, -41, -1, 0, 0.25, 0.5, 1, 2, 10, 20, 39, 39.9, 40, 40.5, 41, 100, width / 2, width - 100, width - 41, width - 40.5, width - 40, width - 39.9, width - 39, width - 20, width - 1, width, width + 1, width + 500]
  const ys = [-300, -40, -3, 0, 0.01, 1, 5, 39.99, 40, 50, height / 2, height - 50, height - 40, height - 39.99, height - 5, height, height + 300]
  for (const x of xs) for (const y of ys) {
    const [sx, sy] = sys.calcAutoPan({ x, y }, { width, height }, 15, 40)
    autopan.push({ pane: [width, height], pointer: [x, y], speed: 15, distance: 40, step: [sx, sy] })
  }
}
// Other speeds and bands than React Flow's own (`autoPanSpeed`, and the distance the function takes).
for (const [width, height] of [[800, 600], [200, 100], [333.5, 421.25]]) {
  for (const [speed, distance] of [[1, 40], [30, 40], [15, 10], [15, 80], [7.5, 25]]) {
    for (const x of [-50, 0, 5, distance - 1, distance, distance + 1, width / 2, width - distance - 1, width - distance, width - 3, width + 50]) for (const y of [-20, 0, 3, distance - 0.5, distance, height / 2, height - distance, height - 2, height + 20]) {
      const [sx, sy] = sys.calcAutoPan({ x, y }, { width, height }, speed, distance)
      autopan.push({ pane: [width, height], pointer: [x, y], speed, distance, step: [sx, sy] })
    }
  }
}

// ---- points ----
const points = []
for (let i = 0; i < 200; i++) {
  const t = [num(), num(), pick([0.5, 0.75, 1, 1.2, 1.44, 2, 0.8333333333333334])]
  const p = { x: num(), y: num() }
  points.push({ viewport: t, point: p, flow: sys.pointToRendererPoint(p, t), screen: sys.rendererPointToPoint(p, t) })
}

// ---- zoom ----
const pane = (width, height) => {
  const el = document.createElement('div')
  el.getBoundingClientRect = () => ({ width, height, x: 0, y: 0, top: 0, left: 0, right: width, bottom: height })
  document.body.append(el)
  return el
}
const zoom = []
const starts = [[0, 0, 1], [10, 20, 1], [-300.5, 120.25, 0.5], [55, -80, 2], [-1200, -700, 1.7], [400, 300, 0.75], [0, 0, 1.2], [13.37, -42.5, 0.6944444444444445]]
for (const [width, height] of [[800, 600], [1024, 768], [333.5, 421.25]]) {
  for (const [x, y, k] of starts) {
    const el = pane(width, height)
    const view = sys.XYPanZoom({ domNode: el, minZoom: 0.5, maxZoom: 2, translateExtent: INFINITE, viewport: { x, y, zoom: k }, onPanZoom() {}, onPanZoomStart() {}, onPanZoomEnd() {}, onDraggingChange() {} })
    const step = async (op, factor) => {
      const from = view.getViewport()
      if (op === 'by') await view.scaleBy(factor)
      else await view.scaleTo(factor)
      const to = view.getViewport()
      zoom.push({ pane: [width, height], from: [from.x, from.y, from.zoom], op, value: factor, around: null, to: [to.x, to.y, to.zoom] })
    }
    for (const factor of [1.2, 1 / 1.2]) await step('by', factor)
    for (const level of [0.1, 0.5, 0.9, 1, 1.3, 2, 5]) await step('to', level)
    // repeated: the toolbar clicked until it stops
    for (let i = 0; i < 6; i++) await step('by', 1.2)
    for (let i = 0; i < 12; i++) await step('by', 1 / 1.2)
  }
  // about a point, d3-zoom as XYPanZoom configures it
  for (const [x, y, k] of starts) {
    const el = pane(width, height)
    const z = d3zoom().extent(() => [[0, 0], [width, height]]).scaleExtent([0.5, 2]).translateExtent(INFINITE)
    const selection = select(el).call(z)
    for (const [px, py, factor] of [[0, 0, 1.2], [width, height, 1.2], [width / 3, height / 7, 1 / 1.2], [123.5, 77.25, 1.5], [300, 200, 0.2], [-20, 500, 3]]) {
      selection.call(z.transform, zoomIdentity.translate(x, y).scale(k))
      const from = el.__zoom
      z.scaleBy(selection, factor, [px, py])
      const to = el.__zoom
      zoom.push({ pane: [width, height], from: [from.x, from.y, from.k], op: 'by', value: factor, around: [px, py], to: [to.x, to.y, to.k] })
    }
  }
}

// ---- bounds and fit ----
const bounds = []
const rectOf = () => ({ x: num(), y: num(), width: pick([0, 1, 50, 300, 640.5, Math.floor(rnd() * 900)]), height: pick([0, 1, 40, 250, 480.25, Math.floor(rnd() * 700)]) })
for (let i = 0; i < 200; i++) {
  const b = rectOf()
  const size = pick([[800, 600], [1024, 768], [333.5, 421.25], [100, 50]])
  const padding = pick([0, 0.1, 0.2, 0.5, 1])
  const v = sys.getViewportForBounds(b, size[0], size[1], 0.5, 2, padding)
  bounds.push({ bounds: b, pane: size, padding, viewport: [v.x, v.y, v.zoom] })
}
const fit = []
for (let i = 0; i < 150; i++) {
  const count = pick([0, 1, 1, 2, 3, 5, 9])
  const nodes = Array.from({ length: count }, () => ({ ...rectOf(), width: pick([0, 150, 300, 360.5, 420]), height: pick([0, 90, 200, 333.25]) }))
  if (i % 7 === 0) for (const node of nodes) { node.width = 0 }
  const size = pick([[800, 600], [1280, 720], [333.5, 421.25]])
  const padding = pick([0.1, 0.2])
  let got = null
  const nodeMap = new Map(nodes.map((n, at) => [`n${at}`, { id: `n${at}`, measured: { width: n.width, height: n.height }, hidden: false, internals: { positionAbsolute: { x: n.x, y: n.y }, userNode: {} } }]))
  await sys.fitViewport({ nodes: nodeMap, width: size[0], height: size[1], panZoom: { setViewport: async (v) => { got = [v.x, v.y, v.zoom] } }, minZoom: 0.5, maxZoom: 2 }, { padding })
  fit.push({ nodes, pane: size, padding, viewport: got })
}

// ---- path ----
const SIDES = ['left', 'right', 'top', 'bottom']
const path_rows = []
const addPath = (input) => {
  const [p, lx, ly, ox, oy] = sys.getSmoothStepPath({ sourceX: input.source[0], sourceY: input.source[1], sourcePosition: input.sourceSide, targetX: input.target[0], targetY: input.target[1], targetPosition: input.targetSide, ...input.options })
  path_rows.push({ ...input, path: p, label: [lx, ly], offset: [ox, oy] })
}
for (const sourceSide of SIDES) for (const targetSide of SIDES) {
  for (let i = 0; i < 40; i++) {
    const source = [num(), num()]
    // some with equal coordinates, and some close together: where the corners go wrong
    const target = [pick([source[0], source[0] + 3, source[0] + 19, source[0] - 20, num()]), pick([source[1], source[1] + 1, source[1] - 39, num()])]
    addPath({ source, target, sourceSide, targetSide, options: {} })
  }
  addPath({ source: [0, 0], target: [200, 100], sourceSide, targetSide, options: { borderRadius: 12, offset: 30, stepPosition: 0.25 } })
  addPath({ source: [10, 10], target: [10, 10], sourceSide, targetSide, options: {} })
}
for (let i = 0; i < 150; i++) addPath({ source: [num() * 3, num()], target: [num() * 3, num()], sourceSide: 'right', targetSide: 'left', options: {} })
// A grid of whole numbers around the offsets, where a corner sits exactly on a gapped end or two ends line up: every pair of sides, the standard offset of 20 and the offsets 0 and 1.
for (const [offset, steps] of [[20, [-20, -1, 0, 1, 20]], [0, [-1, 0, 1]], [1, [-1, 0, 1]]]) {
  for (const sourceSide of SIDES) for (const targetSide of SIDES) for (const dx of steps) for (const dy of steps) {
    addPath({ source: [0, 0], target: [dx, dy], sourceSide, targetSide, options: offset === 20 ? {} : { offset } })
  }
}
// ---- bends ----
// `getBend` is a function of the dist file that is not exported: take its source, and `distance` with it.
const dist = readFileSync(path.join(pnpm, '@xyflow+system@0.0.83/node_modules/@xyflow/system/dist/esm/index.js'), 'utf8')
const between = (from, to) => dist.slice(dist.indexOf(from), dist.indexOf(to, dist.indexOf(from)))
const getBend = new Function(`${between('const distance = ', '\n') }\n${between('function getBend(', '\nfunction ')}\nreturn getBend`)()
const bends = []
const grid = [-30, -3, 0, 3]
// The corner at the origin, where a sign cannot show in a distance, and away from it.
const fractions = [-1.7, 0, 2.3, 4.1]
// Short fractional sides, where the radius is half a diagonal and the rounding of the distance shows.
for (const [bx, by] of [[0.3, -0.7], [12.9, 8.35]]) for (const ax of fractions) for (const ay of fractions) for (const cx of fractions) for (const cy of fractions) {
  const a = { x: bx + ax, y: by + ay }, b = { x: bx, y: by }, c = { x: bx + cx, y: by + cy }
  for (const size of [5, 100]) bends.push({ prev: [a.x, a.y], corner: [b.x, b.y], next: [c.x, c.y], size, text: getBend(a, b, c, size) })
}
for (const [bx, by] of [[0, 0], [7, -5]]) for (const ax of grid) for (const ay of grid) for (const cx of grid) for (const cy of grid) {
  const a = { x: bx + ax, y: by + ay }, b = { x: bx, y: by }, c = { x: bx + cx, y: by + cy }
  for (const size of [5, 100]) bends.push({ prev: [a.x, a.y], corner: [b.x, b.y], next: [c.x, c.y], size, text: getBend(a, b, c, size) })
}
// the edge of DB Diagram: right of the source handle to the left of the target's, 5 px in from each
const relationship = []
for (let i = 0; i < 150; i++) {
  const source = [num() * 2, num()], target = [num() * 2, num()]
  const [p, lx, ly, ox, oy] = sys.getSmoothStepPath({ sourcePosition: 'right', sourceX: source[0] - 5, sourceY: source[1], targetPosition: 'left', targetX: target[0] + 5, targetY: target[1] })
  relationship.push({ source, target, path: p, label: [lx, ly], offset: [ox, oy] })
}

// ---- handles ----
const handles = []
for (let i = 0; i < 80; i++) {
  const zoomLevel = pick([0.5, 0.75, 1, 1.2, 1.44, 2])
  const node = { left: num(), top: num(), width: 300, height: 200 }
  const origin = { x: num(), y: num() }
  const nodeEl = document.createElement('div')
  const specs = []
  for (const type of ['source', 'target']) {
    for (let h = 0; h < 3; h++) {
      const side = pick(SIDES)
      const rect = { left: node.left + Math.round(rnd() * 300 * zoomLevel * 4) / 4, top: node.top + Math.round(rnd() * 200 * zoomLevel * 4) / 4, width: 10 * zoomLevel, height: 10 * zoomLevel }
      const size = pick([[10, 10], [8, 8], [12, 6]])
      const el = document.createElement('div')
      el.className = `react-flow__handle ${type}`
      el.setAttribute('data-handleid', `${type}-${h}`)
      el.setAttribute('data-handlepos', side)
      el.getBoundingClientRect = () => rect
      Object.defineProperty(el, 'offsetWidth', { value: size[0] })
      Object.defineProperty(el, 'offsetHeight', { value: size[1] })
      nodeEl.append(el)
      specs.push({ type, id: `${type}-${h}`, side, rect, size })
    }
  }
  const measured = specs.map((spec) => {
    const [found] = sys.getHandleBounds(spec.type, nodeEl, node, zoomLevel, 'n').filter((b) => b.id === spec.id)
    const position = sys.getHandlePosition({ internals: { positionAbsolute: origin } }, found, found.position)
    return { ...spec, bounds: { x: found.x, y: found.y, width: found.width, height: found.height }, position }
  })
  handles.push({ zoom: zoomLevel, node, origin, handles: measured })
}

// ---- minimap ----
// `renderToString` runs no effect, and `defaultViewport` reaches the store in one: a panned pane is rendered on the client, in jsdom, as the library itself puts the viewport in.
const { createRoot } = require('react-dom/client')
let paneSize = [1280, 720]
globalThis.IS_REACT_ACT_ENVIRONMENT = true
globalThis.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} }
globalThis.requestAnimationFrame = (call) => setTimeout(call, 0)
globalThis.cancelAnimationFrame = clearTimeout
globalThis.DOMMatrixReadOnly = class { constructor() { this.m22 = 1 } }
Object.defineProperty(globalThis, 'navigator', { value: dom.window.navigator, configurable: true })
Object.defineProperty(dom.window.HTMLElement.prototype, 'offsetWidth', { get: () => paneSize[0] })
Object.defineProperty(dom.window.HTMLElement.prototype, 'offsetHeight', { get: () => paneSize[1] })
const renderPanned = async (nodes, size, viewport, miniProps) => {
  paneSize = size
  const host = document.createElement('div')
  document.body.appendChild(host)
  const view = createRoot(host)
  const props = { nodes, edges: [], width: size[0], height: size[1], defaultViewport: { x: viewport[0], y: viewport[1], zoom: viewport[2] } }
  await React.act(async () => { view.render(React.createElement(flow.ReactFlow, props, React.createElement(flow.MiniMap, miniProps))) })
  await React.act(async () => { await new Promise((resolve) => setTimeout(resolve, 20)) })
  const html = host.innerHTML
  await React.act(async () => { view.unmount() })
  host.remove()
  return html
}
const minimap = []
const sizes = [[800, 600], [1024, 768], [1280, 720]]
// Where the pane is when it is not fitted: at the origin, and panned and zoomed.
const viewports = [[0, 0, 1], [-120, -60, 2], [300, 180, 0.5], [-35.5, 12.25, 1.2]]
for (let i = 0; i < 60; i++) {
  const count = pick([0, 1, 2, 3, 6])
  const nodes = Array.from({ length: count }, (_, at) => ({ id: `n${at}`, position: { x: num() * 2, y: num() * 2 }, data: {}, width: pick([150, 300, 360]), height: pick([90, 200, 330]) }))
  const size = pick(sizes)
  // With no node, the store's first transform is the fit of the empty bounds, which the pane replaces at once (zoom 2 at the origin is not what the canvas shows).
  const fitView = i % 2 === 0 && count > 0
  const element = pick([null, null, [260, 120]])
  const miniProps = { pannable: true, zoomable: true, ...(element ? { style: { width: element[0], height: element[1] } } : {}) }
  const viewport = viewports[i % 4]
  const html = fitView
    ? renderToString(React.createElement(flow.ReactFlow, { nodes, edges: [], width: size[0], height: size[1], fitView }, React.createElement(flow.MiniMap, miniProps)))
    : await renderPanned(nodes, size, viewport, miniProps)
  const tag = html.match(/<svg[^>]*react-flow__minimap-svg[^>]*>/)?.[0]
  const box = tag.match(/viewBox="([^"]*)"/)[1]
  minimap.push({ viewport, nodes: nodes.map((n) => ({ x: n.position.x, y: n.position.y, width: n.width, height: n.height })), pane: size, fitView, element, viewBox: box.split(' ').map(Number) })
}

const rows = (list) => `[\n${list.map((row) => JSON.stringify(row)).join(',\n')}\n]`
// What the tests of this crate read: a later part of the crate adds the sections it reads to this list.
const EMITTED = ['autopan', 'bends', 'bounds', 'fit', 'handles', 'minimap', 'numbers', 'path', 'points', 'relationship', 'zoom']
const sections = { autopan, bends, bounds, fit, handles, minimap, numbers, path: path_rows, points, relationship, zoom }
console.log(`{\n${EMITTED.map((key) => `"${key}": ${rows(sections[key])}`).join(',\n')}\n}`)
process.exit(0)
