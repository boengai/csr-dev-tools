# PDF fixtures

Two-page PDFs whose page 1 reads `Encrypted fixture page one`. `plain.pdf` was
written by pdf-lib; the rest are `plain.pdf` encrypted by qpdf 12.4.2:

| File                 | Command                                                                                 |
| -------------------- | --------------------------------------------------------------------------------------- |
| `rc4-128.pdf`        | `qpdf --allow-weak-crypto --encrypt "" owner 128 --use-aes=n -- plain.pdf rc4-128.pdf`  |
| `aes-128.pdf`        | `qpdf --encrypt "" owner 128 --use-aes=y -- plain.pdf aes-128.pdf`                      |
| `aes-256-objstm.pdf` | `qpdf --object-streams=generate --encrypt "" owner 256 -- plain.pdf aes-256-objstm.pdf` |
| `locked.pdf`         | `qpdf --encrypt user owner 256 -- plain.pdf locked.pdf`                                 |

All but `locked.pdf` have an empty user password (owner password only), so any
reader opens them. `locked.pdf` needs the user password `user`.

`rc4-identity-array.pdf` is RC4 by default (V4), with page 1's content left
clear: its `/Filter [/Crypt /FlateDecode]` has `/DecodeParms
[<< /Name /Identity >> null]`, which exempts it from the default. lopdf ignores
a crypt filter named in an array and would decrypt that clear stream with RC4.
`qpdf --check` passes and qpdf reads page 1 intact. It is an incremental update
written by `identity-update.mjs` over a qpdf-encrypted `plain.pdf`:

```sh
qpdf --allow-weak-crypto --encrypt "" owner 128 --use-aes=n --force-V4 -- plain.pdf rc4-v4.pdf
qpdf --show-object=6 --filtered-stream-data rc4-v4.pdf > page1.txt   # page 1's content stream
node identity-update.mjs rc4-v4.pdf page1.txt 6 rc4-identity-array.pdf
```

`rc4-none-filter.pdf` is the same RC4 file with a second crypt filter,
`/ClearCF << /CFM /None >>`. Page 1's content is clear and names it:
`/Filter /Crypt`, `/DecodeParms << /Type /CryptFilterDecodeParms /Name /ClearCF >>`.
pdf.js reads page 1 intact. qpdf 12.4.2 does not: it knows no `/None` method and
decrypts that stream with RC4, so it is no reference for this file. It is made
from the `rc4-v4.pdf` and `page1.txt` above:

```sh
node crypt-updates.mjs none-filter rc4-v4.pdf rc4-none-filter.pdf page1.txt
```

`rc4-none-default.pdf` makes `/ClearCF` the `/StmF` default, so both pages'
content is clear. pdf.js reads both pages. lopdf runs RC4 for a default it
left out of its table, which would scramble them.

```sh
qpdf --show-object=8 --filtered-stream-data rc4-v4.pdf > page2.txt   # page 2's content stream
node crypt-updates.mjs none-default rc4-v4.pdf rc4-none-default.pdf page1.txt page2.txt
```

`rc4-none-default-unused.pdf` has the same default, but each page's content
names `/ClearCF` itself, as in `rc4-none-filter.pdf`, so nothing takes the
default. pdf.js reads both pages.

```sh
node crypt-updates.mjs none-default-unused rc4-v4.pdf rc4-none-default-unused.pdf page1.txt page2.txt
```

`rc4-clear-attachment.pdf` and `aes-128-clear-attachment.pdf` add
`/EFF /Identity`, which leaves embedded files clear, and a clear 16-byte
`/EmbeddedFile` stream that page 1 holds in a file attachment annotation.
pdf.js reads the attachment as `clear attachment`. lopdf ignores `/EFF`: it
scrambles it under RC4, and under AES reads the 16 bytes as an IV with no
data, which empties it. The crate takes the attachment's bytes from the file
instead, so both merge with it intact (#285).

```sh
node crypt-updates.mjs clear-attachment rc4-v4.pdf rc4-clear-attachment.pdf
node crypt-updates.mjs clear-attachment aes-128.pdf aes-128-clear-attachment.pdf
```

`aes-128-bad-length.pdf` is `aes-128.pdf` with the last byte of page 1's
ciphertext cut off, so it can't be decrypted. lopdf keeps the stream
encrypted and loads the file anyway. qpdf warns, and pdf.js draws page 1 blank.

```sh
node crypt-updates.mjs bad-length aes-128.pdf aes-128-bad-length.pdf
```

`aes-128-iv-only.pdf` is `aes-128.pdf` with page 1's ciphertext cut to its first
16 bytes, the initialization vector and no data. No encryptor writes that (an
empty stream is the IV and one padding block, 32 bytes), but lopdf decrypts it
to empty content without a warning, so the page would merge blank as a success.

```sh
node crypt-updates.mjs iv-only aes-128.pdf aes-128-iv-only.pdf
```
