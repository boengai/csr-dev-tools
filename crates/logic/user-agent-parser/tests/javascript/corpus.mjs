// The answers of `main`'s `src/utils/user-agent.ts` that logic-user-agent-parser is
// held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/user-agent-parser/tests/javascript/corpus.mjs > crates/logic/user-agent-parser/tests/javascript/corpus.json
import { parseUserAgent } from '../../../../../src/utils/user-agent.ts'

// Hand-picked: real user agents, then where JavaScript and Rust could differ.
const INPUTS = [
  '',
  ' ',
  '\u{85}',
  '\u{feff}\u{a0}',
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0',
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 OPR/106.0.0.0',
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:121.0) Gecko/20100101 Firefox/121.0',
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.1 Safari/605.1.15',
  'Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1',
  'Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/120.0.6099.119 Mobile/15E148 Safari/604.1',
  'Mozilla/5.0 (iPod touch; CPU iPhone OS 12_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/12.0 Mobile/15E148 Safari/604.1',
  'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36',
  'Mozilla/5.0 (Linux; Android 13; SM-X800) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
  'Mozilla/5.0 (Android 13; Mobile; rv:121.0) Gecko/121.0 Firefox/121.0',
  'Mozilla/5.0 (X11; Linux x86_64; rv:109.0) Gecko/20100101 Firefox/115.0',
  'Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chromium/120.0.0.0 Chrome/120.0.0.0 Safari/537.36',
  'Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
  'Mozilla/5.0 (compatible; MSIE 9.0; Windows NT 6.1; Trident/5.0)',
  'Mozilla/5.0 (Windows NT 6.1; WOW64; Trident/7.0; rv:11.0) like Gecko',
  'Mozilla/5.0 (Windows NT 6.3; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/60.0 Safari/537.36',
  'Mozilla/5.0 (Windows NT 6.2) Firefox/40',
  'Mozilla/5.0 (Windows NT 5.1) Firefox/40',
  'Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)',
  'not a real user agent string at all',
  'Edg/',
  'Edg/x Edg/5',
  'edg/5 EDG/6',
  'Chrome/ Chrome/7',
  'Chrome/..',
  'Chrome/\u{663}5',
  'Chrome/１２',
  'Chrome/1_2',
  'Safari/1 Version/2',
  'Safari/1 Version/2 CriOS/3',
  'Safari/1 Version/2 Chrome',
  'Safari/1 Version/2 Firefox/3',
  'Chromium/1 Chrome/1',
  'Chromium/1 Firefox/3',
  'MSIE',
  'MSIE x rv:11.0 Trident/5.0',
  'rv:11.0 MSIE 9.0 Trident/5.0',
  'MSIE 9.0 rv:11.0 Trident/5.0',
  'Trident/7.0 Gecko/1 Firefox',
  'Gecko/2010 Firefox rv:3.5',
  'Gecko/2010 Firefox',
  'Gecko/2010',
  'Firefox rv:3.5',
  'AppleWebKit/1.2 Chrome',
  'AppleWebKit',
  'iPhone OS x iPad OS 9_1',
  'iPhone os 17',
  'iPhone iOS 17_1',
  'iPad Android Mobile',
  'Android\nMobile',
  'Android\rMobile',
  'Android\u{2028}Mobile',
  'Android\u{2029}Mobile',
  'Android\u{85}Mobile',
  'Android\u{b}Mobile',
  'Android\u{a0}Mobile',
  'Android\nAndroid Mobile',
  'Android Mobile\nAndroid',
  'Mobile Android\nAndroid',
  'Android Mobile Android',
  'Mac OS X',
  'Mac OS X 10_15_7',
  'Mac OS X 10.15.7_1',
  'Windows NT',
  'Windows NT 10',
  'Windows NT 6.0',
  'CrOS Linux',
  'ANDROID 9 MOBILE',
  'ıPhone',
  'Chrome/1 \u{212a}',
  'Linu\u{212a}',
  '\u{17f}afari/1 Version/2',
  'Chrome/1 Safari/1 Version/2',
  'Firefox/121.0\nChrome/120.0',
  '  Firefox/121.0  ',
  '日本語 Chrome/120 テスト',
  '😀 Android 😀 Mobile',
]

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
// Pieces of real user agents, cut and mixed, with the letters that fold
// differently in Unicode, the line terminators and the other spaces.
const PIECES = [
  'Edg/', 'OPR/', 'Chrome/', 'Chromium', 'Safari/', 'Version/', 'CriOS', 'Firefox/', 'Firefox', 'Trident/', 'Trident',
  'MSIE ', 'MSIE', 'rv:', 'Gecko/', 'AppleWebKit/', 'AppleWebKit', 'iPhone', 'iPad', 'iPod', 'OS ', 'Android ',
  'Android', 'Mobile', 'Mac OS X ', 'Windows NT ', 'CrOS', 'Linux', 'KHTML', '120.0.0.0', '10.0', '6.1', '6.3', '17_2',
  '7', '.', '_', ' ', ' ', ' ', '\n', '\r', '\u{2028}', '\u{85}', '\u{a0}', '\u{feff}', '\t', 'edg/', 'CHROME/',
  'android', 'MOBILE', 'ſ', 'K', 'ı', '\u{663}', 'é', '😀', '日', 'x',
]
for (let i = 0; i < 700; i += 1) {
  const count = 1 + next(8)
  let input = ''
  for (let j = 0; j < count; j += 1) input += PIECES[next(PIECES.length)]
  INPUTS.push(input)
}

const corpus = INPUTS.map((input) => ({ input, ...parseUserAgent(input) }))
console.log(`{"agents":[\n${corpus.map((answer) => JSON.stringify(answer)).join(',\n')}\n]}`)
