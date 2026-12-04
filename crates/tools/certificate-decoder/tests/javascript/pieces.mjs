// The pieces corpus.mjs builds certificates from: the names, dates, serials, keys, extensions and
// envelopes, each a list of the shapes `main`'s reading meets. Every list is for `certificate()`.
import {
  OIDS, bits, bool, certificate, ecKey, edKey, explicit, extension, generalized, implicit, name, nul, octets, oid, pem,
  rawInt, rsaKey, seq, set, small, text, tlv, uint, utc,
} from './asn1.mjs'

export const NAMES = [
  [['CN', 'example.com']],
  [['CN', 'a'], ['O', 'b'], ['OU', 'c'], ['C', 'US'], ['L', 'Paris'], ['ST', 'Ile']],
  [['CN', 'Acme, Inc.'], ['O', 'Acme']],
  [['CN', 'a\\b'], ['O', 'x\\,y'], ['OU', 'a=b+c']],
  [['CN', '  padded  '], ['O', ' ']],
  [['CN', 'quote"d'], ['O', "it's"], ['OU', '<b>x</b>']],
  [['CN', 'line\nbreak'], ['O', 'tab\there']],
  [['CN', '\u{1f600} emoji'], ['O', 'éè café'], ['C', '日本']],
  [['CN', 'bmp é中', 'bmp'], ['O', 'latin é', 't61']],
  [['CN', 'printable', 'printable'], ['O', 'ia5', 'ia5'], ['OU', 'visible', 'visible']],
  [['CN', 'multi'], ['OU', 'a'], ['OU', 'b']],
  [['CN', 'x', 'utf8'], ['CN', 'y', 'utf8']],
  [['CN', 'a'], ['email', 'a@b.example'], ['DC', 'example'], ['DC', 'com']],
  [['unknown', 'odd'], ['2.5.4.99', 'odd2'], ['serialNumber', '123'], ['title', 'Dr'], ['SN', 'Smith'], ['UID', 'u']],
  [['CN', 'a'.repeat(500)]],
  [['CN', '']],
  [['CN', 'a'], ['CN', 'a'], ['O', 'a']],
  [],
]

// Names of multi-valued RDNs, each a list of RDNs.
export const MULTI_VALUED = [[[['CN', 'one'], ['O', 'two']]], [[['CN', 'a,b'], ['OU', 'c']]], [[['CN', 'x'], ['O', 'y']], [['OU', 'z']]]]

// [notBefore, notAfter] as DER: past, future, boundaries, and dates that are not dates.
const U = utc
const G = generalized
export const VALIDITIES = [
  [U('260101000000Z'), U('270101000000Z')],
  [U('250101000000Z'), U('250102000000Z')],
  [U('270101000000Z'), U('280101000000Z')],
  [U('260301000000Z'), U('260301000000Z')],
  [U('260228120000Z'), U('260301120000Z')],
  [U('260228115959Z'), U('260301115959Z')],
  [U('260228120001Z'), U('260301120001Z')],
  [U('260301000000Z'), U('260401000000Z')],
  [U('260131000000Z'), U('260301000000Z')],
  [U('260301120000Z'), U('260302120000Z')],
  [U('260301115959Z'), U('260302000001Z')],
  [U('260228000000Z'), U('260228235959Z')],
  [U('270101000000Z'), U('260101000000Z')],
  [U('500101000000Z'), U('491231235959Z')],
  [U('490101000000Z'), U('500101000000Z')],
  [U('0001010000Z'), U('0001020000Z')],
  [U('2601010000Z'), U('2701010000Z')],
  [U('260101000000+0100'), U('270101000000-0530')],
  [U('260101000000'), U('270101000000')],
  [U('261301000000Z'), U('270101000000Z')],
  [U('260001000000Z'), U('270100000000Z')],
  [U('260230000000Z'), U('270231000000Z')],
  [U('260101240000Z'), U('270101236000Z')],
  [U('260101235960Z'), U('270101235961Z')],
  [U('26010100000xZ'), U('270101000000Z')],
  [U(''), U('270101000000Z')],
  [U('260101000000Z'), U('')],
  [G('20260101000000Z'), G('20270101000000Z')],
  [G('19700101000000Z'), G('19700101000000Z')],
  [G('19000101000000Z'), G('21000101000000Z')],
  [G('00010101000000Z'), G('99991231235959Z')],
  [G('00000101000000Z'), G('99991231235959Z')],
  [G('20260101000000.5Z'), G('20270101000000.999Z')],
  [G('20260101000000.123456Z'), G('20270101000000Z')],
  [G('202601010000Z'), G('202701010000Z')],
  [G('20260101000000+0100'), G('20270101000000')],
  [G('2026-01-01T00:00:00Z'), G('2027-01-01T00:00:00Z')],
  [G('20261301000000Z'), G('20270101000000Z')],
  [G('20260229000000Z'), G('20280229000000Z')],
  [G('21000229000000Z'), G('20000229000000Z')],
  [G('99999999999999Z'), G('20270101000000Z')],
  [U('260101000000Z'), G('20270101000000Z')],
  [tlv(0x13, Buffer.from('260101000000Z')), U('270101000000Z')],
  [tlv(0x02, [1]), U('270101000000Z')],
  [U('260101000000Z'), U('270101000000Z'), U('280101000000Z')],
  [U('260101000000Z')],
]

export const SERIALS = [
  '00', '01', '7f', '0080', '00ff', '00ffffffff', '0100', '000001', '00', '80', 'ff', '', '0102030405060708090a0b0c0d0e0f1011121314',
  '00ff'.repeat(10), 'c3'.repeat(100), '7a'.repeat(1000), '00'.repeat(5), '00ab'.repeat(40),
]

const SAN = '2.5.29.17'
const dns = (value) => implicit(2, Buffer.from(value))
const general = {
  dns, email: (value) => implicit(1, Buffer.from(value)), uri: (value) => implicit(6, Buffer.from(value)),
  ip: (bytes) => implicit(7, Buffer.from(bytes)), dir: (n) => explicit(4, n), rid: (id) => implicit(8, oid(id).subarray(2)),
  other: (id, value) => implicit(0, oid(id), explicit(0, value)), x400: () => implicit(3, seq()), edi: () => implicit(5, seq()),
}
export const san = (...names) => extension(SAN, seq(...names))
export { general }

export const SANS = [
  san(dns('a.example'), dns('b.example')),
  san(general.email('x@y.example'), general.uri('https://x.example/p?q=1'), general.rid('1.2.3.4')),
  san(general.ip([127, 0, 0, 1]), general.ip([10, 1, 2, 3]), general.ip(Array(16).fill(0)), general.ip([0x20, 1, 0xd, 0xb8, ...Array(11).fill(0), 1])),
  san(general.ip([1, 2, 3]), general.ip([1, 2, 3, 4, 5]), general.ip([]), general.ip(Array(8).fill(255)), general.ip(Array(32).fill(1))),
  san(general.dir(name([['CN', 'dir'], ['O', 'x']])), general.other('1.3.6.1.4.1.311.20.2.3', text('u@d')), general.x400(), general.edi()),
  san(dns('é.example'), dns('a b'), dns(''), dns('<script>alert(1)</script>'), dns('x'.repeat(300))),
  san(implicit(9, Buffer.from('?')), implicit(31, Buffer.from('?'))),
  san(),
  extension(SAN, Buffer.from('not der')),
  extension(SAN, seq(tlv(0x82, [0xff, 0xfe]))),
  extension(SAN, Buffer.alloc(0)),
  extension(SAN, nul()),
  san(...Array.from({ length: 3 }, (_, i) => dns(`h${i}.example`))),
  san(...Array.from({ length: 200 }, (_, i) => dns(`host-${i}.example.com`))),
  san(...Array.from({ length: 700 }, (_, i) => (i % 3 ? dns(`host-${i}.example.com`) : general.ip([10, 0, i >> 8, i & 255])))),
]

const flagBits = (n, unused = 0, wide = false) => bits(wide ? Buffer.from([n >> 8, n & 255]) : Buffer.from([n]), unused)

export const KEY_USAGES = [
  ...[0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01, 0xff, 0xa0, 0x00, 0x55].map((n) => extension('2.5.29.15', flagBits(n), true)),
  extension('2.5.29.15', bits(Buffer.from([0x80, 0x80]), 7)),
  extension('2.5.29.15', bits(Buffer.from([0xff, 0x80]), 7)),
  extension('2.5.29.15', bits(Buffer.from([0xff, 0xff, 0xff]), 0)),
  extension('2.5.29.15', bits(Buffer.alloc(0), 0)),
  extension('2.5.29.15', bits(Buffer.from([0x05]), 5)),
  extension('2.5.29.15', bits(Buffer.from([0x05]), 9)),
  extension('2.5.29.15', Buffer.from([1, 2, 3])),
  extension('2.5.29.15', nul()),
]

const EKU = ['1.3.6.1.5.5.7.3.1', '1.3.6.1.5.5.7.3.2', '1.3.6.1.5.5.7.3.3', '1.3.6.1.5.5.7.3.4', '1.3.6.1.5.5.7.3.8', '1.3.6.1.5.5.7.3.9']
const ekuOf = (...ids) => extension('2.5.29.37', seq(...ids.map(oid)))
export const EKUS = [
  ekuOf(),
  ...EKU.map((id) => ekuOf(id)),
  ekuOf(...EKU),
  ekuOf(...EKU.toReversed()),
  ekuOf('2.5.29.37.0'),
  ekuOf('2.5.29.37.0', ...EKU),
  ekuOf('1.2.3.4.5', '1.3.6.1.5.5.7.3.1', '2.999.3', '1.3.6.1.4.1.311.10.3.4'),
  ekuOf('1.3.6.1.5.5.7.3.1', '1.3.6.1.5.5.7.3.1'),
  ekuOf('1.3.6.1.5.5.7.3.5', '1.3.6.1.5.5.7.3.6', '1.3.6.1.5.5.7.3.7', '1.3.6.1.5.5.7.3.10'),
  ekuOf('2.25.329800735698586629295641978511506172918'),
  ekuOf('1.2.3.18446744073709551616.5'),
  extension('2.5.29.37', nul()),
  extension('2.5.29.37', seq(nul())),
]

const BC = '2.5.29.19'
export const BASIC = [
  extension(BC, seq()), extension(BC, seq(bool(true))), extension(BC, seq(bool(false))), extension(BC, seq(bool(true), small(0)), true),
  extension(BC, seq(bool(true), small(3))), extension(BC, seq(bool(true), small(255))), extension(BC, seq(bool(true), uint('0100'))),
  extension(BC, seq(bool(true), uint('ffffffff'))), extension(BC, seq(bool(true), uint('0100000000'))), extension(BC, seq(bool(true), rawInt('ff'))),
  extension(BC, seq(small(2))), extension(BC, seq(bool(true), bool(true))), extension(BC, nul()), extension(BC, Buffer.from('xx')),
]

const KEY_ID = [Buffer.alloc(20, 0xab), Buffer.from('a'), Buffer.alloc(0), Buffer.alloc(64, 0x00), Buffer.from([0x0f, 0xf0, 0x00])]
export const IDENTIFIERS = [
  ...KEY_ID.map((id) => extension('2.5.29.14', octets(id))),
  ...KEY_ID.map((id) => extension('2.5.29.35', seq(implicit(0, id)))),
  extension('2.5.29.35', seq(implicit(1, explicit(4, name([['CN', 'ca']]))), implicit(2, Buffer.from([1, 2])))),
  extension('2.5.29.35', seq(implicit(0, Buffer.from([1, 2])), implicit(2, Buffer.from([1])))),
  extension('2.5.29.35', seq()),
  extension('2.5.29.35', nul()),
  extension('2.5.29.14', nul()),
  extension('2.5.29.14', Buffer.from([1, 2])),
]

// Extensions the reading leaves as bytes, and ones it does not know.
export const OTHERS = [
  extension('2.5.29.30', seq(explicit(0, seq(seq(implicit(2, Buffer.from('.example.com'))))))),
  extension('2.5.29.32', seq(seq(oid('2.5.29.32.0')))),
  extension('2.5.29.31', seq(seq(explicit(0, explicit(0, implicit(6, Buffer.from('http://crl.example/a.crl'))))))),
  extension('1.3.6.1.5.5.7.1.1', seq(seq(oid('1.3.6.1.5.5.7.48.1'), implicit(6, Buffer.from('http://ocsp.example'))))),
  extension('2.5.29.18', seq(dns('alt.example'))),
  extension('1.3.6.1.4.1.11129.2.4.2', octets(Buffer.alloc(40, 3))),
  extension('1.3.6.1.5.5.7.1.24', seq()),
  extension('2.5.29.36', seq()),
  extension('2.5.29.33', seq()),
  extension('2.5.29.9', seq()),
  extension('2.5.29.17', seq(dns('critical.example')), true),
  extension('1.2.3.4', Buffer.alloc(0)),
  extension('1.2.3.4', Buffer.from('any bytes é')),
  extension('1.2.3.4', Buffer.alloc(300, 0x61), true),
  extension('2.999.1.2.3', Buffer.from([0, 255, 128, 1])),
  extension('2.5.29.99', Buffer.alloc(1)),
]

export const KEYS = {
  rsa: [8, 15, 16, 24, 31, 32, 64, 127, 128, 255, 256, 257, 511, 512, 1024, 2048, 3072, 4096, 8192, 16384].map((n) =>
    rsaKey(`${'c7'.repeat(Math.max(1, Math.floor(n / 8)))}`.slice(0, Math.max(2, 2 * Math.floor(n / 8))))),
  rsaOdd: [
    rsaKey('00'), rsaKey('0000'), rsaKey('007f'), rsaKey('0000ff'), rsaKey('00ff'), rsaKey('7f'), rsaKey(''),
    rsaKey('c7'.repeat(100), '03'), rsaKey('c7'.repeat(100), '00'), rsaKey('c7'.repeat(100), ''), rsaKey('c7'.repeat(100), 'ff'.repeat(40)),
    rsaKey('c7'.repeat(100), '010001', Buffer.alloc(0)), rsaKey('c7'.repeat(100), '010001', oid('1.2.3')),
    seq(seq(oid(OIDS.rsa), nul()), bits(Buffer.from('not der'))), seq(seq(oid(OIDS.rsa), nul()), bits(Buffer.alloc(0))),
    seq(seq(oid(OIDS.rsa), nul()), bits(seq(uint('c7c7'), uint('03'), uint('04')))), seq(seq(oid(OIDS.rsa), nul()), bits(seq())),
    seq(seq(oid(OIDS.rsa), nul()), bits(seq(nul(), nul()))), seq(seq(oid(OIDS.rsa), nul()), bits(octets(Buffer.alloc(300)))),
    seq(seq(oid(OIDS.rsa), nul()), bits(seq(uint('c7'.repeat(3000)), uint('03')))), rsaKey('c7'.repeat(20000)),
  ],
  ec: [OIDS.p256, OIDS.p384, OIDS.p521, '1.3.132.0.10', '1.3.132.0.33', '1.3.132.0.35', '1.3.36.3.3.2.8.1.1.7', '1.2.3', null].map((c) => ecKey(c)),
  ecOdd: [
    seq(seq(oid(OIDS.ec), nul()), bits(Buffer.alloc(65, 4))),
    seq(seq(oid(OIDS.ec), seq(rawInt('01'), seq(oid('1.2.840.10045.1.1'), uint('ff')))), bits(Buffer.alloc(65, 4))),
    seq(seq(oid(OIDS.ec), text('P-256')), bits(Buffer.alloc(65, 4))), seq(seq(oid(OIDS.ec), oid(OIDS.p256)), bits(Buffer.alloc(0))),
    seq(seq(oid(OIDS.ec), oid(OIDS.p256), nul()), bits(Buffer.alloc(33, 2))),
  ],
  other: [
    edKey(OIDS.ed25519, 32), edKey(OIDS.ed448, 57), edKey('1.3.101.110', 32), edKey('1.3.101.111', 56), edKey('1.2.3.4', 4),
    seq(seq(oid(OIDS.ed25519), nul()), bits(Buffer.alloc(32, 7))),
    seq(seq(oid('1.2.840.10040.4.1'), seq(uint('c7c7'), uint('0b'), uint('09'))), bits(uint('0102'))),
    seq(seq(oid('1.2.840.113549.1.1.10'), seq()), bits(seq(uint('c7'.repeat(128)), uint('010001')))),
    seq(seq(oid('1.2.840.113549.1.3.1')), bits(Buffer.alloc(8))), seq(seq(oid('2.25.1234567890123456789012345678')), bits(Buffer.alloc(3))),
    seq(seq(), bits(Buffer.alloc(3))), seq(seq(nul()), bits(Buffer.alloc(3))), seq(nul()), seq(), nul(),
    seq(seq(oid(OIDS.rsa), nul()), nul()),
  ],
}

export const SIGNATURES = [
  OIDS.sha1Rsa, OIDS.sha256Rsa, OIDS.sha384Rsa, OIDS.sha512Rsa, OIDS.sha256Ec, OIDS.sha384Ec, OIDS.sha512Ec, OIDS.ed25519, OIDS.ed448,
  '1.2.840.113549.1.1.4', '1.2.840.113549.1.1.14', '1.2.840.113549.1.1.10', '1.2.840.10045.4.1', '1.2.840.10045.4.3.1', '1.2.840.10040.4.3',
  '2.16.840.1.101.3.4.3.2', '1.2.3.4.5', '2.25.1', '0.0', '2.999.18446744073709551615',
].map((id) => seq(oid(id), nul()))

export const ENVELOPES = {
  labels: ['CERTIFICATE', 'TRUSTED CERTIFICATE', 'X509 CERTIFICATE', 'CERTIFICATE REQUEST', 'NEW CERTIFICATE REQUEST', 'PUBLIC KEY', 'X509 CRL', 'PKCS7', 'CMS',
    'CERTIFICATE ', ' CERTIFICATE', 'certificate', 'Certificate', 'A', 'AB', 'a b', 'A  B', 'EC PARAMETERS', 'DH PARAMETERS', 'OPENSSH PRIVATE KEY', 'PGP PUBLIC KEY BLOCK', 'CERTIFICATEé', 'éé'],
  widths: [1, 2, 3, 4, 7, 16, 63, 64, 65, 76, 80, 120, 1000, 100000],
  eols: ['\n', '\r\n', '\r', '\n\n', '\r\n\r\n', ' ', ' ', '\n \n', ' \n', '\t\n', '\n\t'],
}

export { bool, nul, seq, set, tlv, certificate, pem }
