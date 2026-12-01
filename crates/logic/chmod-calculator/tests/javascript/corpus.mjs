// The answers of `main`'s `src/utils/chmod-calculator.ts` that logic-chmod-calculator
// is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/chmod-calculator/tests/javascript/corpus.mjs > crates/logic/chmod-calculator/tests/javascript/corpus.json
import {
  digitToPermission,
  isValidOctal,
  isValidSymbolic,
  octalToState,
  permissionToDigit,
  stateToDescription,
  stateToOctal,
  stateToSymbolic,
  symbolicToState,
} from '../../../../../src/utils/chmod-calculator.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

const OCTAL_ALPHABET = ['0', '1', '7', '8', '9', '5', 'a', ' ', '\n', '+', '-', '٧', '😀', '７']
const SYMBOLIC_ALPHABET = ['r', 'w', 'x', '-', '-', 'R', 'X', 's', 't', ' ', '\n', '😀', 'ｒ']

// Every valid input, then where JavaScript and Rust could differ: lengths, which
// characters count as a digit or a letter, and trailing line breaks.
const octals = []
for (let n = 0; n < 512; n += 1) octals.push(n.toString(8).padStart(3, '0'))
octals.push('', '9', '75', '7777', '0755', '888', 'abc', '77\n', '\n77', ' 77', '77 ', '٧٧٧', '７７７', '😀', '7😀')
const symbolics = []
for (let n = 0; n < 512; n += 1) {
  const bits = n.toString(2).padStart(9, '0')
  symbolics.push([...bits].map((bit, at) => (bit === '1' ? 'rwx'[at % 3] : '-')).join(''))
}
symbolics.push('', 'rwx', 'abcdefghi', 'rwxrwxrw', 'rwxrwxrwxr', 'rwxrwxrwx\n', '\nrwxrwxrw', 'wrxwrxwrx', 'RWXRWXRWX', 'rwxrwxrwx ', '😀😀😀😀😀😀😀😀😀', 'rwxrwxrw😀')
for (let i = 0; i < 400; i += 1) {
  const length = 1 + next(11)
  let octal = ''
  let symbolic = ''
  for (let j = 0; j < length; j += 1) octal += OCTAL_ALPHABET[next(OCTAL_ALPHABET.length)]
  for (let j = 0; j < length; j += 1) symbolic += SYMBOLIC_ALPHABET[next(SYMBOLIC_ALPHABET.length)]
  octals.push(octal)
  symbolics.push(symbolic)
}
// Length-correct strings with one wrong character, the likeliest near miss.
for (let at = 0; at < 3; at += 1) for (const wrong of ['8', 'a', ' ', '-']) octals.push('755'.slice(0, at) + wrong + '755'.slice(at + 1))
for (let at = 0; at < 9; at += 1) for (const wrong of ['x', 'w', 'r', '?', ' ']) symbolics.push('rwxr-xr-x'.slice(0, at) + wrong + 'rwxr-xr-x'.slice(at + 1))

// A state as nine 0 and 1 in the grid's order: owner, group, other, each read, write, execute.
const bits = (state) =>
  state === null
    ? null
    : ['owner', 'group', 'other']
        .flatMap((group) => ['read', 'write', 'execute'].map((perm) => (state[group][perm] ? '1' : '0')))
        .join('')
const states = [...new Set(octals.filter(isValidOctal))].map(octalToState)
const digits = Array.from({ length: 64 }, (_, digit) => digit)

const corpus = {
  octals: octals.map((input) => ({ input, valid: isValidOctal(input), state: bits(octalToState(input)) })),
  symbolics: symbolics.map((input) => ({ input, valid: isValidSymbolic(input), state: bits(symbolicToState(input)) })),
  states: states.map((state) => ({
    state: bits(state),
    octal: stateToOctal(state),
    symbolic: stateToSymbolic(state),
    description: stateToDescription(state),
  })),
  digits: digits.map((digit) => ({
    digit,
    permission: bits({ owner: digitToPermission(digit), group: {}, other: {} }).slice(0, 3),
    back: permissionToDigit(digitToPermission(digit)),
  })),
}
const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(
  `{"octals":[\n${lines(corpus.octals)}\n],\n"symbolics":[\n${lines(corpus.symbolics)}\n],\n"states":[\n${lines(corpus.states)}\n],\n"digits":[\n${lines(corpus.digits)}\n]}`,
)
