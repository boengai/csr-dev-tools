//! A `fields` Tool whose valid result has something to say, `main`'s `notices`:
//! the JWT Decoder says in the status slot that a token has expired, and still
//! decodes it.

use super::image::ImageView;
use super::{
    SourceButton, Tool, ToolView, Transformer, TransformerImageShellProps, TransformerShellProps,
    code_source, textarea_source,
};
use crate::components::field_list::Field;

/// What a valid result says, given its rows. Each is a status for assistive
/// technology, shown while there is no error.
pub type Notices = fn(&[Field]) -> Vec<String>;

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is code, with a
    /// [`SourceButton`] (`main`'s Load sample) above the status slot and
    /// [`Notices`] for the rows it makes. It saves nothing.
    pub fn transformer_code_source_button_noted(
        tool: TransformerShellProps,
        button: SourceButton,
        notices: Notices,
    ) -> Self {
        Self::shell(
            Tool::from(tool)
                .with_source_button(button)
                .with_notices(notices),
            code_source,
            None,
        )
    }

    /// [`transformer_code_source_button_noted`](Self::transformer_code_source_button_noted)
    /// with no source button, `main`'s Certificate Decoder: the source is only
    /// ever typed or pasted. It saves nothing.
    pub fn transformer_code_noted(tool: TransformerShellProps, notices: Notices) -> Self {
        Self::shell(code_noted(tool, notices), code_source, None)
    }

    /// A Transformer Tool's view whose source is a `textarea` and whose output
    /// is an `image` with a caption, `main`'s Base64 to Image
    /// (`notices: (image) => [image.alt]`): the image's alt text is also said
    /// in the status slot, beside a valid image and never beside an error. It
    /// saves nothing.
    pub fn transformer_textarea_captioned(tool: TransformerImageShellProps) -> Self {
        Self::shell(captioned(tool), textarea_source, None)
    }
}

/// The Tool of [`ToolView::transformer_textarea_captioned`]: its props, and the
/// image's alt text as its notice.
pub(super) fn captioned(tool: TransformerImageShellProps) -> Tool {
    Tool::from(tool).with_notices(caption)
}

/// The alt text of the image in `rows`, and no notice for no image.
fn caption(rows: &[Field]) -> Vec<String> {
    ImageView::of(rows)
        .map(|image| image.alt.to_owned())
        .into_iter()
        .collect()
}

/// The Tool of [`ToolView::transformer_code_noted`]: its props, the notices
/// for its status slot, and no source button.
pub(super) fn code_noted(tool: TransformerShellProps, notices: Notices) -> Tool {
    Tool::from(tool).with_notices(notices)
}

impl Tool {
    /// This Tool with `notices` for its status slot.
    pub(super) fn with_notices(self, notices: Notices) -> Self {
        Self {
            notices: Some(notices),
            ..self
        }
    }
}

/// Whether two Tools have the same notices: a function is told by its address.
pub(super) fn same(a: Option<Notices>, b: Option<Notices>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::fn_addr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}
