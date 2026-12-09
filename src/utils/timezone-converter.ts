import type { TimezoneEntry, ConversionResult } from '@/types/utils/timezone-converter'

let cachedIndex: Array<TimezoneEntry> | null = null
let cachedRefDate: number | null = null

export function getTimezoneList(): Array<string> {
  const timezones = Intl.supportedValuesOf('timeZone')
  if (!timezones.includes('UTC')) {
    timezones.push('UTC')
  }
  return timezones.sort()
}

export function parseOffsetToMinutes(offset: string): number {
  if (offset === 'GMT' || offset === 'UTC') return 0
  const match = offset.match(/^(?:GMT|UTC)([+-])(\d{2}):(\d{2})$/)
  if (!match) return 0
  const sign = match[1] === '+' ? 1 : -1
  const hours = Number(match[2])
  const minutes = Number(match[3])
  return sign * (hours * 60 + minutes)
}

function getAbbreviation(timezone: string, date: Date): string {
  const formatter = new Intl.DateTimeFormat('en-US', {
    timeZone: timezone,
    timeZoneName: 'short',
  })
  const parts = formatter.formatToParts(date)
  return parts.find((p) => p.type === 'timeZoneName')?.value ?? ''
}

function getOffset(timezone: string, date: Date): string {
  const formatter = new Intl.DateTimeFormat('en-US', {
    timeZone: timezone,
    timeZoneName: 'longOffset',
  })
  const parts = formatter.formatToParts(date)
  return parts.find((p) => p.type === 'timeZoneName')?.value ?? 'GMT'
}

function extractCity(timezoneId: string): string {
  // `split` always yields at least one segment.
  const last = timezoneId.split('/').at(-1) ?? timezoneId
  return last.replace(/_/g, ' ')
}

function extractRegion(timezoneId: string): string {
  return timezoneId.split('/')[0] ?? timezoneId
}

export function buildTimezoneIndex(referenceDate?: Date): Array<TimezoneEntry> {
  const refDate = referenceDate ?? new Date()
  const refTime = Math.floor(refDate.getTime() / 60_000)

  if (cachedIndex && cachedRefDate === refTime) {
    return cachedIndex
  }

  const timezones = getTimezoneList()
  const entries: Array<TimezoneEntry> = timezones.map((id) => {
    const abbreviation = getAbbreviation(id, refDate)
    const offset = getOffset(id, refDate)
    const offsetMinutes = parseOffsetToMinutes(offset)
    const city = extractCity(id)
    const region = extractRegion(id)
    const label = `${city} (${abbreviation}, ${offset})`

    const searchTokens = [
      ...region.toLowerCase().split('/'),
      ...city.toLowerCase().split(' '),
      abbreviation.toLowerCase(),
      offset.toLowerCase(),
    ]

    return {
      abbreviation,
      city,
      id,
      label,
      offset,
      offsetMinutes,
      region,
      searchTokens,
    }
  })

  entries.sort((a, b) => a.offsetMinutes - b.offsetMinutes)

  cachedIndex = entries
  cachedRefDate = refTime
  return entries
}

export function searchTimezones(query: string, index: Array<TimezoneEntry>): Array<TimezoneEntry> {
  const trimmed = query.toLowerCase().trim()
  if (trimmed.length === 0) return index

  const queryParts = trimmed.split(/\s+/)

  return index.filter((entry) => queryParts.every((part) => entry.searchTokens.some((token) => token.includes(part))))
}

export function convertTimezone(date: Date, _sourceTimezone: string, targetTimezone: string): ConversionResult {
  const formatter = new Intl.DateTimeFormat('en-US', {
    day: '2-digit',
    hour: '2-digit',
    hour12: false,
    minute: '2-digit',
    month: '2-digit',
    second: '2-digit',
    timeZone: targetTimezone,
    year: 'numeric',
  })
  const parts = formatter.formatToParts(date)
  const get = (type: string) => parts.find((p) => p.type === type)?.value ?? ''

  const dateStr = `${get('year')}-${get('month')}-${get('day')}`
  const timeStr = `${get('hour')}:${get('minute')}:${get('second')}`

  const abbreviation = getAbbreviation(targetTimezone, date)
  const offset = getOffset(targetTimezone, date)

  return {
    abbreviation,
    date: dateStr,
    offset,
    time: timeStr,
    timezone: targetTimezone,
  }
}

const MS_PER_MINUTE = 60_000
const MS_PER_DAY = 86_400_000

/** How far `timezone`'s clock is ahead of UTC at `ms`, in milliseconds, to the second. */
function getOffsetMs(timezone: string, ms: number): number {
  const parts = new Intl.DateTimeFormat('en-US', {
    day: '2-digit',
    hour: '2-digit',
    hourCycle: 'h23',
    minute: '2-digit',
    month: '2-digit',
    second: '2-digit',
    timeZone: timezone,
    year: 'numeric',
  }).formatToParts(new Date(ms))
  const get = (type: string) => Number(parts.find((p) => p.type === type)?.value ?? '0')
  const clock = new Date(0)
  clock.setUTCFullYear(get('year'), get('month') - 1, get('day'))
  clock.setUTCHours(get('hour'), get('minute'), get('second'), 0)
  return clock.getTime() - Math.floor(ms / 1000) * 1000
}

/** An offset as a source writes it: `+05:30`, `-05:00`. */
export function formatOffsetMinutes(minutes: number): string {
  const abs = Math.abs(minutes)
  return `${minutes < 0 ? '-' : '+'}${String(Math.floor(abs / 60)).padStart(2, '0')}:${String(abs % 60).padStart(2, '0')}`
}

/**
 * The moment a wall clock names in `timezone` when its offset is given. A clock
 * the zone repeats (the hour its clocks go back) has two moments, and the
 * offset says which. Only offsets the zone has at that clock are taken: the
 * ones in force a day before and a day after it, each kept when the zone still
 * has it at the moment it gives. The Dioxus build's Now writes this form in
 * the second pass of a repeated hour (` -05:00`), so a saved source can carry it.
 * The seconds count here, as the Dioxus build reads them.
 */
function parseNamedMoment(
  [year, month, day, hour, minute, second]: [number, number, number, number, number, number],
  timezone: string,
  offsetMinutes: number,
  label: string,
): Date {
  const clock = Date.UTC(year, month - 1, day, hour, minute, second)
  for (const candidate of [getOffsetMs(timezone, clock - MS_PER_DAY), getOffsetMs(timezone, clock + MS_PER_DAY)]) {
    const moment = clock - candidate
    if (candidate === offsetMinutes * MS_PER_MINUTE && getOffsetMs(timezone, moment) === candidate) {
      return new Date(moment)
    }
  }
  throw new Error(`${timezone} has no ${label} at ${formatOffsetMinutes(offsetMinutes)}`)
}

/**
 * The moment a date and a time name in `timezone`. `offsetMinutes` is the
 * offset the source names after the time, if it does: it throws when the zone
 * has no such moment at that clock. Without it, a repeated clock reads as its
 * first pass.
 */
export function parseDateTimeInput(
  dateStr: string,
  timeStr: string,
  timezone: string,
  offsetMinutes?: number,
): Date | null {
  if (!dateStr || !timeStr) return null

  const dateParts = dateStr.split('-')
  const timeParts = timeStr.split(':')

  if (dateParts.length !== 3 || timeParts.length < 2) return null

  const year = Number(dateParts[0])
  const month = Number(dateParts[1])
  const day = Number(dateParts[2])
  const hour = Number(timeParts[0])
  const minute = Number(timeParts[1])

  if ([year, month, day, hour, minute].some((n) => Number.isNaN(n))) return null
  if (month < 1 || month > 12 || day < 1 || day > 31) return null
  if (hour < 0 || hour > 23 || minute < 0 || minute > 59) return null

  if (offsetMinutes !== undefined) {
    const second = Number(timeParts[2] ?? 0)
    if (Number.isNaN(second) || second < 0 || second > 59) return null
    return parseNamedMoment([year, month, day, hour, minute, second], timezone, offsetMinutes, `${dateStr} ${timeStr}`)
  }

  // Build a guess date in UTC and compute the offset for the source timezone
  const guessUtc = new Date(Date.UTC(year, month - 1, day, hour, minute, 0))

  // Get what time it is at guessUtc in the source timezone
  const formatter = new Intl.DateTimeFormat('en-US', {
    day: '2-digit',
    hour: '2-digit',
    hour12: false,
    minute: '2-digit',
    month: '2-digit',
    timeZone: timezone,
    year: 'numeric',
  })
  const parts = formatter.formatToParts(guessUtc)
  const get = (type: string) => Number(parts.find((p) => p.type === type)?.value ?? '0')

  const tzYear = get('year')
  const tzMonth = get('month')
  const tzDay = get('day')
  const tzHour = get('hour')
  const tzMinute = get('minute')

  // Calculate the difference — this is the timezone offset
  const tzTime = new Date(Date.UTC(tzYear, tzMonth - 1, tzDay, tzHour, tzMinute, 0))
  const diffMs = tzTime.getTime() - guessUtc.getTime()

  // Subtract the offset to get the real UTC time
  const result = new Date(guessUtc.getTime() - diffMs)

  // Verify: the result in the source timezone should match the input
  const verifyParts = formatter.formatToParts(result)
  const vGet = (type: string) => Number(verifyParts.find((p) => p.type === type)?.value ?? '0')
  if (
    vGet('year') !== year ||
    vGet('month') !== month ||
    vGet('day') !== day ||
    vGet('hour') !== hour ||
    vGet('minute') !== minute
  ) {
    // DST edge case: the input time might not exist (spring forward)
    // Return best effort
    return result
  }

  return result
}

export function getLocalTimezone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone
}

export type { TimezoneEntry, ConversionResult } from '@/types/utils/timezone-converter'
