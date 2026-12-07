//! The output region: the diagram on the dark ground of the `markup` kind, with
//! a Copy and a button for each file in its label.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use bridges::dompurify::sanitize_markup;
use bridges::{BridgeError, SanitizedMarkup};
use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::controls::repair_button;
use super::{Diagram, DiagramFile, Diagrammed};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field_list::Field;
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;
use crate::shells::transformer::late::{Action, use_late_extras_report, use_late_report};
use crate::shells::transformer::markup::pane::region_with;
use crate::shells::transformer::markup::shadow::Shown;
use crate::shells::transformer::output::placeholder_box;
use crate::shells::transformer::query::Run;

type Drawing = Pin<Box<dyn Future<Output = Result<Diagram, BridgeError>>>>;

/// What the output takes of a [`Diagrammed`] Tool. Two Tools never share a
/// `draw`.
#[derive(Clone, Copy)]
pub(super) struct Form {
    draw: fn(String) -> Drawing,
    repair: Action,
    files: &'static [DiagramFile],
}

impl PartialEq for Form {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.draw, other.draw)
    }
}

impl Form {
    pub(super) fn of<D: Diagrammed>() -> Self {
        Self {
            draw: |source| Box::pin(D::draw(source)),
            repair: Action(repair_button::<D>),
            files: D::FILES,
        }
    }
}

/// A diagram, and what the pane shows and copies of it.
type Shows = (Diagram, SanitizedMarkup);

/// The shell's [`Draw`](crate::shells::transformer::Draw) for a [`Diagrammed`]
/// Tool. `rows` holds the source, and none while it is blank, when the Tool is
/// not asked and the last diagram is dropped.
pub(super) fn diagram_output<D: Diagrammed>(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    if rows.is_empty() {
        return region(label, placeholder, D::FILES, None);
    }
    rsx! {
        Drawn {
            label: label.to_owned(),
            placeholder: placeholder.to_owned(),
            form: Form::of::<D>(),
            run: Run(Rc::clone(rows)),
        }
    }
}

/// Asks the Tool, runs the markup pass over what it drew, and draws that. A run
/// still waiting when the next one comes is dropped, so a diagram never lands
/// on a newer source.
#[component]
pub(super) fn Drawn(label: String, placeholder: String, form: Form, run: Run) -> Element {
    let answer = use_resource(use_reactive!(|run| async move {
        let source = run.0.first().map(|row| row.value.clone());
        let diagram = (form.draw)(source.unwrap_or_default()).await?;
        let url = platform::bridges::DOMPURIFY.to_string();
        let shown = sanitize_markup(&url, diagram.svg.as_str())
            .await
            .map_err(unrepairable)?;
        Ok::<Shows, BridgeError>((diagram, shown))
    }));
    let answer = answer.value();
    let answer = answer.read();
    let (shows, error, repair) = match answer.as_ref() {
        Some(Ok(shows)) => (Some(shows), None, None),
        Some(Err(BridgeError::Engine(message))) => (None, Some(message), Some(form.repair)),
        Some(Err(BridgeError::Load(message))) => (None, Some(message), None),
        None => (None, None, None),
    };
    use_late_report(error.map(String::as_str));
    let notices = shows.map_or_else(Vec::new, |(diagram, _)| diagram.notices.clone());
    use_late_extras_report(notices, repair);
    region(&label, &placeholder, form.files, shows)
}

/// A failure of the pane's own pass. The Tool had drawn the source, so no
/// change to the source is offered for it.
pub(super) fn unrepairable(error: BridgeError) -> BridgeError {
    match error {
        BridgeError::Engine(message) | BridgeError::Load(message) => BridgeError::Load(message),
    }
}

/// The region. Without a diagram there is the placeholder, and the buttons are
/// disabled.
fn region(
    label: &str,
    placeholder: &str,
    files: &'static [DiagramFile],
    shows: Option<&Shows>,
) -> Element {
    let svg = shows.map(|(diagram, _)| &diagram.svg);
    let (copy, body) = match shows {
        Some((_, shown)) => (
            shown.as_str().to_owned(),
            rsx! {
                Shown { markup: shown.clone(), light: false }
            },
        ),
        None => (String::new(), placeholder_box(placeholder)),
    };
    region_with(
        label,
        copy,
        shows.is_some(),
        body,
        rsx! {
            for file in files {
                FileButton {
                    key: "{file.filename}",
                    file: File(file),
                    svg: svg.cloned(),
                }
            }
        },
    )
}

#[derive(Clone, Copy)]
struct File(&'static DiagramFile);

impl PartialEq for File {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

/// `main`'s `DownloadIconButton`: disabled with no diagram, and while the file
/// is being made.
#[component]
fn FileButton(file: File, svg: Option<SanitizedMarkup>) -> Element {
    let mut busy = use_signal(|| false);
    rsx! {
        Button {
            size: ButtonSize::Small,
            variant: ButtonVariant::Text,
            disabled: svg.is_none() || busy(),
            icon: rsx! {
                DownloadIcon { size: 14 }
            },
            aria_label: format!("Download {}", file.0.label),
            on_click: move |()| {
                let Some(svg) = svg.clone() else { return };
                busy.set(true);
                start(file.0, svg, busy);
            },
        }
    }
}

/// Saves the file, and frees the button. The task is the app's and not the
/// button's: the button goes when the source is cleared or reset, and a
/// pressed download still arrives, as `main`'s does.
pub(super) fn start(file: &'static DiagramFile, svg: SanitizedMarkup, mut busy: Signal<bool>) {
    spawn_forever(async move {
        save(file, svg).await;
        if let Ok(mut busy) = busy.try_write() {
            *busy = false;
        }
    });
}

/// Makes the file and hands it to the browser. The toast says how it went, as
/// `main`'s does.
async fn save(file: &DiagramFile, svg: SanitizedMarkup) {
    let name = file.filename;
    let saved = (file.bytes)(svg).await.and_then(|bytes| {
        platform::download::save_bytes(&bytes, file.mime_type, name)
            .map_err(|error| error.to_string())
    });
    match saved {
        Ok(()) => {
            toast::success(format!("Downloaded {name}"));
        }
        Err(error) => {
            warn!("{name} could not be saved: {error}");
            toast::error(format!("Failed to download {name}"));
        }
    }
}
