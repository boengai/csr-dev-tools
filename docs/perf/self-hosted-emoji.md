# Self-hosted loading emoji

What it does to the first load to serve the three Noto Emoji animations from the site, scaled to twice the size shown, instead of Google's 512 px files ([#1204](https://github.com/boengai/csr-dev-tools/issues/1204)). Measured on 2026-12-22 against `origin/main` at `c8f41b49`, both builds made in the same worktree path with `pnpm build`.

**Not shipped.** The maintainer decided against the change on 2026-12-23: it left first load unchanged while adding 3,240 B to the main module and needing a workaround for a dx 0.7.10 bug (an uppercase `.WEBP` extension, since dx keeps only the first frame of a lowercase `.webp`). Its pull requests (#1205, #1206, #1207) were closed unmerged, and #1204 was closed as not planned. The site still loads Google's 512 px files. The files and the README named below were on those branches only. What would move Ready is a still image in place of the animation (about -0.35 to -0.55 s, "Static first frame" below), a UX change left for a later decision.

## Answer

**The change is a wash for first load, and the files are smaller by 26% to 90%.** FCP moved +13 to +22 ms (the main module grew by 3,240 B). Ready moved -75 ms on `/` and +24 ms on the two Tool pages, which is inside the spread of the runs. What the image costs is the bytes it sends before Ready, and an animation of 109 kB to 461 kB still sends them.

| Emoji | Shown | File | Before (Google, 512 px) | After (own, 2x) | Frames |
|---|--:|---|--:|--:|--:|
| Flying saucer | 200 | `flying-saucer.WEBP` (400 px) | 621,906 B | 460,696 B | 133 |
| Robot | 120 | `robot.WEBP` (240 px) | 340,568 B | 109,258 B | 72 |
| Thinking face | 40 | `thinking-face.WEBP` (80 px) | 555,780 B | 55,580 B | 60 |

- The saucer saves the least because its beam is a dithered, two-level alpha that costs about half of every frame at any size. It is near its floor.
- Frame count and every frame's duration equal the source (checked with `webpmux -info`).
- The GIF fallback is gone: animated WebP is in Chrome 32, Firefox 65 and Safari and iOS 14.
- The files are in `crates/ui/assets/emoji/`; the README there has the commands and tool versions.

## Ready and FCP

Mobile profile (slow 4G, 4x CPU slowdown), median of 10 with the range in the raw files: two runs of 5 rounds for each build, interleaved before, after, before, after. The clock check in `runs/self-hosted-emoji/clock-check.txt` shows rate 1.00000 and no drift.

`trace-load.mjs`, 10 loads each:

| Page | FCP before | FCP after | Ready before | Ready after | Emoji response ended before | after |
|---|--:|--:|--:|--:|--:|--:|
| `/` | 2,812 | 2,828 | 4,899 | 4,825 (-74) | 6,026 | 4,679 |
| `/tools/json-formatter/` | 2,820 | 2,836 | 4,439 | 4,462 (+24) | 7,325 | 6,427 |

`e2e/perf/measure.ts` ([runs/self-hosted-emoji/compare.md](runs/self-hosted-emoji/compare.md) has every table):

| Page | FCP before | FCP after | Ready before | Ready after |
|---|--:|--:|--:|--:|
| home | 2,854 | 2,876 | 4,905 | 4,830 (-75) |
| hash-generator | 2,871 | 2,893 | 3,166 | 3,190 (+24) |
| escaped-json-stringifier | 2,871 | 2,884 | 4,558 | 4,582 (+24) |

The largest paint of `/` moved 542 ms earlier. The repeat load and the CPU index did not move (within 1.3% and 0.6%).

## Why Ready does not move

- With the image blocked, Ready is 4,264 / 4,258 ms on `/` (before / after) and 4,078 / 4,081 ms on JSON Formatter. The two builds are the same without the emoji, so the main module's growth is not what moves anything.
- The cost of the emoji is the bytes sent after the shell renders and before Ready, at the profile's 188,744 B/s. A 100 kB to 450 kB animation holds the Tool's own requests back for that long whatever its size.
- An experiment, not shipped: the same files cut to their first frame (1.7 kB robot, 6.9 kB saucer) moved Ready on `/` from 4,830 to 4,279 ms (-551, -11.4%) and on JSON Formatter from 4,463 to 4,121 ms (-342, -7.7%), with FCP unchanged. That is the blocked-emoji ceiling.
- So the lever is to send a tiny first frame and load the animation after Ready (or at low priority), not to shrink the animation. That drops the "animation stays" rule of `docs/ux/parity.md`, so it is the maintainer's call. It is a follow-up, not in this change.

## What the change costs and gains elsewhere

- `wasm:main` grew from 208,636 to 211,876 B (br 11, +3,240 B, +1.55%), under the 2% rule. `Asset::to_string()` would have cost +4,349 B; `bundled().bundled_path()` is cheaper. No page row counts the images, because they are drawn by WebAssembly.
- The files are hashed and served from `/assets/`, so they are immutable-cached; Google's were not ours to cache. The repeat load did not change because the emoji is drawn only while loading.
- `fonts.gstatic.com` stays in the CSP and the preconnect, since Google Fonts' Space Mono needs it. `img-src` already allowed `'self'`.

## Why the extension is `.WEBP`

dx 0.7.10 decodes every file ending in lowercase `.webp` and writes it again through the `image` crate, which keeps the first frame: the 400 px saucer came out as 96,672 B and still. An uppercase extension is copied byte for byte and hashed. `AssetOptions::js()` would also copy it, but renames it `.js`.

## Browser check

Chromium, `dist` served under the production CSP (`serve-site.mjs`), with a route that adds `x-content-type-options: nosniff` and an `application/octet-stream` type to the files:

- Flying saucer on a Tool's loading state (JSON Formatter): 400 px file, shown at 200, animates.
- Robot on `/` (240, shown 120) and in an Image Converter batch (shown 120): animate.
- Thinking face in Color Converter after an invalid hex (80, shown 40): animates.
- No CSP violation, no console error, no request to `fonts.gstatic.com/s/e/notoemoji`.
- `pnpm exec playwright test --project=harness --grep "loading the"` (the parity loading spec): 4 passed.

"Animates" means two screenshots of the element taken some time apart differ.

## Not checked

- **WebKit and Firefox.** WebKit does not start on this machine (missing system libraries); Firefox was not run. Animated WebP is in both by their release notes.
- **The real host.** The harness server (Node `http2`) sends the `.WEBP` files brotli-compressed (it exempts only lowercase extensions) and implements no RFC 9218 priorities, so it cannot show a gain from Chrome marking images low priority. A Cloudflare preview would show the MIME type and compression of an uppercase `.WEBP`, and any prioritisation. Browsers sniff images, so the MIME should not matter.
- **Google's copyright line.** The licence is CC BY 4.0 ([Google Developers Blog](https://developers.googleblog.com/en/updates-to-emoji-new-characters-new-animation-new-color-customization-and-more/)); the repository and FAQ page that would carry the exact attribution could not be fetched. `public/licenses/emoji/NOTICE.txt` names Google and says the files are modified.

## Reproduce

Scripts and raw results are in [runs/self-hosted-emoji/](runs/self-hosted-emoji/): `drive-measure.sh` (interleaved harness and trace runs), `drive-blocked.sh` and `drive-static.sh` (the two experiments), `summarize-trace.mjs` (the tables above from the trace files). The scripts carry the paths of the machine that ran them. The emoji files can be rebuilt from `crates/ui/assets/emoji/README.md`.
