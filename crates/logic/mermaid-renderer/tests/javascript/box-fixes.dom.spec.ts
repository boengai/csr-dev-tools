// The `box` Auto-fix against the real Mermaid, the one the Mermaid bridge
// bundles. `tests/box_fixes.json` holds each source and the source the Rust
// fix gives; the Rust test checks the fix, and this spec asks Mermaid itself
// whether the source is refused and the fix is accepted, so the file cannot
// drift from what Mermaid parses.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

import { describe, expect, it } from 'vitest'

import mermaid from '../../../../bridges/js/node_modules/mermaid/dist/mermaid.core.mjs'

type Case = {
  fixed: string | null
  fixedParses: boolean | null
  name: string
  parses: boolean
  source: string
}

const cases: Array<Case> = JSON.parse(readFileSync(join(import.meta.dirname, '..', 'box_fixes.json'), 'utf8'))

const parses = async (source: string): Promise<boolean> => {
  try {
    await mermaid.parse(source)
    return true
  } catch {
    return false
  }
}

describe('the box fix, parsed by Mermaid', () => {
  it('has the cases the Rust test has', () => {
    expect(cases.length).toBeGreaterThanOrEqual(70)
  })

  it.each(cases.map((one) => [one.name, one] as const))('%s', async (_name, one) => {
    expect(await parses(one.source)).toBe(one.parses)
    if (one.fixed !== null) {
      expect(await parses(one.fixed)).toBe(one.fixedParses)
    }
  })
})
