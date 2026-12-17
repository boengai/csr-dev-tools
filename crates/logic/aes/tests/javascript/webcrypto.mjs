// The browser's `crypto.subtle`, as Node has it, for the `Crypto` that tests/javascript.rs
// gives logic-aes: one JSON request per line on stdin, one JSON answer per line on stdout.
// The parameters are `main`'s `src/utils/aes.ts` `deriveKey`, `encrypt` and `decrypt`.
//   {"op":"encrypt"|"decrypt","password":hex,"salt":hex,"iterations":n,"iv":hex,"data":hex}
//   -> {"ok":true,"data":hex} | {"ok":false}
import { createInterface } from 'node:readline'

const bytes = (hex) => Uint8Array.from(Buffer.from(hex, 'hex'))
const hex = (buffer) => Buffer.from(buffer).toString('hex')

const deriveKey = async (password, salt, iterations) => {
  const material = await crypto.subtle.importKey('raw', password, 'PBKDF2', false, ['deriveKey'])
  return crypto.subtle.deriveKey(
    { hash: 'SHA-256', iterations, name: 'PBKDF2', salt },
    material,
    { length: 256, name: 'AES-GCM' },
    false,
    ['decrypt', 'encrypt'],
  )
}

for await (const line of createInterface({ input: process.stdin })) {
  const request = JSON.parse(line)
  try {
    const key = await deriveKey(bytes(request.password), bytes(request.salt), request.iterations)
    const run = request.op === 'encrypt' ? crypto.subtle.encrypt : crypto.subtle.decrypt
    const out = await run.call(crypto.subtle, { iv: bytes(request.iv), name: 'AES-GCM' }, key, bytes(request.data))
    console.log(JSON.stringify({ ok: true, data: hex(out) }))
  } catch {
    console.log(JSON.stringify({ ok: false }))
  }
}
