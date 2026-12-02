/**
 * @vitest-environment jsdom
 */
import { render } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import { CodeInput } from './CodeInput'

/** The text size and line padding an editor draws, as the theme rules resolve them. */
const drawn = (container: HTMLElement) => {
  const editor = container.querySelector<HTMLElement>('.cm-editor')
  const line = container.querySelector<HTMLElement>('.cm-line')
  expect(editor, 'a CodeMirror editor is mounted').not.toBeNull()
  expect(line, 'the editor holds a line').not.toBeNull()
  const lineStyle = getComputedStyle(line!)
  return { font: getComputedStyle(editor!).fontSize, left: lineStyle.paddingLeft, top: lineStyle.paddingTop }
}

describe('CodeInput', () => {
  // The compact editor is mounted first on purpose: CodeMirror mounts a later extension's theme first, so the editor
  // that renders first is the one whose extension order decides the cascade for every editor after it.
  it('draws size "compact" smaller than the default, text and line padding both', () => {
    const { container: compact } = render(<CodeInput name="compact" size="compact" value="x" />)
    const { container: standard } = render(<CodeInput name="standard" value="x" />)

    expect(drawn(compact), 'compact').toEqual({ font: '12px', left: '8px', top: '0px' })
    expect(drawn(standard), 'default').toEqual({ font: '14px', left: '12px', top: '1.5px' })
  })
})
