// `aes.ts`, the React build's AES code kept beside this file, run in Node for tests/javascript.rs: a JSON array of requests on
// stdin, a JSON array of answers on stdout, in order.
//   {"op":"encrypt","plaintext":s,"password":s}                 -> {"blob":base64}
//   {"op":"decrypt","blob":s,"password":s}                      -> {"ok":true,"text":s} | {"ok":false}
//   {"op":"legacy","plaintext":s,"password":s,"salt":hex,"iv":hex} -> {"blob":base64} (the layout
//     `aesEncrypt` wrote before v2: no version byte, 100,000 rounds)
import { aesDecrypt, aesEncrypt } from './aes.ts'

const hex = (value) => Uint8Array.from(Buffer.from(value, 'hex'))

const legacyBlob = async ({ plaintext, password, salt, iv }) => {
  const encoder = new TextEncoder()
  const material = await crypto.subtle.importKey('raw', encoder.encode(password), 'PBKDF2', false, ['deriveKey'])
  const key = await crypto.subtle.deriveKey(
    { hash: 'SHA-256', iterations: 100_000, name: 'PBKDF2', salt: hex(salt) },
    material,
    { length: 256, name: 'AES-GCM' },
    false,
    ['decrypt', 'encrypt'],
  )
  const ciphertext = new Uint8Array(
    await crypto.subtle.encrypt({ iv: hex(iv), name: 'AES-GCM' }, key, encoder.encode(plaintext)),
  )
  const blob = new Uint8Array([...hex(salt), ...hex(iv), ...ciphertext])
  return Buffer.from(blob).toString('base64')
}

const answer = async (request) => {
  switch (request.op) {
    case 'encrypt':
      return { blob: await aesEncrypt(request.plaintext, request.password) }
    case 'legacy':
      return { blob: await legacyBlob(request) }
    default:
      try {
        return { ok: true, text: await aesDecrypt(request.blob, request.password) }
      } catch {
        return { ok: false }
      }
  }
}

let input = ''
for await (const chunk of process.stdin) input += chunk
const out = []
for (const request of JSON.parse(input)) out.push(await answer(request))
console.log(JSON.stringify(out))
