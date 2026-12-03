// The answers of `main`'s `parseGraphqlSchema` (src/utils/graphql-schema-viewer.ts,
// on `graphql` 17) that logic-graphql-schema is held to (tests/javascript.rs).
// Regenerate the corpus with Node:
//   node crates/logic/graphql-schema/tests/javascript/corpus.mjs > crates/logic/graphql-schema/tests/javascript/corpus.json
import { parseGraphqlSchema } from '../../../../../src/utils/graphql-schema-viewer.ts'
import { HAND, SAMPLE } from './cases.mjs'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (list) => list[next(list.length)]

const cases = new Map()
const add = (name, sdl, extra = {}) => {
  if (![...cases.values()].some((known) => known.sdl === sdl && !extra.keep)) cases.set(name, { name, sdl, ...extra })
}

for (const [name, sdl] of HAND) add(name, sdl)

// Block strings as a default: every way `printBlockString` decides how to
// write one, and the line a list or an object breaks at.
const blockBody = (parts) => parts.join('')
const BLOCKS = [
  'a', ' a', '\ta', 'a ', 'a"', 'a\\', 'a\\\\', 'a"""', '"', '""', '\\"""', 'a\nb', 'a\n b', 'a\n\tb', 'a\n\n', '\na', '\n a', '\n  \n a', 'a\n', 'a\n\n b',
  ' a\n b', 'a\r\nb', 'a\rb', 'a\n"', 'a\n\\', 'a\n b\n', 'a\n b\n  ', '  a\n\n  b', ' ', '  ', '\t', 'a  ', 'a\\"', '\\', '\\\\"""',
]
for (const [i, block] of BLOCKS.entries()) {
  const text = block.replaceAll('"""', '\\"""')
  add(`block string ${i}`, `type Q { a(s: String = """${text}"""): Int }`)
}
for (const n of [60, 66, 67, 68, 69, 70, 71, 72, 73, 100]) {
  add(`block string long ${n}`, `type Q { a(s: String = """${'x'.repeat(n)}"""): Int, b(s: String = """ ${'x'.repeat(n)}"""): Int, c(s: String = """${'x'.repeat(n)}\\""""""): Int }`)
}
for (const n of [70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80]) {
  add(`list boundary ${n}`, `type Q { a(l: [String] = ["${'x'.repeat(n)}"]): Int }`)
  add(`object boundary ${n}`, `input In { a: String } type Q { a(o: In = {a: "${'x'.repeat(n - 5)}"}): Int }`)
  add(`list boundary utf16 ${n}`, `type Q { a(l: [String] = ["${'😀'.repeat((n - 4) / 2 | 0)}${n % 2 ? 'x' : ''}"]): Int, b(l: [String] = ["${'é'.repeat(n - 4)}"]): Int }`)
}
add('nested list breaks', `type Q { a(l: [[String]] = [["${'x'.repeat(30)}", "${'y'.repeat(30)}"], ["${'z'.repeat(30)}"]]): Int }`)
add('nested object breaks', `input In { a: String, b: In } type Q { a(o: In = {a: "${'x'.repeat(30)}", b: {a: "${'y'.repeat(30)}", b: {a: "${'z'.repeat(30)}"}}}): Int }`)
add('list in object breaks', `input In { a: [String] } type Q { a(o: In = {a: ["${'x'.repeat(40)}", "${'y'.repeat(40)}"]}): Int }`)
add('empty list and object', 'input In { a: Int } type Q { a(l: [] = [], o: In = {}): Int }'.replace('l: [] = []', 'l: [Int] = []'))

// Generated schemas: every kind, with extensions, many types.
const generated = (types, tag) => {
  const lines = ['type Query { a: Int }']
  for (let i = 0; i < types; i += 1) {
    const name = `T${tag}${i}`
    switch (i % 6) {
      case 0:
        lines.push(`"""Type ${i}"""\ntype ${name}${i + 2 < types ? ` implements T${tag}${i + 2}` : ''} { id: ID!, f${i}(x: Int = ${i}, y: [String!] = ["a", "b"]): [${name}!]! @deprecated(reason: "r${i}") }`)
        break
      case 1:
        lines.push(`enum ${name} { A${i} B${i} @deprecated C${i} }`)
        break
      case 2:
        lines.push(`interface ${name} { id: ID! }`)
        break
      case 3:
        lines.push(`union ${name} = T${tag}${Math.max(0, i - 3)} | Query`)
        break
      case 4:
        lines.push(`input ${name} { a: Int = ${i}, b: [${name}] }`)
        break
      default:
        lines.push(`scalar ${name}\nextend type Query { q${i}(a: ${name}): ${name} }`)
    }
  }
  return lines.join('\n')
}
add('generated 12', generated(12, 'a'))
add('generated 60', generated(60, 'b'))

// The big ones are not kept in the corpus, only what `main` answers: the
// test builds them again, from these same templates (tests/javascript.rs).
const TEMPLATES = {
  deepFragments: (n) => `query { ${'... on Query { '.repeat(n)}a${' }'.repeat(n)} } type Query { a: Int }`,
  deepList: (n) => `type A { a(x: [Int] = ${'['.repeat(n)}1${']'.repeat(n)}): Int }`,
  deepObject: (n) => `input I { a: Int } type A { a(x: I = ${'{a: '.repeat(n)}1${'}'.repeat(n)}): Int }`,
  deepSelection: (n) => `query { ${'a { '.repeat(n)}b${' }'.repeat(n)} }`,
  deepType: (n) => `type A { a: ${'['.repeat(n)}Int${']'.repeat(n)} }`,
  longDescription: (n) => `type A { "${'x'.repeat(n)}" a: Int }`,
  longList: (n) => `type A { a(x: [Int] = [${Array.from({ length: n }, (_, i) => i).join(', ')}]): Int }`,
  manyArgs: (n) => `type A { a(${Array.from({ length: n }, (_, i) => `x${i}: Int = ${i}`).join(', ')}): Int }`,
  manyDirectiveArgs: (n) => `directive @d(${Array.from({ length: n }, (_, i) => `a${i}: Int`).join(', ')}) on OBJECT\ntype A @d(${Array.from({ length: n }, (_, i) => `a${i}: ${i}`).join(', ')}) { a: Int }`,
  manyDirectives: (n) => `directive @d repeatable on OBJECT\ntype A ${'@d '.repeat(n)}{ a: Int }`,
  manyEnumValues: (n) => `enum E { ${Array.from({ length: n }, (_, i) => `V${i}`).join(' ')} }`,
  manyExtensions: (n) => 'type A { a: Int }\n' + Array.from({ length: n }, (_, i) => `extend type A { e${i}: Int }`).join('\n'),
  manyFields: (n) => `type A { ${Array.from({ length: n }, (_, i) => `f${i}: Int`).join(' ')} }`,
  manyTypes: (n) => generated(n, 'd'),
}
const BIG = []
for (const n of [10, 100, 400, 480, 520, 1000, 5000]) {
  for (const template of ['deepFragments', 'deepList', 'deepObject', 'deepSelection', 'deepType']) BIG.push([template, n])
}
BIG.push(['manyDirectiveArgs', 4000], ['manyFields', 5000], ['manyArgs', 3000], ['manyEnumValues', 5000], ['manyExtensions', 1500], ['manyDirectives', 3000])
BIG.push(['longList', 20000], ['longDescription', 200000], ['manyTypes', 600])

// Mutations of schemas that read: a character taken out or put in, a name
// replaced, a line repeated or swapped. They find what the hand-written ones
// did not think of, in both the verdict and the line.
const BASES = [
  SAMPLE,
  ...['all kinds', 'extend everything', 'defaults', 'descriptions', 'directive on every place', 'query variable directive', 'deprecated reason', 'block indent', 'default nested long']
    .map((name) => HAND.find(([known]) => known === name)[1]),
]
const SNIPPETS = ['{', '}', '(', ')', ':', '!', '[', ']', '@', '=', '"', '"""', '\\', '$', '&', '|', ',', '...', 'type ', 'extend ', 'directive ', ' on ', '#', '\n', 'Int', 'ID!', 'A', '1', '-', '.', 'e', ' ', 'implements ', 'union ', 'enum ', 'input ', 'schema ', 'query ', 'fragment ', '@deprecated', '@d', 'null', 'true']
const mutate = (sdl) => {
  let text = sdl
  for (let round = 1 + next(3); round > 0; round -= 1) {
    const at = next(text.length)
    switch (next(5)) {
      case 0:
        text = text.slice(0, at) + text.slice(at + 1 + next(5))
        break
      case 1:
        text = text.slice(0, at) + pick(SNIPPETS) + text.slice(at)
        break
      case 2: {
        const names = text.match(/[A-Za-z_][A-Za-z0-9_]*/g) ?? ['A']
        text = text.replace(pick(names), pick(names))
        break
      }
      case 3: {
        const lines = text.split('\n')
        const line = next(lines.length)
        lines.splice(line, 0, lines[line])
        text = lines.join('\n')
        break
      }
      default: {
        const lines = text.split('\n')
        const a = next(lines.length)
        const b = next(lines.length)
        ;[lines[a], lines[b]] = [lines[b], lines[a]]
        text = lines.join('\n')
      }
    }
  }
  return text
}
for (let i = 0; i < 1500; i += 1) {
  const base = BASES[i % BASES.length]
  add(`mutation ${i}`, mutate(base))
}

// What `main` answers.
const kind = (message) => {
  if (message.startsWith('Syntax error at line')) return { kind: 'located', line: Number(/line (\d+)/.exec(message)[1]) }
  if (message === 'Failed to parse GraphQL schema') return { kind: 'invalid' }
  if (message === 'Input is empty') return { kind: 'empty' }
  throw new Error(`unknown error: ${message}`)
}
const field = (f) => ({
  args: f.args.map((a) => ({
    defaultValue: a.defaultValue,
    description: a.description,
    formattedType: a.formattedType,
    isList: a.isList,
    isNonNull: a.isNonNull,
    name: a.name,
    typeName: a.typeName,
  })),
  deprecationReason: f.deprecationReason,
  description: f.description,
  formattedType: f.formattedType,
  isList: f.isList,
  isNonNull: f.isNonNull,
  name: f.name,
  typeKind: f.typeKind,
  typeName: f.typeName,
})
const view = (schema) => ({
  mutationTypeName: schema.mutationTypeName,
  queryTypeName: schema.queryTypeName,
  subscriptionTypeName: schema.subscriptionTypeName,
  types: schema.types.map((t) => ({
    description: t.description,
    enumValues: t.enumValues?.map((v) => ({ deprecationReason: v.deprecationReason, description: v.description, name: v.name })) ?? null,
    fields: t.fields?.map(field) ?? null,
    inputFields: t.inputFields?.map(field) ?? null,
    interfaces: t.interfaces,
    kind: t.kind,
    name: t.name,
    possibleTypes: t.possibleTypes,
  })),
})
// A schema too big to keep: its names and counts, how long its defaults print
// and how they start and end, and its first type's name.
const summary = ({ mutationTypeName, queryTypeName, subscriptionTypeName, types }) => {
  const count = (pick) => types.reduce((sum, t) => sum + (pick(t)?.length ?? 0), 0)
  const fields = types.flatMap((t) => [...(t.fields ?? []), ...(t.inputFields ?? [])])
  const defaults = fields.flatMap((f) => f.args.map((a) => a.defaultValue ?? '')).join('')
  return {
    args: fields.reduce((n, f) => n + f.args.length, 0),
    defaultsHead: defaults.slice(0, 120),
    defaultsLength: defaults.length,
    defaultsTail: defaults.slice(-120),
    enumValues: count((t) => t.enumValues),
    fields: count((t) => t.fields),
    first: types[0]?.name ?? null,
    inputFields: count((t) => t.inputFields),
    interfaces: count((t) => t.interfaces),
    mutationTypeName,
    names: types.map((t) => t.name),
    possibleTypes: count((t) => t.possibleTypes),
    queryTypeName,
    subscriptionTypeName,
  }
}
const answer = (sdl, whole) => {
  const result = parseGraphqlSchema(sdl)
  if (!result.success) return { ok: false, ...kind(result.error) }
  const shown = view(result.schema)
  return { ok: true, ...(whole(shown) ? { view: shown } : { summary: summary(shown) }) }
}

const out = []
for (const { name, sdl } of cases.values()) {
  out.push({ expected: answer(sdl, (shown) => JSON.stringify(shown).length < 4000), name, sdl })
}
for (const [template, n] of BIG) {
  out.push({ expected: answer(TEMPLATES[template](n), () => false), n, name: `${template} ${n}`, template })
}
process.stdout.write('[\n' + out.map((c) => JSON.stringify(c)).join(',\n') + '\n]\n')
