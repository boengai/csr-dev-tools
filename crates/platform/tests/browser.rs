//! `platform`'s wasm32 paths, run in a headless browser by
//! `wasm-bindgen-test-runner` (docs/quality/gates.md → "Browser tests"). The
//! host has no browser, and its tests only see `Unsupported`.

#![cfg(target_arch = "wasm32")]

use platform::head::{self, Meta};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn the_title_is_written_to_the_document() {
    assert_eq!(head::set_title("browser test"), Ok(()));
    assert_eq!(
        web_sys::window()
            .and_then(|window| window.document())
            .map(|document| document.title()),
        Some("browser test".to_owned())
    );
}

#[wasm_bindgen_test]
fn a_meta_tag_is_added_once_and_then_edited_in_place() {
    let description = Meta::Name("description");
    assert_eq!(head::meta_content(description), Ok(None));

    assert_eq!(head::set_meta_content(description, "first"), Ok(()));
    assert_eq!(head::set_meta_content(description, "second"), Ok(()));

    assert_eq!(
        head::meta_content(description),
        Ok(Some("second".to_owned()))
    );
    let tags = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector_all("meta[name=description]").ok())
        .map(|tags| tags.length());
    assert_eq!(tags, Some(1));
}

#[wasm_bindgen_test]
async fn png_is_always_writable_and_the_others_come_back_as_themselves() {
    use platform::image::{Format, writable_formats};

    let found = writable_formats().await;
    assert!(found.contains(&Format::Png));
    assert!(found.contains(&Format::Jpeg));
    // In `Format::ALL` order, each at most once.
    let order: Vec<usize> = found
        .iter()
        .filter_map(|format| Format::ALL.iter().position(|each| each == format))
        .collect();
    assert_eq!(order.len(), found.len());
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
}

/// A canvas of `side` pixels each way filled with `color`.
fn filled(side: u32, color: &str) -> Result<platform::image::Canvas, platform::Error> {
    use platform::image::{Canvas, Rect};

    let canvas = Canvas::new(side, side)?;
    canvas.set_fill_color(color)?;
    canvas.fill_rect(Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(side),
        height: f64::from(side),
    })?;
    Ok(canvas)
}

/// The 4 by 4 PNG made in the page, red on the left half and blue on the right,
/// read back in the two halves.
async fn halves_of_an_image() -> Result<(Vec<u8>, Vec<u8>), platform::Error> {
    use platform::image::{Canvas, Format, Rect, decode};

    let canvas = filled(4, "#ff0000")?;
    canvas.set_fill_color("#0000ff")?;
    canvas.fill_rect(Rect {
        x: 2.0,
        y: 0.0,
        width: 2.0,
        height: 4.0,
    })?;
    let file = canvas.encode(Format::Png, None).await?;
    let image = decode(&file.bytes, "image/png").await?;

    let scratch = Canvas::new_readable(2, 4)?;
    let left = scratch.read_image_tile(&image, 0, 0, 2, 4)?;
    let right = scratch.read_image_tile(&image, 2, 0, 2, 4)?;
    Ok((left.into_rgba(), right.into_rgba()))
}

#[wasm_bindgen_test]
async fn a_tile_of_an_image_is_read_at_its_own_size() {
    let red = [255, 0, 0, 255].repeat(8);
    let blue = [0, 0, 255, 255].repeat(8);
    assert_eq!(halves_of_an_image().await, Ok((red, blue)));
}

/// A JPEG made in the page: whether the browser decodes it, and whether it
/// decodes bytes that are no image.
async fn jpeg_and_junk() -> Result<(Result<(), platform::Error>, bool), platform::Error> {
    use platform::image::{Format, decodes};

    let file = filled(8, "#336699")?
        .encode(Format::Jpeg, Some(0.9))
        .await?;
    let junk = decodes(b"not an image at all", "image/jpeg").await;
    Ok((
        decodes(&file.bytes, "image/jpeg").await,
        matches!(junk, Err(platform::Error::Browser { .. })),
    ))
}

#[wasm_bindgen_test]
async fn a_jpeg_made_in_the_page_decodes_and_bytes_that_are_no_image_do_not() {
    assert_eq!(jpeg_and_junk().await, Ok((Ok(()), true)));
}

/// What a half-transparent red pixel drawn at the top left of a blue canvas
/// leaves in the canvas's four pixels.
fn red_over_blue() -> Result<Vec<u8>, platform::Error> {
    use platform::image::Pixels;

    let canvas = filled(2, "#0000ff")?;
    let red = Pixels::new(1, 1, vec![255, 0, 0, 128]).ok_or(platform::Error::Unsupported)?;
    canvas.draw_pixels(&red, 0.0, 0.0)?;
    Ok(canvas.read_pixels(0, 0, 2, 2)?.into_rgba())
}

#[wasm_bindgen_test]
fn pixels_are_drawn_over_what_the_canvas_holds() {
    let rgba = red_over_blue().unwrap_or_default();
    assert_eq!(rgba.len(), 16);
    assert_eq!(
        rgba[4..8],
        [0, 0, 255, 255],
        "the pixel beside is untouched"
    );
    assert!(
        rgba[0] > 100 && rgba[2] > 100 && rgba[3] == 255,
        "red over blue: {:?}",
        &rgba[..4]
    );
}

#[wasm_bindgen_test]
fn a_tool_page_is_opened_in_a_new_tab_and_a_blocked_one_is_told() {
    use platform::tab::{NewTab, ToolRoute, open};
    use wasm_bindgen::JsValue;

    let window = JsValue::from(web_sys::window());
    let route = ToolRoute::new("mermaid-renderer");
    // Chromium keeps `open` on `window` itself, so it is put back, not deleted.
    let native = js_sys::Reflect::get(&window, &"open".into()).unwrap_or(JsValue::UNDEFINED);
    assert!(native.is_function());
    let ask = |body: &str| {
        // A stand-in for `window.open`, which keeps what it was called with.
        let stand_in = js_sys::Function::new_with_args("...asked", body);
        assert_eq!(
            js_sys::Reflect::set(&window, &"open".into(), &stand_in),
            Ok(true)
        );
        let outcome = route.as_ref().map(open);
        assert_eq!(
            js_sys::Reflect::set(&window, &"open".into(), &native),
            Ok(true)
        );
        outcome
    };

    assert_eq!(
        ask("window.askedFor = JSON.stringify(asked); return window;"),
        Some(Ok(NewTab::Opened))
    );
    assert_eq!(
        js_sys::Reflect::get(&window, &"askedFor".into())
            .ok()
            .and_then(|asked| asked.as_string()),
        Some(r#"["/tools/mermaid-renderer","_blank"]"#.to_owned())
    );
    assert_eq!(ask("return null;"), Some(Ok(NewTab::Blocked)));
    assert!(matches!(
        ask("throw new Error('refused');"),
        Some(Err(platform::Error::Browser {
            call: "Window.open",
            ..
        }))
    ));
    assert_eq!(js_sys::Reflect::get(&window, &"open".into()), Ok(native));
}

#[wasm_bindgen_test]
fn the_confirm_prompt_gives_the_message_and_returns_the_answer() {
    use wasm_bindgen::JsValue;

    let window = JsValue::from(web_sys::window());
    let native = js_sys::Reflect::get(&window, &"confirm".into()).unwrap_or(JsValue::UNDEFINED);
    assert!(native.is_function());
    let ask = |body: &str| {
        // A stand-in for `window.confirm`: a real prompt would stop the run.
        let stand_in = js_sys::Function::new_with_args("message", body);
        assert_eq!(
            js_sys::Reflect::set(&window, &"confirm".into(), &stand_in),
            Ok(true)
        );
        let answer = platform::prompt::confirm("Delete this?");
        assert_eq!(
            js_sys::Reflect::set(&window, &"confirm".into(), &native),
            Ok(true)
        );
        answer
    };

    assert_eq!(ask("return message === 'Delete this?';"), Ok(true));
    assert_eq!(ask("return false;"), Ok(false));
    assert!(matches!(
        ask("throw new Error('refused');"),
        Err(platform::Error::Browser {
            call: "Window.confirm",
            ..
        })
    ));
}
