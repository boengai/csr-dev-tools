// The answers of `main`'s Unix Timestamp that logic-unix-timestamp is held to
// (src/tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/unix-timestamp/tests/javascript/corpus.mjs > crates/logic/unix-timestamp/tests/javascript/corpus.json
//
// The helpers are `main`'s own: they are read out of `TimeUnixTimestamp.tsx`
// (types stripped), so the corpus follows the component. Only `writeDate` and
// the two `onChange`s live inside the component's JSX; they are written out
// below as they are there, and the script stops if the component no longer
// holds those lines.
//
// A time zone is the browser's data: each zone below has had one offset since
// 1951, so the Rust test reads it as a fixed offset (and no date is before it).
// `new Date(y, …)` reads a year from 0 to 99 as 1900 to 1999 and no browser date
// field gives one, so no date here is before the year 100.
import { readFileSync } from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'

import { isValidTimestamp } from '../../../../../src/utils/validation.ts'

const component = readFileSync(new URL('../../../../../src/components/feature/time/TimeUnixTimestamp.tsx', import.meta.url), 'utf8')

const start = component.indexOf('const INVALID')
const end = component.indexOf('/**\n * One source')
if (start < 0 || end < 0) throw new Error('TimeUnixTimestamp.tsx no longer has the helpers this reads')
const helpers = stripTypeScriptTypes(component.slice(start, end))
const { computeDates, parseTimestamp, isMilliseconds, localDate, localTime } = new Function(
  'isValidTimestamp',
  `${helpers}\nreturn { computeDates, parseTimestamp, isMilliseconds, localDate, localTime }`,
)(isValidTimestamp)

for (const line of [
  'onChange={(val: string) => val && writeDate(val, current ? localTime(current) : \'00:00\')}',
  'onChange={(val: string) => val && writeDate(current ? localDate(current) : localDate(new Date()), val)}',
  'const d = new Date(y ?? 0, (mo ?? 1) - 1, day ?? 1, h ?? 0, mi ?? 0, current?.getSeconds() ?? 0)',
  'setFieldsImmediate({ source: String(inMs ? d.getTime() : Math.floor(d.getTime() / 1_000)) })',
  'setFieldsImmediate({ source: String(Math.floor(Date.now() / 1_000)) })',
]) {
  if (!component.includes(line)) throw new Error(`TimeUnixTimestamp.tsx no longer holds: ${line}`)
}

// `Date.now()` for the cases: 2023-11-14 22:13:20 UTC.
const NOW = 1_700_000_000_000

// The date field's and the time field's `onChange`, with the clock fixed.
const pick = (source, kind, val) => {
  const current = parseTimestamp(source)
  const inMs = current != null && isMilliseconds(Number(source.trim()))
  const writeDate = (date, time) => {
    const [y, mo, day] = date.split('-').map(Number)
    const [h, mi] = time.split(':').map(Number)
    const d = new Date(y ?? 0, (mo ?? 1) - 1, day ?? 1, h ?? 0, mi ?? 0, current?.getSeconds() ?? 0)
    if (Number.isNaN(d.getTime())) return null
    return String(inMs ? d.getTime() : Math.floor(d.getTime() / 1_000))
  }
  return kind === 'date'
    ? writeDate(val, current ? localTime(current) : '00:00')
    : writeDate(current ? localDate(current) : localDate(new Date(NOW)), val)
}

// Hand-picked: the spec's inputs, then where JavaScript and Rust could differ.
const SOURCES = [
  '',
  ' ',
  '0',
  '1',
  '999',
  '1700000000',
  '1700000045',
  ' 1700000000 ',
  ' 1700000000﻿',
  '\u00851700000000',
  '1700000000\n',
  '100000000000',
  '100000000001',
  '99999999999',
  '1700000000000',
  '1700000045999',
  '4398046511103',
  '4398046511104',
  '0001700000000',
  '007',
  '-1',
  '1.5',
  '1700000000.5',
  'abc',
  'NaN',
  'Infinity',
  '1e3',
  '1e10',
  '0x10',
  '0xFF',
  '0o17',
  '0b1010',
  '17 00',
  '٣',
  '１２３',
  '18446744073709551615',
  '18446744073709551616',
  '99999999999999999999999999999999',
  '1'.repeat(400),
]

// What a pick is made over: no timestamp, a bad one, and each unit and edge.
const PICK_SOURCES = [
  '',
  'abc',
  '0',
  '99999999999',
  '100000000000',
  '1700000000',
  '1700000045',
  ' 1700000000 ',
  '1700000000000',
  '1700000045999',
  '4398046511103',
]

const DATES = [
  '2023-11-14',
  '1970-01-01',
  '1970-01-02',
  '1969-12-31',
  '1971-06-15',
  '2000-02-29',
  '1999-12-31',
  '2038-01-19',
  '2100-12-31',
  '9999-12-31',
  '10000-01-01',
  '139000-06-01',
  '275760-09-13',
  '275760-09-12',
]

const TIMES = ['00:00', '00:01', '07:05', '12:34', '23:59', '23:00']

// Unix timestamps hold no offset that changed after 1970 in these.
const ZONES = ['UTC', 'Asia/Kolkata', 'Asia/Tokyo', 'Asia/Riyadh', 'Pacific/Honolulu', 'Pacific/Pago_Pago']

const rows = SOURCES.map((source) => {
  process.env.TZ = 'UTC'
  try {
    const all = computeDates({ source })
    const local = all.find((row) => row.label === 'Local')
    if (!local) throw new Error('no Local row')
    return { source, trimmed: source.trim(), rows: all.filter((row) => row.label !== 'Local').map(({ label, value, copy }) => ({ label, value, copy: copy !== false })) }
  } catch (error) {
    return { source, trimmed: source.trim(), error: error.message }
  }
})

const zones = ZONES.map((tz) => {
  process.env.TZ = tz
  const offset = -new Date(0).getTimezoneOffset()
  const shown = SOURCES.map((source) => {
    const current = parseTimestamp(source)
    return { source, trimmed: source.trim(), date: current ? localDate(current) : '', time: current ? localTime(current) : '' }
  })
  const picks = []
  for (const source of PICK_SOURCES) {
    for (const date of DATES) picks.push({ source, trimmed: source.trim(), kind: 'date', value: date, result: pick(source, 'date', date) })
    for (const time of TIMES) picks.push({ source, trimmed: source.trim(), kind: 'time', value: time, result: pick(source, 'time', time) })
  }
  // The offset must not change over the span: a zone that moved would read
  // wrongly as a fixed one.
  for (const probe of [0, 1_700_000_000_000, 4_398_046_511_103, 8_640_000_000_000_000]) {
    if (-new Date(probe).getTimezoneOffset() !== offset) throw new Error(`${tz} has more than one offset`)
  }
  return { tz, offset, shown, picks }
})

process.env.TZ = 'UTC'
console.log(JSON.stringify({ now: NOW, nowSeconds: Math.floor(NOW / 1_000), rows, zones }))
