# ADR 0037 — Combine PDF decrypts its inputs with lopdf, in its own WASM crate

- **Status:** Accepted
- **Date:** 2026-11-27

Numbers 0031–0036 are taken by ADRs on `develop` and in open pull requests.

## Context

Combine PDF wrote blank pages for every input encrypted with an empty user
password ([#61](https://github.com/boengai/csr-dev-tools/issues/61)). Files
with only an owner password are common: ISO 32000 itself is one.

pdf-lib 1.17.1 cannot decrypt. `combinePdfPages` loaded each source with
`ignoreEncryption: true` and copied the still-encrypted streams into an
output with no `/Encrypt`. A file with a real user password became a blank
page the same way, and an encrypted file with object streams failed the
whole merge. The thumbnails looked right throughout, because pdf.js decrypts.

## Decision

1. **A `pdf-decrypt` crate** (`crates/logic/pdf-decrypt`, lopdf 0.47.0, with
   `wasm/crates/pdf-decrypt` as its wasm wrapper)
   rewrites a PDF without its encryption. It tries the empty user password
   only. A file that needs a real password is an error, never an output.
2. **pdf-lib still does the merge.** `combinePdfPages` loads each source
   strictly, without `ignoreEncryption`. A source that fails goes through
   the decrypt step and is loaded strictly again. A document that still
   declares `/Encrypt` therefore never reaches `copyPages`.
3. **A file that can't be decrypted lands in `skipped`**, and
   `SortablePdfShell` now names the pipeline's skipped files in its status
   slot. It used to name only the files the upload rejected.
   A decrypt step that fails to load (offline, a failed fetch) is not a
   property of the file: the merge fails with an error instead, so no
   download is offered with a file quietly missing.
4. **The crate returns bytes** (`Vec<u8>`, thrown `JsError`). It is the
   second crate to leave the string convention of [[ADR 0018]], after
   `pdf` in [[ADR 0022]]. The rule that comes out of the two: a crate
   whose output is a binary file returns the bytes; everything else keeps
   the string return.
5. **The decrypted bytes are kept per `File`** in a `WeakMap`, because the
   merge reruns on every re-order and decrypting ISO 32000 (22 MB, 756
   pages) takes seconds.

## Considered

- **Skip encrypted inputs with a warning.** Small, but it loses files that
  every PDF reader opens without asking.
- **A pdf-lib fork that decrypts.** It would replace the engine under
  `image-to-pdf` as well, or ship a second copy of pdf-lib beside the
  first. Not measured.
- **Hand-written RC4 and AES over pdf-lib's parsed objects.** pdf-lib has
  already tried to read the encrypted object streams by then.
- **lopdf for the whole merge.** The #43 trial turned that down on bytes
  and on what it drops. Decrypting only keeps pdf-lib's behaviour for
  everything else.

## Consequences

- **Bytes:** `pdf-decrypt_bg.wasm` is 713 KB, 331 KB gzipped. It is fetched
  only when a source fails pdf-lib's strict load, so a merge of plain PDFs
  pays nothing.
- **A broken but unencrypted PDF** also goes through lopdf now. If lopdf
  can read it, it is merged where it used to be skipped.
- **Unusual crypt filters:** lopdf reads a stream's own `/Crypt` filter
  only from a direct `/DecodeParms` dictionary. Given an array, a
  reference or no parameters at all (which means Identity), it decrypts the
  stream with the document default instead. Unless the default runs the
  same method (`/CFM`; none means Identity) as the stream's own filter, the
  stream comes out scrambled or still encrypted, so the crate reports such a
  file and the merge skips it by name (issue 69: a clear stream marked
  Identity in an array was scrambled). A stream lopdf skips (a metadata
  stream under `/EncryptMetadata false`) counts as Identity, so one whose
  own filter encrypts it is reported. An indirect filter name is not
  followed, so it is reported too. lopdf can't decode `/Crypt` itself, so
  an object stream the cross-reference table still uses can't be unpacked
  if it has `/Crypt`, and the file is reported rather than written without
  the objects inside. A null entry counts as an absent one. None was seen in RC4-128, AES-128,
  AES-256 or ISO 32000.
- **`/CFM /None` filters** (issue 262): a stream that names one counts as
  Identity, as pdf.js reads it (qpdf runs the default instead). lopdf leaves
  such a filter out of its table and drops `/Encrypt` as it loads, so the
  crate reads the encryption dictionary from the file again. One written in
  the trailer itself has no object id, so a stream naming its `/None`
  filter is still reported. As a `/StmF` or `/StrF` default, such a filter,
  or one `/CF` does not declare, makes lopdf run RC4 over what may be clear.
  The file is reported only if something takes that default: for `/StmF`,
  a stream lopdf decrypts (object streams included) with no `/Crypt` and
  direct `/DecodeParms` dictionary; for `/StrF`, any string outside the
  streams lopdf skips.
- **`/EFF /Identity` is applied by reading the file again** (issues 262,
  285). lopdf never reads `/EFF`, so it runs the `/StmF` default on an
  embedded file with no `/Crypt` filter. Under `/EFF /Identity` that
  scrambled a clear attachment with RC4, emptied a 16-byte one with AES, or
  failed (and logged) for another length. pdf.js applies `/EFF` to a
  `/Type /EmbeddedFile` stream; the specification applies it to the streams
  a file specification's `/EF` reaches. When `/EFF` leaves embedded files
  clear (`/Identity`, or a `/None` filter) and `/StmF` does not, the crate
  takes the bytes of each such stream from the file itself: the copy it
  already reads as ciphertext (every `/Encrypt` name hidden, so nothing is
  decrypted). A stream is taken only when two copies, with different marks
  over the `/Encrypt` names, read the same bytes (an attachment that holds
  the name is refused), the parser's first pass read it by its `/Length`
  with no recovery, and it is the same object (number, generation and
  dictionary, once the copy's strings are decrypted). lopdf's failure to
  decrypt such a stream no longer fails the file: the warning names the
  object, and only an embedded file that is put right is excused. The file is
  still refused when `/EFF` names a filter that differs from `/StmF` and is
  not Identity (applying it is not done), when a stream is reached only by
  `/EF` or `/RF` and not typed (pdf.js and the specification disagree),
  when `/EF` or `/RF` reaches a stream lopdf dropped (one whose data holds
  `endobj`), when an embedded file's `/Filter` is or holds a reference (it may
  name `/Crypt`), and when the dictionary can't be read again (as when
  written in the trailer).
- **A failed decryption fails the file** (issue 262). When an object can't
  be decrypted (an AES stream or string that is no whole number of blocks,
  or whose padding is wrong), lopdf keeps it as it was, loads the rest, and
  only logs a warning. The output then held ciphertext with no `/Encrypt`.
  The crate listens for that warning and reports the file. The loaded
  document keeps no mark, and decrypting again can't tell leftover
  ciphertext from plain bytes. This ties the crate to the warning's wording
  in lopdf 0.47.0, which its tests hold, and to being the process's logger:
  if another is set, every encrypted file is reported. The reverse fails
  open: a build that compiles `warn!` out (`log`'s `max_level_off`,
  `max_level_error` or their `release_` forms) leaves the listener deaf, so
  `crates/logic/pdf-decrypt/src/failures.rs` asserts on
  `log::STATIC_MAX_LEVEL` and the build fails
  ([#346](https://github.com/boengai/csr-dev-tools/issues/346)). A string counts too,
  so a file with one bad string is skipped although its pages may be sound.
  qpdf and pdf.js are more lenient with such a file.
- **The `/Crypt` stage is dropped on write.** lopdf has applied it, and the
  output has no `/Encrypt` to define the filter it names, so a strict reader
  would fail on it.
- **Non-empty passwords are not asked for.** The upload already rejects
  such a file, because pdf.js cannot draw its thumbnails.
- **Attachment-only encryption is skipped.** A file that encrypts only its
  attachments (`StmF` and `StrF` Identity, `AuthEvent /EFOpen`) opens in
  pdf.js without a password, so it shows page cards, but lopdf needs the
  password, so the merge skips it by name. The old `ignoreEncryption` path
  copied its clear pages.
- **Memory:** an encrypted file is held about three times while it loads
  (source, decrypted bytes, parsed document), and its decrypted bytes stay
  until the file is removed.

## Revisit when

- A user needs to merge a file with a real user password: add a password
  prompt and pass the password to lopdf.
- The Dioxus port reaches Combine PDF: its engine choice (ADR-0033 on
  `develop`) decides whether this crate carries over.
