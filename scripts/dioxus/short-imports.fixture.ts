// A stand-in for the main module dx writes and the script that holds its glue.
export const GLUE = './app_bg.js'
export const SPLIT = './__wasm_split.js'
export const FIRST = '__wbg_first_0123456789abcdef'
export const SECOND = '__wbindgen_second_0000000000000001'
export const LOAD = '__wasm_split_load_tool_00ff_ToolEntry'

const IMPORTS: ReadonlyArray<readonly [string, string]> = [
  [GLUE, FIRST],
  [GLUE, SECOND],
  [SPLIT, LOAD],
]

// A length of under 16,384 as the binary format writes it.
const length = (value: number): Array<number> => (value < 128 ? [value] : [(value % 128) + 128, value >> 7])
const text = (value: string): Array<number> => [value.length, ...Buffer.from(value)]
const vector = (entries: Array<Array<number>>): Array<number> => [entries.length, ...entries.flat()]
const section = (id: number, body: Array<number>): Array<number> => [id, ...length(body.length), ...body]

/** A module whose `main` adds up what its three imports, of `kind`, return. */
export const moduleBytes = (kind = 0): Buffer =>
  Buffer.from([
    // "\0asm", version 1.
    0,
    97,
    115,
    109,
    1,
    0,
    0,
    0,
    // One type: () -> i32.
    ...section(1, vector([[0x60, 0, 1, 0x7f]])),
    ...section(2, vector(IMPORTS.map(([module, name]) => [...text(module), ...text(name), kind, 0]))),
    ...section(3, vector([[0]])),
    ...section(7, vector([[...text('main'), 0, IMPORTS.length]])),
    // call 0, call 1, add, call 2, add.
    ...section(10, vector([[10, 0, 0x10, 0, 0x10, 1, 0x6a, 0x10, 2, 0x6a, 0x0b]])),
  ])

/** The glue as dx writes it: an object of import modules, then the URL of the main module `main`. */
export const gluedScript = (main: string): string =>
  `imports={"${GLUE}":{__proto__:null,${FIRST}:function(){return 1},${SECOND}:()=>2},` +
  `"${SPLIT}":{${LOAD}:()=>4}};main="/./assets/${main}"`
