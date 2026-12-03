import { describe, expect, it, vi } from 'vitest'

import { yamlToEnv } from './env'

const TOO_LARGE = 'Output is too large (more than 64 MiB)'

// The wasm `parsers` module throws a JsError carrying the text of its limit.
vi.mock('@/wasm/parsers', () => ({
  jsonToYaml: vi.fn(),
  yamlToJson: vi.fn(async (input: string) => {
    if (input === 'huge: mapping') throw new Error(TOO_LARGE)
    throw new Error('did not find expected node content')
  }),
}))

describe('yamlToEnv — output too large', () => {
  it('keeps the size error of a mapping whose JSON is over the limit', async () => {
    await expect(yamlToEnv('huge: mapping')).rejects.toThrow(TOO_LARGE)
  })

  it('still reports a YAML that does not parse as not a mapping', async () => {
    await expect(yamlToEnv('a: [')).rejects.toThrow('Input must be a YAML mapping')
  })
})
