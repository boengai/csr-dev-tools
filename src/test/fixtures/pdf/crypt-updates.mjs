// Appends an incremental update to a qpdf-encrypted plain.pdf, to make a file
// that qpdf can't write itself. See README.md for the commands.
//
//   none-filter  adds a crypt filter /ClearCF with /CFM /None to /CF, and
//                redefines page 1's content stream as clear bytes that name it
//                in a /DecodeParms dictionary.
//   none-default adds the same /ClearCF filter, makes it the /StmF default,
//                and redefines both pages' content streams as clear bytes.
//   none-default-unused
//                the same, but each of the two streams names /ClearCF itself
//                in a /DecodeParms dictionary, so neither takes the default.
//   bad-length   redefines page 1's content stream as its own AES ciphertext
//                without the last byte, which is no whole number of blocks.
import { readFileSync, writeFileSync } from 'node:fs'

const [, , mode, input, output, contentFile, secondContentFile] = process.argv
const PAGE_ONE = 6
const PAGE_TWO = 8
const base = readFileSync(input)
const text = base.toString('latin1')
const trailer = text.slice(text.lastIndexOf('trailer'))
const dict = /trailer\s*<<([\s\S]*?)>>\s*startxref/.exec(trailer)[1]
const prev = /startxref\s+(\d+)/.exec(trailer)[1]
const size = /\/Size (\d+)/.exec(dict)[1]
const encrypt = Number(/\/Encrypt (\d+) 0 R/.exec(dict)[1])

/** The text between `N 0 obj` and its `endobj`. */
const objectBody = (number) => new RegExp(`\\n${number} 0 obj\\n([\\s\\S]*?)\\nendobj`).exec(text)[1]

const stream = (entries, data) =>
  Buffer.concat([
    Buffer.from(`<< /Length ${data.length} ${entries} >>\nstream\n`, 'latin1'),
    data,
    Buffer.from('\nendstream', 'latin1'),
  ])

const withClearFilter = () => objectBody(encrypt).replace('/CF << ', '/CF << /ClearCF << /CFM /None >> ')
const withClearDefault = () => withClearFilter().replace('/StmF /StdCF', '/StmF /ClearCF')

const namesClearFilter = '/Filter /Crypt /DecodeParms << /Type /CryptFilterDecodeParms /Name /ClearCF >>'

const updates = {
  'none-filter': () => [
    [PAGE_ONE, stream(namesClearFilter, readFileSync(contentFile))],
    [encrypt, Buffer.from(withClearFilter(), 'latin1')],
  ],
  'none-default': () => [
    [PAGE_ONE, stream('', readFileSync(contentFile))],
    [PAGE_TWO, stream('', readFileSync(secondContentFile))],
    [encrypt, Buffer.from(withClearDefault(), 'latin1')],
  ],
  'none-default-unused': () => [
    [PAGE_ONE, stream(namesClearFilter, readFileSync(contentFile))],
    [PAGE_TWO, stream(namesClearFilter, readFileSync(secondContentFile))],
    [encrypt, Buffer.from(withClearDefault(), 'latin1')],
  ],
  'bad-length': () => {
    const [, length, data] = /\/Length (\d+) >>\nstream\n([\s\S]*)endstream/.exec(objectBody(PAGE_ONE))
    const ciphertext = Buffer.from(data, 'latin1').subarray(0, Number(length) - 1)
    return [[PAGE_ONE, stream('/Filter /FlateDecode', ciphertext)]]
  },
}

const parts = [base]
const offsets = []
let offset = base.length
for (const [number, body] of updates[mode]()) {
  const object = Buffer.concat([Buffer.from(`\n${number} 0 obj\n`, 'latin1'), body, Buffer.from('\nendobj', 'latin1')])
  offsets.push([number, offset + 1])
  offset += object.length
  parts.push(object)
}

const keep = dict
  .replace(/\/Size \d+/, '')
  .replace(/\/Prev \d+/, '')
  .trim()
const entries = offsets.map(([number, at]) => `${number} 1\n${String(at).padStart(10, '0')} 00000 n \n`).join('')
parts.push(
  Buffer.from(
    `\nxref\n${entries}trailer << ${keep} /Size ${size} /Prev ${prev} >>\nstartxref\n${offset + 1}\n%%EOF\n`,
    'latin1',
  ),
)
writeFileSync(output, Buffer.concat(parts))
