// The answers of `main`'s `src/utils/css-animation.ts` and the handlers and preview of
// `CssAnimationBuilder.tsx` that logic-css-animation is held to (tests/javascript.rs). Regenerate the
// corpus with Node:
//   node crates/logic/css-animation/tests/javascript/corpus.mjs > crates/logic/css-animation/tests/javascript/corpus.json
//
// `generateAnimationCss`, `buildTransformString` and `DEFAULT_ANIMATION_CONFIG` are `main`'s own, imported.
// The handlers (`updateConfig`, `updateKeyframe`, `addKeyframe`, `removeKeyframe`, the restart and the play
// button) and the `previewStyle` expression sit inside the component and cannot be imported, so what they do
// is copied here.
import {
  buildTransformString,
  DEFAULT_ANIMATION_CONFIG,
  generateAnimationCss,
} from '../../../../../src/utils/css-animation.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261205
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const timings = ['ease', 'linear', 'ease-in', 'ease-out', 'ease-in-out']
const directions = ['normal', 'reverse', 'alternate', 'alternate-reverse']
const fills = ['none', 'forwards', 'backwards', 'both']
const fields = ['translateX', 'translateY', 'rotate', 'scale', 'opacity']
const percents = [0, 25, 50, 75, 100]
const colors = ['#6366f1', '#000000', '#ff0000', '#00ff7f', '#abcdef', '#ffffff']

// What a slider or the iteration box hands over: its text, as typed. Numbers as `String` writes them.
const texts = [
  '', '-', '+', '0', '-0', '1', '2', '3', '10', '11', '100', '-1', '-5', '-200', '200', '360', '361', ' 12 ', '\t7\n',
  '1.5', '2.9', '0.5', '0.1', '0.01', '0.3', '-1.5', '1e2', '1E2', '1e-2', '.5', '5.', '-.5', '0x10', '0o17', '0b101',
  '-0x10', '++5', '--5', '1_000', '1,5', 'abc', '12abc', 'Infinity', '-Infinity', 'NaN', '  ', '１２',
  '9007199254740993', '1e21', '1e400', '-1e400', '1e-7', '999', '100000', '4294967295', 'infinite', 'Infinite',
  'INFINITE', 'infinite ', '1; background: red', '} * { x: y', '1 2', '3 alternate', '0.30000000000000004',
]
for (let i = 0; i < 40; i++) texts.push(String(next(401) - 200))
for (let i = 0; i < 30; i++) texts.push(String((next(401) - 200) / (1 + next(20))))

// A state, as the component holds it, and the handlers acting on it.
const fresh = () => ({
  config: { ...DEFAULT_ANIMATION_CONFIG, keyframes: DEFAULT_ANIMATION_CONFIG.keyframes.map((k) => ({ ...k })) },
  key: 0,
  playing: true,
})
const createKeyframe = (percent) => ({
  backgroundColor: '#6366f1',
  opacity: 1,
  percent,
  rotate: 0,
  scale: 1,
  translateX: 0,
  translateY: 0,
})
const apply = (state, op) => {
  const [kind, a, b, c] = op
  const update = (partial) => {
    state.config = { ...state.config, ...partial }
    state.key += 1
  }
  if (kind === 'duration') update({ duration: Number(a) })
  else if (kind === 'timing') update({ timingFunction: a })
  else if (kind === 'direction') update({ direction: a })
  else if (kind === 'fill') update({ fillMode: a })
  else if (kind === 'iterations') update({ iterationCount: a })
  else if (kind === 'step' || kind === 'color') {
    const partial = kind === 'step' ? { [b]: Number(c) } : { backgroundColor: b }
    state.config = {
      ...state.config,
      keyframes: state.config.keyframes.map((kf, i) => (i === a ? { ...kf, ...partial } : kf)),
    }
    state.key += 1
  } else if (kind === 'add') {
    // The button is drawn only for a percentage with no keyframe.
    if (state.config.keyframes.some((kf) => kf.percent === a)) return
    state.config = {
      ...state.config,
      keyframes: [...state.config.keyframes, createKeyframe(a)].sort((x, y) => x.percent - y.percent),
    }
    state.key += 1
  } else if (kind === 'remove') {
    // The button is drawn only while there are more than two, and for a keyframe that exists.
    if (state.config.keyframes.length <= 2 || a >= state.config.keyframes.length) return
    state.config = { ...state.config, keyframes: state.config.keyframes.filter((_, i) => i !== a) }
    state.key += 1
  } else if (kind === 'pause') state.playing = !state.playing
  else if (kind === 'restart') {
    state.key += 1
    state.playing = true
  } else throw new Error(kind)
}

// `previewStyle`'s pieces, copied from the component.
const previewOf = (config) => {
  const sorted = [...config.keyframes].sort((a, b) => a.percent - b.percent)
  const iterations =
    config.iterationCount === 'infinite' ? 'infinite' : Number(config.iterationCount) > 0 ? config.iterationCount : '1'
  return {
    animation: `csr-anim-preview ${config.duration}s ${config.timingFunction} ${iterations} ${config.direction} ${config.fillMode}`,
    frames: sorted.map((s) => [String(s.percent), String(s.opacity), buildTransformString(s), s.backgroundColor]),
    color: config.keyframes[0]?.backgroundColor ?? '#6366f1',
  }
}

const outcome = (ops) => {
  const state = fresh()
  for (const op of ops) apply(state, op)
  const preview = previewOf(state.config)
  return {
    ops,
    css: generateAnimationCss(state.config),
    animation: preview.animation,
    frames: preview.frames,
    color: preview.color,
    durationText: String(state.config.duration),
    key: state.key,
    playing: state.playing,
    steps: state.config.keyframes.map((k) => [
      String(k.percent),
      String(k.translateX),
      String(k.translateY),
      String(k.rotate),
      String(k.scale),
      String(k.opacity),
      k.backgroundColor,
    ]),
  }
}

const cases = []
const add = (...ops) => cases.push(outcome(ops))

add()
for (const t of timings) add(['timing', t])
for (const d of directions) add(['direction', d])
for (const f of fills) add(['fill', f])
for (const t of timings) for (const d of directions) for (const f of fills) add(['timing', t], ['direction', d], ['fill', f])
for (const text of texts) add(['iterations', text])
for (const text of texts) add(['duration', text])
for (const field of fields) for (const text of texts.slice(0, 66)) add(['step', 0, field, text])
for (const field of fields) for (const text of texts.slice(0, 20)) add(['add', 50], ['step', 1, field, text])
for (const c of colors) add(['color', 0, c], ['color', 1, c])
for (const p of percents) add(['add', p])
add(['add', 25], ['add', 50], ['add', 75])
add(['add', 25], ['add', 50], ['add', 75], ['remove', 1], ['remove', 1], ['remove', 0], ['remove', 0])
add(['remove', 0], ['remove', 1])
add(['pause'], ['pause'], ['pause'])
add(['restart'], ['pause'], ['restart'])
add(['step', 5, 'rotate', '90'], ['color', 5, '#ffffff'])

const ops = () => {
  const kind = pick([
    'duration', 'timing', 'direction', 'fill', 'iterations', 'step', 'step', 'step', 'color', 'add', 'add', 'remove',
    'pause', 'restart',
  ])
  if (kind === 'duration' || kind === 'iterations') return [kind, pick(texts)]
  if (kind === 'timing') return [kind, pick(timings)]
  if (kind === 'direction') return [kind, pick(directions)]
  if (kind === 'fill') return [kind, pick(fills)]
  if (kind === 'step') return [kind, next(6), pick(fields), pick(texts)]
  if (kind === 'color') return [kind, next(6), pick(colors)]
  if (kind === 'add') return [kind, pick(percents)]
  if (kind === 'remove') return [kind, next(6)]
  return [kind]
}
for (let i = 0; i < 250; i++) {
  const sequence = []
  for (let n = 1 + next(14); n > 0; n--) sequence.push(ops())
  add(...sequence)
}

process.stdout.write(JSON.stringify({ cases }) + '\n')
