// Names a file by a hash of its final bytes (#993). `_headers` serves `/assets/*` as immutable
// for a year, so a file the stamper changes after dx wrote it must not keep dx's name: a visitor
// would keep the old bytes until the name moved, and it moves only when dx's input does.
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, renameSync } from 'node:fs'
import { join } from 'node:path'

/** dx's content hash in a file name: `-dxh` and the hex digits that follow. */
const DX_HASH = /-dxh[0-9a-f]+(?=\.[^.]+$)/

/**
 * Renames `assets/<file>` to carry a hash of its current bytes in place of dx's, and returns the
 * new name (the same name when the bytes are what the name already says). A script or stylesheet
 * beside it that names the old file fails the build: only pages are rewritten, and the scripts
 * of `rewritten`, which the caller rewrites.
 */
export const nameByContent = (dist: string, file: string, rewritten: ReadonlyArray<string> = []): string => {
  const assets = join(dist, 'assets')
  if (!DX_HASH.test(file)) throw new Error(`[stamp] assets/${file} has no dx hash in its name to replace`)
  const bytes = readFileSync(join(assets, file))
  const renamed = file.replace(DX_HASH, `-dxh${createHash('sha256').update(bytes).digest('hex').slice(0, 16)}`)
  if (renamed === file) return file
  const holders = readdirSync(assets).filter(
    (other) =>
      other !== file &&
      !rewritten.includes(other) &&
      /\.(?:css|js|mjs)$/.test(other) &&
      readFileSync(join(assets, other), 'utf8').includes(file),
  )
  if (holders.length > 0) {
    throw new Error(
      `[stamp] ${holders.join(', ')} names assets/${file}, which the stamper renames: only pages are rewritten`,
    )
  }
  renameSync(join(assets, file), join(assets, renamed))
  return renamed
}
