// Cleans the captured shell markup and injects it into #root of one Tool page of a copy of the build.
//   node docs/perf/runs/prerendered-shell/inject-shell.mjs <captured.html> <shell-dist> <tool-key> [--keep-image] [--out-markup <file>]
// <shell-dist> is a copy of the build (cp -R base-dist shell-dist); only tools/<key>/index.html is changed.
//
// Cleaning, in order:
//  1. comments (<!--placeholder--> is Dioxus's marker for an empty node) and data-dioxus-id="N" go: they are the
//     interpreter's bookkeeping, and the hand-over leaves a node it does not know about;
//  2. id="app-shell" goes, so that the id is not twice in the document while the static shell is still in it;
//  3. the loading image: a <picture> whose <img> would fetch the 621.9 kB emoji from fonts.gstatic.com when the HTML
//     is parsed becomes the same box with a 1x1 data: GIF (img-src allows data:). --keep-image leaves it as captured.
// Nothing in the markup is an inline handler, a <script> or a style="" the production CSP would refuse (checked below).
//
// Hand-over (docs/perf/prerendered-shell-prototype.md "The hand-over"): the markup sits in a wrapper with
// display:contents, so it adds no box of its own. dioxus-web appends its nodes to #root after it and never clears it,
// and a rule in an inline <style> (style-src allows 'unsafe-inline') hides the wrapper as soon as it has a later
// sibling: the same style recalculation as Dioxus's first frame, so no frame shows both.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { parseArgs } from 'node:util'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { 'keep-image': { default: false, type: 'boolean' }, 'out-markup': { type: 'string' } },
})
const [captured, dist, key] = positionals
if (!captured || !dist || !key) throw new Error('usage: inject-shell.mjs <captured.html> <shell-dist> <tool-key>')

let markup = readFileSync(captured, 'utf8')
markup = markup.replace(/<!--[\s\S]*?-->/g, '')
markup = markup.replace(/ data-dioxus-id="\d+"/g, '')
markup = markup.replace(/ id="app-shell"/g, '')
if (!values['keep-image']) {
  const before = markup
  markup = markup.replace(
    /<picture\b[^>]*>[\s\S]*?<img\b([^>]*?)>[\s\S]*?<\/picture>/g,
    (whole, attrs) => {
      const size = ['width', 'height'].map((a) => new RegExp(`${a}="(\\d+)"`).exec(attrs)?.[0]).filter(Boolean).join(' ')
      const klass = /<picture\b([^>]*)>/.exec(whole)?.[1] ?? ''
      return `<picture${klass}><img alt="" ${size} src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7"></picture>`
    },
  )
  if (markup === before) throw new Error('no <picture> found: the loading state was not captured')
}
for (const [what, re] of [
  ['an inline handler', /\son[a-z]+\s*=/i],
  ['a script', /<script/i],
  ['a style attribute', /\sstyle\s*=/i],
  ['an iframe or object', /<(iframe|object|embed)/i],
]) {
  if (re.test(markup)) throw new Error(`the markup holds ${what}`)
}
if (values['out-markup']) writeFileSync(values['out-markup'], markup)

const path = join(dist, 'tools', key, 'index.html')
let html = readFileSync(path, 'utf8')
const root = '<div id="root"></div>'
if (html.split(root).length !== 2) throw new Error(`${path} does not hold exactly one empty ${root}`)
// Before the stylesheet <link>s that follow, so the rule is in the first style computation.
const style =
  '<style>#root>[data-static-shell]{display:contents}#root>[data-static-shell]:not(:last-child){display:none}</style>'
if (!html.includes('</head>')) throw new Error('no </head>')
html = html.replace('</head>', `${style}</head>`)
html = html.replace(root, `<div id="root"><div data-static-shell>${markup}</div></div>`)
writeFileSync(path, html)
process.stderr.write(`injected ${markup.length} chars of markup into ${path}\n`)
