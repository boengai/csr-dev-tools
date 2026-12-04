//! What `main`'s `RsaKeyGenerator.tsx` and its journeys do: the two files a key
//! pair makes, the messages, and the one option that is saved.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use dioxus::core::{AttributeValue, Mutation};

use super::*;

/// What the future is ready with, or panics if it waits.
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut context = Context::from_waker(Waker::noop());
    let Poll::Ready(value) = pin!(future).poll(&mut context) else {
        unreachable!("the stand-in settles at once")
    };
    value
}

/// A pair of DER the browser did not make, which differs with `seed`.
fn pair(seed: u8) -> RsaKeyPair {
    RsaKeyPair {
        public_spki: vec![seed; 294],
        private_pkcs8: vec![seed.wrapping_add(1); 1218],
    }
}

fn made(size: f64) -> Result<Vec<GeneratorFile>, String> {
    ready(keys(size, |_| std::future::ready(Ok(pair(7)))))
}

/// The journey: a pair is made on open, with its two blocks, in the PEM shape
/// `main`'s `generateRsaKeyPair` spec asks for.
#[test]
fn a_pair_is_a_public_key_and_a_private_key_in_pem() {
    let files = made(2048.0).unwrap();
    assert_eq!(files.len(), 2);
    let (public, private) = (&files[0], &files[1]);
    assert_eq!(
        (&*public.filename, &*public.label),
        ("public.pem", "Public key (SPKI)")
    );
    assert_eq!(
        (&*private.filename, &*private.label),
        ("private.pem", "Private key (PKCS#8)")
    );
    assert!(public.value.starts_with("-----BEGIN PUBLIC KEY-----\n"));
    assert!(public.value.ends_with("\n-----END PUBLIC KEY-----"));
    assert!(private.value.starts_with("-----BEGIN PRIVATE KEY-----\n"));
    assert!(private.value.ends_with("\n-----END PRIVATE KEY-----"));
    assert_ne!(public.value, private.value);
    // Each block holds its own key's DER, not the other's.
    assert_eq!(public.value, pem(&pair(7).public_spki, PUBLIC_LABEL));
    assert_eq!(private.value, pem(&pair(7).private_pkcs8, PRIVATE_LABEL));
    assert!(
        files
            .iter()
            .all(|file| file.mime_type == "application/x-pem-file")
    );
}

/// `produces different key pairs on consecutive calls`, for what the Tool does
/// with them: each call takes what the browser gives.
#[test]
fn each_call_takes_the_pair_the_browser_gives() {
    let first = ready(keys(2048.0, |_| std::future::ready(Ok(pair(1))))).unwrap();
    let second = ready(keys(2048.0, |_| std::future::ready(Ok(pair(2))))).unwrap();
    assert_ne!(first[0].value, second[0].value);
    assert_ne!(first[1].value, second[1].value);
}

/// The size asked of the browser is the one chosen.
#[test]
fn the_browser_is_asked_for_the_size_chosen() {
    for bits in [2048, 4096] {
        let asked = std::cell::Cell::new(0);
        let made = ready(keys(f64::from(bits), |asking| {
            asked.set(asking);
            std::future::ready(Ok(pair(3)))
        }));
        assert!(made.is_ok());
        assert_eq!(asked.get(), bits);
    }
}

/// The layout fixture: a saved `{ keySize: 1024 }` is the reason in the status
/// slot, and the browser is not asked.
#[test]
fn a_size_that_is_not_offered_is_refused_before_the_browser_is_asked() {
    let asked = std::cell::Cell::new(false);
    let refused = ready(keys(1024.0, |_| {
        asked.set(true);
        std::future::ready(Ok(pair(4)))
    }));
    assert_eq!(
        refused.err(),
        Some("Key size must be 2048 or 4096 bits".to_owned())
    );
    assert!(
        !asked.get(),
        "a size that is not offered reached the browser"
    );
}

/// A page with no `crypto.subtle`, and the host.
#[test]
fn a_page_with_no_web_crypto_says_it_needs_a_secure_context() {
    let refused = ready(keys(2048.0, |_| {
        std::future::ready(Err(platform::Error::Unsupported))
    }));
    assert_eq!(
        refused.err(),
        Some("RSA key generation requires a secure context (HTTPS)".to_owned())
    );
    let host = ready(generate(Options::default()));
    assert_eq!(
        host.err(),
        Some("RSA key generation requires a secure context (HTTPS)".to_owned())
    );
}

/// A key the browser refuses to make is `main`'s one message, whatever the
/// browser said.
#[test]
fn a_key_the_browser_could_not_make_is_one_message() {
    let refused = ready(keys(4096.0, |_| {
        std::future::ready(Err(platform::Error::Browser {
            call: "SubtleCrypto.generateKey",
            message: "OperationError: secret detail".to_owned(),
        }))
    }));
    assert_eq!(
        refused.err(),
        Some("Key generation failed. Please try again.".to_owned())
    );
}

/// `initial: { keySize: 2048 }`, saved as `main` saves it: the size and nothing
/// of a key.
#[test]
fn the_size_is_the_only_option_saved() {
    assert_eq!(Options::default().key_size, 2048.0);
    let saved = serde_json::to_value(Options::default()).unwrap();
    assert_eq!(saved, serde_json::json!({ "keySize": 2048.0 }));
    assert_eq!(saved.as_object().map(serde_json::Map::len), Some(1));
}

/// The persistence journey's golden: `{"keySize":4096}` as `main` wrote it.
#[test]
fn a_size_saved_by_main_is_read_and_text_is_not_a_size() {
    let read: Options = serde_json::from_str(r#"{"keySize":4096}"#).unwrap();
    assert_eq!(read.key_size, 4096.0);
    let odd: Options = serde_json::from_str(r#"{"keySize":1024}"#).unwrap();
    assert_eq!(
        odd.key_size, 1024.0,
        "a size not offered is kept and refused"
    );
    assert!(serde_json::from_str::<Options>(r#"{"keySize":"big"}"#).is_err());
}

/// A pair is never in what the Tool logs: its files and the browser's pair name
/// themselves and show no key.
#[test]
fn a_pair_shows_nothing_of_a_key_when_logged() {
    let shown = format!("{:?} {:?}", made(2048.0).unwrap(), pair(9));
    assert!(!shown.contains("BEGIN"), "{shown}");
    assert!(shown.contains("public.pem") && shown.contains("RsaKeyPair"));
}

fn drawn(options: Options) -> Vec<Mutation> {
    let mut dom = VirtualDom::new_with_props(
        |options: Options| {
            draw(
                &options,
                use_callback(|_: ui::shells::generator::Edit<Options>| {}),
            )
        },
        options,
    );
    dom.rebuild_to_vec().edits
}

/// The `aria-pressed` of each size button, in the order they are drawn.
fn pressed(edits: &[Mutation]) -> Vec<String> {
    let mut found = Vec::new();
    for edit in edits {
        if let Mutation::SetAttribute {
            name: "aria-pressed",
            value: AttributeValue::Text(text),
            ..
        } = edit
        {
            found.push(text.clone());
        }
    }
    found
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// The journey: 2048 is pressed by default, as a button named for its size. The
/// note, the group's name and the costs are static, so a native test cannot read
/// them: the journey does.
#[test]
fn the_options_show_the_note_and_two_sizes_with_2048_pressed() {
    let edits = drawn(Options::default());
    assert_eq!(texts(&edits), ["2048 bits", "4096 bits"]);
    assert_eq!(pressed(&edits), ["true", "false"]);
}

#[test]
fn the_size_chosen_is_the_one_pressed() {
    let edits = drawn(Options { key_size: 4096.0 });
    assert_eq!(pressed(&edits), ["false", "true"]);
    let odd = drawn(Options { key_size: 1024.0 });
    assert_eq!(pressed(&odd), ["false", "false"]);
}
