// The page a missing file under /assets/ answers with. Cloudflare Pages falls
// back to the app shell, a 200, for any path it has no file for, and the
// `/assets/*` rule would make that answer immutable under a script's or a wasm
// module's URL. A `404.html` in a subdirectory gives a missing path under it a
// real 404 and leaves every other path on the app shell, so a mistyped page
// still lands on the home page (docs/quality/gates.md → "Cache rule for
// /assets/*", #971).
//
// It is the one file under assets/ with no content hash in its name, since the
// host takes the name; `asset_names.rs` lets exactly this path through, at 512
// bytes or less. It loads nothing and runs nothing, so the CSP has nothing to
// allow for it.
export const NOT_FOUND_PAGE = 'assets/404.html'

export const renderNotFoundPage = (): string => `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="robots" content="noindex">
<title>Not found</title>
<p>Not found.</p>
</html>
`
