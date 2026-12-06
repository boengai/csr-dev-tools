import { match } from './regex.js'
export * from './more.js'
const glue = new URL('./glue.js', import.meta.url)
onmessage = async (event) => {
  const { default: later } = await import('./later.js')
  const fresh = await import(`./${event.data.name}.js`)
  postMessage({ id: event.data.id, result: match(later, fresh, glue) })
}
