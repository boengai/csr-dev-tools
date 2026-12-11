/**
 * @vitest-environment jsdom
 */
import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { useToast } from '@/hooks'
import { WorkerAbortError } from '@/wasm/worker-bridge'

const mocks = vi.hoisted(() => ({
  cancelBcrypt: vi.fn(),
  hashPassword: vi.fn(),
  verifyPassword: vi.fn(),
}))

vi.mock('@/utils', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/utils')>()
  return { ...actual, ...mocks }
})

// CodeMirror needs layout jsdom does not have: stand in a plain textarea.
vi.mock('@/components/common', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/components/common')>()
  return {
    ...actual,
    CodeInput: ({
      'aria-label': ariaLabel,
      onChange,
      value,
    }: {
      'aria-label'?: string
      onChange: (v: string) => void
      value: string
    }) => <textarea aria-label={ariaLabel} onChange={(e) => onChange(e.target.value)} value={value} />,
  }
})

const { BcryptHasher } = await import('./BcryptHasher')

/** Open the Radix "Cost factor" select with the keyboard and choose `label`. */
const pickCost = (label: string) => {
  fireEvent.keyDown(screen.getByRole('combobox', { name: 'Cost factor' }), { key: 'ArrowDown' })
  fireEvent.keyDown(screen.getByRole('option', { name: label }), { key: 'Enter' })
}

const errorToasts = () =>
  useToast
    .getState()
    .items.filter((t) => t.type === 'error')
    .map((t) => t.label)

beforeEach(() => {
  // Radix Select scrolls the highlighted option into view; jsdom has no layout.
  Element.prototype.scrollIntoView = vi.fn()
  vi.stubGlobal(
    'ResizeObserver',
    class {
      disconnect() {}
      observe() {}
      unobserve() {}
    },
  )
  useToast.setState({ items: [] })
  mocks.cancelBcrypt.mockReset().mockResolvedValue(undefined)
  mocks.hashPassword.mockReset()
  mocks.verifyPassword.mockReset()
})

afterEach(() => {
  vi.clearAllMocks()
})

describe('BcryptHasher', () => {
  it('masks passwords by default with a show/hide toggle', () => {
    render(<BcryptHasher autoOpen />)

    const input = screen.getByLabelText('Password to hash')
    expect(input).toHaveAttribute('type', 'password')

    fireEvent.click(screen.getByRole('button', { name: 'Show password' }))
    expect(input).toHaveAttribute('type', 'text')
    fireEvent.click(screen.getByRole('button', { name: 'Hide password' }))
    expect(input).toHaveAttribute('type', 'password')
  })

  it('offers a Cancel button while hashing that terminates the worker without an error toast', async () => {
    let rejectHash: (err: Error) => void = () => {}
    mocks.hashPassword.mockImplementation(
      () =>
        new Promise((_, reject) => {
          rejectHash = reject
        }),
    )
    mocks.cancelBcrypt.mockImplementation(async () => rejectHash(new WorkerAbortError('cancel')))

    render(<BcryptHasher autoOpen />)
    fireEvent.change(screen.getByLabelText('Password to hash'), { target: { value: 'pw' } })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: 'Hash Password' }))
    })

    const cancel = screen.getByRole('button', { name: 'Cancel' })
    await act(async () => {
      fireEvent.click(cancel)
    })

    expect(mocks.cancelBcrypt).toHaveBeenCalled()
    expect(screen.queryByRole('button', { name: 'Cancel' })).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Hash Password' })).toBeEnabled()
    expect(errorToasts()).toEqual([])
  })

  it('still toasts genuine hashing failures', async () => {
    mocks.hashPassword.mockRejectedValue(new Error('wasm exploded'))

    render(<BcryptHasher autoOpen />)
    fireEvent.change(screen.getByLabelText('Password to hash'), { target: { value: 'pw' } })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: 'Hash Password' }))
    })

    expect(errorToasts()).toEqual(['Hashing failed. Please try again.'])
  })

  it('terminates the worker when the dialog content unmounts', () => {
    const { unmount } = render(<BcryptHasher autoOpen />)
    mocks.cancelBcrypt.mockClear()
    unmount()
    expect(mocks.cancelBcrypt).toHaveBeenCalledTimes(1)
  })

  it('shows an invalid hash in the status slot, not as a toast, and clears it on edit', async () => {
    render(<BcryptHasher autoOpen />)
    await act(async () => {
      fireEvent.mouseDown(screen.getByRole('tab', { name: 'Verify' }))
    })

    fireEvent.change(screen.getByLabelText('Password to verify'), { target: { value: 'pw' } })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: 'Verify Password' }))
    })

    expect(screen.getByRole('alert')).toHaveTextContent(/^Invalid bcrypt hash/)
    expect(screen.getByRole('alert').closest('[data-slot="tool-status"]')).not.toBeNull()
    expect(errorToasts()).toEqual([])
    expect(mocks.verifyPassword).not.toHaveBeenCalled()

    fireEvent.change(screen.getByLabelText('Password to verify'), { target: { value: 'pw2' } })
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })

  it('clears the shown hash when the cost changes, like a password change, but not for the same cost', async () => {
    mocks.hashPassword.mockResolvedValue({ elapsed: 12, hash: `$2b$10$${'.'.repeat(53)}`, rounds: 10 })

    render(<BcryptHasher autoOpen />)
    fireEvent.change(screen.getByLabelText('Password to hash'), { target: { value: 'pw' } })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: 'Hash Password' }))
    })
    expect(screen.getByText(/^\$2b\$10\$/)).toBeInTheDocument()
    expect(screen.getByText(/Generated in/)).toBeInTheDocument()

    pickCost('10 (default)')
    expect(screen.getByText(/^\$2b\$10\$/)).toBeInTheDocument()

    pickCost('4 (fast)')
    expect(screen.queryByText(/^\$2b\$10\$/)).not.toBeInTheDocument()
    expect(screen.queryByText(/Generated in/)).not.toBeInTheDocument()
    expect(screen.queryByText(/Version:/)).not.toBeInTheDocument()
    expect(screen.getByRole('combobox', { name: 'Cost factor' })).toHaveTextContent('4 (fast)')
  })

  it('refuses a junk hash at cost 16 at once, before any hashing', async () => {
    render(<BcryptHasher autoOpen />)
    await act(async () => {
      fireEvent.mouseDown(screen.getByRole('tab', { name: 'Verify' }))
    })

    fireEvent.change(screen.getByLabelText('Password to verify'), { target: { value: 'pw' } })
    fireEvent.change(screen.getByLabelText('Bcrypt hash to verify'), { target: { value: `$2b$16$${'a'.repeat(53)}` } })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: 'Verify Password' }))
    })

    expect(screen.getByRole('alert')).toHaveTextContent(/^Invalid bcrypt hash/)
    expect(errorToasts()).toEqual([])
    expect(mocks.verifyPassword).not.toHaveBeenCalled()
  })

  it('labels the Verify tab inputs and masks its password', async () => {
    render(<BcryptHasher autoOpen />)
    await act(async () => {
      fireEvent.mouseDown(screen.getByRole('tab', { name: 'Verify' }))
    })

    expect(screen.getByLabelText('Bcrypt hash to verify')).toBeInTheDocument()
    expect(screen.getByLabelText('Password to verify')).toHaveAttribute('type', 'password')
  })
})
