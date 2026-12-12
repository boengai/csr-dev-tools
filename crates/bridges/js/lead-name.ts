/**
 * The name a legal comment that speaks of a licence or a copyright opens with,
 * after any `!` and any `@license` or `@preserve` tag: `DOMPurify` in
 * `! @license DOMPurify 3.4.16 | …`, `regenerator-runtime` in
 * `! regenerator-runtime -- Copyright … -- license (MIT): …`. A legal comment is
 * one the minifier keeps: it opens with `!`, or holds `@license` or
 * `@preserve`. Undefined for any other comment, one that opens with no name,
 * such as `(c) …` or `Copyright …`, whose next word is a year or a holder, a
 * banner, or a standalone SPDX tag (`SPDX-License-Identifier: MIT`), which names
 * a licence and not the code under it. The gates read it the same way
 * (bridge_notices.rs).
 */
export const leadName = (comment: string) => {
  const legal = comment.startsWith('!') || comment.includes('@license') || comment.includes('@preserve')
  if (!legal || !/licen[cs]e|copyright|\(c\)/i.test(comment)) return undefined
  const body = comment.replace(/^!?[\s*]*/, '')
  if (body.startsWith('Licences:')) return undefined
  // One tag, as a word of its own, then the name, if one follows it.
  const rest = body.replace(/^@(?:license|preserve)(?![\w@./-])[\s*]*/i, '')
  const name = /^[\w@./-]+/.exec(rest)?.[0]
  const lower = name?.toLowerCase()
  return lower === 'copyright' || lower?.startsWith('spdx-') ? undefined : name
}
