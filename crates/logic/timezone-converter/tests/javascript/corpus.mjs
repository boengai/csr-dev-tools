// The answers of `main`'s Timezone Converter that logic-timezone-converter is
// held to (src/tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/timezone-converter/tests/javascript/corpus.mjs > crates/logic/timezone-converter/tests/javascript/corpus.json
//
// The functions are `main`'s own: `src/utils/timezone-converter.ts` is read
// with its types stripped, and the helpers of `TimezoneConverter.tsx` that
// make the rows are read out of the component, so the corpus follows both. A
// zone's clock, short name and offset are the browser's ICU data, which Rust
// cannot compute: each moment a case asks a zone about is recorded under
// `answers` ("zone|ms"), as the platform layer asks it, and the Rust test
// replays them. A zone the test asks about and no case recorded fails it.
import { readFileSync } from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'

const read = (path) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

const util = stripTypeScriptTypes(read('src/utils/timezone-converter.ts')).replace(/^export /gm, '')
const react = new Function(
  `${util}\nreturn { buildTimezoneIndex, convertTimezone, getTimezoneList, parseDateTimeInput, parseOffsetToMinutes, searchTimezones }`,
)()

const component = read('src/components/feature/time/TimezoneConverter.tsx')
const start = component.indexOf('const DEFAULT_TARGETS')
const end = component.indexOf('const toolEntry')
if (start < 0 || end < 0) throw new Error('TimezoneConverter.tsx no longer has the helpers this reads')
const helpers = stripTypeScriptTypes(component.slice(start, end))
const { computeConversion, getInitialTargets, cityOf } = new Function(
  'parseDateTimeInput',
  'convertTimezone',
  `${helpers}\nreturn { computeConversion, getInitialTargets, cityOf }`,
)(react.parseDateTimeInput, react.convertTimezone)

// What the platform layer asks of a zone: its clock on a 24-hour clock with no
// hour 24 (`bc` where the era is not the common one, which the layer answers
// with no clock), its short name and its long offset, in `en-US`.
const CLOCK = { day: '2-digit', era: 'short', hour: '2-digit', hourCycle: 'h23', minute: '2-digit', month: '2-digit', second: '2-digit', year: 'numeric' }
const answers = {}
const ask = (zone, ms) => {
  const key = `${zone}|${ms}`
  if (answers[key]) return
  const date = new Date(ms)
  const part = (options, type, fallback) =>
    new Intl.DateTimeFormat('en-US', { timeZone: zone, ...options }).formatToParts(date).find((p) => p.type === type)?.value ?? fallback
  const parts = new Intl.DateTimeFormat('en-US', { timeZone: zone, ...CLOCK }).formatToParts(date)
  const n = (type) => Number(parts.find((p) => p.type === type)?.value ?? '0')
  answers[key] = {
    time: [n('year'), n('month'), n('day'), n('hour'), n('minute'), n('second')],
    bc: parts.find((p) => p.type === 'era')?.value === 'BC',
    abbreviation: part({ timeZoneName: 'short' }, 'timeZoneName', ''),
    offset: part({ timeZoneName: 'longOffset' }, 'timeZoneName', 'GMT'),
  }
}

const message = (run) => {
  try {
    return { value: run() }
  } catch (error) {
    return { error: error.message }
  }
}

// Where `main` answers wrongly, the answer this port gives instead, from a
// reference written here. `parseDateTimeInput` reads the zone's offset at the
// clock taken as a UTC moment, so for the hours after a change of clocks it
// uses the old offset and is an hour off, or takes the later of two moments
// for a repeated clock; it does not read the seconds; it
// reads the zone's own year 99 as 1999 (`Date.UTC`), so a moment in the year
// 100 west of UTC is some 1,900 years off; and a clock before the year 1 is
// shown as a positive year. The reference finds the offset at the moment the
// clock names (the offsets a day before and after are the ones that can apply,
// each is kept if the zone has it at the moment it gives, and the earliest
// moment is taken: a clock that happens twice is the first, one that does not
// happen is read with the offset from before and goes forward), reads
// the seconds and the zone's year as they are, and says so for a clock before
// the year 1. Each row where the two differ has the reference as `fixed`.
const exactMs = (year, month, day, hour, minute, second) => {
  const date = new Date(0)
  date.setUTCFullYear(year, month - 1, day)
  date.setUTCHours(hour, minute, second, 0)
  return date.getTime()
}
const beforeYearOne = (zone) => ({ error: `${zone} has no clock before the year 1` })
const NO_CLOCK = Symbol('no clock')
// How far the zone's clock is ahead of UTC at `ms`, in milliseconds.
const offsetAt = (zone, ms) => {
  ask(zone, ms)
  const answer = answers[`${zone}|${ms}`]
  if (answer.bc) throw NO_CLOCK
  const [y, mo, d, h, mi, s] = answer.time
  return exactMs(y, mo, d, h, mi, s) - ms
}
const parseFixed = (date, time, zone) => {
  const [y, mo, d] = date.split('-').map(Number)
  const [h, mi, sec = 0] = time.split(':').map(Number)
  if (react.parseDateTimeInput(date, time.split(':').slice(0, 2).join(':'), zone) === null || sec > 59 || Number.isNaN(sec)) return { value: null }
  const clock = Date.UTC(y, mo - 1, d, h, mi, sec)
  try {
    const before = offsetAt(zone, clock - DAY)
    const after = offsetAt(zone, clock + DAY)
    const moments = [before, after].map((candidate) => [clock - candidate, candidate]).filter(([moment, candidate]) => offsetAt(zone, moment) === candidate).map(([moment]) => moment)
    return { value: moments.length > 0 ? Math.min(...moments) : clock - before }
  } catch (error) {
    if (error === NO_CLOCK) return beforeYearOne(zone)
    throw error
  }
}
const DAY = 86_400_000
// The deliberate difference "Now in the second pass": a source that ends with
// an offset, `2024-11-03 01:30 -05:00`, which `main` does not read (it answers
// that the source is no date and time). The offset names which of a repeated
// clock's two moments is meant, and must be one the zone has at that clock.
const offsetText = (ms) => {
  const minutes = Math.abs(ms) / 60_000
  return `${ms < 0 ? '-' : '+'}${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`
}
const parseNamed = (date, time, zone, named) => {
  const [y, mo, d] = date.split('-').map(Number)
  const [h, mi, sec = 0] = time.split(':').map(Number)
  const clock = Date.UTC(y, mo - 1, d, h, mi, sec)
  const before = offsetAt(zone, clock - DAY)
  const after = offsetAt(zone, clock + DAY)
  const moments = [before, after].map((candidate) => [clock - candidate, candidate]).filter(([moment, candidate]) => offsetAt(zone, moment) === candidate)
  const found = moments.find(([, candidate]) => candidate === named)
  return found ? { value: found[0] } : { error: `${zone} has no ${date} ${time} at ${offsetText(named)}` }
}
const INVALID = 'Enter a date and time as YYYY-MM-DD HH:mm (e.g. 2026-11-10 14:30)'
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
const rowsOf = (ms, targets) => {
  const rows = []
  for (const target of targets) {
    ask(target, ms)
    if (answers[`${target}|${ms}`].bc) return beforeYearOne(target)
    const { abbreviation, date, offset, time } = react.convertTimezone(new Date(ms), 'UTC', target)
    rows.push({ label: `${cityOf(target)} — ${abbreviation}, ${offset}`, value: `${date} ${time} ${abbreviation}` })
  }
  return { value: rows }
}

// One zone for each kind of offset: whole hours, half hours, 45 minutes, +14,
// a half-hour summer time, a negative summer time, and the day Samoa skipped.
const ZONES = [
  'UTC', 'America/New_York', 'America/Los_Angeles', 'America/St_Johns', 'America/Sao_Paulo', 'Europe/London',
  'Europe/Dublin', 'Africa/Casablanca', 'Asia/Tokyo', 'Asia/Kolkata', 'Asia/Kathmandu', 'Asia/Bangkok',
  'Australia/Sydney', 'Australia/Lord_Howe', 'Pacific/Auckland', 'Pacific/Chatham', 'Pacific/Kiritimati', 'Pacific/Apia',
]

// Dates and times: the spec's, then each zone's gaps and overlaps, midnight,
// the ends of the years Date holds well, and the years that read as 19xx.
const MOMENTS = [
  ['2024-01-15', '12:00'], ['2024-07-15', '12:00'], ['2020-01-15', '12:00'], ['2020-07-15', '12:00'],
  ['2026-11-10', '14:30'], ['2024-01-15', '00:00'], ['2024-01-15', '23:59'], ['2024-12-31', '23:59'],
  ['2024-01-01', '00:00'], ['2024-02-29', '12:00'], ['2023-02-29', '12:00'], ['2024-04-31', '12:00'],
  // Spring forward: the hour that does not exist.
  ['2024-03-10', '01:59'], ['2024-03-10', '02:00'], ['2024-03-10', '02:30'], ['2024-03-10', '03:00'],
  ['2024-03-31', '00:59'], ['2024-03-31', '01:30'], ['2024-03-31', '02:30'],
  ['2024-10-06', '01:59'], ['2024-10-06', '02:00'], ['2024-10-06', '02:15'], ['2024-10-06', '02:45'], ['2024-10-06', '03:00'],
  ['2024-09-29', '02:30'], ['2024-09-29', '03:30'],
  // Fall back: the hour that happens twice.
  ['2024-11-03', '00:59'], ['2024-11-03', '01:00'], ['2024-11-03', '01:30'], ['2024-11-03', '02:00'],
  ['2024-10-27', '00:59'], ['2024-10-27', '01:30'], ['2024-10-27', '02:00'],
  ['2024-04-07', '01:59'], ['2024-04-07', '02:00'], ['2024-04-07', '02:30'], ['2024-04-07', '03:00'],
  ['2024-04-06', '02:30'], ['2024-04-28', '01:45'],
  // The day Samoa skipped, and the first of 2038, 2100.
  ['2011-12-29', '12:00'], ['2011-12-30', '12:00'], ['2011-12-31', '12:00'],
  ['2038-01-19', '03:14'], ['2038-01-19', '03:15'], ['2100-06-15', '12:00'], ['2100-02-28', '23:30'],
  // Far in the past and far in the future.
  ['1970-01-01', '00:00'], ['1969-12-31', '23:59'], ['1900-06-01', '12:00'], ['1900-01-01', '00:00'],
  ['1883-11-18', '12:00'], ['1850-01-01', '12:00'], ['1800-01-01', '00:00'], ['1000-01-01', '12:00'],
  ['0500-06-15', '12:00'], ['0101-01-01', '00:00'], ['0100-01-01', '00:00'], ['0100-01-01', '12:00'], ['0100-12-31', '23:59'],
  ['0099-12-31', '12:00'], ['0050-06-15', '12:00'], ['0001-01-01', '00:00'], ['0000-06-15', '12:00'],
  ['3000-01-01', '00:00'], ['5000-06-15', '12:00'], ['9998-12-31', '23:59'], ['9999-12-31', '23:59'], ['9999-12-31', '12:00'],
  // The hours after a change of clocks, where the offset at the clock as a UTC moment is the old one.
  ['2024-03-10', '03:30'], ['2024-03-10', '04:00'], ['2024-03-10', '05:00'], ['2024-03-10', '06:30'],
  ['2024-03-31', '03:30'], ['2024-03-31', '04:30'], ['2024-10-27', '02:30'], ['2024-10-27', '03:30'],
  ['2024-11-03', '02:30'], ['2024-11-03', '03:30'], ['2024-11-03', '04:30'], ['2024-10-06', '03:30'],
  ['2024-10-06', '04:30'], ['2024-04-07', '03:30'], ['2024-04-07', '04:30'], ['2024-09-29', '04:30'],
  ['2024-04-28', '02:30'], ['2024-04-28', '03:30'],
  // Seconds, and a month or a day short of two digits.
  ['2024-01-15', '12:00:45'], ['2024-03-10', '03:30:15'], ['2024-11-03', '01:30:59'], ['1900-06-01', '12:00:30'],
  ['2024-1-5', '9:05'], ['2024-01-15', '07:05'],
]

const parse = []
for (const zone of ZONES) {
  for (const [date, time] of MOMENTS) {
    const run = message(() => {
      const result = react.parseDateTimeInput(date, time, zone)
      return result === null ? null : result.getTime()
    })
    const row = { date, time, zone, ...run }
    const fixed = run.error ? undefined : message(() => parseFixed(date, time, zone)).value
    if (fixed && !same(fixed, run)) row.fixed = fixed
    parse.push(row)
  }
}
// The spec's own, and text that is not a date and time.
for (const [date, time, zone] of [
  ['', '12:00', 'UTC'], ['2024-01-15', '', 'UTC'], ['not-a-date', '12:00', 'UTC'], ['2024-13-01', '12:00', 'UTC'],
  ['2024-01-15', '25:00', 'UTC'], ['2024-01-15', '12:60', 'UTC'], ['2024-00-10', '12:00', 'UTC'], ['2024-01-32', '12:00', 'UTC'],
  ['2024-01-00', '12:00', 'UTC'], ['2024-01', '12:00', 'UTC'], ['2024-01-15-01', '12:00', 'UTC'], ['2024-01-15', '12', 'UTC'],
  ['2024-01-15', 'noon', 'UTC'], ['2024-01-15', ':30', 'UTC'], ['2024--5', '12:00', 'UTC'], ['2024-01-15', '12:00', 'Mars/Olympus'],
  ['nope', '12:00', 'Mars/Olympus'], ['2024-01-15', '12:00:75', 'UTC'], ['2024-01-15', '12:00:60', 'UTC'], ['2024-01-15', '12:00:ab', 'UTC'],
]) {
  const row = { date, time, zone, ...message(() => {
    const result = react.parseDateTimeInput(date, time, zone)
    return result === null ? null : result.getTime()
  }) }
  const fixed = row.error ? undefined : message(() => parseFixed(date, time, zone)).value
  if (fixed && !same(fixed, row)) row.fixed = fixed
  parse.push(row)
}
// `convertTimezone` asks the zone about the moment alone.
const convert = []
const BC = (() => { const date = new Date(0); date.setUTCFullYear(-100, 5, 15); return date.getTime() })()
const MS = [BC, 0, 1_700_000_000_000, 1_721_044_800_000, 1_710_054_000_000, 1_730_613_600_000, -1_000, 253_402_300_799_000]
for (const zone of ZONES) {
  for (const ms of MS) {
    ask(zone, ms)
    const row = { ms, zone, ...message(() => react.convertTimezone(new Date(ms), 'UTC', zone)) }
    if (answers[`${zone}|${ms}`].bc) row.fixed = beforeYearOne(zone)
    convert.push(row)
  }
}
convert.push({ ms: 0, zone: 'Mars/Olympus', ...message(() => react.convertTimezone(new Date(0), 'UTC', 'Mars/Olympus')) })

// What the Tool makes of its source: four targets, each a different one for each source.
const compute = []
const computeRow = (source, zone, targets) => {
  const row = { source, sourceTz: zone, targets, ...message(() => computeConversion({ source, sourceTz: zone, targetTzIds: targets })) }
  if (row.value) {
    const [d, t] = source.trim().split(/[ T]/)
    const fixedMs = parseFixed(d, t, zone)
    const fixed = fixedMs.error ? fixedMs : fixedMs.value === null ? { error: INVALID } : rowsOf(fixedMs.value, targets)
    if (!same(fixed, { value: row.value })) row.fixed = fixed
  }
  return row
}
const SOURCE_ZONES = ['UTC', 'America/New_York', 'Europe/London', 'Asia/Kolkata', 'Asia/Kathmandu', 'Australia/Lord_Howe', 'Pacific/Chatham', 'Pacific/Apia']
for (const zone of SOURCE_ZONES) {
  for (const [i, [date, time]] of MOMENTS.entries()) {
    const targets = [0, 1, 2].map((k) => ZONES[(i + k * 5 + ZONES.indexOf(zone)) % ZONES.length])
    compute.push(computeRow(i % 2 === 0 ? `${date} ${time}` : `${date}T${time}`, zone, targets))
  }
}
for (const source of ['', 'next tuesday', '2026-11-10', '14:30', '2026-11-10  14:30', '26-11-10 14:30', '2026-11-10 14:3', '2026-11-10 14:30:5', '2026/11/10 14:30', '2026-11-10 14:30 UTC', '2026-13-10 14:30', '2026-11-10 24:00', '2026-1-5 4:30', '2026-11-10 14:30:59', '2026-11-10 14:30:75', '  2026-11-10 14:30  ', '2026-11-10\n14:30']) {
  compute.push(computeRow(source, 'UTC', ['UTC', 'Asia/Tokyo']))
}
compute.push(computeRow('2026-11-10 14:30', 'UTC', []))
compute.push(computeRow('2026-11-10 14:30', 'UTC', ['UTC', 'Mars/Olympus']))
compute.push(computeRow('2026-11-10 14:30', 'Mars/Olympus', ['UTC']))

// A source with an offset: the clocks around each change of clocks, with each
// offset the zone has a day either side of the clock, and two it never has.
const CHANGE_DAYS = ['2024-03-10', '2024-03-31', '2024-04-07', '2024-04-28', '2024-09-29', '2024-10-06', '2024-10-27', '2024-11-03', '2024-01-15', '2024-07-15']
const OFFSET_ZONES = ['America/New_York', 'Europe/London', 'Europe/Dublin', 'Australia/Sydney', 'Australia/Lord_Howe', 'Pacific/Chatham', 'America/Sao_Paulo', 'Asia/Kolkata', 'UTC']
let variant = 0
for (const zone of OFFSET_ZONES) {
  for (const [date, time] of MOMENTS.filter(([d, t]) => CHANGE_DAYS.includes(d) && t.length === 5)) {
    const clock = Date.UTC(...date.split('-').map(Number).map((n, i) => (i === 1 ? n - 1 : n)), ...time.split(':').map(Number))
    const offsets = [...new Set([offsetAt(zone, clock - DAY), offsetAt(zone, clock + DAY), 9 * 3_600_000, -(23 * 60 + 59) * 60_000])]
    for (const named of offsets) {
      variant += 1
      const source = `${date}${variant % 2 ? ' ' : 'T'}${time}${variant % 3 ? ' ' : ''}${offsetText(named)}`
      const targets = ['UTC', ZONES[variant % ZONES.length]]
      const row = { source, sourceTz: zone, targets, ...message(() => computeConversion({ source, sourceTz: zone, targetTzIds: targets })) }
      const moment = parseNamed(date, time, zone, named)
      row.fixed = moment.error ? moment : rowsOf(moment.value, targets)
      compute.push(row)
    }
  }
}

// The list, at a moment, with the zones this Node has.
const NOW = 1_700_000_000_000
const supported = Intl.supportedValuesOf('timeZone')
const ids = react.getTimezoneList()
const index = new Function('Date', `${util}\nreturn buildTimezoneIndex(new Date(${NOW}))`)(Date)
for (const id of ids) ask(id, NOW)
const SEARCHES = ['', ' ', 'tokyo', 'TOKYO', 'new york', 'york new', 'los angeles', 'gmt+09', 'gmt-05', 'gmt+05:30', 'gmt+05:45', 'asia', 'utc', 'est', 'gmt', 'singapore', 'zzzzzznonexistent', 'america argentina', 'buenos', 'st johns', 'pacific kiritimati', '+14', '  asia   tokyo  ']
const search = SEARCHES.map((query) => ({ query, ids: react.searchTimezones(query, index).map((e) => e.id) }))

const offsets = ['GMT', 'UTC', 'GMT+00:00', 'GMT+05:30', 'GMT-08:00', 'GMT+14:00', 'GMT-12:00', 'GMT+05:45', 'GMT-03:30', 'UTC+01:00', 'UTC-01:15', '', 'EST', 'GMT+5', 'GMT+05', 'GMT+0530', 'GMT+05:30:00', 'GMT+5:30', 'gmt+05:30', 'GMT+aa:bb', 'GMT−05:00'].map((text) => ({ text, minutes: react.parseOffsetToMinutes(text) }))

const initial = ['Asia/Bangkok', 'UTC', 'America/New_York', 'Europe/London', 'Asia/Tokyo', ''].map((local) => ({ local, targets: getInitialTargets(local) }))
const cities = ['America/New_York', 'America/Argentina/Buenos_Aires', 'UTC', 'Etc/GMT+5', 'Asia/Ho_Chi_Minh', 'a/b/c_d_e'].map((id) => ({ id, city: cityOf(id) }))

console.log(JSON.stringify({
  now: NOW,
  node: { icu: process.versions.icu, tz: process.versions.tz },
  answers,
  parse,
  convert,
  compute,
  list: { supported, ids },
  index: index.map((e) => ({ id: e.id, abbreviation: e.abbreviation, city: e.city, label: e.label, offset: e.offset, offsetMinutes: e.offsetMinutes, region: e.region, tokens: e.searchTokens })),
  search,
  offsets,
  initial,
  cities,
}))
