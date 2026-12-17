// The answers of `main`'s RSA Key Generator that logic-rsa is held to
// (tests/javascript.rs). `arrayBufferToPem` is imported from
// `src/utils/rsa-key-generator.ts` as it is, and run on fixed DER bytes; the
// key size test sits inside `RsaKeyGenerator.tsx` and cannot be imported, so
// its lines are copied here. Regenerate the corpus with Node 24 or later:
//   node crates/logic/rsa/tests/javascript/corpus.mjs \
//     > crates/logic/rsa/tests/javascript/corpus.json
const { arrayBufferToPem } = await import('../../../../../src/utils/rsa-key-generator.ts')

// Seeded, so the corpus is the same on every run.
let seed = 20261204
const bytesOf = (length) => {
  const bytes = new Uint8Array(length)
  for (let i = 0; i < length; i++) {
    seed = (seed * 1664525 + 1013904223) % 4294967296
    bytes[i] = seed >>> 24
  }
  return bytes
}
const hex = (bytes) => Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('')

// Every length up to two lines and a bit, the lengths where a line fills and
// where it does not (a multiple of 48 bytes fills a line of 64 characters),
// and the lengths of the DER a browser exports: an SPKI is 294 bytes at 2048
// bits and 550 at 4096, a PKCS #8 about 1218 and 2376.
const lengths = new Set([...Array.from({ length: 200 }, (_, i) => i), 255, 256, 257, 294, 550, 1217, 1218, 1219, 2375, 2376])
const labels = ['PUBLIC KEY', 'PRIVATE KEY', 'X']
const pems = []
for (const length of [...lengths].sort((a, b) => a - b)) {
  const der = bytesOf(length)
  const label = labels[length % labels.length]
  pems.push({ der: hex(der), label, pem: arrayBufferToPem(der.buffer, label) })
}

// `RsaKeyGenerator.tsx`.
const KEY_SIZES = [{ value: 2048 }, { value: 4096 }]
const sizeError = (keySize) => (KEY_SIZES.some((s) => s.value === keySize) ? null : 'Key size must be 2048 or 4096 bits')
const sizes = [2048, 4096, 1024, 3072, 0, -1, -2048, 2047, 2049, 2048.5, 4097, 8192, 1e300, 1e-300, 0.1]
  .map((size) => ({ size, error: sizeError(size) }))

console.log(JSON.stringify({ pems, sizes }))
