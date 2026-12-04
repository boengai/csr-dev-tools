// A small DER writer for corpus.mjs: certificates built piece by piece, so that each odd shape
// (a date, a name, a length, an extension) is reached on purpose, with a signature that is
// random bytes, since nothing in the Tool checks one.

const toBuffer = (part) => (Buffer.isBuffer(part) ? part : Buffer.from(part))

const lengthBytes = (n) => {
  if (n < 128) return [n]
  const bytes = []
  for (let v = n; v > 0; v = Math.floor(v / 256)) bytes.unshift(v & 255)
  return [0x80 | bytes.length, ...bytes]
}

/** A tag, its length and its parts. */
export const tlv = (tag, ...parts) => {
  const content = Buffer.concat(parts.map(toBuffer))
  return Buffer.concat([Buffer.from([tag, ...lengthBytes(content.length)]), content])
}

export const seq = (...parts) => tlv(0x30, ...parts)
export const set = (...parts) => tlv(0x31, ...parts)
export const nul = () => Buffer.from([0x05, 0x00])
export const octets = (bytes) => tlv(0x04, bytes)
export const bool = (value) => tlv(0x01, [value ? 0xff : 0x00])
/** The content bytes of an INTEGER, as hex, exactly as given. */
export const rawInt = (hex) => tlv(0x02, Buffer.from(hex, 'hex'))
/** A non-negative INTEGER of the bytes in `hex`, with the zero DER puts before a high bit. */
export const uint = (hex) => rawInt(/^[89a-f]/i.test(hex) ? `00${hex}` : hex)
export const small = (n) => uint(n.toString(16).padStart(2, '0').replace(/^(.)$/, '0$1'))
export const bits = (bytes, unused = 0) => tlv(0x03, [unused], bytes)
export const explicit = (n, ...parts) => tlv(0xa0 | n, ...parts)
export const implicit = (n, ...parts) => tlv(0x80 | n, ...parts)

/** The first two arcs make one sub-identifier, 40 times the first and the second, which may need more than a byte. */
export const oid = (dotted) => {
  const [first, second, ...rest] = dotted.split('.').map(BigInt)
  const out = []
  for (const arc of [first * 40n + second, ...rest]) {
    const chunk = [Number(arc & 127n)]
    for (let v = arc >> 7n; v > 0n; v >>= 7n) chunk.unshift(Number(v & 127n) | 128)
    out.push(...chunk)
  }
  return tlv(0x06, out)
}

const TEXT = { utf8: 0x0c, printable: 0x13, t61: 0x14, ia5: 0x16, visible: 0x1a, bmp: 0x1e }

/** A string of a kind: UTF-8 unless asked, and BMP as UTF-16 big-endian. */
export const text = (value, kind = 'utf8') => {
  if (kind === 'bmp') {
    const little = Buffer.from(value, 'utf16le')
    return tlv(TEXT.bmp, little.swap16())
  }
  return tlv(TEXT[kind], Buffer.from(value, kind === 't61' ? 'latin1' : 'utf8'))
}

export const utc = (value) => tlv(0x17, Buffer.from(value, 'ascii'))
export const generalized = (value) => tlv(0x18, Buffer.from(value, 'ascii'))

const ATTRIBUTES = {
  CN: '2.5.4.3', SN: '2.5.4.4', serialNumber: '2.5.4.5', C: '2.5.4.6', L: '2.5.4.7', ST: '2.5.4.8',
  O: '2.5.4.10', OU: '2.5.4.11', title: '2.5.4.12', email: '1.2.840.113549.1.9.1', DC: '0.9.2342.19200300.100.1.25',
  UID: '0.9.2342.19200300.100.1.1', unknown: '1.2.3.4.5',
}

/** A name from RDNs, each a list of [attribute, value, kind] (more than one makes a multi-valued RDN). */
export const name = (...rdns) =>
  seq(
    ...rdns.map((rdn) =>
      set(...rdn.map(([attribute, value, kind]) => seq(oid(ATTRIBUTES[attribute] ?? attribute), text(value, kind)))),
    ),
  )

export const extension = (id, value, critical = false) =>
  seq(oid(id), ...(critical ? [bool(true)] : []), octets(value))

export const OIDS = {
  rsa: '1.2.840.113549.1.1.1', ec: '1.2.840.10045.2.1', ed25519: '1.3.101.112', ed448: '1.3.101.113',
  sha1Rsa: '1.2.840.113549.1.1.5', sha256Rsa: '1.2.840.113549.1.1.11', sha384Rsa: '1.2.840.113549.1.1.12',
  sha512Rsa: '1.2.840.113549.1.1.13', sha256Ec: '1.2.840.10045.4.3.2', sha384Ec: '1.2.840.10045.4.3.3',
  sha512Ec: '1.2.840.10045.4.3.4', p256: '1.2.840.10045.3.1.7', p384: '1.3.132.0.34', p521: '1.3.132.0.35',
}

export const rsaKey = (modulusHex, exponentHex = '010001', parameters = nul()) =>
  seq(seq(oid(OIDS.rsa), parameters), bits(seq(uint(modulusHex), uint(exponentHex))))

export const ecKey = (curve, point = Buffer.alloc(65, 4)) =>
  seq(seq(oid(OIDS.ec), curve === null ? Buffer.alloc(0) : oid(curve)), bits(point))

export const edKey = (algorithm, size) => seq(seq(oid(algorithm)), bits(Buffer.alloc(size, 7)))

/** What `certificate` takes, each part DER, so any of them may be wrong. */
export const certificate = (options = {}) => {
  const {
    version = explicit(0, rawInt('02')),
    serial = uint('0a'),
    signature = seq(oid(OIDS.sha256Rsa), nul()),
    issuer = name([['CN', 'issuer']]),
    validity = seq(utc('260101000000Z'), utc('270101000000Z')),
    subject = name([['CN', 'subject']]),
    key = rsaKey('c5'.repeat(128)),
    extensions = [],
    outer = signature,
    signatureValue = bits(Buffer.alloc(32, 1)),
    after = Buffer.alloc(0),
  } = options
  const tbs = seq(
    version,
    serial,
    signature,
    issuer,
    validity,
    subject,
    key,
    ...(extensions === null ? [] : [explicit(3, seq(...extensions))]),
  )
  return Buffer.concat([seq(tbs, outer, signatureValue), toBuffer(after)])
}

/** DER as PEM: `width` columns, line ends `eol`, under a label. */
export const pem = (der, { label = 'CERTIFICATE', width = 64, eol = '\n', trailing = '' } = {}) => {
  const body = der.toString('base64')
  const lines = []
  for (let i = 0; i < body.length; i += width) lines.push(body.slice(i, i + width))
  return [`-----BEGIN ${label}-----`, ...lines, `-----END ${label}-----`].join(eol) + trailing
}
