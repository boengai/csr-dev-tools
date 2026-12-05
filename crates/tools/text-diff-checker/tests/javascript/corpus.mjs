// The answers of `main`'s Text Diff that the Tool is held to
// (src/tests/javascript.rs). `computeSideBySideDiff`, `createUnifiedDiff` and
// `computeLineDiff` are imported from `src/utils/diff.ts` as they are (the
// file is the same on `main` and `develop`), and the wasm they call is `main`'s
// own `wasm/crates/diff`, built for Node from `origin/main`, not
// `logic-diff`: the only line of `main` replaced is the import of
// `@/wasm/diff`, which the browser's loader answers. The corpus is hand-picked
// pairs (blank lines, carriage returns, trailing newlines, tabs, every kind of
// space, emoji and combining marks, ties between shortest diffs, moved
// blocks) and seeded random ones: texts of a few lines, and the same texts
// after random edits. Regenerate it with Node 24 or later:
//   git worktree add --detach /tmp/main origin/main
//   (cd /tmp/main/wasm/crates/diff && wasm-pack build --target nodejs \
//      --out-dir /tmp/main-diff-pkg --out-name diff)
//   node crates/tools/text-diff-checker/tests/javascript/corpus.mjs /tmp/main-diff-pkg \
//     > crates/tools/text-diff-checker/tests/javascript/corpus.json
import { createRequire, registerHooks } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const pkg = resolve(process.argv[2] ?? '')
const wasm = createRequire(import.meta.url)(resolve(pkg, 'diff.js'))

// `src/wasm/diff.ts` is `loadWasm` and three calls: answer them from the Node build.
globalThis.mainDiffWasm = wasm
const shim = `
  const wasm = globalThis.mainDiffWasm
  export const diffLines = async (a, b) => wasm.diff_lines(a, b)
  export const diffWords = async (a, b) => wasm.diff_words(a, b)
  export const createUnifiedDiffWasm = async (a, b, context) => wasm.create_unified_diff(a, b, context)
`
const shimUrl = `data:text/javascript,${encodeURIComponent(shim)}`
registerHooks({
  resolve: (specifier, context, next) =>
    specifier === '@/wasm/diff' ? { shortCircuit: true, url: shimUrl } : next(specifier, context),
})

const { computeLineDiff, computeSideBySideDiff, createUnifiedDiff } = await import(
  pathToFileURL(resolve(import.meta.dirname, '../../../../../src/utils/diff.ts')).href
)

// A small seeded generator (mulberry32), so the corpus is the same every time.
const seeded = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}

const cases = []
const seen = new Set()
const add = async (label, original, modified) => {
  const key = `${original}\u0000${modified}`
  if (seen.has(key)) return
  seen.add(key)
  const rows = await computeSideBySideDiff(original, modified)
  cases.push({
    label,
    original,
    modified,
    lines: (await computeLineDiff(original, modified)).map((c) => [c.added ? 1 : c.removed ? 2 : 0, c.value]),
    rows: rows.map((r) => [
      r.leftLineNum,
      r.leftType,
      r.leftContent,
      r.leftSpans?.map((s) => [s.type, s.text]) ?? null,
      r.rightLineNum,
      r.rightType,
      r.rightContent,
      r.rightSpans?.map((s) => [s.type, s.text]) ?? null,
    ]),
    unified: await createUnifiedDiff(original, modified),
  })
}

const picked = [
  ['both empty', '', ''],
  ['one empty', '', 'a\n'],
  ['other empty', 'a\n', ''],
  ['identical', 'alpha\nbeta\ngamma\n', 'alpha\nbeta\ngamma\n'],
  ['identical, no last newline', 'alpha\nbeta', 'alpha\nbeta'],
  ['trailing newline added', 'hello', 'hello\n'],
  ['trailing newline removed', 'hello\n', 'hello'],
  ['all different', 'alpha\nbeta\n', 'gamma\ndelta\n'],
  ['added only', 'a\n', 'a\nb\nc\n'],
  ['removed only', 'a\nb\nc\n', 'a\n'],
  ['mixed', 'a\nb\nc\nd\n', 'a\nx\nc\ny\nz\n'],
  ['one word', 'hello world\n', 'hello earth\n'],
  ['more removed', 'a\nb\nc\n', 'x\n'],
  ['more added', 'a\n', 'x\ny\nz\n'],
  ['blank lines', '\n\n', '\n'],
  ['blank line moved', 'a\n\nb\n', 'a\nb\n\n'],
  ['only newlines', '\n\n\n', '\n\n'],
  ['crlf', 'a\r\nb\r\n', 'a\r\nc\r\n'],
  ['crlf against lf', 'a\r\nb\r\n', 'a\nb\n'],
  ['carriage returns alone', 'a\rb\r', 'a\rc\r'],
  ['tabs and spaces', 'a\tb c\n', 'a b\tc\n'],
  ['indentation', '  a\n    b\n', '    a\n  b\n'],
  ['space runs', 'a  b   c\n', 'a b c\n'],
  ['whitespace only', '   \n\t\n', '  \n'],
  ['nbsp and ideographic space', 'a b　c\n', 'a b c\n'],
  ['line and paragraph separators', 'a b c\n', 'a b c\n'],
  ['form feed and vertical tab', 'a\fb\vc\n', 'a b c\n'],
  ['emoji', 'hello 🌍\n', 'hello 🌍\nnew 日本語\n'],
  ['emoji changed', 'x 👍🏽 y\n', 'x 👍 y\n'],
  ['combining marks', 'école\n', 'école\n'],
  ['right to left', 'שלום עולם\n', 'שלום עולם!\n'],
  ['surrogate-adjacent text', '𝒳𝒴𝒵 abc\n', '𝒳𝒴 abc\n'],
  ['ties: one shortest diff of several', 'a\nb\na\n', 'b\na\nb\n'],
  ['ties: repeated lines', 'a\na\na\n', 'a\na\n'],
  ['ties: swapped lines', 'a\nb\n', 'b\na\n'],
  ['moved block', 'a\nb\nc\nd\ne\n', 'd\ne\na\nb\nc\n'],
  ['reversed', '1\n2\n3\n4\n5\n', '5\n4\n3\n2\n1\n'],
  ['change at the start', 'x\nb\nc\n', 'a\nb\nc\n'],
  ['change at the end', 'a\nb\nx\n', 'a\nb\nc\n'],
  ['two far changes (two hunks)', Array.from({ length: 20 }, (_, i) => `l${i}`).join('\n') + '\n',
    Array.from({ length: 20 }, (_, i) => (i === 2 || i === 17 ? `changed ${i}` : `l${i}`)).join('\n') + '\n'],
  ['two near changes (one hunk)', Array.from({ length: 20 }, (_, i) => `l${i}`).join('\n') + '\n',
    Array.from({ length: 20 }, (_, i) => (i === 8 || i === 12 ? `changed ${i}` : `l${i}`)).join('\n') + '\n'],
  ['changes seven lines apart (hunks that just touch)', Array.from({ length: 20 }, (_, i) => `l${i}`).join('\n') + '\n',
    Array.from({ length: 20 }, (_, i) => (i === 5 || i === 12 ? `changed ${i}` : `l${i}`)).join('\n') + '\n'],
  ['a long line, a word changed', 'the quick brown fox jumps over the lazy dog '.repeat(50) + '\n',
    'the quick brown fox jumps over the lazy cat '.repeat(50) + '\n'],
  ['html is text', '<b>bold</b>\n<script>alert(1)</script>\n', '<i>bold</i>\n<script>alert(2)</script>\n'],
  ['json text', '{"a":1,"b":[1,2]}\n', '{"a":2,"b":[1,2,3]}\n'],
]
for (const [label, original, modified] of picked) await add(label, original, modified)

const WORDS = ['a', 'b', 'c', 'foo', 'bar', 'baz', 'the', 'quick', '{', '}', 'x=1', 'é', '日本', '👍', '']
const SPACES = [' ', ' ', ' ', '  ', '\t', ' ']
const rand = seeded(20260205)
const pick = (list) => list[Math.floor(rand() * list.length)]
const line = () => {
  const count = Math.floor(rand() * 5)
  let text = ''
  for (let i = 0; i < count; i++) text += (i > 0 ? pick(SPACES) : rand() < 0.2 ? '  ' : '') + pick(WORDS)
  return text
}
const makeText = (count) => Array.from({ length: count }, line)
const join = (lines) => lines.join(rand() < 0.15 ? '\r\n' : '\n') + (lines.length > 0 && rand() < 0.8 ? '\n' : '')
const edit = (lines) => {
  const out = [...lines]
  const edits = 1 + Math.floor(rand() * 3)
  for (let i = 0; i < edits; i++) {
    const at = Math.floor(rand() * (out.length + 1))
    const kind = Math.floor(rand() * 4)
    if (kind === 0) out.splice(at, 0, line())
    else if (kind === 1 && out.length > 0) out.splice(Math.min(at, out.length - 1), 1)
    else if (kind === 2 && out.length > 0) out[Math.min(at, out.length - 1)] = line()
    else if (out.length > 1) {
      const from = Math.min(at, out.length - 1)
      const [moved] = out.splice(from, 1)
      out.splice(Math.floor(rand() * (out.length + 1)), 0, moved)
    }
  }
  return out
}
for (let i = 0; i < 1500; i++) {
  const lines = makeText(Math.floor(rand() * 9))
  await add(`edited ${i}`, join(lines), join(edit(lines)))
}
for (let i = 0; i < 700; i++) {
  await add(`unrelated ${i}`, join(makeText(Math.floor(rand() * 7))), join(makeText(Math.floor(rand() * 7))))
}
for (let i = 0; i < 400; i++) {
  // Few distinct lines, so there are many shortest diffs to choose from.
  const few = (count) => Array.from({ length: count }, () => pick(['a', 'b', 'c', '']))
  await add(`ties ${i}`, join(few(Math.floor(rand() * 10))), join(few(Math.floor(rand() * 10))))
}
for (let i = 0; i < 200; i++) {
  // One long line each: words that differ.
  const words = (count) => Array.from({ length: count }, () => pick(WORDS) + pick(SPACES)).join('')
  const base = words(10 + Math.floor(rand() * 30))
  await add(`long ${i}`, base + '\n', base.replace(pick(WORDS) || 'a', pick(WORDS)) + words(Math.floor(rand() * 4)) + '\n')
}

process.stdout.write(JSON.stringify({ cases }))
