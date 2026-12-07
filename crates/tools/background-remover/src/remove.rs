//! One run: the cut-out of the image on show, which the worker makes once for
//! each file ([`crate::kept`]), and the colour drawn under it on a canvas of the
//! page's own, as `main`'s `removeBackground` and `applyBackground` do.

use std::rc::Rc;

use logic_background_remover::{Cutout, answer, fits, request};
use platform::image::{Canvas, Format, Pixels, Rect};
use platform::worker::{CallOptions, Payload, WorkerBridge, WorkerError};
use platform::workers::WorkerPackage;
use ui::shells::file_processor::{FileOutput, Source};
use ui::shells::generator::Making;

use crate::kept::{self, Pending};
use crate::{Controls, MODEL};

const PNG: &str = "image/png";
/// Reasons of a failed run. The status slot says `main`'s one sentence for each.
pub(crate) const UNDECODED: &str = "Image loading failed: Failed to load image";
pub(crate) const TOO_LARGE: &str = "Image is too large to process";
pub(crate) const BAD_ANSWER: &str = "The worker's answer is not a cut-out";

pub(crate) fn make(source: Rc<Source>, controls: Controls) -> Making<FileOutput> {
    Box::pin(async move {
        let cut = kept::of(&source, begin).await?;
        let bytes = match controls.background.colour(&controls.colour) {
            None => cut.to_vec(),
            Some(colour) => over(&cut, colour).await?,
        };
        Ok(FileOutput {
            mime_type: PNG.to_owned(),
            bytes,
        })
    })
}

/// Starts removing `source`'s background. It runs to its end whether or not a
/// run still waits for it: the worker cannot be stopped without losing its
/// model, and its answer says whether to drop it.
fn begin(source: &Source, pending: Pending) {
    match prepare(source) {
        Err(reason) => pending.finish(Err(reason)),
        Ok(request) => {
            let bridge = WorkerBridge::shared(WorkerPackage::BgRemoval);
            let call = bridge.call(Payload::bytes(request), CallOptions::new());
            // In the root's scope: closing the Tool must not lose the answer.
            dioxus::core::spawn_forever(async move {
                pending.finish(finish(call.await, &bridge).await);
            });
        }
    }
}

/// The worker's request for `source`, unless it is one not to send.
pub(crate) fn prepare(source: &Source) -> Result<Vec<u8>, String> {
    if !fits(source.width(), source.height()) {
        return Err(TOO_LARGE.to_owned());
    }
    if source.image().is_none() {
        return Err(UNDECODED.to_owned());
    }
    request(&MODEL.to_string(), source.mime_type(), source.bytes()).map_err(str::to_owned)
}

/// The cut-out in the worker's reply, or why there is none.
pub(crate) fn cutout(reply: Result<Payload, WorkerError>) -> Result<Cutout, String> {
    match reply {
        Ok(Payload::Bytes(bytes)) => answer(bytes).ok_or_else(|| BAD_ANSWER.to_owned()),
        Ok(Payload::Text(_)) => Err(BAD_ANSWER.to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// The reply as a PNG, after dropping a worker that asked for it.
async fn finish(reply: Result<Payload, WorkerError>, bridge: &WorkerBridge) -> kept::Cut {
    let cut = cutout(reply)?;
    // Its memory never shrinks. With another call in flight it stays, and that
    // call's answer asks again.
    if cut.recycle && !bridge.has_pending() {
        bridge.cancel();
    }
    let pixels = Pixels::new(cut.width, cut.height, cut.rgba).ok_or(BAD_ANSWER)?;
    let canvas = Canvas::new(pixels.width(), pixels.height()).map_err(|error| error.to_string())?;
    canvas
        .write_pixels(&pixels, 0, 0)
        .map_err(|error| error.to_string())?;
    drop(pixels);
    png(&canvas).await.map(Rc::from)
}

/// The cut-out over `colour`.
async fn over(cut: &[u8], colour: &str) -> Result<Vec<u8>, String> {
    let image = platform::image::decode(cut, PNG)
        .await
        .map_err(|error| error.to_string())?;
    let canvas = Canvas::new(image.width(), image.height()).map_err(|error| error.to_string())?;
    let all = Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(image.width()),
        height: f64::from(image.height()),
    };
    canvas
        .set_fill_color(colour)
        .and_then(|()| canvas.fill_rect(all))
        .and_then(|()| canvas.draw_image(&image, all))
        .map_err(|error| error.to_string())?;
    png(&canvas).await
}

async fn png(canvas: &Canvas) -> Result<Vec<u8>, String> {
    let file = canvas
        .encode(Format::Png, None)
        .await
        .map_err(|error| error.to_string())?;
    Ok(file.bytes)
}
