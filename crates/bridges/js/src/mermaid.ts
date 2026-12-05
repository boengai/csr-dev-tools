// The Mermaid bridge (ADR-0033 §2): what React's `mermaid-renderer.ts` does
// around `mermaid.render`, from the diagram's text to its SVG. `bridges::mermaid`
// is its facade. The config is React's, fixed here, and so is the one place the
// output differs from mermaid's: labels that mermaid draws as HTML are redrawn
// as SVG text (`mermaid-labels.ts`). Mermaid's own copy of DOMPurify has already
// run, with `securityLevel: 'strict'`. The caller sanitises the result again,
// with the DOMPurify bridge, as React does.
//
// React aliases `mermaid` to the prebuilt `mermaid.esm.min.mjs`. This bundles
// mermaid's core entry (`mermaid.core.mjs`, what `import 'mermaid'` resolves to)
// instead, since the prebuilt file's one composite legal comment cannot be
// given a licence entry. The diagrams are the same: both are mermaid 12.1.0.
// It runs on the main thread, because mermaid measures text in the document.
import mermaid from 'mermaid'

import { countHiddenMathLabels, redrawHtmlLabels } from './mermaid-labels.ts'

type Rendered = {
  /** Mermaid's name for what it drew, as `flowchart-v2` or `sequence`. */
  diagramType: string
  /** How many `$$…$$` math labels the SVG leaves out, as React's notice counts them. */
  hiddenMathLabels: number
  svg: string
}

let initialized = false
/** Ids already handed to mermaid, so none repeats while the page lives. */
let renders = 0

const initialize = (): void => {
  if (initialized) return
  mermaid.initialize({
    // Swimlane's cluster labels still read this deprecated key, which
    // defaults to true, so the root `htmlLabels` below doesn't reach them.
    flowchart: { htmlLabels: false, useMaxWidth: true },
    // HTML labels live in <foreignObject>, which the sanitizer strips and which
    // taints the PNG export's canvas. SVG <text> labels survive both.
    htmlLabels: false,
    logLevel: 'error',
    // Mermaid adds these keys to its secure list, so frontmatter cannot set them
    // and a diagram cannot turn HTML labels back on.
    secure: ['htmlLabels'],
    securityLevel: 'strict',
    startOnLoad: false,
    suppressErrorRendering: true,
    theme: 'dark',
  })
  initialized = true
}

/**
 * Removes every `%%{…}%%` directive, so a diagram cannot set its own config
 * (`%%{init: {"securityLevel": "loose"}}%%`), then trims. React runs
 * `/%%\{.*?\}%%/gs` here. This is the same match, found in one pass: the
 * regex scans on from every opener that has no closer, which is quadratic in
 * input that React's own size limit has not met yet.
 */
const stripDirectives = (code: string): string => {
  let out = ''
  let from = 0
  for (;;) {
    const open = code.indexOf('%%{', from)
    const close = open < 0 ? -1 : code.indexOf('}%%', open + 3)
    // No closer after this opener means none after any later one.
    if (close < 0) break
    out += code.slice(from, open)
    from = close + 3
  }
  return (out + code.slice(from)).trim()
}

/** Takes out what a render left in the document: mermaid's scratch element, and an element of the id. */
const clean = (id: string): void => {
  for (const name of [id, `d${id}`]) document.getElementById(name)?.remove()
}

/** What mermaid rejected with, as an `Error` whose message is its own. */
const failure = (thrown: unknown): Error =>
  thrown instanceof Error ? thrown : new Error(typeof thrown === 'string' ? thrown : 'Invalid Mermaid syntax')

/**
 * Draws `code`. Rejects with mermaid's own message for text it cannot draw, as
 * React shows it, and with `Empty diagram input` for a blank one. Mermaid's size
 * limits stay at their defaults, as in React. Over 500 edges it throws `Edge
 * limit exceeded`. Over 50,000 characters, counted after the directives go, it
 * throws nothing: it draws a one-box flowchart that says the text size was
 * exceeded, and that is what `render` returns, as React shows it. Nothing it
 * draws stays in the document, whether the render succeeded or not.
 */
export const render = async (code: string): Promise<Rendered> => {
  const source = stripDirectives(code)
  if (!source) throw new Error('Empty diagram input')
  initialize()
  const id = `mermaid-render-${++renders}`
  try {
    const { diagramType, svg } = await mermaid.render(id, source)
    const drawn = redrawHtmlLabels(svg)
    return { diagramType, hiddenMathLabels: countHiddenMathLabels(drawn), svg: drawn }
  } catch (thrown) {
    throw failure(thrown)
  } finally {
    clean(id)
  }
}
