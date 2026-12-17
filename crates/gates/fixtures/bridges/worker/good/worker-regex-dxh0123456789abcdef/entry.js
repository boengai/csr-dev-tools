// A worker's one self-contained module: it loads nothing, so a worker folder of this one file is all of it.
onmessage = (event) => {
  const { id, payload } = event.data
  postMessage({ id, result: String([...payload.matchAll(/a/g)].length) })
}
// Text and URLs that only look like loads.
export const mention = "import x from './in-a-string.js'"
export const other = (base) => new URL('./other-base.js', base)
