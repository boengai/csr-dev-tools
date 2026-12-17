// The answers of `main`'s Cron Parser that logic-cron-parser is held to
// (src/tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/cron-parser/tests/javascript/corpus.mjs > crates/logic/cron-parser/tests/javascript/corpus.json
//
// `parseCron` is `main`'s own (src/utils/cron-parser.ts, run as it is), with
// `new Date()` fixed to each `NOWS` in turn. `main` counts its runs in UTC, so
// no time zone should change an answer: the script runs the whole corpus under
// each of `ZONES` (a child process each, with `TZ` set) and stops if two of them
// differ. `whitespace` is every code point `\s` matches, which Rust's reading of
// a field is held to one by one.
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

import { parseCron } from '../../../../../src/utils/cron-parser.ts'

// 2023-11-14 22:13:20 UTC; the last millisecond of 2024-02-29; an exact minute
// (2025-01-01 00:00:00); 2100-01-01, whose year is no leap year; 2000-02-28
// 23:59:59; the epoch; the last millisecond before it; 1900-03-01 and the year
// 0999, whose years `toISOString` pads.
const NOWS = [
  1_700_000_000_000, 1_709_251_199_999, 1_735_689_600_000, 4_102_444_800_000, 951_782_399_000, 0, -1,
  -2_203_891_200_000, -30_610_224_000_000,
]
const ZONES = ['UTC', 'Asia/Kolkata', 'America/New_York', 'Australia/Lord_Howe', 'Pacific/Kiritimati']

const handPicked = [
  // The spec's cases and the presets.
  '* * * * *', '0 0 * * *', '0 9 * * 1-5', '*/15 * * * *', '0 0 1 1,6 *', '* * *', '60 * * * *', '5-2 * * * *',
  '* 1-2-3 * * *', '0 8,12,18 * * *', '*/5 * * * *', '0 * * * *', '0 0 * * 0', '0 0 1 * *', '30 4 * * *',
  // Impossible, rare and boundary dates.
  '0 0 31 2 *', '0 0 30 2 *', '0 0 29 2 *', '0 0 31 4 *', '0 0 31 * *', '59 23 31 12 *', '0 0 1 1 *', '0 0 29 2 1',
  '* * 31 2 *', '0 0 * 2 *', '0 0 1 1 1', '0 0 13 * 5', '59 23 * * 6',
  // Words.
  '0 0 * * 0-6', '0 0 * * 0,6', '0 0 * 1-12 *', '0 0 * 12 *', '0,30 9-17 * * 1-5', '* 9 * * *', '*/15 9 * * *',
  '0 */6 * * *', '0 0-23/3 * * *', '*/30 0-12 * * *', '5 4 * * 0', '15,45 */2 1-15 1,4,7,10 *',
  '0-59 0-23 * * *', '* * 1-31 1-12 0-6', '0 0 1-31 * *', '0-58 * * * *', '* 0-22 * * *', '* * 1-30 * *', '* * * 1-11 *',
  '* * * * 1-6', '* * * * 0-5',
  // Steps.
  '*/0 * * * *', '5/0 * * * *', '5/10 * * * *', '5/2 * * * *', '1-10/3 * * * *', '1-10/0 * * * *', '*/61 * * * *',
  '*/59 * * * *', '*/1 * * * *', '*/99999999999999999999 * * * *', '5/99999999999999999999 * * * *', '1/2/3 * * * *',
  '*/5/ * * * *', '*/ * * * *', '/5 * * * *', '*/-1 * * * *', '*/+5 * * * *', '*/5.5 * * * *', '*/٣ * * * *',
  '*//5 * * * *', '1//5 * * * *', '0-59/15 * * * *', '0/15 * * * *', '10-20/5 * * * *', '10-20/100 * * * *',
  // What `parseInt` reads.
  '5abc * * * *', '+5 * * * *', '05 * * * *', '007 * * * *', '1e1 * * * *', '0x5 * * * *', '5.5 * * * *', '٣ * * * *',
  '+ * * * *', '-1 * * * *', '- * * * *', '+0 * * * *', '0+ * * * *', '1-+5 * * * *', '+1-+5 * * * *', '1.5-3 * * * *',
  '99999999999999999999 * * * *', '00000000000000000000005 * * * *', '5-99999999999999999999 * * * *',
  // Lists and ranges that are not.
  ',5 * * * *', '5, * * * *', '5,,6 * * * *', ', * * * *', '5,6,7,5,6 * * * *', '7,3,5 * * * *', '1-3,2-5 * * * *',
  '1- * * * *', '-5 * * * *', '1-5- * * * *', '*-5 * * * *', '* -5 * * * *', '1--5 * * * *', '1-2-3 * * * *', '5-5 * * * *',
  '0-0 * * * *', '59-59 * * * *', '59-60 * * * *', '0-60 * * * *', '* * 0 * *', '* * 32 * *', '* * 0-5 * *', '* * 1-32 * *',
  '* * * 0 *', '* * * 13 *', '* * * 0-5 *', '* * * 1-13 *', '* * * * 7', '* * * * 0-7', '* * * * -1', '* 24 * * *', '* 0-24 * * *',
  '*5 * * * *', '5* * * * *', '** * * * *', '*,* * * * *', '*,5 * * * *', '5,* * * * *', '*/5,10 * * * *', '5,*/10 * * * *',
  // Words and symbols cron has elsewhere, which `main` does not read.
  '@daily', '@hourly', '@reboot', 'MON * * * *', '* * * JAN *', '* * * * MON', '* * * * SUN', '? * * * *', '* * ? * *',
  'L * * * *', '* * L * *', '* * * * 5L', '* * * * 5#2', '0 0 1W * *', 'H * * * *', '* * * * * *', '0 * * * * *',
  '* * * * * * *', '', ' ', '*', '* *', '* * * *', '* * * * * ', ' * * * * *', '  *   *  *   *  * ',
  '*\t*\t*\t*\t*', '*\n*\n*\n*\n*', '*\r\n*\r\n*\r\n*\r\n*', '* * * * *', '* * * * *',
  '﻿* * * * *', '* * * * *﻿', '\u0085* * * * *', '*\u0085*\u0085*\u0085*\u0085*', '᠎* * * * *', '*​*​*​*​*',
  ' * * * * * ', '　*　*　*　*　', '* * * * *', '* * * * *',
  '* * * * *', '* * * * *', '*\u000b*\u000b*\u000b*\u000b*', '*\u000c*\u000c*\u000c*\u000c*',
  // Many values.
  '0-59 0-23 1-31 1-12 0-6', '0,15,30,45 0,6,12,18 * * *', '*/7 */5 */3 */2 */2', '0-59/2 0-23/2 * * *', '1-59/2 1-23/2 * * *',
  '* * * * 1,3,5', '0 12 * * 1,3,5', '0 12 1,15 * *', '0 12 1,15 * 1', '0 12 1,15 1-3 1', '0 12 1,15 2,4 5',
]

// Every field's tokens that `main` reads, and some it does not, combined at
// random from a fixed seed. Each combination is one case.
const TOKENS = [
  ['*', '*', '*', '*', '*/2', '*/5', '*/15', '*/30', '*/60', '0', '1', '5', '30', '59', '60', '0-59', '10-20', '0,15,30,45', '5,5', '1-3,7', '5-2', '*/0', 'x', '+3', '5abc', '-'],
  ['*', '*', '*', '0', '1', '9', '12', '17', '23', '24', '0-23', '9-17', '*/2', '*/6', '*/24', '0,12', '8,12,18', '22-3', '1-2-3', '+1', '5.5'],
  ['*', '*', '*', '1', '2', '15', '28', '29', '30', '31', '32', '0', '1-15', '1,15', '*/2', '*/10', '1-31', '10-20/3', '31/2', '20-'],
  ['*', '*', '*', '1', '2', '4', '6', '9', '11', '12', '13', '0', '1-6', '6-12', '1,6', '*/3', '*/12', '1-12', '2/5', 'JAN'],
  ['*', '*', '*', '0', '1', '3', '5', '6', '7', '0-6', '1-5', '0,6', '1,3,5', '*/2', '*/7', '6-0', '2-4/2', 'MON', '5/2'],
]
let seed = 20_261_202
const random = (bound) => {
  seed = (Math.imul(seed, 1_103_515_245) + 12_345) >>> 0
  return (seed >>> 8) % bound
}
const generated = []
for (let i = 0; i < 1000; i++) generated.push(TOKENS.map((tokens) => tokens[random(tokens.length)]).join(' '))

const expressions = [...new Set([...handPicked, ...generated])]

const run = () => {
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
  const cases = expressions.map((expression) => {
    // Every hand-picked case under every `now`; a generated one under the first three.
    const nows = handPicked.includes(expression) ? NOWS : NOWS.slice(0, 3)
    const results = nows.map((at) => {
      now = at
      return parseCron(expression, 10)
    })
    const [first] = results
    if (!first.valid) return { expression, error: first.error }
    return { expression, description: first.description, runs: results.map((result) => result.nextRuns) }
  })
  globalThis.Date = RealDate
  return cases
}

if (process.env.CORPUS_CHILD) {
  process.stdout.write(JSON.stringify(run()))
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
  const whitespace = []
  for (let code = 0; code <= 0x10ffff; code++) {
    if (code >= 0xd800 && code <= 0xdfff) continue
    if (/\s/.test(String.fromCodePoint(code))) whitespace.push(code)
  }
  process.stdout.write(
    JSON.stringify({ nows: NOWS, zones: ZONES, whitespace, cases: JSON.parse(first) }) + '\n',
  )
}
