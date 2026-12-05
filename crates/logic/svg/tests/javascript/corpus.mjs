// The answers of `main`'s `optimizeSvg` (`src/utils/svg-optimize.ts`) that logic-svg is held to
// (tests/javascript.rs). Regenerate the corpus with Node, from a checkout of `main`'s `src`:
//   node crates/logic/svg/tests/javascript/corpus.mjs > crates/logic/svg/tests/javascript/corpus.json
// The sources are the cases of `src/utils/svg-optimize.spec.ts` and of `e2e/image-tools.spec.ts`, then
// edge cases for each of the nine replacements, then sources built at random from the pieces that make
// them differ (declarations, comments, the three elements in any case, empty attributes, every kind of
// white space), with a fixed seed so the corpus is the same on every run.
import { optimizeSvg } from '../../../../../src/utils/svg-optimize.ts'

const SPEC = [
  '<?xml version="1.0" encoding="UTF-8"?><svg><rect/></svg>',
  '<svg><!-- comment --><rect/></svg>',
  '<svg><metadata><rdf:RDF>data</rdf:RDF></metadata><rect/></svg>',
  '<svg><rect class="" id="" fill="red"/></svg>',
  '<svg>   <rect/>   </svg>',
  '<?xml version="1.0"?>\n<svg>  <!-- comment -->  <rect/>  </svg>',
  '',
  '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">\n  <!-- a comment -->\n  <rect width="10" height="10"/>\n</svg>',
  '<div>not svg</div>',
]

const EDGES = [
  '<?xml version="1.0"?>\n\n  <svg/>', '<?XML a?><svg/>', '<?xml a?b?><svg/>', '<?xml a?b?><?xml c?><svg/>', '<?xml a<svg/>',
  '<?xml?>', '<?xml ?><?xml ?>  <svg/>', 'x<?xml a?> y', '<a><!-- x --><b/><!-- y --></a>', '<a><!-- x <b/></a>', '<a><!--></a>',
  '<a><!---->x</a>', '<a><!-- -- --></a>', '<svg><TITLE>t</Title><Desc>d</DESC><METADATA>m</metadata><g/></svg>',
  '<svg><description>x</desc><g/></svg>', '<svg><title>x</svg>', '<svg><titles>a</title></svg>', '<a  b=""  c="1" d=""/>',
  '<a b=""c=""/>', "<a b='' c=\"x\"/>", '<a =""/>', '<a é=""/>', '<a  _9=""/>', '<a b=""', ' b=""', 'b=""', '  b=""  ', '<a b="" ="" c=""/>',
  '<a> ﻿x</a>', '<a>\u0085\u0085x</a>', '﻿<a/> ', '<a>x\ny</a>', '<a>x\n\ty</a>', '<a> <b/> </a>', '<a>x <b/></a>',
  '<a> <b/>　</a>', '>  <', '> <', '><', '>\n<\n>\n<', '   ', ' \n ', 'é  é', '😀  😀', '<a>é<!-- é -->😀</a>',
  '<a>᠎᠎</a>', '<a>​​</a>', '<a  >', '<a\tb=""\n>',
]

const PIECES = [
  '<svg>', '</svg>', '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">', '<g>', '</g>', '<rect/>', '<path d="M0 0L1 1"/>',
  '<?xml version="1.0"?>', '<?xml', '?>', '?', '<?XML a?>', '<!--', '-->', '<!-- c -->', '<!---->', '<metadata>', '</metadata>', '<METADATA>',
  '<title>', '</title>', '<Title>', '</TITLE>', '<desc>', '</desc>', '<description>', ' class=""', ' id=""', ' a=""', ' b=\'\'', '=""', ' x="1"',
  ' ', '  ', '\n', '\t', '\r\n', ' ', '﻿', ' ', '\u0085', '᠎', 'text', 'é', '😀', '>', '<', '"', '_', '9', 'a',
]

let seed = 129
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const random = () => {
  const count = 1 + next(14)
  let text = ''
  for (let index = 0; index < count; index++) text += PIECES[next(PIECES.length)]
  return text
}

const sources = [...SPEC, ...EDGES]
for (let count = 0; count < 1500; count++) sources.push(random())

const cases = sources.map((input) => ({ input, ...optimizeSvg(input) }))
console.log(JSON.stringify(cases))
