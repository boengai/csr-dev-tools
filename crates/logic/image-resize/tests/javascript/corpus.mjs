// The answers of `main`'s Image Resizer that logic-image-resize is held to
// (tests/javascript.rs): `parseDimension` and `resolveFormat` (ImageResizer.tsx),
// and the size arithmetic of `processImage` and `calculateDimensions`
// (utils/image.ts) that decides the canvas and the part of the image drawn on
// it. Each is written below exactly as it is on `main`, with its TypeScript
// types removed and the browser left out (`resolveFormat` takes the formats the
// browser writes as an argument). Regenerate the corpus with Node:
//   node crates/logic/image-resize/tests/javascript/corpus.mjs > crates/logic/image-resize/tests/javascript/corpus.json

const parseDimension = (value) => {
  const n = Math.round(Number(value))
  return Number.isFinite(n) && n > 0 ? n : null
}

const VALID_IMAGE_FORMATS = new Set(['image/avif', 'image/bmp', 'image/gif', 'image/jpeg', 'image/png', 'image/webp'])
const isValidImageFormat = (format) => VALID_IMAGE_FORMATS.has(format)

const resolveFormat = (choice, file, encodable) => {
  if (choice !== 'original') return choice
  return isValidImageFormat(file.type) && encodable.includes(file.type) ? file.type : 'image/png'
}

const validateCoordinates = (x, y, width, height, maxWidth, maxHeight) => {
  const clampedX = Math.max(0, Math.min(x, maxWidth - width))
  const clampedY = Math.max(0, Math.min(y, maxHeight - height))
  const clampedWidth = Math.max(1, Math.min(width, maxWidth - clampedX))
  const clampedHeight = Math.max(1, Math.min(height, maxHeight - clampedY))
  return { height: clampedHeight, width: clampedWidth, x: clampedX, y: clampedY }
}

// `calculateDimensions`, the `stretch` and `cover` cases (the resizer never asks for `contain`).
const calculateDimensions = (source, target, strategy) => {
  if (source.width <= 0 || source.height <= 0 || target.width <= 0 || target.height <= 0) {
    throw new Error('Invalid dimensions: width and height must be positive numbers')
  }
  switch (strategy) {
    case 'cover': {
      if (source.height === 0 || target.height === 0) {
        throw new Error('Invalid dimensions: height cannot be zero for cover strategy')
      }
      const sourceAspectRatio = source.width / source.height
      const targetAspectRatio = target.width / target.height
      let sourceX = 0
      let sourceY = 0
      let cropSourceWidth = source.width
      let cropSourceHeight = source.height
      if (Math.abs(targetAspectRatio) < Number.EPSILON) {
        throw new Error('Invalid target aspect ratio: width cannot be zero')
      }
      if (sourceAspectRatio > targetAspectRatio) {
        cropSourceWidth = Math.min(source.width, source.height * targetAspectRatio)
        sourceX = (source.width - cropSourceWidth) / 2
      } else {
        cropSourceHeight = Math.min(source.height, source.width / targetAspectRatio)
        sourceY = (source.height - cropSourceHeight) / 2
      }
      if (typeof source.x === 'number' || typeof source.y === 'number') {
        const validated = validateCoordinates(
          source.x ?? sourceX,
          source.y ?? sourceY,
          cropSourceWidth,
          cropSourceHeight,
          source.width,
          source.height,
        )
        sourceX = validated.x
        sourceY = validated.y
        cropSourceWidth = validated.width
        cropSourceHeight = validated.height
      }
      return {
        canvas: { height: target.height, width: target.width },
        source: { height: cropSourceHeight, width: cropSourceWidth, x: sourceX, y: sourceY },
      }
    }
    case 'stretch':
    default: {
      return {
        canvas: { height: target.height, width: target.width },
        source: { height: source.height, width: source.width, x: 0, y: 0 },
      }
    }
  }
}

// The part of `processImage` that sets the size, and the two calls `ImageResizer.process` makes of it.
const layout = (mode, sourceWidth, sourceHeight, width, height) => {
  const options =
    mode === 'fit'
      ? { maxHeight: height ?? undefined, maxWidth: width ?? undefined, strategy: 'stretch' }
      : { height: height ?? 1, strategy: mode, width: width ?? 1 }
  let targetWidth = options.width || sourceWidth
  let targetHeight = options.height || sourceHeight
  if (options.maxWidth || options.maxHeight) {
    const maxW = options.maxWidth ?? Number.POSITIVE_INFINITY
    const maxH = options.maxHeight ?? Number.POSITIVE_INFINITY
    const widthScale = maxW / sourceWidth
    const heightScale = maxH / sourceHeight
    const scale = Math.min(widthScale, heightScale)
    if (Number.isFinite(scale) && scale < 1) {
      targetWidth = Math.max(1, Math.round(sourceWidth * scale))
      targetHeight = Math.max(1, Math.round(sourceHeight * scale))
    }
  }
  try {
    const dimensions = calculateDimensions(
      { height: sourceHeight, width: sourceWidth, x: undefined, y: undefined },
      { height: targetHeight, width: targetWidth },
      options.strategy,
    )
    return { ok: dimensions }
  } catch (error) {
    return { error: error.message }
  }
}

const texts = [
  '', ' ', '0', '-0', '1', '-1', '10', '100', '1920', '1080', '0.4', '0.5', '0.49999999999999994', '1.5', '2.5', '3.49',
  '1e3', '1E3', '1e-3', '1e+2', '.5', '5.', '.', 'e5', '1e', '+7', '+', '-', '1_000', '1,000', ' 12 ', '\t12\n', '12px', 'abc',
  'Infinity', '-Infinity', '+Infinity', 'infinity', 'NaN', 'inf', '0x10', '0X1f', '0o17', '0b101', '0x', '0xg', '0b2', '-0x10',
  '9007199254740993', '1e21', '1e308', '1e309', '4294967295', '4294967296', '65535', '65536', ' 12', '12 ', '1 2',
  '00012', '0.0000001', '123456789.987654321',
]
const dimensionRows = texts.map((text) => ({ text, value: parseDimension(text) }))

const modes = ['fit', 'cover', 'stretch']
const sources = [[1, 1], [2, 1], [1, 2], [400, 200], [100, 300], [50, 50], [1920, 1080], [3000, 4000], [7, 5000], [5000, 7]]
const sizes = [null, 1, 3, 20, 100, 200, 333, 1920, 5000]
const layoutRows = []
for (const mode of modes) {
  for (const [sw, sh] of sources) {
    for (const width of sizes) {
      for (const height of sizes) {
        if (width !== null && height !== null && width * height > 2 ** 26) continue
        if (mode === 'fit' && width === null && height === null) continue
        const result = layout(mode, sw, sh, width, height)
        layoutRows.push({ mode, source: [sw, sh], width, height, ...result })
      }
    }
  }
}
// A box whose aspect ratio is smaller than EPSILON: `main` throws.
layoutRows.push({ mode: 'cover', source: [100, 100], width: 1, height: 1e17, ...layout('cover', 100, 100, 1, 1e17) })

const encodables = [
  [], ['image/png'], ['image/png', 'image/jpeg'], ['image/png', 'image/jpeg', 'image/webp'],
  ['image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/bmp', 'image/avif'],
]
const fileTypes = ['', 'image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/bmp', 'image/avif', 'image/svg+xml', 'image/tiff', 'text/plain', 'IMAGE/PNG']
const choices = ['original', ...VALID_IMAGE_FORMATS]
const formatRows = []
for (const encodable of encodables) {
  for (const choice of choices) {
    for (const type of fileTypes) {
      formatRows.push({ choice, type, encodable, result: resolveFormat(choice, { type }, encodable) })
    }
  }
}

// One row to a line, so the file diffs and stays small.
const lines = (rows) => rows.map((row) => `  ${JSON.stringify(row)}`).join(',\n')
console.log(
  `{\n"dimensions": [\n${lines(dimensionRows)}\n],\n"layouts": [\n${lines(layoutRows)}\n],\n"formats": [\n${lines(formatRows)}\n]\n}`,
)
