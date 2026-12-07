//! The `markup` output kind, `main`'s `outputKind: 'markup'`: HTML or SVG that
//! a Tool's `compute` returns, which the shell sanitises through the `DOMPurify`
//! bridge before it shows or copies any of it (ADR-0033 §2).
//!
//! Only this kind's output holds the bridge, and only a Tool that names it
//! reaches that output: a Tool of any other kind carries none of it in its
//! module (each Tool's module has a byte ceiling), and the bridge's own file is
//! fetched the first time markup is not empty.
//!
//! The pane draws it in [`shadow`]: a shadow root, so that
//! a `<style>` in the markup styles the pane and not the page. It takes only
//! [`SanitizedMarkup`](bridges::SanitizedMarkup), which only the bridge's
//! facades can make. While the bridge loads, or when it fails, the pane says so
//! and shows no markup: never the Tool's own, unsanitised.

mod diagram;
mod pane;
mod shadow;
mod svg;

pub use self::diagram::{
    Diagram, DiagramFile, Diagrammed, FileBytes, Repair, TransformerDiagramShellProps,
};

pub(super) use self::pane::{light_markup_output, markup_output};
pub(super) use self::svg::svg_output;
use super::kind::{LightMarkup, Markup, Svg};
use super::tool::TransformerProps;

/// The props of a `markup` output on a dark pane: the HTML or SVG `compute`
/// returns, sanitised, with a Copy in the label that takes exactly what is
/// shown. The source is the one the constructor gives it (`transformer`,
/// `transformer_textarea`, `transformer_code`, and their saved forms).
pub type TransformerMarkupShellProps = TransformerProps<Markup>;

/// [`TransformerMarkupShellProps`] on a white pane, `main`'s
/// `markupBackground="light"`, for SVG drawn in dark ink.
pub type TransformerLightMarkupShellProps = TransformerProps<LightMarkup>;

/// [`TransformerLightMarkupShellProps`] for SVG, `main`'s SVG Viewer: the
/// source is sanitised as SVG only (HTML tags go and their text stays), a
/// source with no `<svg>` is an error in the status slot, and Download, in the
/// label, saves that SVG as `image.svg`. Copy takes what is shown.
pub type TransformerSvgShellProps = TransformerProps<Svg>;
