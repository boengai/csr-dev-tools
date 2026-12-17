//! The controls, for the pane that draws the image: `main`'s `renderSource` is
//! given `controls` and `setControls`, and here the pane is a component that
//! asks for them. Image Cropper's crop box commits its region to the controls on
//! release, and the aspect buttons in the controls row reset it.

use dioxus::prelude::*;

use super::Controls;
use super::run::FileRun;
use crate::shells::generator::Edit;

/// The Tool's controls and the way to change them, as the controls row has.
pub struct FileControls<C: 'static> {
    controls: Signal<C>,
    edit: Callback<Edit<C>>,
}

impl<C: 'static> Clone for FileControls<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: 'static> Copy for FileControls<C> {}

impl<C: Controls> FileControls<C> {
    /// The controls now. Read in a component, it draws again when they change.
    pub fn get(&self) -> C {
        self.controls.cloned()
    }

    /// Applies `edit` to the controls in use now and runs the Tool after they
    /// rest: the controls row's setter.
    pub fn edit(&self, edit: Edit<C>) {
        self.edit.call(edit);
    }
}

/// The controls of the Tool this pane belongs to. Call it in a component the
/// pane draws, with the Tool's own controls type: any other is a bug in the
/// Tool, and panics as Dioxus does for a context that is not there.
pub fn use_file_controls<C: Controls>() -> FileControls<C> {
    use_context()
}

/// Makes the controls of `run` available to the panes under this component.
pub(super) fn provide<C: Controls>(run: &FileRun<C>) {
    let run = *run;
    provide_controls(run.controls_signal(), move |edit| run.edit(edit));
}

/// Makes `controls` and the way to change them available to the panes under this
/// component, for a pipeline that is not [`FileRun`].
pub(in crate::shells::file_processor) fn provide_controls<C: Controls>(
    controls: Signal<C>,
    edit: impl Fn(Edit<C>) + 'static,
) {
    use_context_provider(|| FileControls {
        controls,
        edit: Callback::new(edit),
    });
}
