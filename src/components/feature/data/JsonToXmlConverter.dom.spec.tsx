/**
 * @vitest-environment jsdom
 */
import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { JsonToXmlConverter } from './JsonToXmlConverter'

const TOO_LARGE = 'Output is too large (more than 64 MiB)'

// The wasm `parsers` module throws a JsError carrying the text of its limit.
vi.mock('@/wasm/parsers', () => ({
  jsonToXml: vi.fn(async () => {
    throw new Error(TOO_LARGE)
  }),
  xmlToJson: vi.fn(async () => {
    throw new Error(TOO_LARGE)
  }),
}))

vi.mock('@/utils/parse-error-narrators', () => ({
  narrateParseError: vi.fn(async () => null),
}))

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
})

afterEach(() => {
  vi.useRealTimers()
})

describe('JsonToXmlConverter — output too large', () => {
  it.each([
    ['JSON → XML', 'json-to-xml'],
    ['XML → JSON', 'xml-to-json'],
  ])('opens on a saved source the %s converter refuses, with the error in the status slot', async (label, mode) => {
    // The shell converts the saved source again when the Tool is opened: the
    // refusal has to be an error shown there, not a failure to open.
    localStorage.setItem('csr-dev-tools-json-to-xml-mode', JSON.stringify(mode))
    localStorage.setItem(`csr-dev-tools-${mode}-source`, JSON.stringify('{"k":[1,1]}'))

    render(<JsonToXmlConverter />)
    fireEvent.click(screen.getByRole('button', { name: label }))

    await act(async () => {
      await vi.runAllTimersAsync()
    })

    const alert = screen.getByRole('alert')
    expect(alert.textContent).toBe(TOO_LARGE)
    expect(alert.closest('[data-slot="tool-status"]')).not.toBeNull()
  })
})
