// The answers of `main`'s `src/utils/ip-subnet.ts` that logic-ip-subnet is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/ip-subnet/tests/javascript/corpus.mjs > crates/logic/ip-subnet/tests/javascript/corpus.json
import {
  calculateSubnet,
  computeSubnet,
  ipToBinary,
  ipToNumber,
  maskToPrefix,
  numberToIp,
  parseCidr,
  prefixToMask,
  validateIpv4,
  validatePrefixLength,
  validateSubnetMask,
} from '../../../../../src/utils/ip-subnet.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (list) => list[next(list.length)]

// Parts that are valid, and parts where a hand-written check and a library differ.
const PARTS = ['0', '1', '9', '10', '99', '100', '127', '128', '192', '199', '200', '249', '250', '254', '255', '256', '300', '999', '1000', '00', '01', '001', '010', '0255', '', ' ', '-1', '+1', '1.5', '1e2', '0x1', '٣', '１', 'a', '１２', '99999999999999999999999', '000', '0'.repeat(40)]
const SEPARATORS = ['.', '.', '.', '.', ',', ' ', '..', '/']
const WRAPS = ['', '', '', ' ', '\n', '\t', ' ', ' ', '﻿', '\u0085']

const addresses = new Set()
for (const part of PARTS) {
  for (const base of ['1.2.3.4', '255.255.255.255', '0.0.0.0', '192.168.1.0']) {
    const parts = base.split('.')
    for (let at = 0; at < 4; at += 1) addresses.add(parts.map((p, i) => (i === at ? part : p)).join('.'))
  }
}
for (const wrap of WRAPS) for (const base of ['1.2.3.4', '10.0.0.0']) addresses.add(wrap + base).add(base + wrap).add(wrap + base + wrap)
for (const text of ['', '.', '...', '....', '1', '1.2', '1.2.3', '1.2.3.4.5', '1.2.3.4.', '.1.2.3.4', '1..3.4', 'abc.def.ghi.jkl', '01.02.03.04', '-1.0.0.0', '1.2.3.256', '256.1.1.1', '1,2,3,4', '1.2.3.4/24']) addresses.add(text)
for (let i = 0; i < 1000; i += 1) {
  const count = pick([3, 4, 4, 4, 4, 5])
  let text = ''
  for (let j = 0; j < count; j += 1) text += (j === 0 ? '' : pick(SEPARATORS)) + pick(PARTS)
  addresses.add(pick(WRAPS) + text + pick(WRAPS))
}
for (let i = 0; i < 600; i += 1) addresses.add(Array.from({ length: 4 }, () => next(256)).join('.'))
// The edges of every octet.
for (const edge of [0, 1, 127, 128, 254, 255]) for (let at = 0; at < 4; at += 1) addresses.add(Array.from({ length: 4 }, (_, i) => (i === at ? edge : 0)).join('.'))

const masks = new Set()
for (let prefix = 0; prefix <= 32; prefix += 1) {
  masks.add(prefixToMask(prefix))
  // One bit off the contiguous run, and the run with a zero moved in.
  const number = prefix === 0 ? 0 : (~0 << (32 - prefix)) >>> 0
  for (let bit = 0; bit < 32; bit += 1) masks.add(numberToIp((number ^ (1 << bit)) >>> 0))
}
for (const text of ['255.255.255.254', '255.255.255.253', '0.0.0.1', '128.0.0.0', '127.255.255.255', '255.255.255.255', '0.0.0.0', '255.255.255.0 ', ' 255.255.255.0', '255.255.255.00', '255.255.255']) masks.add(text)
for (const text of addresses) if (next(8) === 0) masks.add(text)

const prefixes = [0, 1, 8, 16, 24, 31, 32, 33, 34, 64, 100, 255, 256, -1, -0.5, 0.5, 1.5, 32.5, 1e21, NaN, Infinity, -Infinity]

const prefixTexts = new Set(['', '0', '00', '000', '8', '08', '24', '024', '0024', '32', '032', '0032', '33', '033', '1e1', '0x10', '-1', '+1', '1.5', ' 1', '1 ', '1\n', '٢٤', '２４', '9'.repeat(30), '0'.repeat(30), '0'.repeat(30) + '24', '0'.repeat(30) + '33', '100', '256', '4294967296', '18446744073709551616'])
for (let n = 0; n <= 40; n += 1) prefixTexts.add(String(n))

const cidrs = new Set()
for (const text of prefixTexts) for (const ip of ['192.168.1.0', '10.0.0.5', '0.0.0.0', '255.255.255.255', '01.2.3.4', ' 1.2.3.4', '1.2.3']) cidrs.add(`${ip}/${text}`)
for (const ip of addresses) if (next(3) === 0) cidrs.add(`${ip}/${pick(['24', '8', '32', '0', '31'])}`)
for (const text of ['', '/', '//', '/24', '1.2.3.4', '1.2.3.4/', '1.2.3.4//24', '1.2.3.4/24/', '1.2.3.4/24/8', '1.2.3.4/24 ', ' 1.2.3.4/24', '192.168.1.0/24', 'not-an-ip/24', '999.999.999.999/24', '192.168.1.0/33', '1.2.3.4\\24', '1.2.3.4/２４']) cidrs.add(text)
for (let i = 0; i < 600; i += 1) cidrs.add(pick(WRAPS) + `${pick(PARTS)}.${pick(PARTS)}.${pick(PARTS)}.${pick(PARTS)}/${pick([...prefixTexts])}` + pick(WRAPS))

// A subnet result as an object of the fields the Rust side holds, in one place.
const subnet = (ip, prefix) => calculateSubnet(ip, prefix)

const validIps = [...addresses].filter(validateIpv4)
const calculations = []
for (const ip of validIps.slice(0, 600)) calculations.push({ ip, prefix: next(33) })
for (let prefix = 0; prefix <= 32; prefix += 1) for (const ip of ['0.0.0.0', '255.255.255.255', '192.168.77.123', '10.0.0.1', '172.16.5.4', '1.2.3.7']) calculations.push({ ip, prefix })

const result = (ip, prefix) => ({ ip, prefix, ...subnet(ip, prefix) })

// What `handleModeChange` and `handlePreset` of IpSubnetCalculator.tsx do: copied
// character for character (they are inside the component and cannot be imported),
// with the state as an object in place of `setFields`.
const DEFAULT_IP = '192.168.1.0'
const handleModeChange = (inputs, newMode) => {
  const { cidrInput, ipInput, maskInput, mode } = inputs
  const { result: current } = computeSubnet(inputs)
  const out = { ...inputs }
  const set = (patch) => Object.assign(out, patch)
  if (newMode === 'cidr') {
    set({ cidrInput: current?.cidr ?? cidrInput, mode: newMode })
  } else if (current) {
    set({ ipInput: current.networkAddress, maskInput: current.subnetMask, mode: newMode })
  } else {
    set({ mode: newMode })
  }
  return out
}
const handlePreset = (inputs, prefix) => {
  const { cidrInput, ipInput, mode } = inputs
  const out = { ...inputs }
  const set = (patch) => Object.assign(out, patch)
  if (mode === 'cidr') {
    const parsed = parseCidr(cidrInput)
    const ip = parsed ? parsed.ip : DEFAULT_IP
    set({ cidrInput: `${ip}/${prefix}` })
  } else {
    const ip = ipInput || DEFAULT_IP
    const mask = prefixToMask(prefix)
    if (validateIpv4(ip)) {
      set({ ipInput: ip, maskInput: mask })
    } else {
      set({ maskInput: mask })
    }
  }
  return out
}
// `formatBinarySegment` and `BinaryDisplay`'s split.
const formatBinarySegment = (bits, startBitIndex) => {
  let text = ''
  for (let i = 0; i < bits.length; i++) {
    const globalIndex = startBitIndex + i
    if (globalIndex > 0 && globalIndex % 8 === 0) text += '.'
    text += bits[i]
  }
  return text
}
const splitBinary = (binary, prefixLength) => {
  const bitsOnly = binary.replace(/\./g, '')
  return [formatBinarySegment(bitsOnly.slice(0, prefixLength), 0), formatBinarySegment(bitsOnly.slice(prefixLength), prefixLength)]
}

// Boxes for `computeSubnet`: every mode, over addresses, masks and CIDRs, and blanks.
const BLANKS = ['', ' ', '\n', ' ', '﻿', '\u0085', ' ', '​']
const boxes = []
const mix = (list) => pick(list)
const addressList = [...addresses]
const maskList = [...masks]
const cidrList = [...cidrs]
for (const cidr of cidrList) boxes.push({ cidrInput: cidr, ipInput: '', maskInput: '', mode: 'cidr' })
for (const blank of BLANKS) {
  boxes.push({ cidrInput: blank, ipInput: '', maskInput: '', mode: 'cidr' })
  boxes.push({ cidrInput: '', ipInput: blank, maskInput: blank, mode: 'ip-mask' })
  boxes.push({ cidrInput: '', ipInput: '10.0.0.1', maskInput: blank, mode: 'ip-mask' })
  boxes.push({ cidrInput: '', ipInput: blank, maskInput: '255.0.0.0', mode: 'ip-mask' })
}
for (let i = 0; i < 600; i += 1) {
  const ip = next(3) === 0 ? mix(addressList) : validIps[next(validIps.length)]
  const mask = next(3) === 0 ? mix(maskList) : prefixToMask(next(33))
  boxes.push({ cidrInput: mix(cidrList), ipInput: ip, maskInput: mask, mode: 'ip-mask' })
}
// The other mode's boxes hold something, and must not matter.
for (let i = 0; i < 200; i += 1) boxes.push({ cidrInput: mix(cidrList), ipInput: mix(addressList), maskInput: mix(maskList), mode: 'cidr' })

const transitions = boxes.filter((_, i) => i % 4 === 0).map((inputs) => ({
  inputs,
  toCidr: handleModeChange(inputs, 'cidr'),
  toIpMask: handleModeChange(inputs, 'ip-mask'),
}))
const presets = []
for (const inputs of boxes.filter((_, i) => i % 24 === 0)) for (const prefix of [8, 16, 24, 25, 26, 27, 28, 29, 30, 31, 32]) presets.push({ inputs, prefix, after: handlePreset(inputs, prefix) })

const binaries = []
for (const ip of validIps.slice(0, 80)) for (let prefix = 0; prefix <= 32; prefix += 1) binaries.push({ ip, prefix, parts: splitBinary(ipToBinary(ip), prefix) })

// `toLocaleString()` of a whole number, in en-US as the journey runs it.
const counts = [0, 1, 2, 10, 99, 100, 999, 1000, 1001, 9999, 10000, 99999, 100000, 999999, 1000000, 16777214, 4294967294, 4294967295]
for (let i = 0; i < 100; i += 1) counts.push(next(4294967296))

const corpus = {
  addresses: [...addresses].map((input) => ({ input, valid: validateIpv4(input), number: validateIpv4(input) ? ipToNumber(input) : null, binary: validateIpv4(input) ? ipToBinary(input) : null })),
  masks: [...masks].map((input) => ({ input, valid: validateSubnetMask(input), prefix: validateSubnetMask(input) ? maskToPrefix(input) : null })),
  prefixes: prefixes.map((prefix) => ({ prefix: Number.isNaN(prefix) ? 'NaN' : prefix === Infinity ? 'Infinity' : prefix === -Infinity ? '-Infinity' : prefix, valid: validatePrefixLength(prefix) })),
  maskOf: Array.from({ length: 33 }, (_, prefix) => ({ prefix, mask: prefixToMask(prefix) })),
  numbers: Array.from({ length: 300 }, () => next(4294967296)).concat([0, 1, 255, 256, 65535, 65536, 16777215, 16777216, 2147483647, 2147483648, 4294967295]).map((number) => ({ number, ip: numberToIp(number) })),
  cidrs: [...cidrs].map((input) => {
    const parsed = parseCidr(input)
    return { input, parsed }
  }),
  calculations: calculations.map(({ ip, prefix }) => result(ip, prefix)),
  boxes: boxes.map((inputs) => ({ inputs, output: computeSubnet(inputs) })),
  transitions,
  presets,
  binaries,
  counts: counts.map((count) => ({ count, text: count.toLocaleString('en-US') })),
}
const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{${Object.entries(corpus).map(([key, rows]) => `"${key}":[\n${lines(rows)}\n]`).join(',\n')}}`)
