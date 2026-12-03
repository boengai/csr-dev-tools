// The answers logic-crontab is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/crontab/tests/javascript/corpus.mjs > crates/logic/crontab/tests/javascript/corpus.json
//
// The expression: `main`'s `buildCronExpression`, `describeCron` and
// `getNextRuns` (src/utils/crontab.ts, run as they are) over configs, with
// `new Date()` fixed to each `NOWS` in turn. `crontab.ts` imports
// `./cron-parser` with no extension, which Node does not resolve, so it is run
// from a copy with that import pointed at the file and its type lines taken
// out. `main` counts its runs in UTC, so no time zone should change an answer:
// the script runs the corpus under each of `ZONES` (a child process each, with
// `TZ` set) and stops if two of them differ.
// The editors: the three expressions of `CrontabGenerator.tsx` that read a box
// (`parseInt`, the range and the interval's `||`), read out of that file and
// run, and the JavaScript built-ins the logic stands on (`parseInt`, `Number`
// and `String` of a number).
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const root = (path) => fileURLToPath(new URL(`../../../../../${path}`, import.meta.url))

const NOWS = [1_700_000_000_000, 1_709_251_199_999, 1_735_689_600_000, 0, 4_102_444_800_000]
const ZONES = ['UTC', 'Pacific/Kiritimati']

const field = (mode, rest = {}) => ({ mode, ...rest })
const every = field('every')

// The configs: hand-picked, then every field's choices combined from a fixed seed.
const CHOICES = [
  every, every, every,
  field('specific', { values: [] }), field('specific'), field('specific', { values: [5] }),
  field('specific', { values: [30, 0, 15] }), field('specific', { values: [1, 1, 2] }),
  field('specific', { values: [0, 59] }), field('specific', { values: [12, 31, 2] }),
  field('specific', { values: [1.5, 2] }), field('specific', { values: [-3, 100] }),
  field('specific', { values: [1e21] }), field('specific', { values: [1e-7, 5e-324] }),
  field('specific', { values: [-0, 0] }), field('specific', { values: [100000000000000000000] }),
  field('range', { rangeStart: 9, rangeEnd: 17 }), field('range', { rangeStart: 17, rangeEnd: 9 }),
  field('range', { rangeStart: 5, rangeEnd: 5 }), field('range', { rangeStart: 0, rangeEnd: 0 }),
  field('range', { rangeStart: 1 }), field('range', { rangeEnd: 9 }), field('range'),
  field('range', { rangeStart: 1.5, rangeEnd: 2.5 }), field('range', { rangeStart: -1, rangeEnd: 1 }),
  field('range', { rangeStart: 0, rangeEnd: 1e21 }), field('range', { rangeStart: 1e-7, rangeEnd: 1 }),
  field('interval', { interval: 5 }), field('interval', { interval: 1 }), field('interval', { interval: 0 }),
  field('interval', { interval: -3 }), field('interval', { interval: 2.5 }), field('interval'),
  field('interval', { interval: 61 }), field('interval', { interval: 1e21 }), field('interval', { interval: 1e-7 }),
  // Parts a mode does not use are left as they were.
  field('every', { values: [1, 2], interval: 5, rangeStart: 1, rangeEnd: 2 }),
  field('specific', { values: [3], interval: 5, rangeStart: 1, rangeEnd: 2 }),
  field('range', { values: [3], interval: 5, rangeStart: 2, rangeEnd: 4 }),
  field('interval', { values: [3], interval: 7, rangeStart: 2, rangeEnd: 4 }),
]
const NAMES = ['minute', 'hour', 'dayOfMonth', 'month', 'dayOfWeek']
const HAND = [
  { minute: every, hour: every, dayOfMonth: every, month: every, dayOfWeek: every },
  { minute: field('specific', { values: [0, 30] }), hour: every, dayOfMonth: every, month: every, dayOfWeek: every },
  { minute: every, hour: field('range', { rangeStart: 9, rangeEnd: 17 }), dayOfMonth: every, month: every, dayOfWeek: every },
  { minute: field('interval', { interval: 5 }), hour: every, dayOfMonth: every, month: every, dayOfWeek: every },
  { minute: every, hour: field('range', { rangeStart: 17, rangeEnd: 9 }), dayOfMonth: every, month: every, dayOfWeek: every },
  {
    minute: field('specific', { values: [0] }), hour: field('range', { rangeStart: 9, rangeEnd: 17 }),
    dayOfMonth: every, month: every, dayOfWeek: field('specific', { values: [1, 2, 3, 4, 5] }),
  },
  // The golden's current value.
  {
    dayOfMonth: every, dayOfWeek: every, hour: field('interval', { interval: 1 }),
    minute: field('interval', { interval: 5 }), month: every,
  },
  // Dates that are rare or never.
  {
    minute: field('specific', { values: [0] }), hour: field('specific', { values: [0] }),
    dayOfMonth: field('specific', { values: [31] }), month: field('specific', { values: [2] }), dayOfWeek: every,
  },
  {
    minute: field('specific', { values: [0] }), hour: field('specific', { values: [0] }),
    dayOfMonth: field('specific', { values: [29] }), month: field('specific', { values: [2] }),
    dayOfWeek: field('specific', { values: [1] }),
  },
]
let seed = 20_261_203
const random = (bound) => {
  seed = (Math.imul(seed, 1_103_515_245) + 12_345) >>> 0
  return (seed >>> 8) % bound
}
// A choice the editors can make, in a field's own range, most of the time; one
// of the odd ones above (a saved value can be anything) one time in ten.
const RANGE = { minute: [0, 59], hour: [0, 23], dayOfMonth: [1, 31], month: [1, 12], dayOfWeek: [0, 6] }
const within = ([min, max]) => min + random(max - min + 1)
const sane = (name) => {
  const range = RANGE[name]
  switch (random(4)) {
    case 0:
      return every
    case 1:
      return field('specific', { values: Array.from({ length: 1 + random(3) }, () => within(range)) })
    case 2:
      return field('range', { rangeStart: within(range), rangeEnd: within(range) })
    default:
      return field('interval', { interval: 1 + random(12) })
  }
}
const generated = []
for (let i = 0; i < 700; i++) {
  generated.push(
    Object.fromEntries(NAMES.map((name) => [name, random(10) === 0 ? CHOICES[random(CHOICES.length)] : sane(name)])),
  )
}
const configs = [...HAND, ...generated].map((config) => JSON.stringify(config))

// Numbers, by the text JSON gives them.
const NUMBERS = [
  '0', '-0', '1', '-1', '5', '59', '1.5', '-1.5', '0.1', '0.30000000000000004', '100', '1000000', '123456789',
  '99999999999999990000', '100000000000000000000', '1e21', '1e+21', '1.5e21', '-1e21', '1.2345e25', '1e300',
  '1.7976931348623157e308', '0.000001', '0.0000015', '1e-6', '1e-7', '1.5e-7', '-1e-7', '5e-324', '123456789.123456789',
  '0.1e1', '4294967296', '9007199254740993', '9007199254740992', '1e20', '1.5e20', '999999999999999900000',
]
for (let n = -5; n <= 70; n++) NUMBERS.push(String(n))
const numbers = [...new Set(NUMBERS)].map((text) => ({ text, written: String(JSON.parse(text)) }))

// A number as text, which JSON can hold when it is `Infinity`, and with no sign on zero.
const plain = (n) => (Object.is(n, -0) ? '0' : String(n))

// Texts a box can hold, and what `parseInt` and `Number` make of them.
const whitespace = []
for (let code = 0; code <= 0x10ffff; code++) {
  if (code >= 0xd800 && code <= 0xdfff) continue
  if (/\s/.test(String.fromCodePoint(code))) whitespace.push(String.fromCodePoint(code))
}
const BASE = [
  '', ' ', '0', '-0', '+0', '00', '5', '-5', '+5', '05', '007', '59', '60', '23', '24', '31', '32', '1.5', '5.9', '-5.9',
  '.5', '5.', '1e1', '1e3', '5abc', 'abc', '0x10', '0b1', '0o7', '0XfF', '0B11', '0O17', '0x', '0b', '0o', '0xg', '0b2', '0o8', '-0x10', '- 5', '+ 5', '--5', '++5', '-', '+', '5-', '5,6', '1,2,3',
  '٣', '５', '5٣', 'Infinity', '-Infinity', 'NaN', 'nan', 'inf', 'infinity', '1_000', '1 000', '99999999999999999999',
  '999999999999999999999999999999', '9'.repeat(400), '-' + '9'.repeat(400), '0.000001', '00000000000000000000005',
]
const SPACED = whitespace.flatMap((space) => [`${space}5`, `5${space}`, `${space}-5${space}`, space])
const texts = [...new Set([...BASE, ...SPACED, '\u0085 5', '5\u0085', '᠎5', '​5', '﻿5'])]
const ints = texts.map((text) => {
  const parsed = parseInt(text, 10)
  return { text, parsed: Number.isNaN(parsed) ? null : plain(parsed), number: !Number.isNaN(Number(text)) }
})

// The boxes' own expressions, read out of the component.
const normal = (text) => text.replace(/\s+/g, ' ')
const source = normal(readFileSync(root('src/components/feature/time/CrontabGenerator.tsx'), 'utf8'))
const snippet = (expected) => {
  if (!source.includes(normal(expected))) {
    throw new Error(`CrontabGenerator.tsx no longer has ${expected}: update the corpus`)
  }
  return expected
}
const specific = new Function(
  'value', 'min', 'max',
  `return ${snippet("value .split(',') .map((s) => parseInt(s.trim(), 10)) .filter((n) => !isNaN(n) && n >= min && n <= max)")}`,
)
const start = new Function('value', 'min', `return ${snippet('parseInt(value, 10) || min')}`)
const end = new Function('value', 'max', `return ${snippet('parseInt(value, 10) || max')}`)
const interval = new Function('value', `return ${snippet('parseInt(value, 10) || 1')}`)
const RANGES = [[0, 59], [0, 23], [1, 31], [1, 12], [0, 6]]
const LISTS = [
  '', '5', '0,30', '30,0,15', '1,2,3', ' 5 , 6 ', '5,,6', ',5', '5,', 'a,5,b', '60,59,-1', '0,0,0', '1.5,2.5', '5abc,6x',
  '٣,4', '1e1,2', '99999999999999999999,5', '-0,0', ' 5,　6', '24,23,0', '31,32,0,1',
]
const editors = {
  values: LISTS.flatMap((text) =>
    RANGES.map(([min, max]) => ({ text, min, max, kept: specific(text, min, max).map(Number) })),
  ),
  start: texts.flatMap((text) => [0, 1].map((min) => ({ text, min, value: plain(start(text, min)) }))),
  end: texts.flatMap((text) => [23, 31, 59].map((max) => ({ text, max, value: plain(end(text, max)) }))),
  interval: texts.map((text) => ({ text, value: plain(interval(text)) })),
}

const run = async () => {
  const dir = mkdtempSync(join(tmpdir(), 'crontab-corpus-'))
  const parser = pathToFileURL(root('src/utils/cron-parser.ts')).href
  const copy = readFileSync(root('src/utils/crontab.ts'), 'utf8')
    .replace("from './cron-parser'", `from '${parser}'`)
    .replace(/^import type .*$/gm, '')
    .replace(/^export type .*$/gm, '')
  writeFileSync(join(dir, 'crontab.ts'), copy)
  const { buildCronExpression, describeCron, getNextRuns } = await import(pathToFileURL(join(dir, 'crontab.ts')).href)

  const RealDate = Date
  let now = 0
  globalThis.Date = class extends RealDate {
    constructor(...args) {
      if (args.length === 0) super(now)
      else super(...args)
    }
    static now() {
      return now
    }
  }
  const cases = configs.map((config, i) => {
    const expression = buildCronExpression(JSON.parse(config))
    // The hand-picked configs under every `now`, the others under the first two.
    const nows = i < HAND.length ? NOWS : NOWS.slice(0, 2)
    const runs = nows.map((at) => {
      now = at
      return getNextRuns(expression, 5)
    })
    return { config, expression, description: describeCron(expression), runs }
  })
  globalThis.Date = RealDate
  return cases
}

if (process.env.CORPUS_CHILD) {
  process.stdout.write(JSON.stringify(await run()))
} else {
  const self = fileURLToPath(import.meta.url)
  const answers = ZONES.map((tz) =>
    execFileSync(process.execPath, [self], {
      env: { ...process.env, CORPUS_CHILD: '1', TZ: tz },
      maxBuffer: 1 << 28,
    }).toString(),
  )
  const [first, ...rest] = answers
  for (const [i, answer] of rest.entries()) {
    if (answer !== first) throw new Error(`${ZONES[i + 1]} answers differently from ${ZONES[0]}`)
  }
  const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
  const { values, ...boxes } = editors
  process.stdout.write(
    `{"nows":${JSON.stringify(NOWS)},\n"zones":${JSON.stringify(ZONES)},\n"cases":[\n${lines(JSON.parse(first))}\n],\n` +
      `"numbers":[\n${lines(numbers)}\n],\n"ints":[\n${lines(ints)}\n],\n` +
      `"editors":{"values":[\n${lines(values)}\n],\n"start":[\n${lines(boxes.start)}\n],\n` +
      `"end":[\n${lines(boxes.end)}\n],\n"interval":[\n${lines(boxes.interval)}\n]}}\n`,
  )
}
