//! The shell's status slot: why there is no output, which is the run's error or
//! one the output found later, or what is to be said of a valid one.

use dioxus::prelude::*;

use super::Notices;
use super::late::{Action, use_late_error, use_late_extras};
use super::run::Transform;
use crate::components::field_list::Field;
use crate::components::tool_status::ToolStatus;

/// The slot for a run that ended in `error`, or in `rows`. What the output says
/// late is heard only while there are rows for it to say it of.
pub(super) fn use_status(
    transform: Transform,
    error: Option<String>,
    rows: &[Field],
    notices: Option<Notices>,
) -> Element {
    let drawn = error.is_none() && !rows.is_empty();
    // An output's own error, for a result it could not draw.
    let late = use_late_error().filter(|_| drawn);
    let extras = use_late_extras();
    // `main` asks for notices of a result, so not of an error or of no result.
    let mut said = notices
        .filter(|_| drawn)
        .map_or_else(Vec::new, |notices| notices(rows));
    let mut action = None;
    if drawn {
        said.extend(extras.notices);
        action = extras
            .action
            .zip(late.as_deref())
            .map(|(Action(draw), error)| draw(transform, error));
    }
    rsx! {
        ToolStatus { error: error.or(late), notices: said, {action} }
    }
}
