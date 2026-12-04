// The SDLs written by hand for the differential test: each is a place where
// `apollo-compiler`'s parser or the port's rules could part from `graphql-js`.
export const SAMPLE = `type Query {
  user(id: ID!): User
  users(limit: Int = 10): [User!]!
  search(query: String!): [SearchResult!]!
}

type Mutation {
  createUser(input: CreateUserInput!): User!
  deleteUser(id: ID!): Boolean!
}

"""A user in the system"""
type User implements Node {
  id: ID!
  name: String!
  email: String!
  role: Role!
  posts: [Post!]!
}

type Post implements Node {
  id: ID!
  title: String!
  content: String!
  author: User!
  status: PostStatus!
}

interface Node {
  id: ID!
}

union SearchResult = User | Post

enum Role {
  ADMIN
  USER
  MODERATOR
}

enum PostStatus {
  DRAFT
  PUBLISHED
  ARCHIVED @deprecated(reason: "Use DRAFT instead")
}

input CreateUserInput {
  name: String!
  email: String!
  role: Role = USER
}

scalar DateTime`

export const INVALID_E2E = `type Query {
  user(: User
}`

// [name, sdl]
export const HAND = [
  // Every kind of type, and the viewer's own examples.
  ['sample', SAMPLE],
  ['e2e invalid', INVALID_E2E],
  ['one object', 'type NewType { id: ID! }'],
  ['no types', '{ a }'],
  ['all kinds', `scalar Date
interface Named { name: String }
type Obj implements Named { name: String, list: [[Int!]!]! }
union U = Obj | Other
type Other { x: Float }
enum E { A B C }
input In { a: Int = 1, b: [In!] }
directive @tag(name: String!) repeatable on OBJECT | FIELD_DEFINITION`],
  ['bare types', 'type A\ninterface B\nunion C\nenum D\ninput E\nscalar F'],
  ['sort order', 'type b { a: Int } type B { a: Int } type a { a: Int } type A { a: Int } type _a { a: Int } type a1 { a: Int } type a_ { a: Int } type Z { a: Int } type z { a: Int } type a10 { a: Int } type a2 { a: Int } type Ab { a: Int } type aB { a: Int } type ab { a: Int } type __Hidden { a: Int } type Query { a: Int }'],
  ['std redefined', 'scalar String scalar Int scalar Float scalar Boolean scalar ID type Q { a: Int }'],
  ['std as object', 'type Int { a: String @deprecated(reason: 1) } type Q { a: Int }'],
  ['introspection type name', 'type __Type { a: Int } type __Mine { a: Int }'],
  ['introspection reference', 'type Q { t: __Type, d: __DirectiveLocation }'],
  ['hidden but built', 'type __Mine { a: Int @deprecated(reason: 1) }'],
  // Extensions.
  ['extend object', 'type A { a: Int } extend type A { b: Int } extend type A implements I { c: Int } interface I { c: Int }'],
  ['extend before define', 'extend type A { b: Int } type A { a: Int }'],
  ['extend everything', `scalar S extend scalar S @specifiedBy(url: "x")
interface I { a: Int } extend interface I { b: Int }
union U = A extend union U = B
type A { a: Int } type B { b: Int }
enum E { X } extend enum E { Y Z }
input In { a: Int } extend input In { b: Int }
extend type A @tag
directive @tag on OBJECT`],
  ['extend missing', 'extend type B { b: Int }'],
  ['extend wrong kind', 'type A { a: Int } extend interface A { b: Int }'],
  ['extend std scalar', 'extend scalar Int @tag directive @tag on SCALAR'],
  ['extend duplicate field', 'type A { a: Int } extend type A { a: Int }'],
  ['extend duplicate enum value', 'enum E { A } extend enum E { A }'],
  ['extend duplicate input field', 'input I { a: Int } extend input I { a: Int }'],
  ['extend schema', 'type Q { a: Int } schema { query: Q } extend schema { mutation: Q }'],
  ['extend schema alone', 'type Q { a: Int } extend schema { query: Q }'],
  ['extend schema directive', 'directive @d on SCHEMA extend schema @d'],
  ['extend schema twice same op', 'type Q { a: Int } schema { query: Q } extend schema { query: Q }'],
  ['extend directives repeated', 'directive @d on OBJECT type A @d { a: Int } extend type A @d'],
  ['extend directives repeatable', 'directive @d repeatable on OBJECT type A @d { a: Int } extend type A @d'],
  ['extend with description', 'type A { a: Int } "d" extend type A { b: Int }'],
  // Schema definitions.
  ['schema', 'schema { query: Q mutation: M subscription: S } type Q { a: Int } type M { a: Int } type S { a: Int }'],
  ['schema unknown type', 'schema { query: Q }'],
  ['schema std type', 'schema { query: Int }'],
  ['schema twice', 'schema { query: Q } schema { query: Q } type Q { a: Int }'],
  ['schema same op twice', 'schema { query: Q query: Q } type Q { a: Int }'],
  ['schema with description', '"desc" schema { query: Q } type Q { a: Int }'],
  ['schema not an object', 'schema { query: E } enum E { A }'],
  // Directives.
  ['directive unknown', 'type A @nope { a: Int }'],
  ['directive field unknown', 'type A { a: Int @nope }'],
  ['directive wrong place', 'type A @deprecated { a: Int }'],
  ['skip on field definition', 'type A { a: Int @skip(if: true) }'],
  ['directive defined late', 'type A @d { a: Int } directive @d on OBJECT'],
  ['directive missing arg', 'directive @d(x: Int!) on OBJECT type A @d { a: Int }'],
  ['directive arg given', 'directive @d(x: Int!) on OBJECT type A @d(x: 1) { a: Int }'],
  ['directive arg defaulted', 'directive @d(x: Int! = 1) on OBJECT type A @d { a: Int }'],
  ['directive arg unknown', 'directive @d(x: Int) on OBJECT type A @d(y: 1) { a: Int }'],
  ['directive arg twice', 'directive @d(x: Int) on OBJECT type A @d(x: 1, x: 2) { a: Int }'],
  ['directive twice', 'directive @d on OBJECT type A @d @d { a: Int }'],
  ['directive repeatable', 'directive @d repeatable on OBJECT type A @d @d { a: Int }'],
  ['directive redefined', 'directive @d on OBJECT directive @d on OBJECT'],
  ['directive redefines std', 'directive @deprecated on FIELD type A { a: Int }'],
  ['directive redefines skip', 'directive @skip(if: Int) on FIELD'],
  ['directive redefines deprecated with Int', 'directive @deprecated(reason: Int) on FIELD_DEFINITION type A { a: Int @deprecated(reason: 1) }'],
  ['directive without args redefines specifiedBy', 'directive @specifiedBy on SCALAR scalar S @specifiedBy'],
  ['directive locations', 'directive @d on QUERY | MUTATION | SUBSCRIPTION | FIELD | FRAGMENT_DEFINITION | FRAGMENT_SPREAD | INLINE_FRAGMENT | VARIABLE_DEFINITION | SCHEMA | SCALAR | OBJECT | FIELD_DEFINITION | ARGUMENT_DEFINITION | INTERFACE | UNION | ENUM | ENUM_VALUE | INPUT_OBJECT | INPUT_FIELD_DEFINITION'],
  ['directive leading pipe', 'directive @d on | OBJECT'],
  ['directive bad location', 'directive @d on OBJECT | NOWHERE'],
  ['directive no location', 'directive @d on'],
  ['directive arg type unknown', 'directive @d(x: Nope) on OBJECT'],
  ['directive arg defaults', 'directive @d(x: [Int] = [1, 2], y: In = { a: 1 }) on OBJECT input In { a: Int }'],
  ['directive on every place', `directive @d repeatable on SCHEMA | SCALAR | OBJECT | FIELD_DEFINITION | ARGUMENT_DEFINITION | INTERFACE | UNION | ENUM | ENUM_VALUE | INPUT_OBJECT | INPUT_FIELD_DEFINITION
schema @d { query: Q }
type Q @d { a(x: Int @d): Int @d }
scalar S @d
interface I @d { a: Int @d }
union U @d = Q
enum E @d { A @d }
input In @d { a: Int @d }`],
  ['directive on input arg vs field', 'directive @d on ARGUMENT_DEFINITION type A { a(x: Int @d): Int } directive @d on INPUT_FIELD_DEFINITION input I { a: Int @d }'],
  ['directive on directive def v17', 'directive @a @deprecated on FIELD'],
  ['extend directive v17', 'directive @a on FIELD extend directive @a @deprecated'],
  ['oneOf', 'input I @oneOf { a: Int b: String }'],
  ['oneOf on object', 'type A @oneOf { a: Int }'],
  ['specifiedBy', 'scalar S @specifiedBy(url: "https://example.com")'],
  ['specifiedBy missing', 'scalar S @specifiedBy'],
  ['specifiedBy int', 'scalar S @specifiedBy(url: 1)'],
  ['specifiedBy on extension int', 'scalar S extend scalar S @specifiedBy(url: 1)'],
  ['specifiedBy on std', 'scalar String @specifiedBy(url: 1) type Q { a: Int }'],
  ['specifiedBy before field error', 'type A { a: Int @deprecated(reason: 1) } scalar S @specifiedBy(url: 2)'],
  // Deprecations.
  ['deprecated reason', 'type A { a: Int @deprecated(reason: "old") b: Int @deprecated c: Int @deprecated(reason: "") }'],
  ['deprecated enum', 'enum E { A @deprecated B @deprecated(reason: "no") C @deprecated(reason: "") }'],
  ['deprecated input field', 'input I { a: Int @deprecated(reason: "no") b: Int @deprecated }'],
  ['deprecated arg', 'type A { a(x: Int @deprecated(reason: "no"), y: Int @deprecated): Int }'],
  ['deprecated null', 'type A { a: Int @deprecated(reason: null) }'],
  ['deprecated int', 'type A { a: Int @deprecated(reason: 1) }'],
  ['deprecated enum value', 'type A { a: Int @deprecated(reason: ENUM) }'],
  ['deprecated list', 'type A { a: Int @deprecated(reason: ["x"]) }'],
  ['deprecated bool', 'type A { a: Int @deprecated(reason: true) }'],
  ['deprecated object', 'type A { a: Int @deprecated(reason: {a: 1}) }'],
  ['deprecated block', 'type A { a: Int @deprecated(reason: """ a block """) }'],
  ['deprecated int on arg', 'type A { a(x: Int @deprecated(reason: 1)): Int }'],
  ['deprecated int on enum value', 'enum E { A @deprecated(reason: 1) }'],
  ['deprecated int on input field', 'input I { a: Int @deprecated(reason: 1) }'],
  ['deprecated int in extension', 'type A { a: Int } extend type A { b: Int @deprecated(reason: 1) }'],
  ['deprecated twice', 'type A { a: Int @deprecated @deprecated }'],
  ['deprecated twice repeatable', 'directive @deprecated(reason: String) repeatable on FIELD_DEFINITION type A { a: Int @deprecated(reason: "a") @deprecated(reason: "b") }'],
  ['deprecated unknown arg', 'type A { a: Int @deprecated(because: "x") }'],
  ['deprecated on type', 'type A @deprecated(reason: "x") { a: Int }'],
  ['two deprecation errors', 'type A { a: Int @deprecated(reason: 1) }\ntype B { b: Int @deprecated(reason: 2) }'],
  ['deprecation error in later line first type', 'type Z { a: Int @deprecated(reason: 1) }\ntype A { b: Int @deprecated(reason: 2) }'],
  // Type references.
  ['unknown field type', 'type A { a: Foo }'],
  ['unknown arg type', 'type A { a(x: Foo): Int }'],
  ['unknown interface', 'type A implements Nope { a: Int }'],
  ['unknown union member', 'union U = Nope'],
  ['unknown input type', 'input I { a: Nope }'],
  ['interface not an interface', 'type A implements Int { a: Int }'],
  ['union of std', 'union U = Int'],
  ['interface not implemented', 'type A implements I { a: Int } interface I { b: Int }'],
  ['implements twice', 'type A implements I & I { a: Int } interface I { a: Int }'],
  ['implements legacy comma', 'type A implements I, J { a: Int } interface I { a: Int } interface J { a: Int }'],
  ['implements ampersand', 'type A implements I & J { a: Int } interface I { a: Int } interface J { a: Int }'],
  ['implements leading ampersand', 'type A implements & I { a: Int } interface I { a: Int }'],
  ['interface implements interface', 'interface I implements J { a: Int } interface J { a: Int }'],
  ['interface cycle', 'interface I implements J { a: Int } interface J implements I { a: Int }'],
  ['object as input', 'type A { a: Int } input I { a: A }'],
  ['input as output', 'input I { a: Int } type A { a: I }'],
  ['query as input type', 'type Q { a(x: Q): Int }'],
  ['no query', 'type A { a: Int }'],
  ['query type missing fields', 'type Query'],
  ['recursive type', 'type A { a: A, b: [A!]! }'],
  // Names.
  ['type twice', 'type A { a: Int } type A { b: Int }'],
  ['type and interface twice', 'type A { a: Int } interface A { a: Int }'],
  ['field twice', 'type A { a: Int a: Int }'],
  ['field twice in interface', 'interface A { a: Int a: Int }'],
  ['field twice in input', 'input A { a: Int a: Int }'],
  ['enum value twice', 'enum E { A A }'],
  ['arg twice', 'type A { a(x: Int, x: Int): Int }'],
  ['arg twice in directive', 'directive @d(x: Int, x: Int) on OBJECT'],
  ['union member twice', 'union U = A | A type A { a: Int }'],
  ['field named like keyword', 'type type { type: type, enum: Int, query: Int, on: Int, true: Int, null: Int, fragment: Int }'],
  ['enum value true', 'enum E { true }'],
  ['enum value null', 'enum E { null }'],
  ['enum value false', 'enum E { false }'],
  ['underscore names', 'type _ { _: _ __a: Int } type __ { a: Int }'],
  ['long name', `type ${'A'.repeat(5000)} { ${'b'.repeat(5000)}: Int }`],
  ['unicode name', 'type Ünï { a: Int }'],
  ['digit name', 'type 1A { a: Int }'],
  ['dash name', 'type A-B { a: Int }'],
  // Descriptions.
  ['descriptions', `"""Type"""
type A {
  "field" a("arg" x: Int = 1, """block arg""" y: Int): Int
  """block field""" b: Int
}
"enum" enum E { "value" A """block value""" B }
"input" input In { "f" a: Int }
"union" union U = A
"iface" interface I { "f" a: Int }
"scalar" scalar S`],
  ['empty descriptions', 'type A { "" a: Int, """""" b: Int } "" enum E { "" A }'],
  ['block indent', 'type A {\n  """\n    Line one\n      indented\n    line three\n  """\n  a: Int\n}'],
  ['block tab indent', 'type A {\n\t"""\n\t\tone\n\t  two\n\t"""\n\ta: Int\n}'],
  ['block blank lines', 'type A {\n  """\n\n    a\n\n    b\n\n  """\n  a: Int\n}'],
  ['block crlf', 'type A {\r\n  """\r\n    one\r\n    two\r\n  """\r\n  a: Int\r\n}'],
  ['block cr only', 'type A {\r  """\r    one\r    two\r  """\r  a: Int\r}'],
  ['block escaped quotes', 'type A { """say \\"""hi\\"""""" a: Int }'],
  ['block trailing quote', 'type A { """a"\n""" a: Int }'],
  ['block unterminated', 'type A { """a: Int }'],
  ['block only whitespace', 'type A { """   """ a: Int }'],
  ['block first line text', 'type A { """first\n   second\n   third""" a: Int }'],
  ['description unicode', 'type A { "caf\\u00e9 \\u{1F600} \\uD83D\\uDE00 \\n \\t \\\\ \\" \\/ \\b \\f \\r" a: Int }'],
  ['description raw unicode', 'type A { "café 😀   \u0085" a: Int }'],
  ['description bad escape', 'type A { "\\q" a: Int }'],
  ['description lone surrogate', 'type A { "\\uD800" a: Int }'],
  ['description bad unicode', 'type A { "\\u12" a: Int }'],
  ['description newline', 'type A { "a\nb" c: Int }'],
  ['description unterminated', 'type A { "abc c: Int }'],
  ['description markup', 'type A { "<script>alert(1)</script> **bold** [x](javascript:1) <img src=x onerror=1>" a: Int }'],
  ['description long', `type A { "${'word '.repeat(2000)}" a: Int }`],
  ['description on enum value deprecated', 'enum E { "d" A @deprecated(reason: "<b>no</b>") }'],
  // Default values.
  ['defaults', `type Q {
  a(i: Int = 1, f: Float = 1.50, s: String = "x", b: Boolean = true, n: Int = null, e: E = A,
    l: [Int] = [1, 2, 3], o: In = {a: 1, b: [2]}, ne: [In] = [{a: 1}, {a: 2}], z: Int = -0, big: Int = 12345678901234567890,
    ex: Float = 1e10, ex2: Float = 1.5E-3, neg: Float = -1.0): Int
}
enum E { A }
input In { a: Int, b: [Int] }`],
  ['default empty', 'type Q { a(l: [Int] = [], o: In = {}): Int } input In { a: Int }'],
  ['default string escapes', 'type Q { a(s: String = "q\\"b\\\\n\\n\\t\\u0001\\u007f\\u0080\\u009f\\u00a0é😀\\u2028") : Int }'],
  ['default block string', 'type Q { a(s: String = """block""", t: String = """\n  two\n  lines\n  """, u: String = """a"b""", v: String = """ lead""", w: String = """ends\\\\""") : Int }'],
  ['default block long', `type Q { a(s: String = """${'long '.repeat(30)}""") : Int }`],
  ['default block escaped', 'type Q { a(s: String = """a\\"""b""") : Int }'],
  ['default block trailing slash', 'type Q { a(s: String = """a\\\\""") : Int }'],
  ['default block trailing quote', 'type Q { a(s: String = """a\\"""" ) : Int }'],
  ['default long list', `type Q { a(l: [Int] = [${Array.from({ length: 40 }, (_, i) => i * 1000).join(', ')}]): Int }`],
  ['default long object', `type Q { a(o: In = {${Array.from({ length: 12 }, (_, i) => `field${i}: ${i}0000`).join(', ')}}): Int } input In { a: Int }`],
  ['default nested long', `type Q { a(o: In = {a: [${Array.from({ length: 30 }, (_, i) => `{b: ${i}${i}${i}}`).join(', ')}], c: {d: [${Array.from({ length: 30 }, (_, i) => i * 7777).join(', ')}]}}): Int }`],
  ['default list of long strings', `type Q { a(l: [String] = ["${'x'.repeat(50)}", "${'y'.repeat(50)}"]): Int }`],
  ['default boundary 80', `type Q { a(l: [String] = ["${'x'.repeat(71)}"]): Int, b(l: [String] = ["${'x'.repeat(72)}"]): Int, c(l: [String] = ["${'x'.repeat(73)}"]): Int }`],
  ['default boundary 80 unicode', `type Q { a(l: [String] = ["${'é'.repeat(72)}"]): Int, b(l: [String] = ["${'😀'.repeat(36)}"]): Int, c(l: [String] = ["${'😀'.repeat(37)}"]): Int }`],
  ['default variable', 'type A { a(x: Int = $v): Int }'],
  ['default object duplicate', 'type A { a(x: In = {a: 1, a: 2}): Int } input In { a: Int }'],
  ['default object nested duplicate', 'type A { a(x: [In] = [{a: 1, b: {c: 1, c: 2}}]): Int } input In { a: Int }'],
  ['default on field', 'type A { a: Int = 1 }'],
  ['input default object duplicate', 'input I { a: In = {a: 1, a: 2} } input In { a: Int }'],
  ['default ill-typed', 'type A { a(x: Int = "no", y: [Int] = 5, z: In = 1): Int } input In { a: Int }'],
  ['default enum-like', 'type A { a(x: Int = FOO, y: String = true): Int }'],
  ['default number forms', 'type A { a(x: Int = 007): Int }'],
  ['default float forms', 'type A { a(x: Float = .5): Int }'],
  ['default minus', 'type A { a(x: Int = - 1): Int }'],
  ['default on input field', 'input I { a: Int = 1, b: String = "x" }'],
  ['directive arg object duplicate', 'directive @d(x: In) on OBJECT input In { a: Int } type A @d(x: {a: 1, a: 2}) { a: Int }'],
  ['directive arg variable', 'directive @d(x: Int) on OBJECT type A @d(x: $v) { a: Int }'],
  // Executable definitions in the document.
  ['query', 'type A { a: Int } query { a }'],
  ['query named', 'type A { a: Int } query Q($v: A) { a }'],
  ['anonymous operations twice', 'type A { a: Int } query { a } query { b }'],
  ['query unknown directive', 'query @nope { a }'],
  ['query field unknown directive', 'query { a @nope }'],
  ['query known directive', 'directive @d on QUERY query @d { a }'],
  ['query directive wrong place', 'directive @d on FIELD query @d { a }'],
  ['query skip', 'query { a @skip(if: true) @include(if: false) }'],
  ['query skip twice', 'query { a @skip(if: true) @skip(if: false) }'],
  ['query skip missing if', 'query { a @skip }'],
  ['query skip on query', 'query @skip(if: true) { a }'],
  ['mutation', 'directive @d on MUTATION mutation @d { a }'],
  ['subscription', 'directive @d on SUBSCRIPTION subscription @d { a }'],
  ['query variable std type', 'query ($v: Int) { a }'],
  ['query variable defined type', 'input I { a: Int } query ($v: [I!]) { a }'],
  ['query variable unknown type', 'query ($v: Unknown) { a }'],
  ['query variable directive', 'directive @d on VARIABLE_DEFINITION query ($v: Int @d) { a }'],
  ['query variable default dup', 'input I { a: Int } query ($v: I = {a: 1, a: 2}) { a }'],
  ['fragment', 'type A { a: Int } fragment F on A { a }'],
  ['fragment unknown type', 'fragment F on Unknown { a }'],
  ['fragment std type', 'fragment F on Int { a }'],
  ['fragment directive', 'directive @d on FRAGMENT_DEFINITION type A { a: Int } fragment F on A @d { a }'],
  ['fragment spread directive', 'directive @d on FRAGMENT_SPREAD type A { a: Int } fragment F on A { a } query { ...F @d }'],
  ['inline fragment', 'type A { a: Int } query { ... on A { a } ... { a } }'],
  ['inline fragment unknown', 'query { ... on Unknown { a } }'],
  ['inline fragment directive', 'directive @d on INLINE_FRAGMENT query { ... @d { a } }'],
  ['field args duplicate', 'query { a(x: 1, x: 2) }'],
  ['field args object duplicate', 'query { a(x: {a: 1, a: 2}) }'],
  ['field directive args duplicate', 'directive @d(x: Int) on FIELD query { a @d(x: 1, x: 2) }'],
  ['nested selection', 'type A { a: Int } query { a { b { c @nope } } }'],
  ['alias', 'query { x: a(y: 1) { b } }'],
  ['fragment variables', 'fragment F($x: Int) on Query { a }'],
  ['operation directive repeat', 'directive @d on QUERY query @d @d { a }'],
  ['query only', 'query Q { a }'],
  ['query description', '"desc" query Q { a }'],
  ['shorthand query', '{ a { b } }'],
  ['only fragment', 'fragment F on Q { a }'],
  // Syntax.
  ['empty braces', 'type A {}'],
  ['empty args', 'type A { a(): Int }'],
  ['empty input braces', 'input A {}'],
  ['empty enum braces', 'enum E {}'],
  ['empty list type', 'type A { a: [] }'],
  ['missing type', 'type A { a }'],
  ['missing colon', 'type A { a Int }'],
  ['missing brace', 'type A { a: Int'],
  ['extra brace', 'type A { a: Int } }'],
  ['union empty', 'union U ='],
  ['union leading pipe', 'union U = | A | B type A { a: Int } type B { b: Int }'],
  ['union trailing pipe', 'union U = A | type A { a: Int }'],
  ['enum with comma', 'enum E { A, B, C }'],
  ['commas everywhere', 'type A { a: Int,, b: Int, } ,'],
  ['comments', '# top\ntype A { # inline\n a: Int # end\n}\n# bottom'],
  ['only comment', '# only a comment'],
  ['bom', '﻿type Q { a: Int }'],
  ['nul', 'type A { a: Int } \u0000'],
  ['control char', 'type A { a: Int }\u0001'],
  ['unicode whitespace', 'type A { a: Int }'],
  ['line separator', 'type A { a: Int } type B { b: Int }'],
  ['unicode outside string', 'type A { a: Int } ©'],
  ['tabs and crlf', 'type A {\r\n\ta: Int\r\n}\r\n'],
  ['cr line numbers', 'type A {\r  a: Int\r  b(: Int\r}'],
  ['crlf line numbers', 'type A {\r\n  a: Int\r\n  b(: Int\r\n}'],
  ['lf line numbers', 'type A {\n  a: Int\n  b(: Int\n}'],
  ['syntax error on line 5', '\n\n\n\ntype A { a Int }'],
  ['syntax error at end', 'type A { a: Int }\n\n\n  type'],
  ['syntax error at eof', 'type A {\n  a: Int\n'],
  ['unexpected token first', '}'],
  ['bad token', 'type A { a: Int } @'],
  ['bad number', 'type A { a(x: Int = 1.) : Int }'],
  ['bad number 2', 'type A { a(x: Int = 1a) : Int }'],
  ['bad number 3', 'type A { a(x: Int = 00) : Int }'],
  ['spread', 'type A { a: Int } ...'],
  ['keyword as name', 'type on { a: Int }'],
  ['query keyword as type', 'type query { a: Int }'],
  ['extend without name', 'extend'],
  ['extend nothing', 'type A { a: Int } extend type A'],
  ['extend with nothing 2', 'extend scalar S'],
  ['extend schema nothing', 'extend schema'],
  ['repeatable on type', 'type A repeatable { a: Int }'],
  ['input implements', 'input I implements J { a: Int }'],
  ['directive def with args', 'directive @d(a: Int = 1 @x, b: [Int!]! = [1]) on FIELD'],
  ['directive def no at', 'directive d on FIELD'],
  ['type no name', 'type { a: Int }'],
  ['whitespace only', '   \n\t '],
  ['nbsp only', ' '],
  ['bom only', '﻿'],
  ['nel only', '\u0085'],
  ['zero width space only', '​'],
  ['mixed white space only', ' \t\u000b\u000c  　 ﻿\r\n'],
  ['single char', 'a'],
  ['two documents', 'type A { a: Int } type B { b: Int }'],
  // The kinds the fields name, and the root types.
  ['field kinds', 'scalar S interface I { a: Int } union U = O type O { a: Int } enum E { A } input In { a: Int } type Q { s: S, i: I, u: U, o: O, e: E, n(x: In, y: S): Int, l: [[U!]]! , int: Int, id: ID, introspection: __Type, kind: __TypeKind }'],
  ['field kinds of a defined std name', 'type Int { a: Int } type Q { n: Int, m: String } scalar ID'],
  ['roots by name', 'type Query { a: Int } type Mutation { a: Int } type Subscription { a: Int }'],
  ['root subscription by name', 'type Subscription { a: Int }'],
  ['root mutation by name', 'type Mutation { a: Int }'],
  ['roots by name of any kind', 'enum Query { A } scalar Mutation union Subscription = X type X { a: Int }'],
  ['roots by the schema', 'schema { query: A mutation: B subscription: C } type A { a: Int } type B { a: Int } type C { a: Int } type Query { a: Int } type Mutation { a: Int } type Subscription { a: Int }'],
  ['roots by the schema, one of them', 'schema { mutation: B } type B { a: Int } type Query { a: Int } type Subscription { a: Int }'],
  ['roots by an extension', 'type A { a: Int } type B { a: Int } type C { a: Int } extend schema { query: A mutation: B subscription: C }'],
  ['roots by the schema and an extension', 'schema { query: A } extend schema { query: B mutation: C } type A { a: Int } type B { a: Int } type C { a: Int }'],
  ['roots by an extension before the schema', 'extend schema { query: B } schema { query: A } type A { a: Int } type B { a: Int }'],
  ['roots by name win over an extension', 'type A { a: Int } type Query { a: Int } extend schema { query: A subscription: A }'],
  ['roots by the schema, std names', 'schema { query: Int mutation: String subscription: __Type }'],
  // Rules, each in the kinds of definition and extension it covers.
  ['two schemas, other operations', 'schema { query: Q } schema { mutation: Q } type Q { a: Int }'],
  ['two schemas, no operations', 'schema @d schema @d directive @d on SCHEMA'],
  ['extend input missing', 'extend input I { a: Int }'],
  ['extend input of an object', 'type I { a: Int } extend input I { b: Int }'],
  ['extend interface of an input', 'input I { a: Int } extend interface I { b: Int }'],
  ['extend union of an enum', 'enum U { A } extend union U = A'],
  ['extend enum of a union', 'union E = A type A { a: Int } extend enum E { B }'],
  ['extend scalar of an object', 'type S { a: Int } extend scalar S @d directive @d on SCALAR'],
  ['extend object of a scalar', 'scalar S extend type S { a: Int }'],
  ['extend interface duplicate field', 'interface I { a: Int } extend interface I { a: Int }'],
  ['extend interface duplicate argument', 'interface I { a: Int } extend interface I { b(x: Int, x: Int): Int }'],
  ['extend object duplicate argument', 'type A { a: Int } extend type A { b(x: Int, x: Int): Int }'],
  ['object duplicate argument', 'type A { b(x: Int, x: Int): Int }'],
  ['interface duplicate argument', 'interface A { b(x: Int, x: Int): Int }'],
  ['object duplicate field only', 'type A { a: Int a: Int }'],
  ['interface duplicate field only', 'interface A { a(x: Int): Int a(y: Int): Int }'],
  ['interface extension duplicate field only', 'interface A { a: Int } extend interface A { a(x: Int): Int }'],
  ['extend schema unknown directive', 'type Q { a: Int } schema { query: Q } extend schema @nope'],
  ['extend schema unknown type', 'extend schema { query: Missing }'],
  ['extend schema std type', 'extend schema { query: Int }'],
  ['extend scalar unknown directive', 'scalar S extend scalar S @nope'],
  ['extend object unknown directive', 'type A { a: Int } extend type A @nope'],
  ['extend object unknown type', 'type A { a: Int } extend type A { b: Missing }'],
  ['extend object unknown argument type', 'type A { a: Int } extend type A { b(x: Missing): Int }'],
  ['extend object unknown interface', 'type A { a: Int } extend type A implements Missing'],
  ['extend interface unknown directive', 'interface A { a: Int } extend interface A @nope'],
  ['extend interface unknown type', 'interface A { a: Int } extend interface A { b: Missing }'],
  ['extend interface unknown interface', 'interface A { a: Int } extend interface A implements Missing'],
  ['extend union unknown directive', 'union U = A type A { a: Int } extend union U @nope'],
  ['extend union unknown member', 'union U = A type A { a: Int } extend union U = Missing'],
  ['extend enum unknown directive', 'enum E { A } extend enum E @nope'],
  ['extend enum value unknown directive', 'enum E { A } extend enum E { B @nope }'],
  ['extend input unknown directive', 'input I { a: Int } extend input I @nope'],
  ['extend input unknown type', 'input I { a: Int } extend input I { b: Missing }'],
  ['extend input field unknown directive', 'input I { a: Int } extend input I { b: Int @nope }'],
  ['extend input default duplicate', 'input In { a: Int } input I { a: Int } extend input I { b: In = {a: 1, a: 2} }'],
  ['extend object field directive place', 'type A { a: Int } extend type A { b: Int @skip(if: true) }'],
  ['directive twice across extensions', 'directive @d on INTERFACE interface I @d { a: Int } extend interface I @d'],
  ['directive twice across union extensions', 'directive @d on UNION union U @d = A type A { a: Int } extend union U @d'],
  ['directive twice across enum extensions', 'directive @d on ENUM enum E @d { A } extend enum E @d'],
  ['directive twice across input extensions', 'directive @d on INPUT_OBJECT input I @d { a: Int } extend input I @d'],
  ['directive twice across scalar extensions', 'directive @d on SCALAR scalar S @d extend scalar S @d'],
  ['directive twice across schema extensions', 'directive @d on SCHEMA schema @d { query: Q } extend schema @d type Q { a: Int }'],
  ['directive on arguments twice', 'directive @d on ARGUMENT_DEFINITION type A { a(x: Int @d @d): Int }'],
  ['directive on enum value twice', 'directive @d on ENUM_VALUE enum E { A @d @d }'],
  ['directive on input field twice', 'directive @d on INPUT_FIELD_DEFINITION input I { a: Int @d @d }'],
  ['directive on field twice', 'directive @d on FIELD_DEFINITION type A { a: Int @d @d }'],
  ['directive on every place, each once and not repeated', 'directive @d on FIELD_DEFINITION | ARGUMENT_DEFINITION | ENUM_VALUE | INPUT_FIELD_DEFINITION type A { a(x: Int @d): Int @d } enum E { A @d B @d } input I { a: Int @d b: Int @d }'],
  ['directive on type but not its field', 'directive @d on OBJECT type A @d { a: Int @d }'],
  ['directive on argument not field', 'directive @d on ARGUMENT_DEFINITION type A { a(x: Int): Int @d }'],
  ['directive on input field not argument', 'directive @d on INPUT_FIELD_DEFINITION type A { a(x: Int @d): Int }'],
  ['directive on enum value not enum', 'directive @d on ENUM_VALUE enum E @d { A }'],
  ['directive on scalar not object', 'directive @d on SCALAR type A @d { a: Int }'],
  ['directive on interface not object', 'directive @d on INTERFACE type A @d { a: Int }'],
  ['directive on union not enum', 'directive @d on UNION enum E @d { A }'],
  ['directive on input object not object', 'directive @d on INPUT_OBJECT type A @d { a: Int }'],
  ['directive on object not interface', 'directive @d on OBJECT interface A @d { a: Int }'],
  ['directive on enum not union', 'directive @d on ENUM union U @d = A type A { a: Int }'],
  ['directive on schema not object', 'directive @d on SCHEMA type A @d { a: Int }'],
  ['directive on object not schema', 'directive @d on OBJECT schema @d { query: Q } type Q { a: Int }'],
  ['directive on field definition not argument', 'directive @d on FIELD_DEFINITION type A { a(x: Int @d): Int }'],
  ['query directives on every place', 'directive @d on QUERY | MUTATION | SUBSCRIPTION | FIELD | FRAGMENT_DEFINITION | FRAGMENT_SPREAD | INLINE_FRAGMENT | VARIABLE_DEFINITION fragment F on Q @d { a @d ...G @d ... @d { a } ... on Q @d { a } } query ($v: Int @d) @d { a } mutation @d { a } subscription @d { a } type Q { a: Int }'],
  ['query directive on mutation not query', 'directive @d on QUERY mutation @d { a }'],
  ['query directive on subscription not mutation', 'directive @d on MUTATION subscription @d { a }'],
  ['query directive on query not subscription', 'directive @d on SUBSCRIPTION query @d { a }'],
  ['query directive on variable not field', 'directive @d on FIELD query ($v: Int @d) { a }'],
  ['query directive on fragment not inline', 'directive @d on FRAGMENT_DEFINITION type A { a: Int } query { ... on A @d { a } }'],
  ['query directive on spread not fragment', 'directive @d on FRAGMENT_SPREAD fragment F on Q @d { a } type Q { a: Int }'],
  ['query directive on inline not spread', 'directive @d on INLINE_FRAGMENT query { ...F @d } fragment F on Q { a } type Q { a: Int }'],
  ['query directive on field not inline', 'directive @d on INLINE_FRAGMENT query { a @d }'],
  ['fragment unknown directive', 'fragment F on Q @nope { a } type Q { a: Int }'],
  ['spread unknown directive', 'query { ...F @nope } fragment F on Q { a } type Q { a: Int }'],
  ['inline unknown directive', 'query { ... @nope { a } }'],
  ['inline known type', 'type Q { a: Int } query { ... on Q { a } }'],
  ['variable directive twice', 'directive @d on VARIABLE_DEFINITION query ($v: Int @d @d) { a }'],
  ['field directive twice', 'directive @d on FIELD query { a @d @d }'],
  ['fragment directive twice', 'directive @d on FRAGMENT_DEFINITION fragment F on Q @d @d { a } type Q { a: Int }'],
  ['spread directive twice', 'directive @d on FRAGMENT_SPREAD query { ...F @d @d } fragment F on Q { a } type Q { a: Int }'],
  ['inline directive twice', 'directive @d on INLINE_FRAGMENT query { ... @d @d { a } }'],
  ['operation directive twice', 'directive @d on QUERY query @d @d { a }'],
  ['operation directive repeatable across operations', 'directive @d on QUERY query A @d { a } query B @d { a }'],
  ['directive arg unknown on query', 'directive @d(x: Int) on QUERY query @d(y: 1) { a }'],
  ['directive arg missing on query', 'directive @d(x: Int!) on QUERY query @d { a }'],
  ['directive arg object duplicate on query', 'directive @d(x: In) on QUERY input In { a: Int } query @d(x: {a: 1, a: 2}) { a }'],
  ['field arg list of objects duplicate', 'input In { a: Int } query { a(x: [{a: 1}, {a: 1, a: 2}]) }'],
  ['field arg object nested list duplicate', 'query { a(x: {a: [{b: 1, b: 2}]}) }'],
  ['field arg object twice in a list, no duplicate', 'query { a(x: [{a: 1}, {a: 2}], y: {a: {a: 1}}) }'],
  ['variable default list duplicate', 'input In { a: Int } query ($v: [In] = [{a: 1, a: 2}]) { a }'],
  ['variable default nested', 'input In { a: Int } query ($v: [In] = [{a: 1}, {a: [{a: 2}]}]) { a }'],
  ['arg default list of objects duplicate', 'input In { a: Int } type A { a(x: [In] = [{a: 1, a: 2}]): Int }'],
  ['arg default nested no duplicate', 'input In { a: Int } type A { a(x: [In] = [{a: 1}, {a: [{a: 2}]}]): Int }'],
  ['input field default object duplicate nested', 'input In { a: Int } input I { a: [In] = [{a: 1}, {a: 1, a: 2}] }'],
  ['directive definition arg default duplicate', 'input In { a: Int } directive @d(x: In = {a: 1, a: 2}) on OBJECT'],
  ['directive definition arg default list duplicate', 'input In { a: Int } directive @d(x: [In] = [{a: 1, a: 2}]) on OBJECT'],
  ['directive definition arg directive', 'directive @e on ARGUMENT_DEFINITION directive @d(x: Int @e) on OBJECT'],
  ['directive definition arg unknown directive', 'directive @d(x: Int @nope) on OBJECT'],
  ['directive definition arg deprecated', 'directive @d(x: Int @deprecated(reason: "no")) on OBJECT'],
  ['directive definition arg deprecated int', 'directive @d(x: Int @deprecated(reason: 1)) on OBJECT'],
  ['directive arg deprecation error first, then a field', 'type A { a: Int @deprecated(reason: 1) }\ndirective @d(x: Int @deprecated(reason: 2)) on OBJECT'],
  ['directive arg deprecation error after a scalar', 'directive @d(x: Int @deprecated(reason: 2)) on OBJECT\nscalar S @specifiedBy(url: 1)'],
  ['implements unknown on interface', 'interface A implements Missing { a: Int }'],
  ['union unknown member', 'union U = A | Missing type A { a: Int }'],
  ['union std member', 'union U = Int | String'],
  ['arg of directive def std type', 'directive @d(x: Int, y: __Type, z: [ID!]) on OBJECT'],
  ['arg of directive def unknown type', 'directive @d(x: [Missing!]) on OBJECT'],
  // `apollo-parser` leaves a part out without an error where `graphql-js` has one.
  ['argument without colon', 'type A { a: Int @d(x) } directive @d(x: Int) on FIELD_DEFINITION'],
  ['argument name twice', 'type A { a: Int @d(x x: 1) } directive @d(x: Int) on FIELD_DEFINITION'],
  ['argument value twice', 'directive @d(x: Int) on FIELD_DEFINITION type A { a: Int @d(x: 1 2) }'],
  ['argument deprecated reason twice', 'type A { a: Int @deprecated(reason reason: "x") }'],
  ['object field without colon', 'type A { a(x: In = {a}): Int } input In { a: Int }'],
  ['object field name twice', 'type A { a(x: In = {a a: 1}): Int } input In { a: Int }'],
  ['object field keyword', 'type A { a(x: In = {enum a: 1}): Int } input In { a: Int }'],
  ['schema root without type', 'type Q { a: Int } schema { query: }'],
  ['schema root without colon', 'type Q { a: Int } schema { query Q }'],
  ['schema without braces', 'directive @d on SCHEMA schema @d'],
  ['schema extension without braces', 'directive @d on SCHEMA extend schema @d'],
  ['schema empty braces', 'schema { }'],
  ['schema extension empty braces', 'directive @d on SCHEMA extend schema @d {}'],
  ['schema extension only braces', 'extend schema { }'],
  ['query argument without colon', 'query { a(x) }'],
  // Places `graphql-js` is more lenient, or newer: its 17 reads descriptions
  // before an operation, a fragment and a variable, and directives on a directive.
  ['extend comma', 'extend , type A { b: Int } type A { a: Int }'],
  ['description comma', '"d" , type A { a: Int }'],
  ['description before fragment', 'type A { a: Int } "d" fragment F on A { a }'],
  ['description before variable', 'query Q("d" $v: Int) { a }'],
  ['description before shorthand', '"d" { a }'],
  ['description before name', '"d" a'],
  ['two descriptions', '"a" "b" type A { a: Int }'],
  ['description at end', 'type A { a: Int } "d"'],
  ['extend at end', 'type A { a: Int } extend'],
  ['extend at start then string', 'extend\n\n"x"\ntype B {\n  b: Int\n}'],
  ['extend at start then end', 'extend\n\n\n'],
  ['extend then string on the next line', 'type A { a: Int }\nextend\n"x" type B'],
  ['extend then comment then string', 'type A { a: Int }\nextend # a note\n# another\n\n"x" type B'],
  ['extend then end after comment', 'type A { a: Int }\nextend # a note\n\n# another\n'],
  ['extend then comment with cr', 'type A { a: Int }\r\nextend # a note\r\n"x" type B'],
  ['description then comment then string', '"a" # note\n"b" type A { a: Int }'],
  ['description then comment then name', '"a" # note\nfoo'],
  ['description then comment then punctuation', '"a" # note\n{ a }'],
  ['description then commas then punctuation', '"a"\n,\n, ( a }'],
  ['description on the line before a name', 'type A { a: Int }\n"a"\n\n\nfoo'],
  ['description with bom after', '"a" ﻿foo'],
  ['description then underscore name', '"a"\n_foo'],
  ['description then digit', '"a" 1'],
  ['extend then string', 'type A { a: Int } extend "x" type B'],
  ['unterminated string line 2', 'type A {\n  "oops a: Int\n  b: Int\n}'],
  ['unterminated string crlf', 'type A {\r\n  "oops a: Int\r\n  b: Int\r\n}'],
  ['unterminated string cr', 'type A {\r  "oops a: Int\r  b: Int\r}'],
  ['unterminated block line 2', 'type A {\n  """oops\n  a: Int\n  b: Int\n}\n'],
  ['unterminated block no newline', 'type A { """oops a: Int }'],
]
