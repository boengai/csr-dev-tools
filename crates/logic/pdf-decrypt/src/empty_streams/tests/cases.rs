#[cfg(test)]
mod streams {
    use std::fmt::Write as _;

    use lopdf::{Dictionary, Document, Object, Stream};

    use crate::dictionary::find;
    use crate::empty_streams::*;
    use crate::testing::*;
    use crate::{DecryptError, decrypt};

    /// `aes-128.pdf` with page 1's ciphertext cut to its 16-byte IV.
    const AES_128_IV_ONLY: &[u8] =
        include_bytes!("../../../../../../src/test/fixtures/pdf/aes-128-iv-only.pdf");

    #[test]
    fn reports_a_stream_cut_to_its_iv() {
        // lopdf decrypts an IV and nothing else to empty content, unwarned.
        let doc = Document::load_mem(AES_128_IV_ONLY).unwrap();
        assert_eq!(page_one_content(AES_128_IV_ONLY).trim(), "");
        assert!(has_unproven_empty_stream(AES_128_IV_ONLY, &doc));
        assert_eq!(
            decrypt(AES_128_IV_ONLY),
            Err(DecryptError::DecryptionFailed)
        );
    }

    #[test]
    fn reads_every_stream_of_an_encrypted_file_as_ciphertext() {
        // Each fixture loads with its encryption switched off, object streams
        // included, which lopdf can't unpack there. The page's stream is read
        // whole: a whole number of blocks, an IV and some data.
        for (name, bytes) in [
            ("aes-128", AES_128),
            ("aes-256", AES_256),
            ("rc4-128", RC4_128),
        ] {
            let raw = load_as_ciphertext(bytes).unwrap_or_else(|| panic!("{name} did not load"));
            assert!(raw.encryption_state.is_none(), "{name}");
            let encrypted = Document::load_mem(bytes).unwrap();
            for (id, object) in &encrypted.objects {
                let Ok(stream) = object.as_stream() else {
                    continue;
                };
                if stream.dict.has_type(b"ObjStm") {
                    continue;
                }
                let raw = raw
                    .objects
                    .get(id)
                    .and_then(|object| object.as_stream().ok());
                assert!(
                    raw.is_some_and(|raw| raw.content.len() >= stream.content.len()),
                    "{name} {id:?}"
                );
            }
        }
    }

    #[test]
    fn leaves_a_file_with_no_encryption_unreadable_as_ciphertext() {
        // A copy that still names an encryption dictionary can't be measured.
        assert!(load_as_ciphertext(PLAIN).is_some());
        assert!(load_as_ciphertext(b"not a pdf").is_none());
    }

    #[test]
    fn measures_a_copy_only_when_it_applied_no_decryption() {
        let mut doc = Document::load_mem(PLAIN).unwrap();
        assert!(reads_as_ciphertext(&doc));
        doc.trailer.set("Encrypt", Object::Reference((9, 0)));
        assert!(!reads_as_ciphertext(&doc));
        doc.trailer.remove(b"Encrypt");
        doc.encryption_state = Document::load_mem(AES_128).unwrap().encryption_state;
        assert!(doc.encryption_state.is_some());
        assert!(!reads_as_ciphertext(&doc));
    }

    #[test]
    fn decodes_a_name_only_at_its_hash_escapes() {
        // A hex pair is read only after a `#`: `ab12` holds two hex pairs and
        // no escape, so it stays as written.
        assert_eq!(decoded_name(b"ab12"), b"ab12".to_vec());
        assert_eq!(decoded_name(b"#45ncrypt"), b"Encrypt".to_vec());
        assert_eq!(decoded_name(b"a#4"), b"a#4".to_vec());
        assert_eq!(decoded_name(b"a#zz1"), b"a#zz1".to_vec());
    }

    #[test]
    fn reads_ciphertext_as_nothing_only_if_it_decrypts_to_nothing() {
        // The ciphertext of a page that has content decrypts, and is not empty.
        let encrypted = Document::load_mem(AES_128).unwrap();
        let state = encrypted.encryption_state.as_ref().unwrap();
        let raw = load_as_ciphertext(AES_128).unwrap();
        let page = *raw.get_pages().get(&1).unwrap();
        let id = raw.get_page_contents(page)[0];
        let stream = raw.get_object(id).unwrap().as_stream().unwrap();
        assert!(!decrypts_to_nothing(id, stream, state));
        // An IV and a block of padding decrypt to no data.
        let empty = Document::load_mem(AES_128_IV_ONLY).unwrap();
        let state = empty.encryption_state.as_ref().unwrap();
        let raw = load_as_ciphertext(AES_128_IV_ONLY).unwrap();
        let id = raw.get_page_contents(*raw.get_pages().get(&1).unwrap())[0];
        let stream = raw.get_object(id).unwrap().as_stream().unwrap();
        assert!(decrypts_to_nothing(id, stream, state));
        // Ciphertext that is no whole number of blocks is an error, not nothing.
        let mut odd = stream.clone();
        odd.set_content(b"0123456789abcdef0123".to_vec());
        assert!(!decrypts_to_nothing(id, &odd, state));
    }

    #[test]
    fn passes_streams_that_have_data() {
        for bytes in [PLAIN, AES_128, AES_256, RC4_128] {
            let doc = Document::load_mem(bytes).unwrap();
            assert!(!has_unproven_empty_stream(bytes, &doc));
        }
    }

    /// `aes-128-iv-only.pdf` with its update's object 6 (page 1's content)
    /// written as `object`: the text between `6 0 obj` and `endobj`. The update
    /// is rebuilt after the file's first revision, so its offsets stay right.
    fn with_page_one_written_as(object: &[u8]) -> Vec<u8> {
        with_page_one_and_stale_entry(object, None)
    }

    /// `with_page_one_written_as`, plus an object 10 that nothing refers to,
    /// whose entry in the update's cross-reference table says `stale(offset)`,
    /// `offset` being where object 6 starts in the file.
    fn with_page_one_and_stale_entry(object: &[u8], stale: Option<&dyn Fn(u64) -> u64>) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let offset = out.len();
        out.extend_from_slice(b"6 0 obj\n");
        out.extend_from_slice(object);
        out.extend_from_slice(b"endobj\n");
        let xref = out.len();
        let mut table = format!("xref\n6 1\n{offset:010} 00000 n \n");
        let mut size = 10;
        if let Some(stale) = stale {
            writeln!(table, "10 1\n{:010} 00000 n ", stale(offset as u64)).unwrap();
            size = 11;
        }
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {size} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    /// Sixteen bytes standing in for an IV: lopdf reads that and no data.
    const IV: &[u8; 16] = b"0123456789abcdef";

    fn iv_only_object(dictionary_and_keyword: &str, line_ending: &str) -> Vec<u8> {
        [
            dictionary_and_keyword.as_bytes(),
            IV,
            line_ending.as_bytes(),
            b"endstream\n",
        ]
        .concat()
    }

    #[test]
    fn reports_an_iv_only_stream_whatever_the_dictionary_says() {
        // The first `stream` in the object is not the keyword in these: a
        // comment, a name, a string. And lopdf allows spaces after the keyword.
        for dictionary_and_keyword in [
            "<< /Length 16 % the stream\n/Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Note /mystream /Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Note (a\nstream\n) /Filter /FlateDecode >>\nstream\n",
            "<< /Length 16 /Filter /FlateDecode >>\nstream  \n",
            "<< /Length 16 /Filter /FlateDecode >>\r\nstream \t\r\n",
        ] {
            let bytes = with_page_one_written_as(&iv_only_object(dictionary_and_keyword, "\n"));
            let doc = Document::load_mem(&bytes).unwrap();
            assert!(
                page_one_content(&bytes).trim().is_empty(),
                "{dictionary_and_keyword:?} is not read as empty"
            );
            assert!(
                has_unproven_empty_stream(&bytes, &doc),
                "{dictionary_and_keyword:?} is not reported"
            );
            assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
        }
    }

    #[test]
    fn reports_an_iv_only_stream_with_any_line_ending_or_none() {
        for line_ending in ["", "\n", "\r", "\r\n"] {
            let bytes = with_page_one_written_as(&iv_only_object(
                "<< /Length 16 /Filter /FlateDecode >>\nstream\n",
                line_ending,
            ));
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{line_ending:?}"
            );
        }
    }

    #[test]
    fn reports_an_iv_only_stream_with_no_length() {
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    /// `aes-128-iv-only.pdf` with an update that adds `count` objects (numbers
    /// 10 and up), each a stream with no `/Length` and no `endstream`, then one
    /// more that does end. lopdf reads the unterminated ones as empty.
    fn with_unterminated_streams(count: usize) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let mut offsets = Vec::new();
        for number in 10..10 + count {
            offsets.push(out.len());
            out.extend_from_slice(
                format!("{number} 0 obj\n<< /Filter /FlateDecode >>\nstream\nendobj\n").as_bytes(),
            );
        }
        offsets.push(out.len());
        out.extend_from_slice(
            format!(
                "{} 0 obj\n<< /Length 0 >>\nstream\nendstream\nendobj\n",
                10 + count
            )
            .as_bytes(),
        );
        let xref = out.len();
        let mut table = format!("xref\n10 {}\n", offsets.len());
        for offset in &offsets {
            writeln!(table, "{offset:010} 00000 n ").unwrap();
        }
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n",
                11 + count
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn reports_an_unterminated_stream_without_scanning_past_its_object() {
        let bytes = with_unterminated_streams(20_000);
        let doc = Document::load_mem(&bytes).unwrap();
        let empty = doc
            .objects
            .iter()
            .filter(|((number, _), object)| {
                *number >= 10
                    && object
                        .as_stream()
                        .is_ok_and(|stream| stream.content.is_empty())
            })
            .count();
        assert!(
            empty > 1_000,
            "lopdf read only {empty} of them as empty streams"
        );
        // The data of each is unknown: its object ends before any `endstream`.
        // The check must stay linear in the file, and not read another
        // object's `endstream` as its own.
        assert!(has_unproven_empty_stream(&bytes, &doc));
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn passes_a_clear_empty_stream_whose_dictionary_has_a_comment() {
        // An empty `/Crypt /Identity` stream, which lopdf leaves as written.
        // The comment holds a `stream`, and the dictionary bytes after it come
        // to 16 with the keyword: not an IV, and no data at all.
        let object = b"<< /Filter /Crypt /DecodeParms << /Name /Identity >> /Length 0 % stream\n\
                       /P /Q >>\nstream\nendstream\n";
        let bytes = with_page_one_written_as(object);
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    /// An empty clear stream, intact, which lopdf leaves as written.
    const EMPTY_CLEAR_STREAM: &[u8] = b"<< /Filter /Crypt /DecodeParms << /Name /Identity >> \
                                         /Length 0 >>\nstream\nendstream\n";

    #[test]
    fn passes_an_intact_empty_stream_with_a_stale_entry_pointing_into_it() {
        // Object 10's entry points at the middle of `endstream`. lopdf can't
        // read an object there and skips it, and the file reads fine.
        let bytes = with_page_one_and_stale_entry(
            EMPTY_CLEAR_STREAM,
            Some(&|offset| {
                offset
                    + (find(EMPTY_CLEAR_STREAM, b"endstream").unwrap() + 3) as u64
                    + b"6 0 obj\n".len() as u64
            }),
        );
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn passes_an_intact_empty_stream_with_an_out_of_range_stale_entry() {
        // Offsets past the file, up to the largest a table can hold. Added to
        // the header's position on a 32-bit target, those wrap.
        for stale in [1_000_000u64, 4_000_000_000, u64::from(u32::MAX)] {
            let bytes = with_page_one_and_stale_entry(EMPTY_CLEAR_STREAM, Some(&|_| stale));
            let doc = Document::load_mem(&bytes).unwrap();
            assert!(!has_unproven_empty_stream(&bytes, &doc), "{stale}");
            assert!(decrypt(&bytes).is_ok(), "{stale}");
        }
    }

    #[test]
    fn still_reports_an_iv_only_stream_with_a_stale_entry_in_the_file() {
        let bytes = with_page_one_and_stale_entry(
            &iv_only_object("<< /Length 16 /Filter /FlateDecode >>\nstream\n", "\n"),
            Some(&|offset| offset + 3),
        );
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    /// `aes-128-iv-only.pdf` with an update that writes each of `objects`, a
    /// number, the generation its cross-reference entry gives, and the whole
    /// object text from `N G obj` to `endobj`, in order.
    fn with_update(objects: &[(u32, u16, &[u8])]) -> Vec<u8> {
        let first_revision = end_of(AES_128_IV_ONLY, 0, b"%%EOF\n");
        let mut out = AES_128_IV_ONLY[..first_revision].to_vec();
        out.push(b'\n');
        let mut table = String::from("xref\n");
        let mut size = 10;
        for (number, generation, object) in objects {
            writeln!(
                table,
                "{number} 1
{:010} {generation:05} n ",
                out.len()
            )
            .unwrap();
            out.extend_from_slice(object);
            size = size.max(number + 1);
        }
        let xref = out.len();
        out.extend_from_slice(
            format!(
                "{table}trailer << /Info 2 0 R /Root 1 0 R \
                 /ID [<58f8f2455fbf4c022b21af517c82837f><58f8f2455fbf4c022b21af517c82837f>] \
                 /Encrypt 9 0 R /Size {size} /Prev 2072 >>\nstartxref\n{xref}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn reports_an_unterminated_stream_beside_an_entry_with_another_generation() {
        // Object 10's entry says generation 1 and its header 0. lopdf loads it
        // all the same. Page 1's stream has no `endstream` or `/Length`, so it
        // reads as empty, and it must not borrow the `endstream` of 10's.
        let page = [
            b"6 0 obj\n<< /Filter /FlateDecode >>\nstream\n".as_slice(),
            IV,
            b"endobj\n",
        ]
        .concat();
        let neighbour = [b"10 0 obj\n".as_slice(), EMPTY_CLEAR_STREAM, b"endobj\n"].concat();
        let bytes = with_update(&[(6, 0, &page), (10, 1, &neighbour)]);
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_an_iv_that_holds_the_bytes_of_endstream() {
        // The IV is ciphertext, so any bytes will do. lopdf replaces `/Length`
        // with the decrypted size, 0, so it can't be read back from the loaded
        // document, and the IV's `endstream` is not the end of the stream.
        let iv = b"abcendstream1234";
        assert_eq!(iv.len(), 16);
        let object = |iv: &[u8]| {
            [
                b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
                iv,
                b"\nendstream\nendobj\n",
            ]
            .concat()
        };
        let bytes = with_update(&[(6, 0, &object(iv))]);
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_an_iv_that_ends_in_a_carriage_return() {
        // The IV's last byte and the line ending after it make a CR LF.
        let object = [
            b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
            b"0123456789abcde\r",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    /// `with_update` object 6 with `iv` as the whole of an IV-only stream.
    fn iv_only_page_with(iv: &[u8]) -> Vec<u8> {
        let object = [
            b"6 0 obj\n<< /Length 16 /Filter /FlateDecode >>\nstream\n".as_slice(),
            iv,
            b"\nendstream\nendobj\n",
        ]
        .concat();
        with_update(&[(6, 0, &object)])
    }

    #[test]
    fn reports_an_iv_only_stream_with_a_real_valued_zero_length() {
        // lopdf reads `0.0` as 0 bytes without looking for `endstream`, and
        // rewrites `/Length` to the integer 0: a zero it was never told.
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Length 0.0 /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_page_stream_lopdf_dropped_with_an_iv_that_holds_endobj() {
        // lopdf ends the object at the IV's `endobj` and keeps no stream, so
        // the page's `/Contents` points at nothing. No stream is left to measure.
        let bytes = iv_only_page_with(b"abcendobj1234567");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn passes_an_empty_stream_when_the_trailer_key_is_escaped() {
        // `/Encryp#74` is `/Encrypt` to lopdf: the copy must not decrypt.
        let mut bytes = with_page_one_written_as(EMPTY_CLEAR_STREAM);
        let at = bytes
            .windows(14)
            .rposition(|w| w == b"/Encrypt 9 0 R")
            .unwrap();
        bytes.splice(at..at + 8, b"/Encryp#74".iter().copied());
        assert!(
            Document::load_mem(&bytes)
                .unwrap()
                .encryption_state
                .is_some()
        );
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn finds_every_spelling_of_the_encrypt_key() {
        let mut bytes =
            b"/Encrypt /Encryp#74 /#45ncrypt /Encrypted /Encry /#45#6e#63#72#79#70#74>>".to_vec();
        hide_encrypt_names(&mut bytes);
        assert_eq!(
            bytes,
            b"/_ncrypt /_ncryp#74 /_45ncrypt /Encrypted /Encry /_45#6e#63#72#79#70#74>>".to_vec()
        );
    }

    /// `aes-128.pdf`'s page 1 object: its dictionary text (from `<<`) and the
    /// ciphertext qpdf wrote for the content.
    fn page_one_as_qpdf_wrote_it() -> (String, Vec<u8>) {
        let object = end_of(AES_128, 0, b"\n6 0 obj\n");
        let data = end_of(AES_128, object, b"stream\n");
        let mut end = data + find(&AES_128[data..], b"endstream").unwrap();
        // The line ending before `endstream` is not part of the data.
        end -= (end - data) % 16;
        let dictionary = String::from_utf8(AES_128[object..data - b"stream\n".len()].to_vec());
        (dictionary.unwrap(), AES_128[data..end].to_vec())
    }

    /// `aes-128-iv-only.pdf`'s object 6 holding page 1's real ciphertext, with
    /// `/Length` written as `length` (the dictionary's own text is the
    /// integer that is right).
    fn page_one_with_length(length: &str) -> Vec<u8> {
        let (dictionary, data) = page_one_as_qpdf_wrote_it();
        let start = dictionary.find("/Length ").unwrap() + "/Length ".len();
        let (before, number) = dictionary.split_at(start);
        let digits = number.find(|c: char| !c.is_ascii_digit()).unwrap();
        let dictionary = format!("{before}{length}{}", number.split_at(digits).1);
        with_page_one_written_as(
            &[dictionary.as_bytes(), b"stream\n", &data, b"\nendstream\n"].concat(),
        )
    }

    #[test]
    fn decrypts_a_page_read_from_a_direct_integer_length() {
        let (_, data) = page_one_as_qpdf_wrote_it();
        let bytes = page_one_with_length(&data.len().to_string());
        let out = decrypt(&bytes).unwrap();
        assert_eq!(page_one_content(&out), page_one_content(PLAIN));
    }

    #[test]
    fn reports_a_page_with_data_that_lopdf_left_unread_behind_a_real_length() {
        // An integral real `/Length` that is right. lopdf reads the data in its
        // second pass, after it decrypted the stream (empty), and says nothing.
        // The copy reads the data in that second pass too, and finds all of it,
        // but that is not what the decrypting load saw.
        let (_, data) = page_one_as_qpdf_wrote_it();
        let bytes = page_one_with_length(&format!("{}.0", data.len()));
        assert!(data.len() > 32);
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_cut_stream_whose_length_the_decrypting_load_resolved_to_a_stale_value() {
        // `/Length` is a reference to an integer that is in an encrypted object
        // stream in the file this stands for. The decrypting load unpacked it
        // and found 32, which is wrong for the 16 bytes there, recovered the
        // real 16 from `endstream`, and decrypted them to nothing. The copy
        // can't unpack the object stream, and reads the page in its second
        // pass. Nothing lets that length stand in for what was read.
        let bytes = with_page_one_written_as(&iv_only_object(
            "<< /Length 7 0 R /Filter /FlateDecode >>\nstream\n",
            "\n",
        ));
        let mut doc = Document::load_mem(&bytes).unwrap();
        assert_eq!(page_one_content(&bytes).trim(), "");
        doc.objects.insert((7, 0), Object::Integer(32));
        assert!(has_unproven_empty_stream(&bytes, &doc));
    }

    /// What lopdf writes for an AES stream with no data, as object 6's
    /// ciphertext: the IV and a block of padding.
    fn empty_aes_data() -> Vec<u8> {
        let state = Document::load_mem(AES_128)
            .unwrap()
            .encryption_state
            .unwrap();
        let mut stream = Object::Stream(Stream::new(Dictionary::new(), Vec::new()));
        lopdf::encryption::encrypt_object(&state, (6, 0), &mut stream).unwrap();
        let data = stream.as_stream().unwrap().content.clone();
        assert_eq!(data.len(), 32);
        data
    }

    /// `with_update` object 6: the empty stream above, `length` the text of its
    /// `/Length`.
    fn empty_aes_page(length: &str) -> Vec<u8> {
        [
            format!("6 0 obj\n<< /Length {length} /Filter /FlateDecode >>\nstream\n").as_bytes(),
            &empty_aes_data(),
            b"\nendstream\nendobj\n",
        ]
        .concat()
    }

    #[test]
    fn passes_an_empty_aes_stream_with_a_direct_integer_length() {
        let bytes = with_update(&[(6, 0, &empty_aes_page("32"))]);
        assert_eq!(page_one_content(&bytes).trim(), "");
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(!has_unproven_empty_stream(&bytes, &doc));
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn passes_an_empty_aes_stream_whose_length_is_an_integer_object_in_the_file_body() {
        // lopdf reads the stream in its first pass, resolving the reference.
        // The copy resolves the same object, so both read the same 32 bytes.
        let bytes = with_update(&[
            (6, 0, &empty_aes_page("10 0 R")),
            (10, 0, b"10 0 obj\n32\nendobj\n"),
        ]);
        assert_eq!(page_one_content(&bytes).trim(), "");
        assert!(decrypt(&bytes).is_ok());
    }

    #[test]
    fn reports_an_empty_aes_stream_lopdf_reads_in_its_second_pass() {
        // Fail closed: a real `/Length`, or a reference that names nothing,
        // is read over a length that nothing checked, so a legitimate empty
        // stream can't be told from one the decrypting load never read.
        let real = with_update(&[(6, 0, &empty_aes_page("32.0"))]);
        let missing = with_update(&[(6, 0, &empty_aes_page("11 0 R"))]);
        for (name, bytes) in [("real", real), ("unresolved", missing)] {
            assert_eq!(
                decrypt(&bytes),
                Err(DecryptError::DecryptionFailed),
                "{name}"
            );
        }
    }

    #[test]
    fn reports_an_aes_stream_whose_data_hides_a_terminator_after_the_iv() {
        // The data is ciphertext, so any bytes can sit there, a whole
        // `endstream` and `endobj` too. lopdf's decrypting load cuts the object
        // at the first `endobj`, recovers the stream from the terminator it
        // finds there, and so keeps the IV and nothing else: empty, unwarned.
        // The ciphertext copy reads all 32 bytes the `/Length` says, a whole
        // number of blocks, so the lengths can't tell the two apart. These 16
        // bytes after the IV are not an empty stream's padding block.
        let object = [
            b"6 0 obj\n<< /Length 32 /Filter /FlateDecode >>\nstream\n".as_slice(),
            IV,
            b"\nendstreamendobj",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        let doc = Document::load_mem(&bytes).unwrap();
        let page = doc.get_object((6, 0)).unwrap().as_stream().unwrap();
        assert_eq!(page.content, Vec::<u8>::new());
        assert_eq!(decrypt(&bytes).err(), Some(DecryptError::DecryptionFailed));
    }

    #[test]
    fn passes_an_aes_stream_a_producer_wrote_with_no_data_at_all() {
        // PDFBox writes a new empty stream as `/Length 0`, with no IV and no
        // padding, even in an AES-encrypted file. lopdf reads it in its first
        // pass and the result is empty, which is what the file holds.
        for ending in ["\n", "\r\n"] {
            let object = format!(
                "6 0 obj\n<< /Length 0 /Filter /FlateDecode >>\nstream{ending}endstream\nendobj\n"
            );
            let bytes = with_update(&[(6, 0, object.as_bytes())]);
            assert_eq!(page_one_content(&bytes).trim(), "");
            assert!(decrypt(&bytes).is_ok(), "{ending:?}");
        }
    }

    #[test]
    fn reports_an_aes_stream_that_is_not_whole_blocks() {
        // 20 bytes: not a ciphertext any encryptor writes.
        let object = [
            b"6 0 obj\n<< /Length 20 /Filter /FlateDecode >>\nstream\n".as_slice(),
            b"0123456789abcdef0123",
            b"\nendstream\nendobj\n",
        ]
        .concat();
        let bytes = with_update(&[(6, 0, &object)]);
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }

    #[test]
    fn reports_a_page_stream_lopdf_kept_only_the_dictionary_of() {
        // An `endobj` in a comment before `stream` ends the object there, so
        // lopdf keeps a dictionary for object 6, which `/Contents` still names.
        let (dictionary, data) = page_one_as_qpdf_wrote_it();
        let bytes = with_page_one_written_as(
            &[
                dictionary.as_bytes(),
                b"\n% endobj\nstream\n",
                &data,
                b"\nendstream\n",
            ]
            .concat(),
        );
        let doc = Document::load_mem(&bytes).unwrap();
        assert!(doc.get_object((6, 0)).unwrap().as_dict().is_ok());
        assert_eq!(decrypt(&bytes), Err(DecryptError::DecryptionFailed));
    }
}
