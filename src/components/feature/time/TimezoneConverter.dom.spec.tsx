import { render, screen, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it } from 'vitest'

import { TimezoneConverter } from './TimezoneConverter'

const STORAGE_KEY = 'csr-dev-tools-timezone-converter'
const FAVORITES_KEY = 'csr-dev-tools-timezone-favorites'

const targets = () => screen.getAllByRole('button', { name: /^Remove (?!.* from favorites$)/ }).map((b) => b.ariaLabel)

beforeEach(() => {
  localStorage.clear()
})

describe('TimezoneConverter — saved input', () => {
  it('keeps the readable zones and favorites of an old, damaged bag, and opening it writes nothing', () => {
    const bag = JSON.stringify({
      dateInput: '2026-01-01',
      sourceTz: 'Asia/Tokyo',
      targetTzIds: ['UTC', 7],
      timeInput: '10:00',
    })
    const favorites = JSON.stringify(['UTC', 7])
    localStorage.setItem(STORAGE_KEY, bag)
    localStorage.setItem(FAVORITES_KEY, favorites)
    const { unmount } = render(<TimezoneConverter autoOpen />)

    expect(targets()).toEqual(['Remove UTC'])
    expect(screen.getByRole('button', { name: 'Remove UTC from favorites' })).toBeTruthy()
    expect(screen.getByText(/^Tokyo \(/)).toBeTruthy()

    // A pending write is flushed on unmount.
    unmount()
    expect(localStorage.getItem(STORAGE_KEY)).toBe(bag)
    expect(localStorage.getItem(FAVORITES_KEY)).toBe(favorites)
  })

  // The Dioxus build saves the offset Now writes in the second pass of a repeated hour (#773).
  describe('a saved source that carries an offset', () => {
    const save = (source: string) =>
      localStorage.setItem(STORAGE_KEY, JSON.stringify({ source, sourceTz: 'America/New_York', targetTzIds: ['UTC'] }))
    const rows = () => Array.from(document.querySelectorAll('[data-slot="tool-output"] dd')).map((el) => el.textContent)

    it.each([
      ['2024-11-03 01:30 -04:00', '2024-11-03 05:30:00 UTC'],
      ['2024-11-03 01:30 -05:00', '2024-11-03 06:30:00 UTC'],
      ['2024-11-03T01:30-05:00', '2024-11-03 06:30:00 UTC'],
      ['2024-11-10 12:00:45 -05:00', '2024-11-10 17:00:45 UTC'],
    ])('converts %s at its own offset', async (source, row) => {
      save(source)
      render(<TimezoneConverter autoOpen />)
      await waitFor(() => expect(rows()).toEqual([row]))
    })

    it('says so for an offset the zone does not have then, and for a malformed one', async () => {
      save('2024-11-03 01:30 +09:00')
      const { unmount } = render(<TimezoneConverter autoOpen />)
      expect((await screen.findByRole('alert')).textContent).toContain(
        'America/New_York has no 2024-11-03 01:30 at +09:00',
      )
      expect(rows()).toEqual([])
      unmount()

      save('2024-11-03 01:30 -5:00')
      render(<TimezoneConverter autoOpen />)
      expect((await screen.findByRole('alert')).textContent).toContain('YYYY-MM-DD')
    })

    it('keeps the saved text as it is', () => {
      save('2024-11-03 01:30 -05:00')
      const { unmount } = render(<TimezoneConverter autoOpen />)
      unmount()
      expect(JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}')).toMatchObject({ source: '2024-11-03 01:30 -05:00' })
    })
  })
})
