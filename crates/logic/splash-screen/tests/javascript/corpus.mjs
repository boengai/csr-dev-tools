// The answers of `main`'s Splash Screen Generator that logic-splash-screen is
// held to (tests/javascript.rs): `IOS_DEVICES`, the icon sizes, `slugify`,
// `generateSplashMetaTags` and `generateManifestIcons`, the arithmetic of
// `generateSplashScreen` and `generatePwaIcon` up to the call to `draw`, and the
// Image Scale control's reading and `computeSafeZoneBorder`. Each is copied from
// `main` below, with its TypeScript types removed. Regenerate the corpus with
// Node:
//   node crates/logic/splash-screen/tests/javascript/corpus.mjs > crates/logic/splash-screen/tests/javascript/corpus.json

const IOS_DEVICES = [
  // iPhones
  { category: 'iphone', height: 2868, name: 'iPhone 17 Pro Max', scaleFactor: 3, width: 1320 },
  { category: 'iphone', height: 2622, name: 'iPhone 17 Pro', scaleFactor: 3, width: 1206 },
  { category: 'iphone', height: 2796, name: 'iPhone 17', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2796, name: 'iPhone 17 Air', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2796, name: 'iPhone 16 Pro Max', scaleFactor: 3, width: 1320 },
  { category: 'iphone', height: 2622, name: 'iPhone 16 Pro', scaleFactor: 3, width: 1206 },
  { category: 'iphone', height: 2796, name: 'iPhone 16', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2778, name: 'iPhone 16 Plus', scaleFactor: 3, width: 1284 },
  { category: 'iphone', height: 2796, name: 'iPhone 15 Pro Max', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2556, name: 'iPhone 15 Pro', scaleFactor: 3, width: 1179 },
  { category: 'iphone', height: 2532, name: 'iPhone 15', scaleFactor: 3, width: 1170 },
  { category: 'iphone', height: 2796, name: 'iPhone 14 Pro Max', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2556, name: 'iPhone 14 Pro', scaleFactor: 3, width: 1179 },
  { category: 'iphone', height: 2532, name: 'iPhone 14', scaleFactor: 3, width: 1170 },
  { category: 'iphone', height: 2796, name: 'iPhone SE 4th gen', scaleFactor: 3, width: 1290 },
  { category: 'iphone', height: 2340, name: 'iPhone 13 mini', scaleFactor: 3, width: 1080 },
  { category: 'iphone', height: 2340, name: 'iPhone 12 mini', scaleFactor: 3, width: 1080 },
  { category: 'iphone', height: 1334, name: 'iPhone 8', scaleFactor: 2, width: 750 },
  { category: 'iphone', height: 1334, name: 'iPhone SE', scaleFactor: 2, width: 750 },
  { category: 'iphone', height: 2208, name: 'iPhone 8 Plus', scaleFactor: 3, width: 1242 },

  // iPads
  { category: 'ipad', height: 2732, name: 'iPad Pro 12.9"', scaleFactor: 2, width: 2048 },
  { category: 'ipad', height: 2388, name: 'iPad Pro 11"', scaleFactor: 2, width: 1668 },
  { category: 'ipad', height: 2360, name: 'iPad Air 10.9"', scaleFactor: 2, width: 1640 },
  { category: 'ipad', height: 2160, name: 'iPad 10.2"', scaleFactor: 2, width: 1620 },
  { category: 'ipad', height: 2266, name: 'iPad mini 8.3"', scaleFactor: 2, width: 1488 },
]

const PWA_ICON_SIZES = [48, 72, 96, 128, 144, 192, 384, 512]

const MASKABLE_ICON_SIZES = [192, 512]

const MASKABLE_SAFE_ZONE_RATIO = 0.8

const slugify = (name) =>
  name
    .toLowerCase()
    .replace(/[""]/g, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/(^-|-$)/g, '')

const generateSplashMetaTags = (devices) => {
  const tags = []

  for (const device of devices) {
    const slug = slugify(device.name)
    const logicalWidth = Math.round(device.width / device.scaleFactor)
    const logicalHeight = Math.round(device.height / device.scaleFactor)

    tags.push(
      `<link rel="apple-touch-startup-image"
  href="/ios-splash/${slug}-portrait.png"
  media="(device-width: ${logicalWidth}px) and (device-height: ${logicalHeight}px) and (-webkit-device-pixel-ratio: ${device.scaleFactor}) and (orientation: portrait)">`,
    )

    tags.push(
      `<link rel="apple-touch-startup-image"
  href="/ios-splash/${slug}-landscape.png"
  media="(device-width: ${logicalWidth}px) and (device-height: ${logicalHeight}px) and (-webkit-device-pixel-ratio: ${device.scaleFactor}) and (orientation: landscape)">`,
    )
  }

  return tags.join('\n')
}

const generateManifestIcons = () => {
  const icons = []

  for (const size of PWA_ICON_SIZES) {
    icons.push({
      purpose: 'any',
      sizes: `${size}x${size}`,
      src: `/icons/icon-${size}x${size}.png`,
      type: 'image/png',
    })
  }

  for (const size of MASKABLE_ICON_SIZES) {
    icons.push({
      purpose: 'maskable',
      sizes: `${size}x${size}`,
      src: `/icons/maskable/maskable-icon-${size}x${size}.png`,
      type: 'image/png',
    })
  }

  return JSON.stringify(icons, null, 2)
}

// `generateSplashScreen` up to the call to `draw`: the rectangle the image goes
// to. A natural size of 0 is never drawn (`clipToImage` finds nothing to draw).
const splashRect = (image, device, orientation, imageScale) => {
  const width = orientation === 'portrait' ? device.width : device.height
  const height = orientation === 'portrait' ? device.height : device.width
  if (image.width === 0 || image.height === 0) return null
  const scale = Math.min(width / image.width, height / image.height) * imageScale
  const scaledW = image.width * scale
  const scaledH = image.height * scale
  const x = (width - scaledW) / 2
  const y = (height - scaledH) / 2
  return { height: scaledH, width: scaledW, x, y }
}

// `generatePwaIcon` up to the call to `draw`.
const iconRect = (image, size, maskable, imageScale) => {
  if (image.width === 0 || image.height === 0) return null
  if (maskable) {
    const safeZoneSize = size * MASKABLE_SAFE_ZONE_RATIO
    const scale = Math.min(safeZoneSize / image.width, safeZoneSize / image.height) * imageScale
    const scaledW = image.width * scale
    const scaledH = image.height * scale
    const x = (size - scaledW) / 2
    const y = (size - scaledH) / 2
    return { height: scaledH, width: scaledW, x, y }
  }
  const scale = Math.min(size / image.width, size / image.height) * imageScale
  const scaledW = image.width * scale
  const scaledH = image.height * scale
  const x = (size - scaledW) / 2
  const y = (size - scaledH) / 2
  return { height: scaledH, width: scaledW, x, y }
}

const computeSafeZoneBorder = (backgroundColor) => {
  const hex = backgroundColor.replace('#', '')
  const r = parseInt(hex.substring(0, 2), 16)
  const g = parseInt(hex.substring(2, 4), 16)
  const b = parseInt(hex.substring(4, 6), 16)
  const luminance = (0.299 * r + 0.587 * g + 0.114 * b) / 255
  return luminance > 0.5 ? 'rgba(0,0,0,0.5)' : 'rgba(255,255,255,0.6)'
}

// Seeded, so the corpus is the same on every run.
let seed = 20261206
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

const naturals = []
const fixed = [0, 1, 16, 512, 4096]
for (const width of fixed) for (const height of [0, 16, 700]) naturals.push([width, height])
for (let i = 0; i < 12; i++) naturals.push([1 + next(6000), 1 + next(6000)])

// The control's text and what `Number(text) / 100` makes of it. The first
// five are what the range makes; the others are what its number box can hold
// for a moment (an empty box, a lone minus, a negative whole number), or what
// `Number` reads of a longer spelling, and only the first images meet them.
const scaleTexts = ['50', '10', '80', '100', '35', '5', '', '-', '-5', '1e2', ' 70 ', '.5', '5.', '+5', 'abc', '5%']
const scales = scaleTexts.map((text) => ({ scale: Number(text) / 100, text }))
const flat = (rect) => (rect ? [rect.x, rect.y, rect.width, rect.height] : null)
const rects = []
naturals.forEach(([width, height], at) => {
  for (const { scale, text } of scales.filter((_, i) => i < 5 || at < 4)) {
    const image = { height, width }
    const splash = []
    for (const device of IOS_DEVICES) {
      for (const orientation of ['portrait', 'landscape']) splash.push(flat(splashRect(image, device, orientation, scale)))
    }
    const icons = []
    for (const size of PWA_ICON_SIZES) icons.push(flat(iconRect(image, size, false, scale)))
    for (const size of MASKABLE_ICON_SIZES) icons.push(flat(iconRect(image, size, true, scale)))
    rects.push({ height, icons, scale: text, splash, width })
  }
})

const backgrounds = ['#01ade1', '#ffffff', '#000000', '#ff0000', '#00ff00', '#0000ff', '#808080', '#7f7f7f', '#fff', 'white', '', '#zz0000', '#12']

console.log(
  JSON.stringify({
    borders: backgrounds.map((background) => ({ background, border: computeSafeZoneBorder(background) })),
    devices: IOS_DEVICES,
    manifest: generateManifestIcons(),
    metaTags: generateSplashMetaTags(IOS_DEVICES),
    rects,
    scaleTexts: scaleTexts.map((text) => ({ scale: Number(text) / 100, text })),
    slugs: IOS_DEVICES.map((device) => slugify(device.name)),
    sizes: { maskable: MASKABLE_ICON_SIZES, pwa: PWA_ICON_SIZES },
  }),
)
