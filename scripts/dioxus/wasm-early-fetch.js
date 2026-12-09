;(() => {
  const meta = document.querySelector('meta[name="wasm-early-fetch"]')
  if (!meta) return
  const nativeFetch = window.fetch
  const key = (url) => new URL(url, location.href).href
  // The first module starts now. The rest, and the scripts of `data-later`, wait until
  // the first has about one round trip left to download: their requests then cross the wire
  // while it finishes, and their bytes do not share its bandwidth.
  const [first, ...others] = `${meta.content} ${meta.dataset.later ?? ''}`.split(' ').filter(Boolean)
  const started = new Map()
  const waiting = new Map()
  let released = false
  const begin = (url) => {
    const response = nativeFetch(url)
    response.catch(() => {})
    started.set(key(url), response)
    return response
  }
  const release = () => {
    if (released) return
    released = true
    for (const url of waiting.values()) begin(url)
    waiting.clear()
    for (const url of others) {
      if (!url.endsWith('.js')) continue
      const link = document.createElement('link')
      link.rel = 'modulepreload'
      link.href = url
      document.head.append(link)
    }
  }
  for (const url of others) if (!url.endsWith('.js')) waiting.set(key(url), url)
  const sent = performance.now()
  begin(first)
    .then((early) => {
      const reader = early.clone().body?.getReader()
      if (!reader) return release()
      const roundTrip = performance.now() - sent
      const size = Number(meta.dataset.size)
      const opened = performance.now()
      let received = 0
      const read = () =>
        reader.read().then(({ done, value }) => {
          if (done) return release()
          received += value.length
          if ((size - received) * ((performance.now() - opened) / received) <= roundTrip) release()
          return read()
        })
      return read()
    })
    .catch(release)
  window.fetch = function (input, init) {
    const url = typeof input === 'string' && init === undefined ? key(input) : ''
    // A module the loader asks for first is its own request, and not one more.
    waiting.delete(url)
    const response = started.get(url)
    started.delete(url)
    if (!started.size && !waiting.size) window.fetch = nativeFetch
    if (!response) return nativeFetch.apply(this, arguments)
    // A failed early request, an HTTP error too, is not handed over: the loader's own call asks again.
    const again = () => nativeFetch(input)
    return response.then((early) => (early.ok ? early : again()), again)
  }
})()
