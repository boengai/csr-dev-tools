export const plain = (): string => 'plain'
// Vite bundles the file itself, as text or as a data: URL, and follows none of
// its imports, when the query holds a bare `raw` or `url` parameter, in any
// place among others, and no `worker` or `sharedworker`.
export { default as sample } from './sample.js?raw'
export { default as link } from './sample.js?url'
export { default as inlined } from './sample.js?url&inline'
export { default as first } from './sample.js?inline&url'
export { default as among } from './sample.js?v=2&raw'
