export const plain = (): string => 'plain'
// Vite bundles the file itself, as text or as a data: URL, and follows none of
// its imports.
export { default as sample } from './sample.js?raw'
export { default as link } from './sample.js?url'
