//! The `image` output: what the shell keeps of an image, what a data URL gives
//! Download, what is drawn, and the whole shell around a Tool that makes one.

use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;

use super::data_url::decode;
use super::download::download;
use super::*;
use crate::shells::transformer::{
    Compute, Draw, Image, ImageWithText, Kind, TextForm, TransformerImageShellProps,
};
use crate::test_support::templates::Templates;

const PNG: &str = "data:image/png;base64,AAAA";

/// A Tool's text form, as it names one.
struct Svg;

impl TextForm for Svg {
    const LABEL: &'static str = "SVG";
}

fn image(copy: Option<&str>) -> TransformerImage {
    let image = TransformerImage::new("QR Code", "qr-code.png", PNG);
    match copy {
        Some(copy) => image.with_copy(copy),
        None => image,
    }
}

fn with_src(src: &str) -> TransformerImage {
    TransformerImage::new("QR Code", "qr-code.png", src)
}

mod rows {
    use super::*;

    /// The shell keeps every output as rows: one for each part, and none for
    /// the empty state.
    #[test]
    fn an_image_is_kept_as_a_row_for_each_part_and_read_back() {
        let rows = image(Some("<svg/>")).into_rows();
        let view = ImageView::of(&rows).expect("an image");
        assert_eq!(
            (view.alt, view.filename, view.src, view.copy),
            ("QR Code", "qr-code.png", PNG, Some("<svg/>"))
        );
        assert_eq!(rows.len(), 4);
    }

    #[test]
    fn an_image_with_no_text_form_has_no_copy_row() {
        let rows = image(None).into_rows();
        assert_eq!(rows.len(), 3);
        assert_eq!(ImageView::of(&rows).expect("an image").copy, None);
    }

    /// A blank source and an error leave no rows, and no rows are no image.
    /// A text form given twice is the last one, so Copy has one thing to take.
    #[test]
    fn a_text_form_given_twice_is_the_last_one() {
        let rows = image(Some("<a/>")).with_copy("<b/>").into_rows();
        assert_eq!(rows.len(), 4);
        assert_eq!(ImageView::of(&rows).expect("an image").copy, Some("<b/>"));
    }

    #[test]
    fn no_rows_are_no_image() {
        assert!(ImageView::of(&[]).is_none());
        let rows = image(None).into_rows();
        assert!(ImageView::of(&rows[..2]).is_none());
    }

    fn make(source: &str) -> Result<TransformerImage, String> {
        if source.contains('!') {
            return Err("cannot render".to_owned());
        }
        Ok(TransformerImage::new(source, "qr-code.png", PNG))
    }

    #[test]
    fn compute_runs_to_the_rows_of_the_image_and_a_blank_source_to_none() {
        let compute = Image::compute(make);
        assert!(matches!(compute, Compute::Image(_)));
        let rows = compute.run("hello", "", "").expect("rows");
        assert_eq!(ImageView::of(&rows).expect("an image").alt, "hello");
        assert!(compute.run("  \n", "", "").expect("rows").is_empty());
    }

    #[test]
    fn an_error_of_compute_is_the_error_and_leaves_no_rows() {
        assert_eq!(
            Image::compute(make).run("a!", "", "").unwrap_err(),
            "cannot render"
        );
    }

    #[test]
    fn both_image_kinds_run_the_same_compute() {
        assert!(Image::compute(make) == ImageWithText::<Svg>::compute(make));
        assert!(Image::compute(make) != Compute::Text(|_| Ok(String::new())));
    }
}

mod saving {
    use super::*;

    #[test]
    fn base64_gives_its_type_and_bytes() {
        assert_eq!(
            decode("data:image/png;base64,SGVsbG8="),
            Some(("image/png".to_owned(), b"Hello".to_vec()))
        );
    }

    /// `atob` skips white space and takes data with no padding.
    #[test]
    fn base64_skips_white_space_and_needs_no_padding() {
        let (_, bytes) = decode("data:image/png;base64,SGVs\n bG8").expect("base64");
        assert_eq!(bytes, b"Hello");
        let (_, bytes) = decode("data:image/png;base64,SGVsbA").expect("base64");
        assert_eq!(bytes, b"Hell");
    }

    #[test]
    fn base64_that_is_not_base64_is_nothing() {
        for url in [
            "data:image/png;base64,SGV*",
            "data:image/png;base64,SGVsbG8=x",
            // One sextet is not a byte.
            "data:image/png;base64,S",
            "data:image/png;base64,SGVsbG8Xa",
        ] {
            assert_eq!(decode(url), None, "{url}");
        }
    }

    /// A parameter and the case of `base64` are the URL's own business.
    #[test]
    fn a_parameter_and_the_case_of_base64_do_not_matter() {
        let (mime_type, bytes) =
            decode("data:image/svg+xml;charset=utf-8;BASE64,PHN2Zz4=").expect("base64");
        assert_eq!(
            (mime_type.as_str(), bytes.as_slice()),
            ("image/svg+xml", &b"<svg>"[..])
        );
    }

    #[test]
    fn percent_encoded_data_is_its_bytes() {
        let (mime_type, bytes) = decode("data:image/svg+xml,%3Csvg%3E ok").expect("data");
        assert_eq!(mime_type, "image/svg+xml");
        assert_eq!(bytes, b"<svg> ok");
    }

    #[test]
    fn a_percent_sign_without_two_hex_digits_is_nothing() {
        for url in ["data:a/b,%", "data:a/b,%4", "data:a/b,%zz", "data:a/b,%é"] {
            assert_eq!(decode(url), None, "{url}");
        }
    }

    #[test]
    fn what_is_not_a_data_url_is_nothing() {
        for url in [
            "",
            "image.png",
            "https://example.com/a.png",
            "data:image/png",
        ] {
            assert_eq!(decode(url), None, "{url}");
        }
    }

    #[test]
    fn a_url_with_no_type_is_bytes_of_no_type() {
        assert_eq!(
            decode("data:;base64,AAAA"),
            Some(("application/octet-stream".to_owned(), vec![0, 0, 0]))
        );
    }

    /// Download hands the browser the bytes, their type and the name.
    #[test]
    fn download_hands_over_the_bytes_the_type_and_the_name() {
        let rows = with_src("data:image/png;base64,SGVsbG8=").into_rows();
        let mut saved = Vec::new();
        let took = download(
            &ImageView::of(&rows).expect("an image"),
            |bytes, mime, name| {
                saved.push((bytes.to_vec(), mime.to_owned(), name.to_owned()));
                true
            },
        );
        assert!(took);
        assert_eq!(
            saved,
            [(
                b"Hello".to_vec(),
                "image/png".to_owned(),
                "qr-code.png".to_owned()
            )]
        );
    }

    /// An image with no bytes to give is not saved, and one the browser
    /// refuses is a failure too.
    #[test]
    fn a_url_with_no_bytes_is_not_saved_and_a_refusal_is_a_failure() {
        let rows = with_src("https://example.com/a.png").into_rows();
        let view = ImageView::of(&rows).expect("an image");
        assert!(!download(&view, |_, _, _| panic!("nothing to save")));
        let rows = image(None).into_rows();
        let view = ImageView::of(&rows).expect("an image");
        assert!(!download(&view, |_, _, _| false));
    }
}

/// What drawing an image output writes: the edits, which hold what varies, and
/// the templates, which hold what does not.
struct Drawn(Vec<Mutation>, Templates);

impl Drawn {
    fn of(draw: Draw, rows: Rc<[Field]>) -> Self {
        let app = move |rows: Rc<[Field]>| draw("QR Code", "Type text to make a QR code", &rows);
        let edits = VirtualDom::new_with_props(app, rows.clone())
            .rebuild_to_vec()
            .edits;
        let mut templates = Templates::default();
        VirtualDom::new_with_props(app, rows).rebuild(&mut templates);
        Self(edits, templates)
    }

    /// Whether a template sets `name` to `value` for good.
    fn fixed(&self, name: &str, value: &str) -> bool {
        self.1.attributes.contains(&(name, value))
    }

    fn attribute(&self, name: &str) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|edit| match edit {
                Mutation::SetAttribute {
                    name: set,
                    value: AttributeValue::Text(text),
                    ..
                } if *set == name => Some(text.clone()),
                Mutation::SetAttribute {
                    name: set,
                    value: AttributeValue::Bool(on),
                    ..
                } if *set == name => Some(on.to_string()),
                _ => None,
            })
            .collect()
    }

    fn texts(&self) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|edit| match edit {
                Mutation::CreateTextNode { value, .. } => Some(value.clone()),
                _ => None,
            })
            .collect()
    }
}

mod drawing {
    use super::*;

    fn plain(rows: Rc<[Field]>) -> Drawn {
        Drawn::of(Image::DRAW, rows)
    }

    fn with_text(rows: Rc<[Field]>) -> Drawn {
        Drawn::of(ImageWithText::<Svg>::DRAW, rows)
    }

    fn none() -> Rc<[Field]> {
        Rc::from([])
    }

    /// The preview is the image's URL, named by its alt, in a region the
    /// contract suite finds: marked as an image, and as holding a value.
    #[test]
    fn the_preview_is_the_image_named_by_its_alt() {
        let drawn = plain(image(None).into_rows());
        assert_eq!(drawn.attribute("src"), [PNG]);
        assert_eq!(drawn.attribute("alt"), ["QR Code"]);
        assert!(drawn.fixed("data-output-kind", "image"));
        assert!(drawn.fixed("data-slot", "tool-output"));
        assert_eq!(drawn.attribute("data-has-value"), [String::new()]);
        assert!(
            !drawn
                .texts()
                .contains(&"Type text to make a QR code".to_owned())
        );
    }

    /// With no image: the placeholder, no preview, and a Download that cannot
    /// be pressed.
    #[test]
    fn with_no_image_there_is_the_placeholder_and_a_disabled_download() {
        let drawn = plain(none());
        assert_eq!(drawn.attribute("src"), Vec::<String>::new());
        assert_eq!(drawn.attribute("data-has-value"), Vec::<String>::new());
        assert!(drawn.fixed("data-slot", "output-placeholder"));
        assert!(
            drawn
                .texts()
                .contains(&"Type text to make a QR code".to_owned())
        );
        assert_eq!(
            drawn.attribute("aria-label"),
            ["QR Code", "Download QR Code"]
        );
        assert_eq!(drawn.attribute("disabled"), ["true"]);
    }

    /// An image with no text form has a Download as wide as the output, with
    /// its words, named for the output, and nothing to copy.
    #[test]
    fn download_is_a_button_with_its_words_and_there_is_no_copy() {
        let drawn = plain(image(None).into_rows());
        assert_eq!(
            drawn.attribute("aria-label"),
            ["QR Code", "Download QR Code"]
        );
        assert_eq!(drawn.attribute("disabled"), ["false"]);
        assert!(drawn.1.texts.contains(&"Download"));
    }

    /// A Tool with a text form has Copy and an icon Download in the label,
    /// and no Download under the preview.
    #[test]
    fn a_text_form_puts_copy_and_an_icon_download_in_the_label() {
        let drawn = with_text(image(Some("<svg/>")).into_rows());
        assert_eq!(
            drawn.attribute("aria-label"),
            ["QR Code", "Copy SVG to clipboard", "Download QR Code"]
        );
        assert_eq!(drawn.attribute("disabled"), ["false", "false"]);
        assert!(!drawn.1.texts.contains(&"Download"));
    }

    /// The same two buttons are there while there is no image, both disabled.
    #[test]
    fn the_empty_state_of_a_text_form_has_both_buttons_disabled() {
        let drawn = with_text(none());
        assert_eq!(
            drawn.attribute("aria-label"),
            ["QR Code", "Copy SVG to clipboard", "Download QR Code"]
        );
        assert_eq!(drawn.attribute("disabled"), ["true", "true"]);
        assert_eq!(drawn.attribute("src"), Vec::<String>::new());
    }

    /// An image with a text form but no text to copy has Copy disabled.
    #[test]
    fn copy_is_disabled_for_an_image_with_no_text() {
        let drawn = with_text(image(None).into_rows());
        assert_eq!(drawn.attribute("disabled"), ["true", "false"]);
    }

    /// What a Tool puts in the preview's attributes is text, never markup.
    #[test]
    fn a_hostile_alt_and_src_are_attribute_text() {
        let hostile = "\"><script>alert(1)</script>";
        let drawn = plain(TransformerImage::new(hostile, "qr-code.png", hostile).into_rows());
        assert_eq!(drawn.attribute("alt"), [hostile]);
        assert_eq!(drawn.attribute("src"), [hostile]);
        assert!(!drawn.texts().iter().any(|text| text.contains("<script>")));
    }
}

mod through_the_shell {
    use super::*;
    use crate::frame::presentation::ToolPresentation;
    use crate::shells::transformer::source::{Source, text_source};
    use crate::shells::transformer::tool::Tool;
    use crate::shells::transformer::{SourceButton, TransformerShell};
    use crate::test_support::click::{click, click_listeners, with_clicks};

    #[expect(
        clippy::unnecessary_wraps,
        reason = "a SourceButton's source is a function of this type"
    )]
    fn given() -> Option<String> {
        Some("hello".to_owned())
    }

    fn app() -> Element {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        let tool = Tool::from(TransformerImageShellProps {
            title: "T".to_owned(),
            description: None,
            trigger_label: "Go",
            source_label: "S".to_owned(),
            source_placeholder: String::new(),
            result_label: "QR Code".to_owned(),
            result_placeholder: "Type something".to_owned(),
            compute: |source| Ok(TransformerImage::new(source, "qr-code.png", PNG)),
        })
        .with_source_button(SourceButton {
            label: "Give",
            source: given,
        });
        rsx! {
            TransformerShell { tool, source: text_source as Source, storage: None }
        }
    }

    /// The Tool's source runs through the shell to the preview: before it
    /// there is the placeholder, after it the image.
    #[test]
    fn a_source_runs_to_the_preview() {
        let mut dom = VirtualDom::new(app);
        let first = Drawn(dom.rebuild_to_vec().edits, Templates::default());
        assert!(first.texts().contains(&"Type something".to_owned()));
        assert_eq!(first.attribute("src"), Vec::<String>::new());
        let mut after = Vec::new();
        with_clicks(|| {
            for id in click_listeners(&mut dom) {
                after = click(&mut dom, id);
                // The button the Tool gave is the one that sets the source;
                // the others only clear or run what is there.
                if after
                    .iter()
                    .any(|edit| matches!(edit, Mutation::SetAttribute { name: "src", .. }))
                {
                    break;
                }
            }
        });
        let drawn = Drawn(after, Templates::default());
        assert_eq!(drawn.attribute("src"), [PNG]);
        assert!(drawn.attribute("alt").contains(&"hello".to_owned()));
    }
}
