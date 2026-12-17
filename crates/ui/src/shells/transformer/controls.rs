//! What a Tool's controls row is, as the shell sees it: the option chosen, the
//! name it gives the output, and how the row is drawn. A Tool's constructor
//! builds the one it uses and the shell holds it as a trait object, so a Tool
//! holds only the controls it names (each Tool's module has a byte ceiling): a
//! Tool with a choice does not carry the key field, and a Tool with neither
//! carries only the calls.

use std::rc::Rc;

use dioxus::prelude::*;

use super::run::Transform;

/// A controls row. The shell keeps what is chosen as one `String`, whatever
/// the row holds, so the signal that carries it is the type the source already
/// uses. The row reaches the pipeline itself, through the [`Transform`] it is
/// drawn with, so the shell holds no handler for it (each is code in every
/// Tool's module).
pub(super) trait Controls {
    /// What is chosen when the Tool opens.
    fn initial(&self) -> String;

    /// Names the output for what is chosen, which is also the name of its Copy.
    fn label(&self, chosen: &str) -> String;

    /// The row above the status slot, over what the pipeline holds: what is
    /// chosen, and the key if there is one.
    fn draw(&self, transform: Transform) -> Element;
}

/// A Tool's controls. Two Tools never share a set, so its address tells them
/// apart.
#[derive(Clone)]
pub(super) struct ControlSet(Rc<dyn Controls>);

impl ControlSet {
    pub(super) fn new(controls: impl Controls + 'static) -> Self {
        Self(Rc::new(controls))
    }

    pub(super) fn get(&self) -> &dyn Controls {
        &*self.0
    }
}

impl PartialEq for ControlSet {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
