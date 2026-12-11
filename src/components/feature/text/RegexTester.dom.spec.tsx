/**
 * @vitest-environment jsdom
 */
import { EditorView } from '@codemirror/view'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

import { formatMatchesForCopy } from '@/utils'

import { RegexTester } from './RegexTester'

vi.mock('@/utils', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/utils')>()
  return { ...actual, formatMatchesForCopy: vi.fn(actual.formatMatchesForCopy) }
})

beforeAll(() => {
  globalThis.ResizeObserver ??= class {
    disconnect() {}
    observe() {}
    unobserve() {}
  }
  // CodeMirror measures text ranges; jsdom has no layout.
  Range.prototype.getClientRects ??= () => [] as unknown as DOMRectList
  Range.prototype.getBoundingClientRect ??= () => new DOMRect()
})

beforeEach(() => {
  localStorage.clear()
  vi.mocked(formatMatchesForCopy).mockClear()
})

const setPattern = (value: string) => {
  const input = document.querySelector<HTMLInputElement>('input[name="pattern"]')
  if (!input) throw new Error('no pattern input')
  fireEvent.change(input, { target: { value } })
}

const setText = (value: string) => {
  const content = document.querySelector<HTMLElement>('.cm-content')
  const view = content ? EditorView.findFromDOM(content) : null
  if (!view) throw new Error('no editor')
  view.dispatch({ changes: { from: 0, insert: value, to: view.state.doc.length } })
}

const status = (text: string) => screen.findByText(text, undefined, { timeout: 3000 })

describe('RegexTester — only the empty string is empty', () => {
  it('runs a pattern that is a single space', async () => {
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setText('a b c')
    setPattern(' ')
    expect(await status('2 matches found')).toBeTruthy()
  })

  it('runs against a text of only spaces and newlines', async () => {
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setPattern('\\n')
    setText('  \n\n  ')
    expect(await status('2 matches found')).toBeTruthy()
  })

  // `a*` matches the empty string, so each field would give a result if its guard were gone.
  it.each([
    ['pattern', () => setPattern('')],
    ['text', () => setText('')],
  ])('still treats an empty %s as nothing to run', async (_field, clear) => {
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setPattern('a*')
    setText('abc')
    await screen.findByText(/matches found/, undefined, { timeout: 3000 })

    clear()
    await waitFor(() => expect(screen.queryByText(/match(es)? found/)).toBeNull())
    await new Promise((r) => setTimeout(r, 450))
    expect(screen.queryByText(/match(es)? found/)).toBeNull()
  })
})

describe('RegexTester — groups that took no part', () => {
  it('shows a named group that did not participate as undefined, like a numbered one, on screen and in Copy', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined)
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } })
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setText('x')
    setPattern('(?<a>x)|(?<b>y)|(z)')
    await status('1 match found')
    expect(screen.getByText(/^a:/).textContent).toBe('a: x')
    expect(screen.getByText(/^b:/).textContent).toBe('b: undefined')
    expect(screen.getByText(/^Group 3:/).textContent).toBe('Group 3: undefined')

    fireEvent.click(screen.getByRole('button', { name: 'Copy matches to clipboard' }))
    const copied = writeText.mock.lastCall?.[0] as string
    expect(copied).toContain('  b: undefined')
    expect(copied).toContain('  Group 3: undefined')
  })
})

describe('RegexTester — the highlighted text', () => {
  it('breaks a long unbroken token with a Tailwind class that exists, and keeps newlines and spaces', async () => {
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setPattern('a+')
    setText(`${'a'.repeat(500)}\n  b`)
    await status('1 match found')
    const box = document.querySelector<HTMLElement>('.font-mono.whitespace-pre-wrap')
    expect(box).not.toBeNull()
    const classes = (box as HTMLElement).className.split(/\s+/)
    expect(classes).toContain('wrap-break-word')
    expect(classes).not.toContain('wrap-break-words')
    expect(box?.textContent).toBe(`${'a'.repeat(500)}\n  b`)
  })
})

describe('RegexTester — Copy text', () => {
  it('is built once per result, not on every render', async () => {
    render(<RegexTester autoOpen />)
    await screen.findByText('Presets:')
    setText('a1 b2')
    setPattern('\\d')
    await status('2 matches found')
    const after = vi.mocked(formatMatchesForCopy).mock.calls.length
    expect(after).toBeGreaterThan(0)

    // Typing re-renders on every keystroke, before the debounce ships a new result.
    setPattern('\\d+')
    setPattern('\\d+?')
    setPattern('\\d')
    expect(vi.mocked(formatMatchesForCopy).mock.calls.length).toBe(after)

    await waitFor(() => expect(vi.mocked(formatMatchesForCopy).mock.calls.length).toBe(after + 1))
    await new Promise((r) => setTimeout(r, 450))
    expect(vi.mocked(formatMatchesForCopy).mock.calls.length).toBe(after + 1)
  })
})
