// The Mermaid bridge's own work around `mermaid.render`: the config, the
// directive strip, the ids, the clean-up and the errors. Mermaid is replaced
// here, since it measures text and jsdom cannot; the drawing itself is checked
// in a browser (`bridges::mermaid`'s browser run).
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { render } from './mermaid.ts'

const calls = vi.hoisted(() => ({
  initialize: [] as Array<Record<string, unknown>>,
  render: [] as Array<{ id: string; source: string }>,
}))
const behaviour = vi.hoisted(() => ({
  render: undefined as undefined | ((id: string, source: string) => Promise<{ diagramType: string; svg: string }>),
}))

vi.mock('mermaid', () => ({
  default: {
    initialize: (config: Record<string, unknown>) => {
      calls.initialize.push(config)
    },
    render: (id: string, source: string) => {
      calls.render.push({ id, source })
      return behaviour.render
        ? behaviour.render(id, source)
        : Promise.resolve({ diagramType: 'flowchart-v2', svg: '<svg><g><text>A</text></g></svg>' })
    },
  },
}))

beforeEach(() => {
  behaviour.render = undefined
  calls.render.length = 0
  document.body.innerHTML = ''
})

describe('the Mermaid bridge', () => {
  it('initialises mermaid once, with the config React fixes', async () => {
    await render('graph TD; A-->B')
    await render('graph TD; B-->C')

    expect(calls.initialize).toHaveLength(1)
    expect(calls.initialize[0]).toMatchObject({
      htmlLabels: false,
      secure: ['htmlLabels'],
      securityLevel: 'strict',
      startOnLoad: false,
      suppressErrorRendering: true,
      theme: 'dark',
    })
  })

  it('returns the diagram type and the svg', async () => {
    const out = await render('graph TD; A-->B')

    expect(out.diagramType).toBe('flowchart-v2')
    expect(out.svg).toContain('<text>A</text>')
    expect(out.hiddenMathLabels).toBe(0)
  })

  it('removes %%{…}%% directives, so a diagram cannot set its own config', async () => {
    await render('%%{init: {"securityLevel": "loose"}}%%\ngraph TD; A-->B  ')

    expect(calls.render[0]?.source).toBe('graph TD; A-->B')
  })

  it('removes directives across lines and leaves an opener with no closer', async () => {
    await render('graph TD\n%%{init:\n{"theme":"x"}\n}%%\nA-->B %%{ broken')

    expect(calls.render[0]?.source).toBe('graph TD\n\nA-->B %%{ broken')
  })

  it('reads an input of many openers and no closer in linear time', async () => {
    const started = performance.now()
    await render(`graph TD\n${'%%{'.repeat(60_000)}`)

    expect(performance.now() - started).toBeLessThan(1500)
  })

  it('rejects blank input, and a directive alone, without calling mermaid', async () => {
    await expect(render('')).rejects.toThrow('Empty diagram input')
    await expect(render('  \n ')).rejects.toThrow('Empty diagram input')
    await expect(render('%%{init: {}}%%')).rejects.toThrow('Empty diagram input')

    expect(calls.render).toHaveLength(0)
  })

  it('gives each render an id of its own', async () => {
    await render('graph TD; A-->B')
    await render('graph TD; A-->B')

    const ids = calls.render.map((call) => call.id)
    expect(new Set(ids).size).toBe(2)
  })

  it('takes mermaid’s scratch elements out of the document after a render', async () => {
    behaviour.render = async (id) => {
      for (const name of [id, `d${id}`]) {
        const element = document.createElement('div')
        element.id = name
        document.body.append(element)
      }
      return { diagramType: 'flowchart-v2', svg: '<svg></svg>' }
    }
    await render('graph TD; A-->B')

    expect(document.body.children).toHaveLength(0)
  })

  it('rejects with mermaid’s own message, and cleans up after it', async () => {
    behaviour.render = async (id) => {
      const element = document.createElement('div')
      element.id = `d${id}`
      document.body.append(element)
      throw new Error('Parse error on line 1')
    }

    await expect(render('graph TD; A-->')).rejects.toThrow('Parse error on line 1')
    expect(document.body.children).toHaveLength(0)
  })

  it('turns a thrown string, or a thrown nothing, into an Error', async () => {
    behaviour.render = () => Promise.reject('bad text')
    await expect(render('x')).rejects.toThrow('bad text')

    behaviour.render = () => Promise.reject(undefined)
    await expect(render('x')).rejects.toThrow('Invalid Mermaid syntax')
  })

  it('redraws a label that mermaid drew as HTML, as the shell does', async () => {
    behaviour.render = async () => ({
      diagramType: 'event-modeling',
      svg:
        '<svg><g class="em-box"><rect x="250"></rect><foreignObject x="260" y="25" width="129" height="80">' +
        '<div xmlns="http://www.w3.org/1999/xhtml" style="display: table;"><span style="display: table-cell;"><b>CartUI</b></span></div>' +
        '</foreignObject></g></svg>',
    })
    const out = await render('eventmodeling')

    expect(out.diagramType).toBe('event-modeling')
    expect(out.svg).not.toContain('foreignObject')
    expect(out.svg).toContain('CartUI')
    expect(out.svg).toContain('<text')
    expect(out.hiddenMathLabels).toBe(0)
  })
})
