// The answers of `main`'s JWT Decoder that logic-jwt is held to
// (tests/javascript.rs). `decodeJwt`, `formatPayloadWithTimestamps` and
// `getExpirationStatus` are imported from `src/utils/jwt.ts` and `isValidJwt`
// from `src/utils/validation.ts` as they are; the lines of `JwtDecoder.tsx`
// that join them (its messages, `formatRelativeSeconds`, `expiryField`) cannot
// be imported from a component, so they are copied here. Every date `main`
// writes (`toLocaleString`) is recorded with the moment it was asked for, so
// the Rust side hands back the same string. Regenerate the corpus with Node 24
// or later, in the same locale and zone as the recorded dates (en-US, UTC):
//   TZ=UTC LC_ALL=en_US.UTF-8 node crates/logic/jwt/tests/javascript/corpus.mjs \
//     > crates/logic/jwt/tests/javascript/corpus.json
const { decodeJwt, formatPayloadWithTimestamps, getExpirationStatus } = await import('../../../../../src/utils/jwt.ts')
const { isValidJwt } = await import('../../../../../src/utils/validation.ts')

// `JwtDecoder.tsx`.
const INVALID_JWT_MESSAGE = 'Enter a valid JWT token (e.g., eyJhbGciOiJIUzI1NiJ9...)'
const DECODE_FAILURE_MESSAGE = 'JWT contains invalid header or payload — could not decode segments'
const formatRelativeSeconds = (seconds) => {
  if (seconds < 60) return `${seconds}s`
  if (seconds < 3600) return `${Math.round(seconds / 60)}m`
  if (seconds < 86400) return `${Math.round(seconds / 3600)}h`
  return `${Math.round(seconds / 86400)}d`
}
const expiryText = (status) => {
  if (status.kind === 'no-exp') return null
  return status.kind === 'expired'
    ? `Expired ${formatRelativeSeconds(status.secondsAgo)} ago (exp: ${status.expiredAt})`
    : `Valid — expires in ${formatRelativeSeconds(status.secondsUntil)} (${status.expiresAt})`
}

// Every date asked of `toLocaleString`, by the moment.
let dates = {}
const toLocaleString = Date.prototype.toLocaleString
Date.prototype.toLocaleString = function () {
  const text = toLocaleString.call(this)
  if (!Number.isNaN(this.getTime())) dates[String(this.getTime())] = text
  return text
}

const decode = (source, nowMs) => {
  dates = {}
  let result
  const token = source.trim() // `compute={({ source }) => decode(source.trim())}`
  try {
    if (!isValidJwt(token)) throw new Error(INVALID_JWT_MESSAGE)
    let decoded
    try {
      decoded = decodeJwt(token)
    } catch {
      throw new Error(DECODE_FAILURE_MESSAGE)
    }
    const { header, payload, signature } = decoded
    result = {
      expiry: expiryText(getExpirationStatus(payload, nowMs)),
      header: JSON.stringify(header, null, 2),
      payload: formatPayloadWithTimestamps(payload),
      payloadJson: JSON.stringify(payload, null, 2),
      signature,
    }
  } catch (error) {
    result = { error: error.message }
  }
  return { token: source, now: nowMs, dates, result }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261205
const next = () => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return seed / 4294967296
}
const int = (n) => Math.floor(next() * n)
const pick = (list) => list[int(list.length)]
const b64 = (bytes) => Buffer.from(bytes).toString('base64url')
const spell = (text) => b64(Buffer.from(text, 'utf8'))
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_'
const signature = () => Array.from({ length: 1 + int(12) }, () => pick([...ALPHABET])).join('')
const tokenOf = (header, payload) => `${spell(header)}.${spell(payload)}.${signature()}`

const NOWS = [1704067200000, 1516239022000, 4102444800000, 0, 1700000000500, 253402300799000, -86400000, 1704067230999]
const space = () => pick(['', '', '', ' ', '\n', '\t ', '\r\n  '])
const NUMBERS = [
  '0', '-0', '1', '-1', '42', '1.5', '-2.25', '0.1', '1E5', '1e+5', '1e-5', '1e21', '1e-7', '1e999', '-1e999', '5e-324',
  '1.7976931348623157e308', '123456789012345678901234567890', '100000000000000000000', '0.000001', '1234567890.123',
  '9007199254740993', '0.30000000000000004', '100000000000000.125', '100000000000000.375', '100000000000000.625', '100000000000000.875', '562949953421312.5', '2251799813685248.5', '4503599627370495.5', '4294967295', '-9223372036854775808', '1.0', '1.50', '2e0', '0e0',
]
const KEYS = [
  'exp', 'iat', 'nbf', 'sub', 'name', 'iss', 'aud', 'roles', '0', '1', '2', '10', '9', '007', '4294967294', '4294967295',
  '-1', '1.5', '__proto__', 'constructor', 'toString', '', ' ', 'é', '😀', '\\u00e9', '\\ud83d\\ude00', '\\ud800', 'a"b',
  'a\\\\b', 'a\\nb', 'exp ', 'EXP', 'expires', 'user.exp',
]
const STRINGS = [
  '', 'x', 'John Doe', 'Zürich', '🔐', '\\u00e9', '\\ud83d\\ude00', '\\ud800', '\\udc00x', '\\ude00\\ud83d', '\\u0000', '\\u001f',
  '\\b\\f\\n\\r\\t', '\\"\\\\\\/', '\u007f', '  ', '日本語', 'a'.repeat(40), '\\u00E9\\u00e9', '<script>alert(1)</script>',
  '</body><img src=x onerror=alert(1)>', '\u0085 ﻿',
]
const value = (depth) => {
  const roll = int(depth > 3 ? 6 : 10)
  if (roll < 3) return pick(NUMBERS)
  if (roll < 5) return `"${pick(STRINGS)}"`
  if (roll === 5) return pick(['true', 'false', 'null'])
  if (roll < 8) return array(depth + 1)
  return object(depth + 1)
}
const array = (depth) => {
  const items = Array.from({ length: int(4) }, () => value(depth))
  return `[${space()}${items.join(`${space()},${space()}`)}${space()}]`
}
const object = (depth) => {
  const entries = Array.from({ length: int(6) }, () => `"${pick(KEYS)}"${space()}:${space()}${value(depth)}`)
  return `{${space()}${entries.join(`${space()},${space()}`)}${space()}}`
}
const withTimes = (nowMs) => {
  const seconds = Math.floor(nowMs / 1000)
  const offset = pick([0, 1, -1, 59, 60, -60, 3599, 3600, -3600, 86399, 86400, -86400, 1e7, -1e7, 31622400, -31536000, 1e12, 8640000000000, 8640000000001, -8640000000001, 1e15, 1.5, 0.4, -0.5])
  const claim = (name) => (int(2) ? `"${name}":${seconds + offset + int(3)},` : '')
  return `{${claim('exp')}${claim('iat')}${claim('nbf')}"sub":${value(0)},"rest":${value(1)}}`
}

const cases = []
const add = (token, nowMs = pick(NOWS)) => cases.push(decode(token, nowMs))

// The two examples of `main`'s spec and the component's sample.
const SAMPLE =
  'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyLCJleHAiOjk5OTk5OTk5OTl9.dummy-sig'
for (const token of [
  SAMPLE,
  'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c',
  'a.b.c', 'header.payload', 'a.b.c.d', '', '!!!.eyJ0ZXN0IjoxfQ.sig', 'bm90IGpzb24.eyJ0ZXN0IjoxfQ.sig', 'eyJhbGciOiJIUzI1NiJ9.bm90IGpzb24.sig',
  'W10.eyJ0ZXN0IjoxfQ.sig', 'eyJhbGciOiJIUzI1NiJ9.NDI.sig', 'abc=.def.ghi', 'a..c', '.b.c', 'a.b.', '..', '.', 'e30.e30.s', 'e.e30.s', 'e30.e.s',
  'e31.e30.s', 'e30.e30.é', ' e30.e30.s', 'e30.e30.s ', 'e30 .e30.s',
]) for (const nowMs of NOWS.slice(0, 3)) add(token, nowMs)

// Payloads written out, with the headers beside them.
const HEADERS = ['{}', '{"alg":"HS256","typ":"JWT"}', '{"alg":"none"}', '{"alg":"RS256","kid":"1","x":[1,{"y":null}]}', ' {"a":1} ', '{"é":"😀"}']
for (const payload of [
  '{}', '{"a":1}', '{"exp":1700000000}', '{"exp":1700000000,"iat":1516239022,"nbf":1516239000}', '{"exp":"soon"}', '{"exp":null}',
  '{"exp":true}', '{"exp":[1]}', '{"exp":{"exp":1}}', '{"data":{"exp":42},"exp":1700000000}', '{"a":1,"b":2,"a":3}', '{"b":0,"10":1,"a":2,"9":3,"01":4}',
  '{"exp":1e999}', '{"exp":-1e999}', '{"iat":1e999,"nbf":-1e999}', '{"exp":1e300}', '{"exp":-1e300}', '{"exp":8640000000000}', '{"exp":8640000000001}',
  '{"exp":1704067200}', '{"exp":1704067199}', '{"exp":1704067201}', '{"exp":1704067230.7}', '{"exp":-0}', '{"exp":0}', '{"exp":5e-324}',
  '{"exp":1e21}', '{"exp":1e-7}', '{"exp":123456789012345678901234567890}', '{"__proto__":{"exp":1},"exp":2}', '{"__proto__":1}',
  '{"exp" : 1700000000 , "iat" : 1 }', '{"exp":1700000000}   ', '[]', '[{}]', '42', '"x"', 'null', 'true', '{', '{"a":1,}', "{'a':1}", '{"a":01}',
  '{"a":+1}', '{"a":.5}', '{"a":1.}', '{"a":NaN}', '{"a":Infinity}', '{"a":"\u0001"}', '{"a":"\\x41"}', '{"a":"\\u12"}', '{"a":1} x', '{"a":1}{}',
  '{a:1}', '{"a" 1}', '{"a":tru}', '{"a":-}', '// c\n{}', '﻿{"a":1}', '﻿﻿{}', '{"a":"\ud800"}',
]) for (const header of HEADERS.slice(0, 3)) add(tokenOf(header, payload))
for (const header of HEADERS) add(tokenOf(header, '{"exp":1700000000}'))
for (const bad of ['', '[]', '1', 'null', '{', '"x"', '{"a":1,}', '﻿']) add(tokenOf(bad, '{}'))

// A segment a character or two past a whole group, which `atob` takes or not.
for (const extra of ['A', 'IA', 'ICA', 'AAAAA', 'IAA', '_', '-IA', 'IAICA', 'ICAIA'])
  for (const json of ['{"a":100}', '{}', '{"exp":1700000000}', '{"abc":1}']) {
    add(`e30.${spell(json)}${extra}.s`)
    add(`${spell(json)}${extra}.e30.s`)
  }

// Bytes that are not text, and text a byte order mark leads.
const bytesToken = (header, bytes) => `${spell(header)}.${b64(bytes)}.s`
const bytesCases = [
  [0x7b, 0x7d], [0xef, 0xbb, 0xbf, 0x7b, 0x7d], [0xef, 0xbb, 0xbf, 0xef, 0xbb, 0xbf, 0x7b, 0x7d], [0xff], [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xff, 0x22, 0x7d],
  [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xc0, 0xaf, 0x22, 0x7d], [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xed, 0xa0, 0x80, 0x22, 0x7d],
  [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xf4, 0x90, 0x80, 0x80, 0x22, 0x7d], [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xf0, 0x9f, 0x98, 0x80, 0x22, 0x7d],
  [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, 0xe2, 0x82, 0x22, 0x7d], [0x7b, 0x00, 0x7d], [0x20, 0x7b, 0x7d, 0x0a],
]
for (const bytes of bytesCases) add(bytesToken('{}', bytes))
for (let i = 0; i < 150; i++) add(bytesToken('{}', Array.from({ length: int(30) }, () => int(256))))
for (let i = 0; i < 150; i++) add(bytesToken('{}', [0x7b, 0x22, 0x61, 0x22, 0x3a, 0x22, ...Array.from({ length: int(6) }, () => pick([0x41, 0xc3, 0xa9, 0xe2, 0x82, 0xac, 0xf0, 0x9f, 0x98, 0x80, 0x80, 0xbf, 0xff])), 0x22, 0x7d]))

// Random payloads, written with random spacing, and with times that sit round `now`.
for (let i = 0; i < 1500; i++) {
  const nowMs = pick(NOWS)
  add(tokenOf(i % 7 === 0 ? object(0) : pick(HEADERS), i % 3 === 0 ? object(0) : withTimes(nowMs)), nowMs)
}

// Tokens broken a character at a time.
const valid = Array.from({ length: 40 }, () => tokenOf(pick(HEADERS), withTimes(pick(NOWS))))
for (let i = 0; i < 700; i++) {
  const token = pick(valid)
  const at = int(token.length)
  const mutation = int(8)
  let broken = token
  if (mutation === 0) broken = token.slice(0, at) + token.slice(at + 1)
  else if (mutation === 1) broken = token.slice(0, at) + pick(['!', '=', '+', '/', ' ', 'é', '.', '\n', '😀', '_', '-']) + token.slice(at + 1)
  else if (mutation === 2) broken = token.slice(0, at)
  else if (mutation === 3) broken = `${token}.${signature()}`
  else if (mutation === 4) broken = token.slice(token.indexOf('.') + 1)
  else if (mutation === 5) broken = token.slice(0, at) + pick([...ALPHABET]) + token.slice(at)
  else if (mutation === 6) broken = token.replace('.', '..')
  else broken = token.slice(0, at) + token.slice(at + 1 + int(5))
  add(broken)
}
// Whatever random text of the alphabet and its dots is.
for (let i = 0; i < 200; i++) add(Array.from({ length: int(40) }, () => pick([...ALPHABET, '.', '.', '.'])).join(''))

// Deep and wide, inside the bound the port keeps.
const nest = (depth, open, close) => open.repeat(depth) + close.repeat(depth)
for (const depth of [1, 2, 10, 50, 100, 200, 254, 255]) {
  add(tokenOf('{}', `{"a":${nest(depth, '[', ']')}}`))
  add(tokenOf('{}', `{"a":${'{"b":'.repeat(depth)}1${'}'.repeat(depth)}}`))
}
add(tokenOf('{}', `{${Array.from({ length: 1200 }, (_, i) => `"k${i % 800}":${i}`).join(',')}}`))
add(tokenOf('{}', `{"a":[${Array.from({ length: 1000 }, (_, i) => i * 1.5).join(',')}]}`))
add(tokenOf('{}', `{"a":"${'é😀'.repeat(1500)}"}`))
add(tokenOf('{}', `{${Array.from({ length: 300 }, (_, i) => `"${i * 7 % 1000}":${i}`).join(',')}}`))

console.log(JSON.stringify({ cases }))
