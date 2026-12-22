# The loading emoji

The three animated Noto emoji that `NotoEmoji` (`crates/ui/src/components/noto_emoji.rs`) shows, hosted here so that the site serves them from its own origin, as hashed `asset!()` files, at the size they are shown at, twice over (issue #1204).

| File | Emoji | Shown at | Stored at | Frames | Source (512 px) | Here |
| --- | --- | --: | --: | --: | --: | --: |
| `flying-saucer.WEBP` | U+1F6F8 | 200 px | 400 px | 133 | 621,906 B | 460,696 B |
| `robot.WEBP` | U+1F916 | 120 px | 240 px | 72 | 340,568 B | 109,258 B |
| `thinking-face.WEBP` | U+1F914 | 40 px | 80 px | 60 | 555,780 B | 55,580 B |

They are Google's Noto Emoji animations, CC BY 4.0, changed by being scaled down and encoded again. The notice, with the source and the SHA-256 of each file, is `public/licenses/emoji/NOTICE.txt`; keep it in step with these files.

## How they are made

Google publishes the animations only at 512 px (`/32`, `/64`, `/128` and `/256` give 404). Each source frame is composited, scaled with `cwebp -resize` and encoded as a lossy WebP frame, and the frames are joined with their own durations. libwebp 1.3.2 (`cwebp`, `dwebp`, `anim_dump`, `webpmux`; `apt install webp`):

```bash
# make.sh <code point> <name> <size>
set -euo pipefail
cp=$1 name=$2 size=$3
w=$(mktemp -d)
curl -sSf -o "$w/src.webp" "https://fonts.gstatic.com/s/e/notoemoji/latest/$cp/512.webp"
mkdir "$w/full" "$w/rs" "$w/enc"
anim_dump -folder "$w/full" -prefix f_ "$w/src.webp"                         # every frame, composited, as PNG
webpmux -info "$w/src.webp" | awk 'NR>5 && NF>8 {print $7}' > "$w/dur.txt"    # each frame's duration in ms
parts=()
i=0
for f in "$w"/full/f_*.png; do
  n=$(basename "$f" .png)
  # Scale losslessly first (-exact keeps the colour under faint pixels), then encode the result.
  cwebp -quiet -lossless -z 0 -exact -resize "$size" "$size" "$f" -o "$w/rs/$n.webp"
  dwebp -quiet "$w/rs/$n.webp" -o "$w/rs/$n.png"
  cwebp -quiet -m 6 -q 10 -alpha_q 0 -sns 100 -f 100 -sharp_yuv "$w/rs/$n.png" -o "$w/enc/$n.webp"
  i=$((i + 1))
  parts+=(-frame "$w/enc/$n.webp" "+$(sed -n "${i}p" "$w/dur.txt")+0+0+0-b")
done
webpmux "${parts[@]}" -loop 0 -bgcolor 255,255,255,0 -o "$name.webp"
rm -rf "$w"
```

```bash
./make.sh 1f6f8 flying-saucer 400
./make.sh 1f916 robot 240
./make.sh 1f914 thinking-face 80
for n in flying-saucer robot thinking-face; do mv "$n.webp" "$n.WEBP"; done
```

**The extension is upper case on purpose.** `asset!()` in dx 0.7.10 decodes and writes again any file whose extension is lowercase `.webp`, as an image, which keeps the first frame of an animation and drops the rest (400 px saucer: 460,696 B in, 96,672 B and no animation out). A file with another spelling is copied as it is and hashed. The JavaScript options copy the bytes too, but name the file `.js`. Browsers take an image by its bytes, whatever its extension; `dist/assets/` holds `flying-saucer-dxh<hash>.WEBP`. If a dx upgrade changes this, `crates/ui/src/components/noto_emoji.rs` is where it shows: the files in `dist` must be the sizes in the table.

Google's files may change; the SHA-256 of the ones used are in the notice.

## What was chosen, and why

- **Every frame and its duration is kept.** `webpmux -info` of each file lists the same durations as its source (about 30 ms, with a few longer holds).
- **Quality 10, `-sharp_yuv`.** The art is flat colour, so a low quality shows no ringing at 1x or 2x (frame stills compared with the lossless scaled frames); without `-sharp_yuv` the robot's eyes bleed at 10 and need about 30, which costs a quarter more. Lossless is 407 KB for the thinking face alone.
- **Two-level transparency (`-alpha_q 0`), as the sources have.** Google's frames carry a transparency with two values (a dithered beam and sparkles, no soft edges); more levels after scaling cost 40 to 60% more for no visible gain.
- **The flying saucer saves the least** (26%): about half of each frame is the dithered beam, which costs the same at any quality. A smaller size saves more (300 px: 390 KB, 200 px: 222 KB at quality 30), and is a choice about sharpness on 2x screens.
- **No GIF fallback.** Animated WebP is in Chrome 32, Firefox 65, Safari 14 and iOS 14, older than anything this WebAssembly app runs on.
