// The answers of `main`'s SSH Key Fingerprint that logic-ssh-fingerprint and tool-ssh-key-fingerprint
// are held to (their `javascript` tests). `main` computes its rows in `SshKeyFingerprint.tsx`, over
// `src/utils/ssh-fingerprint.ts`; main.mjs loads those as they are. Regenerate the corpus with Node,
// from a checkout of this repository and a copy of `main`'s `src`:
//   node crates/logic/ssh-fingerprint/tests/javascript/corpus.mjs <main> > crates/logic/ssh-fingerprint/tests/javascript/corpus.json
// The keys of `ssh-keygen` are made anew each time (they are random), so a regenerated corpus differs in
// them and in nothing else; every other source is drawn from a generator seeded with 125. Each case
// keeps what `main` made of a source: whether the shell would run it at all (`blank` if not), the
// rows it drew (label, value, whether the row has a Copy, and what the Copy takes when it is not the
// value), or the message it failed with. `huge` holds the
// sources too long to keep: `prefix` and then `unit` written `times` over.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { loadMain } from './main.mjs'

const mainCheckout = process.argv[2]
const main = await loadMain(mainCheckout)

// mulberry32: the same draws on every run.
let state = 125
const rand = () => {
  state = (state + 0x6d2b79f5) | 0
  let t = Math.imul(state ^ (state >>> 15), 1 | state)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

const sources = new Set()
// A Rust `String` holds no lone surrogate, which a cut through a 🔑 leaves: the page hands the Tool U+FFFD for it.
const add = (...texts) => texts.forEach((text) => text.isWellFormed() && sources.add(text))
const huge = []

// The wire format: strings led by their length, and the pieces of each type.
const u32 = (n) => Buffer.from([(n >>> 24) & 255, (n >>> 16) & 255, (n >>> 8) & 255, n & 255])
const str = (value) => {
  const bytes = Buffer.isBuffer(value) ? value : Buffer.from(value, 'utf8')
  return Buffer.concat([u32(bytes.length), bytes])
}
const blob = (...parts) => Buffer.concat(parts)
const b64 = (buffer) => buffer.toString('base64')
const line = (type, buffer, comment = 'c@h') => `${type} ${b64(buffer)} ${comment}`.trimEnd()
const TYPES = ['ecdsa-sha2-nistp256', 'ecdsa-sha2-nistp384', 'ecdsa-sha2-nistp521', 'sk-ecdsa-sha2-nistp256@openssh.com',
  'sk-ssh-ed25519@openssh.com', 'ssh-dss', 'ssh-ed25519', 'ssh-rsa']
const modulus = (length, high = 0x80) => Buffer.concat([Buffer.from([high]), Buffer.alloc(length - 1, 0xab)])
const rsa = (n, e = Buffer.from([1, 0, 1])) => blob(str('ssh-rsa'), str(e), str(n))

// What `ssh-keygen` makes of each kind, and the two keys of `main`'s journeys.
const directory = mkdtempSync(join(tmpdir(), 'ssh-corpus-'))
const keygen = (type, bits, comment) => {
  const file = `${type}-${bits}-${below(1e9)}`
  execFileSync('ssh-keygen', ['-q', '-t', type, '-b', String(bits), '-N', '', '-C', comment, '-f', file], { cwd: directory, stdio: 'ignore' })
  return readFileSync(join(directory, `${file}.pub`), 'utf8').trim()
}
const real = []
for (const [type, sizes] of [['rsa', [1024, 2048, 3072, 4096]], ['ecdsa', [256, 384, 521]], ['ed25519', [256]]]) {
  for (const bits of sizes) for (const comment of ['test@example.com', 'a b  c', '']) real.push(keygen(type, bits, comment))
}
try {
  real.push(keygen('dsa', 1024, 'dsa@example.com'))
} catch {
  // an `ssh-keygen` without DSA
}
const spec = readFileSync(join(mainCheckout, 'e2e/ssh-key-fingerprint.spec.ts'), 'utf8')
const journeys = [...spec.matchAll(/'((?:ssh-rsa|ssh-ed25519) [^']+)'/g)].map((m) => m[1])
add(...journeys, ...real)

const words = (text) => text.split(' ')
const parts = (source) => {
  const [type, blobText, ...comment] = words(source)
  return { type, blobText, comment: comment.join(' ') }
}

// A real key, in every company: whitespace of each kind around it, options before it, more lines after it.
const SPACES = [' ', '  ', '\t', ' \t ', ' ', ' ', ' ', ' ', ' ', ' ', ' ', ' ', ' ',
  '　', '﻿', '\n', '\r\n', '\u000b', '\u000c', '\u0085', '᠎', '​']
const OPTIONS = ['no-pty', 'command="/bin/true"', 'from="10.0.0.1",no-port-forwarding', 'restrict', 'ssh-rsa', 'a,b,c',
  'environment="A=B"', 'from="a', 'x"', '"', '', 'ssh-ed25519']
const COMMENTS = ['', 'user@host', 'two words', 'many   spaced\twords', 'ünïcödé 日本語 🔑', '#hash', '<b>x</b>', '&amp;', 'a'.repeat(300),
  'ssh-rsa', 'ssh-ed25519 AAAA']
// one of each kind: rsa 1024 and 2048, ecdsa 256 and 521, ed25519, dsa, and the journeys' keys
const company = [0, 3, 12, 18, 21, 24].map((i) => real[i]).filter(Boolean).concat(journeys)
for (const key of company) {
  const { type, blobText } = parts(key)
  const plain = `${type} ${blobText}`
  for (const space of SPACES) {
    add(`${space}${plain}${space}`, `${type}${space}${blobText}${space}c`, `${plain}${space}one${space}two`, `${plain} a${space}${space}b${space}`)
  }
  for (const comment of COMMENTS) add(`${plain} ${comment}`, `no-pty ${plain} ${comment}`, `# ${comment}\n${plain}`, `${plain}\n# ${comment}`)
  for (const option of OPTIONS) add(`${option} ${plain} user@host`, `${option} ${plain}`, `${option} ${option} ${plain}`, `${option}\t${plain}`)
  add(`${plain} first\n${plain} second`, `${plain}\n\n${plain}`, `\n\n${plain}\n\n`, `#c\n${plain}`, `${plain}\r\n${plain}\r\n`)
  add(`${plain} user\n${real[0]}\n${real[real.length - 1]}`, `${blobText} ${type}`, `${type} ${type} ${blobText}`, `${type}${blobText}`)
  add(plain.toUpperCase(), plain.toLowerCase(), `ssh-rsa ${blobText}`, `ssh-ed25519 ${blobText}`, `ecdsa-sha2-nistp256 ${blobText}`,
    `ssh-dss ${blobText}`, `sk-ssh-ed25519@openssh.com ${blobText}`)
}
// A line of every type over the blob of every other: only the matching one reads.
const blobs = new Map()
const forType = (type) => TYPES.includes(type) && blobs.set(type, true)
for (const key of real) forType(parts(key).type)
for (const key of company) {
  const { blobText } = parts(key)
  for (const type of [...TYPES, 'ssh-ecdsa', 'ssh-rsa-cert-v01@openssh.com', 'ssh-ed448', 'ECDSA', 'ssh-RSA', '']) add(`${type} ${blobText} c`)
}

// Blobs made by hand: each type, whole and every way of cut short or claiming too much.
const point = Buffer.alloc(65, 4)
const WHOLE = {
  'ssh-rsa': rsa(modulus(256)),
  'ssh-ed25519': blob(str('ssh-ed25519'), str(Buffer.alloc(32, 7))),
  'ssh-dss': blob(str('ssh-dss'), str(modulus(128)), str(modulus(20)), str(modulus(128)), str(modulus(128))),
  'ecdsa-sha2-nistp256': blob(str('ecdsa-sha2-nistp256'), str('nistp256'), str(point)),
  'ecdsa-sha2-nistp384': blob(str('ecdsa-sha2-nistp384'), str('nistp384'), str(Buffer.alloc(97, 4))),
  'ecdsa-sha2-nistp521': blob(str('ecdsa-sha2-nistp521'), str('nistp521'), str(Buffer.alloc(133, 4))),
  'sk-ecdsa-sha2-nistp256@openssh.com': blob(str('sk-ecdsa-sha2-nistp256@openssh.com'), str('nistp256'), str(point), str('ssh:')),
  'sk-ssh-ed25519@openssh.com': blob(str('sk-ssh-ed25519@openssh.com'), str(Buffer.alloc(32, 7)), str('ssh:')),
}
for (const [type, whole] of Object.entries(WHOLE)) {
  add(line(type, whole), line(type, Buffer.concat([whole, Buffer.from('trailing garbage')])), line(type, Buffer.concat([whole, Buffer.alloc(1000)])))
  // cut at every byte, as far as the first piece after the type, and a sample beyond
  const stops = new Set(Array.from({ length: Math.min(whole.length, 80) }, (_, i) => i))
  for (let i = 0; i < 40; i += 1) stops.add(below(whole.length))
  for (const stop of stops) add(line(type, whole.subarray(0, stop)))
  // each length prefix changed: too long, the largest, one more than there is, one fewer
  let at = 0
  while (at + 4 <= whole.length && at < 200) {
    const length = whole.readUInt32BE(at)
    for (const claim of [length + 1, length - 1, 0xffffffff, 0x80000000, 0x7fffffff, 0x10000, length * 2, 0]) {
      if (claim < 0) continue
      const copy = Buffer.from(whole)
      copy.writeUInt32BE(claim >>> 0, at)
      add(line(type, copy))
    }
    at += 4 + length
  }
  // the type, as TextDecoder reads it: a byte order mark, invalid UTF-8, another case, a NUL
  const body = whole.subarray(4 + type.length)
  const retyped = (name) => Buffer.concat([str(name), body])
  add(line(type, retyped(Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from(type)]))),
    line(type, retyped(Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf, 0xef, 0xbb, 0xbf]), Buffer.from(type)]))),
    line(type, retyped(Buffer.concat([Buffer.from(type), Buffer.from([0xff])]))), line(type, retyped(Buffer.concat([Buffer.from([0xff]), Buffer.from(type)]))),
    line(type, retyped(`${type}\0`)), line(type, retyped(type.toUpperCase())), line(type, retyped(`${type} `)), line(type, retyped('')),
    line(type, retyped(type.slice(0, -1))), line(type, retyped(`${type}x`)))
  for (const other of TYPES) add(line(type, retyped(other)))
}
// An RSA modulus of every high byte and length, with leading zeros, empty, all zero, and the exponent odd.
for (let high = 0; high < 256; high += 1) for (const length of [1, 2, 33]) add(line('ssh-rsa', rsa(modulus(length, high))))
for (const zeros of [0, 1, 2, 5, 255]) for (const length of [0, 1, 2, 9]) {
  add(line('ssh-rsa', rsa(Buffer.concat([Buffer.alloc(zeros), Buffer.alloc(length, 0x5a)]))), line('ssh-dss', blob(str('ssh-dss'), str(Buffer.concat([Buffer.alloc(zeros), Buffer.alloc(length, 0x01)])))))
}
add(line('ssh-rsa', rsa(Buffer.alloc(0))))
for (const e of [Buffer.alloc(0), Buffer.from([3]), Buffer.alloc(300, 9)]) add(line('ssh-rsa', rsa(modulus(128), e)))
// bigger keys, up to the size an input holds
for (const length of [500, 1000, 2000, 4000, 6000, 8000, 9000, 12000]) add(line('ssh-rsa', rsa(modulus(length))), line('ssh-dss', blob(str('ssh-dss'), str(modulus(length)))))
// the curves: the ones named, others, and the names that are not text
for (const type of ['ecdsa-sha2-nistp256', 'ecdsa-sha2-nistp384', 'ecdsa-sha2-nistp521', 'sk-ecdsa-sha2-nistp256@openssh.com']) {
  for (const curve of ['nistp256', 'nistp384', 'nistp521', 'nistp224', 'secp256k1', 'P-256', 'NISTP256', ' nistp256', 'nistp256 ', '', 'curve25519', '日本語', 'nistp521\0', '﻿nistp384', 'x'.repeat(500)]) {
    add(line(type, blob(str(type), str(curve), str(point))))
  }
  add(line(type, blob(str(type), str(Buffer.from([0xff, 0xfe, 0xfd])), str(point))), line(type, blob(str(type), str(Buffer.from('nistp384')), Buffer.alloc(0))),
    line(type, blob(str(type), str(Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), Buffer.from('nistp521')])))), line(type, blob(str(type), str('nistp384'))))
}
// Base64 as the blob is written: padding, characters outside the alphabet, lengths that cannot be.
for (const key of [real[3], real[real.length - 2], journeys[0]]) {
  const { type, blobText } = parts(key)
  const bare = blobText.replace(/=+$/, '')
  for (const text of [bare, `${bare}=`, `${bare}==`, `${bare}===`, `${bare}====`, `=${bare}`, `${bare.slice(0, 7)}=${bare.slice(7)}`, bare.slice(0, -1), bare.slice(0, -2),
    bare.slice(0, -3), `${bare}A`, `${bare}AA`, `${bare}AAA`, bare.replace(/\+/g, '-').replace(/\//g, '_'), `${bare.slice(0, 5)}!${bare.slice(6)}`,
    `${bare.slice(0, 5)}é${bare.slice(6)}`, `${bare.slice(0, 5)}🔑${bare.slice(6)}`, `${bare.slice(0, 5)}\u0000${bare.slice(6)}`, '=', '==', '===', '====', 'A', 'AA', 'AAA', 'AAAA', 'AAAAA',
    '!!!!', bare.toLowerCase(), bare.toUpperCase()]) add(`${type} ${text} c`)
}
// Private keys, and text that only looks like one.
const PEM = (label) => `-----BEGIN ${label}-----\nAAAA\n-----END ${label}-----`
for (const label of ['RSA PRIVATE KEY', 'OPENSSH PRIVATE KEY', 'PRIVATE KEY', 'EC PRIVATE KEY', 'ENCRYPTED PRIVATE KEY', 'DSA PRIVATE KEY', 'PUBLIC KEY', 'CERTIFICATE', 'RSA PUBLIC KEY', 'SSH2 PUBLIC KEY', 'X PRIVATE KEY BLOCK', 'private key', 'PRIVATE', 'KEY']) {
  add(PEM(label), ` ${PEM(label)} `, `${real[0]}\n${PEM(label)}`, `${PEM(label)}\n${real[0]}`, `-----BEGIN ${label}-----`, `-----BEGIN ${label}`, `BEGIN ${label}-----`)
}
for (const [first, second] of [['\n', ''], ['\r', ''], [' ', ''], [' ', ''], ['\u0085', ''], [' ', ''], ['', '']]) {
  add(`-----BEGIN${first}PRIVATE KEY-----`, `-----BEGIN ${first}PRIVATE KEY-----`, `-----BEGIN X${first}PRIVATE KEY-----`, `-----BEGIN-----${first}PRIVATE KEY-----`,
    `-----BEGIN-----PRIVATE KEY-----${first}`, `x-----BEGIN-----PRIVATE KEY-----`, `-----BEGIN PRIVATE KEY----${first}-`, `-----BEGINPRIVATE KEY-----`, `-----BEGIN PRIVATE KEY---`)
}
add(`${real[0]} -----BEGIN PRIVATE KEY-----`, `ssh-rsa -----BEGIN PRIVATE KEY----- c`, `-----BEGIN -----BEGIN PRIVATE KEY-----`, `-----BEGIN PRIVATE KEY----- -----BEGIN`)
// Text that is no key at all.
add('', ' ', '\n', '#', '# ssh-rsa AAAA', 'ssh-rsa', 'ssh-rsa ', 'ssh-rsa AAAA', 'ssh-rsa AAAAB3NzaC1yc2E', 'ssh-rsa AAAAB3NzaC1yc2E=', 'not a valid key', 'not a key at all',
  'ssh-rsa !!!invalid-base64!!! user@host', 'hello world', '日本語 日本語 日本語', '<script>alert(1)</script> ssh-rsa AAAA x', 'ssh-rsa <script> x', 'ssh-rsa AAAA <img src=x onerror=alert(1)>',
  '\u0000', 'ssh-rsa\u0000AAAA', '-----', '- - -', 'ssh-ed25519 ssh-ed25519 ssh-ed25519', 'ssh-rsa ssh-rsa', 'a b', 'a b c', 'a ssh-rsa', 'a ssh-rsa b', 'a ssh-rsa b c d')
// Sources at the size limit: 16,384 UTF-16 units kept, one more not, a unit that takes two.
const SEEDS = [journeys[0], real[0]]
for (const seed of SEEDS) {
  const { type, blobText } = parts(seed)
  const head = `${type} ${blobText} `
  for (const total of [16383, 16384, 16385, 16386]) add(head + 'x'.repeat(total - head.length), ` ${head}${'x'.repeat(total - head.length)} `, `${' '.repeat(5)}${head}${'x'.repeat(total - head.length - 5)}`)
  for (const total of [16383, 16384, 16385]) add(head + '🔑'.repeat(Math.floor((total - head.length) / 2)), `${head}${'🔑'.repeat(Math.floor((total - head.length) / 2))}${'x'.repeat((total - head.length) % 2)}`)
  add(head + 'a'.repeat(16000) + ' b', `${head}${'ab '.repeat(5000)}`, `${head}${'é'.repeat(8000)}`, `${head}${'😀'.repeat(8192)}`, `${head}${'😀'.repeat(8193)}`)
}
add('ssh-rsa ' + 'A'.repeat(16385), 'ssh-rsa ' + 'A'.repeat(16376), 'ssh-rsa ' + 'A'.repeat(16000), ' '.repeat(20000) + real[0], `${real[0]}${' '.repeat(20000)}`, `${' '.repeat(16000)}${real[0]}${' '.repeat(16000)}`)
add('-----BEGIN PRIVATE KEY-----' + 'x'.repeat(20000), 'x'.repeat(20000) + '-----BEGIN PRIVATE KEY-----', 'x'.repeat(16384), 'x'.repeat(16385))
for (const [prefix, unit, times] of [['ssh-rsa ', 'A', 1_000_000], ['', ' ', 2_000_000], ['', 'ssh-rsa AAAA ', 200_000], ['', '\n', 1_000_000], ['-----BEGIN ', 'x', 500_000], ['', '-----BEGIN ', 100_000],
  [`${real[0]} `, 'word ', 300_000], ['', '🔑', 600_000], [`${journeys[0]} `, 'z', 1_000_000], [`${journeys[0]} `, 'z', 16_000], [`${journeys[0]} `, 'z', 16_400], ['', 'a ', 20_000]]) {
  huge.push({ prefix, unit, times })
}

// Real lines, damaged at random: a character deleted, changed, inserted, a piece moved or repeated.
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/= \t\n#-_!é🔑'
const damage = (text) => {
  const at = below(text.length + 1)
  switch (below(7)) {
    case 0: return text.slice(0, at) + text.slice(at + 1 + below(3))
    case 1: return text.slice(0, at) + pick([...ALPHABET]) + text.slice(at + 1)
    case 2: return text.slice(0, at) + pick([...ALPHABET]) + text.slice(at)
    case 3: return text.slice(0, at)
    case 4: return text.slice(at)
    case 5: return text.slice(0, at) + text.slice(0, at)
    default: return text.slice(0, at) + pick(TYPES) + ' ' + text.slice(at)
  }
}
const seeds = [...real, ...journeys, ...Object.entries(WHOLE).map(([type, whole]) => line(type, whole))]
for (let i = 0; i < 1000; i += 1) {
  let text = pick(seeds)
  for (let n = 1 + below(3); n > 0; n -= 1) text = damage(text)
  add(text)
}
// Blobs of random bytes under a type, and random bytes in a valid frame.
for (let i = 0; i < 150; i += 1) {
  const type = pick(TYPES)
  const noise = Buffer.from(Array.from({ length: below(80) }, () => below(256)))
  add(line(type, noise), line(type, Buffer.concat([str(type), noise])), line(type, Buffer.concat([str(type), str(noise), noise])))
}

// What `main` made of each source.
const rowOf = (row) => [row.label, row.value, row.copy === false ? 0 : 1, row.copyValue ?? null]
const answer = async (source) => {
  if (source.trim() === '') return { blank: true }
  try {
    return { rows: (await main.compute({ source })).map(rowOf) }
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) }
  }
}
const cases = []
for (const source of sources) cases.push({ source, ...(await answer(source)) })
const longs = []
for (const item of huge) longs.push({ ...item, ...(await answer(item.prefix + item.unit.repeat(item.times))) })
// The keys `ssh-keygen` made have no passphrase: do not leave them behind.
rmSync(directory, { recursive: true, force: true })
process.stdout.write(`${JSON.stringify({ cases, huge: longs })}\n`)
