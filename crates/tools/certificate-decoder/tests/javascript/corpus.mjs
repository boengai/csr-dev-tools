// The answers of `main`'s Certificate Decoder that tool-certificate-decoder is held to
// (src/tests/javascript.rs). `main` computes its rows in `CertificateDecoder.tsx`, over
// `src/utils/certificate-decoder.ts` (size, private key and PEM checks, names, validity) and its
// `certificate` wasm package; main.mjs loads those as they are, with the clock fixed at NOW.
// Regenerate the corpus with Node, from a checkout of this repository and one of `main`:
//   (in `main`) wasm-pack build wasm/crates/certificate --target nodejs --out-dir /tmp/pkg-certificate
//   node crates/tools/certificate-decoder/tests/javascript/corpus.mjs /tmp/pkg-certificate <main> \
//     > crates/tools/certificate-decoder/tests/javascript/corpus.json
// The certificates of `openssl` are made anew each time (keys are random), so a regenerated corpus
// differs in them and in nothing else; every other source is drawn from a generator seeded
// with 124. Each case keeps the rows `main` made (label, value, whether the row has a Copy, and
// what the Copy takes when it is not the value) and what `notices` said of them, or the
// message it failed with. `huge` holds the sources too long to keep: `prefix` and then `unit` written `times` over.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, readdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { certificate, pem, seq, nul, tlv, oid, name, extension, explicit, bool, octets, uint, bits } from './asn1.mjs'
import { loadMain, NOW } from './main.mjs'
import { drawn } from './mutate.mjs'
import * as P from './pieces.mjs'

const [wasmPackage, mainCheckout] = process.argv.slice(2)
const main = await loadMain(mainCheckout, wasmPackage)
const { rand, below, pick, flips, deep } = drawn(124)

const sources = new Set()
const add = (...texts) => texts.forEach((text) => sources.add(text))
const build = (options, envelope) => pem(certificate(options), envelope)
const single = (attributes) => name(...attributes.map((attribute) => [attribute]))
const read = (path) => readFileSync(path, 'utf8')

// The certificates of the journeys (`e2e/certificate-decoder.spec.ts`) and the logic crate's fixtures.
const spec = read(join(mainCheckout, 'e2e/certificate-decoder.spec.ts'))
const journeys = [...spec.matchAll(/`(-----BEGIN CERTIFICATE-----[\s\S]*?-----END CERTIFICATE-----)`/g)].map((m) => m[1])
const FIXTURES = 'crates/logic/certificate/tests/fixtures'
const fixtures = readdirSync(FIXTURES).filter((file) => file.endsWith('.pem')).map((file) => read(join(FIXTURES, file)))
add(...journeys, ...fixtures)

// What `openssl` makes: real keys of each kind, chains and long SAN lists.
const directory = mkdtempSync(join(tmpdir(), 'certificate-corpus-'))
const run = (...args) => execFileSync('openssl', args, { cwd: directory, stdio: ['ignore', 'pipe', 'ignore'] })
const issue = (file, keyArgs, subject, extra = []) => {
  run('req', '-x509', '-newkey', keyArgs[0], ...keyArgs.slice(1), '-nodes', '-keyout', `${file}.key`, '-out', `${file}.pem`, '-days', '30', '-subj', subject, ...extra)
  return read(join(directory, `${file}.pem`))
}
const KEYS = [['rsa:1024'], ['rsa:2048'], ['rsa:3072'], ['rsa:4096'], ['ec', '-pkeyopt', 'ec_paramgen_curve:P-256'],
  ['ec', '-pkeyopt', 'ec_paramgen_curve:P-384'], ['ec', '-pkeyopt', 'ec_paramgen_curve:P-521'],
  ['ec', '-pkeyopt', 'ec_paramgen_curve:secp256k1'], ['ec', '-pkeyopt', 'ec_paramgen_curve:brainpoolP256r1'], ['ed25519'], ['ed448']]
KEYS.forEach((key, i) => add(issue(`k${i}`, key, '/CN=openssl.example/O=Test, Inc./C=US', ['-addext', 'subjectAltName=DNS:a.example,IP:10.0.0.1,email:a@b.example'])))
for (const count of [10, 120, 700, 1600]) {
  const names = Array.from({ length: count }, (_, i) => `DNS:host-${i}.example.com`).join(',')
  add(issue(`san${count}`, ['rsa:2048'], '/CN=many.example', ['-addext', `subjectAltName=${names}`]))
}
issue('ca', ['ec', '-pkeyopt', 'ec_paramgen_curve:P-256'], '/CN=Test CA/O=Chain', ['-addext', 'basicConstraints=critical,CA:TRUE,pathlen:1', '-addext', 'keyUsage=critical,keyCertSign,cRLSign'])
run('req', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:P-256', '-nodes', '-keyout', 'leaf.key', '-out', 'leaf.csr', '-subj', '/CN=leaf.example/OU=Leaf')
{
  const extfile = join(directory, 'leaf.ext')
  execFileSync('sh', ['-c', `printf 'subjectAltName=DNS:leaf.example\\nextendedKeyUsage=serverAuth,clientAuth,codeSigning,emailProtection,timeStamping,OCSPSigning,1.2.3.4\\nkeyUsage=digitalSignature,keyEncipherment,keyAgreement,dataEncipherment,nonRepudiation\\nauthorityInfoAccess=OCSP;URI:http://ocsp.example\\ncrlDistributionPoints=URI:http://crl.example/a.crl\\ncertificatePolicies=2.23.140.1.2.1\\nsubjectKeyIdentifier=hash\\nauthorityKeyIdentifier=keyid,issuer\\n' > '${extfile}'`])
  run('x509', '-req', '-in', 'leaf.csr', '-CA', 'ca.pem', '-CAkey', 'ca.key', '-set_serial', '0x7fedcba9876543210fedcba9876543210fedcba', '-days', '365', '-extfile', extfile, '-out', 'leaf.pem')
  add(read(join(directory, 'ca.pem')), read(join(directory, 'leaf.pem')))
  add(`${read(join(directory, 'leaf.pem'))}${read(join(directory, 'ca.pem'))}`)
}

// Certificates built piece by piece: one odd piece at a time in a plain certificate, then the pieces together.
const PLAIN = { subject: single([['CN', 'plain']]), issuer: single([['CN', 'plain']]) }
for (const attributes of P.NAMES) add(build({ subject: single(attributes), issuer: single(attributes.slice().reverse()) }))
for (const rdns of P.MULTI_VALUED) add(build({ subject: name(...rdns), issuer: name(...rdns.toReversed()) }))
for (const validity of P.VALIDITIES) add(build({ validity: seq(...validity) }))
for (const serial of P.SERIALS) add(build({ serial: tlv(0x02, Buffer.from(serial, 'hex')) }))
for (const key of [...P.KEYS.rsa, ...P.KEYS.rsaOdd, ...P.KEYS.ec, ...P.KEYS.ecOdd, ...P.KEYS.other]) add(build({ key }))
for (const signature of P.SIGNATURES) {
  add(build({ signature }), build({ signature, outer: P.SIGNATURES[1] }), build({ outer: signature }))
}
for (const group of [P.SANS, P.KEY_USAGES, P.EKUS, P.BASIC, P.IDENTIFIERS, P.OTHERS]) {
  for (const one of group) add(build({ extensions: [one] }))
  for (let i = 0; i < 12; i += 1) add(build({ extensions: Array.from({ length: 1 + below(5) }, () => pick(group)) }))
}
const everyKind = [P.SANS, P.KEY_USAGES, P.EKUS, P.BASIC, P.IDENTIFIERS, P.OTHERS]
for (let i = 0; i < 60; i += 1) add(build({ extensions: Array.from({ length: 1 + below(8) }, () => pick(pick(everyKind))) }))
add(build({ extensions: [] }), build({ extensions: null }), build({ version: Buffer.alloc(0), extensions: null }))
for (const version of ['00', '01', '02', '03', '04', 'ff']) add(build({ version: explicit(0, tlv(0x02, Buffer.from(version, 'hex'))) }))
add(build({ version: explicit(0, nul()) }), build({ version: explicit(1, tlv(0x02, [2])) }), build({ version: explicit(0, tlv(0x02, [2, 2])) }))
add(build({ key: P.KEYS.rsa[10], issuer: single([]), subject: single([]), extensions: [P.SANS[0]] }))

// A real shape to damage: cut anywhere, a byte changed, bytes after it, a length that lies.
const BASE = certificate({
  subject: single([['CN', 'base.example'], ['O', 'Base']]), issuer: single([['CN', 'ca.example']]), key: P.KEYS.rsa[8],
  extensions: [P.SANS[0], P.KEY_USAGES[0], P.BASIC[3], P.IDENTIFIERS[0], P.EKUS[7], P.OTHERS[0]],
})
add(pem(BASE))
for (let end = 0; end < BASE.length; end += 5) add(pem(BASE.subarray(0, end)))
for (const copy of flips(BASE, 350)) add(pem(copy))
for (const tail of ['', '00', '0000', '30', '3000', 'ff'.repeat(20), '30820001', '0a0a0a0a']) add(pem(Buffer.concat([BASE, Buffer.from(tail, 'hex')])))
for (const prefix of [[0x30, 0x80], [0x30, 0x81, 0x05], [0x30, 0x84, 0x00, 0x00, 0x00, 0x05], [0x30, 0x88, 0, 0, 0, 0, 0, 0, 0, 5], [0x30, 0x89, 1, 0, 0, 0, 0, 0, 0, 0, 0], [0x31, 0x03], [0x10, 0x03], [0x70, 0x00]]) {
  add(pem(Buffer.concat([Buffer.from(prefix), BASE.subarray(2)])), pem(Buffer.concat([Buffer.from(prefix), BASE])))
}

// Nesting: in each place a certificate has to read something, and past any limit a reader has.
for (const depth of [1, 5, 10, 20, 30, 40, 49, 50, 51, 52, 64, 100, 200, 1000, 3000]) {
  const nest = deep(depth)
  add(
    build({ extensions: [extension('2.5.29.17', nest)] }), build({ extensions: [extension('1.2.3.4', nest)] }),
    build({ extensions: [extension('2.5.29.19', nest), extension('2.5.29.32', nest), extension('2.5.29.35', nest)] }),
    build({ extensions: [P.san(P.general.other('1.2.3', nest))] }), build({ key: seq(seq(oid('1.2.840.10045.2.1'), nest), bits(Buffer.alloc(65, 4))) }),
    build({ subject: nest }), build({ validity: nest }), build({ serial: nest }), build({ signature: nest }),
    pem(Buffer.from(deep(depth, BASE))), pem(deep(depth, Buffer.alloc(0))),
  )
}
for (const length of [100, 1000, 8000]) add(build({ extensions: [extension('1.2.3.4', Buffer.alloc(length, 0x30))] }))
const wide = seq(...Array.from({ length: 900 }, () => nul()))
add(build({ extensions: [extension('2.5.29.17', wide), extension('1.2.3.4', wide)] }))

// The envelope: width, line ends, labels, the base64, and text round it.
const ENVELOPE_BASE = certificate({ ...PLAIN, extensions: [P.SANS[0]] })
for (const width of P.ENVELOPES.widths) add(pem(ENVELOPE_BASE, { width }))
for (const eol of P.ENVELOPES.eols) add(pem(ENVELOPE_BASE, { eol }), pem(ENVELOPE_BASE, { eol, trailing: eol }))
for (const label of P.ENVELOPES.labels) add(pem(ENVELOPE_BASE, { label }), pem(ENVELOPE_BASE, { label }).replace(/END .*-----$/, 'END CERTIFICATE-----'))
const lines = pem(ENVELOPE_BASE).split('\n')
const body = lines.slice(1, -1)
const wrap = (rows) => [lines[0], ...rows, lines.at(-1)].join('\n')
for (const mutate of [
  (rows) => rows.map((row) => row.replace(/=+$/, '')), (rows) => rows.map((row, i) => (i === 0 ? `${row}==` : row)),
  (rows) => rows.map((row, i) => (i === 1 ? `${row.slice(0, 5)} ${row.slice(5)}` : row)), (rows) => rows.map((row, i) => (i === 1 ? `${row.slice(0, 5)}\t${row.slice(5)}` : row)),
  (rows) => rows.map((row, i) => (i === 1 ? `${row.slice(0, 5)}!${row.slice(6)}` : row)), (rows) => rows.map((row, i) => (i === 1 ? `${row.slice(0, 5)}é${row.slice(6)}` : row)),
  (rows) => rows.map((row, i) => (i === 1 ? `${row.slice(0, 5)}=${row.slice(6)}` : row)), (rows) => rows.map((row) => row.replaceAll('+', '-').replaceAll('/', '_')),
  (rows) => ['', ...rows, ''], (rows) => rows.flatMap((row) => [row, '']), (rows) => rows.slice(1), (rows) => rows.slice(0, -1),
  (rows) => [rows[1], rows[0], ...rows.slice(2)], (rows) => [rows[0], rows[0], ...rows.slice(1)], (rows) => [rows.join('')], (rows) => rows.map((row) => `  ${row}  `),
  (rows) => rows.map((row) => row.toLowerCase()), (rows) => rows.map((row) => `${row}\r`), (rows) => rows.map((row) => `${row} `),
]) add(wrap(mutate(body)))
const SOURCE = pem(ENVELOPE_BASE)
for (const around of ['Certificate:\n', 'junk ', '﻿', '\n\n', '# comment\n', ' ', ' ', ' ', '\t', '--', 'text -----BEGIN CERTIFICATE-----\n']) {
  add(`${around}${SOURCE}`, `${SOURCE}${around}`, `${around}${SOURCE}${around}`)
}
for (const other of ['text', '\n-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----', SOURCE, '-----BEGIN CERTIFICATE-----', '-----END CERTIFICATE-----', '\n-----BEGIN RSA PRIVATE KEY-----\nAAAA\n-----END RSA PRIVATE KEY-----']) {
  add(`${SOURCE}\n${other}`, `${other}\n${SOURCE}`)
}
for (const dashes of [0, 1, 3, 4, 5, 6, 7]) {
  add(SOURCE.replace(/-----/g, '-'.repeat(dashes)), SOURCE.replace('-----BEGIN', `${'-'.repeat(dashes)}BEGIN`), SOURCE.replace('CERTIFICATE-----\n', `CERTIFICATE${'-'.repeat(dashes)}\n`))
}
for (const word of ['begin', 'Begin', 'BEGIN']) add(SOURCE.replace('-----BEGIN CERTIFICATE', `-----${word} CERTIFICATE`), SOURCE.replace('BEGIN CERTIFICATE', `${word}  CERTIFICATE`), SOURCE.replace('BEGIN CERTIFICATE', `${word}\tCERTIFICATE`), SOURCE.replace('BEGIN CERTIFICATE', `${word}\nCERTIFICATE`))

// What the checks before the reading say: private keys, other PEM blocks, and the labels the pattern of a label reads.
const PRIVATE = ['RSA PRIVATE KEY', 'PRIVATE KEY', 'EC PRIVATE KEY', 'ENCRYPTED PRIVATE KEY', 'DSA PRIVATE KEY', 'OPENSSH PRIVATE KEY', 'X PRIVATE KEY', 'PRIVATE KEY ']
for (const label of PRIVATE) add(`-----BEGIN ${label}-----\nMIIEpAIBAAKCAQEA...fake...\n-----END ${label}-----`, `${SOURCE}\n-----BEGIN ${label}-----\nAAAA`, `-----BEGIN ${label}`)
for (const joiner of ['', ' ', '  ', '\t', '\n', '\r', '\r\n', ' ', ' ', ' ', '﻿', '\u000b', '\u000c', '\u0085', '᠎', '​', '-----', 'x', ' x ']) {
  add(`-----BEGIN${joiner}PRIVATE KEY-----`, `-----BEGIN${joiner}CERTIFICATE-----`, `-----BEGIN${joiner}ab-----`, `-----BEGIN${joiner}a-----`, `-----BEGIN${joiner}a b${joiner}-----`, `-----BEGIN ${joiner}PRIVATE${joiner}KEY-----`)
}
const WORDS = ['', 'a', 'ab', 'a_', '_', '1 2', 'a-b', 'a.b', 'aé', 'éa', 'aéb', ' a b ', 'A B C', 'PUBLIC KEY', 'X509 CRL', 'a  \n  b', ' a b ']
for (const word of WORDS) for (const lead of ['', ' ', '\n', ' ', '  \t']) for (const trail of ['', ' ', '\n']) add(`-----BEGIN${lead}${word}${trail}-----`, `x\n-----BEGIN${lead}${word}${trail}-----\ny`)
for (let i = 0; i < 300; i += 1) {
  const alphabet = ['-----BEGIN ', '-----', 'CERTIFICATE', 'PRIVATE KEY', ' ', '\n', '\r', ' ', 'a', 'b1', '_', '-', 'é', '\t', 'END ', 'BEGIN']
  add(Array.from({ length: 2 + below(14) }, () => pick(alphabet)).join(''))
}
for (const text of ['x', '0', '{}', 'null', 'a'.repeat(100), '\u0000', '<cert/>', 'MIIDvjCCAqag', '   x   ', 'é', '\u{1f600}', 'BEGIN CERTIFICATE', '-----BEGIN CERTIFICATE']) add(text)
add('', ' ', '\n', ' ', '﻿', '  　')

// Too long: kept as a prefix and a unit written `times` over.
const HUGE = [
  [SOURCE, 40], [SOURCE, 100], ['-----BEGIN ', 3000], ['-----BEGIN ', 4000], ['-----BEGIN a ', 2500], ['-----BEGIN a ', 2600], ['a ', 16384], ['a ', 16380],
  ['\u{1f600}', 16384], ['\u{1f600}', 16385], ['-', 32768], ['-', 32769], ['A', 200000], ['\n', 40000], ['\u00a0', 32800], ['-----BEGIN PRIVATE KEY-----\n', 2000],
  ['-----BEGIN CERTIFICATE-----\nAAAA\n', 2000], ['-----BEGIN CERTIFICATE-----\nAAAA\n', 1200], [`${SOURCE}\n`, 30], [`${SOURCE}\n`, 20],
].map(([unit, times]) => ({ prefix: '', unit, times }))
// A certificate padded to each side of 32,768 UTF-16 code units, with one-unit and two-unit filler.
for (const [filler, units] of [[' ', 1], ['\n', 1], ['#', 1], ['\u{1f600}', 2], ['\u00e9', 1]]) {
  for (const room of [-4, -2, -1, 0, 1, 2, 3]) {
    const prefix = `${SOURCE}\n`
    HUGE.push({ prefix, unit: filler, times: Math.floor((32768 + room - prefix.length) / units) })
  }
}

const answer = async (source) => {
  if (source.trim().length === 0) return { blank: true }
  try {
    const fields = await main.compute({ source })
    return { rows: fields.map((f) => [f.label, f.value, f.copy === false ? 0 : 1, f.copyValue ?? null]), notices: main.notices(fields) }
  } catch (error) {
    return { error: error.message }
  }
}
const sourceOf = ({ prefix, unit, times }) => prefix + unit.repeat(times)

const cases = []
for (const source of sources) cases.push({ source, ...(await answer(source)) })
const huge = []
for (const entry of HUGE) huge.push({ ...entry, ...(await answer(sourceOf(entry))) })
process.stdout.write(JSON.stringify({ now: NOW, cases, huge }))
