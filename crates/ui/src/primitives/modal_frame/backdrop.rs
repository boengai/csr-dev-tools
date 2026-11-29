//! Which clicks on the `<dialog>` are backdrop clicks. The panel fills the
//! `<dialog>` and keeps its own presses and clicks from getting there.

/// What the pointer has done since it last went down.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BackdropPress {
    armed: bool,
}

impl BackdropPress {
    /// A `pointerdown` that reached the `<dialog>`.
    pub(super) fn down_on_backdrop(&mut self) {
        self.armed = true;
    }

    /// A `pointerdown` in the panel.
    pub(super) fn down_in_panel(&mut self) {
        self.armed = false;
    }

    /// A `pointerup` in the panel.
    pub(super) fn up_in_panel(&mut self) {
        self.armed = false;
    }

    /// A `click` that reached the `<dialog>`: whether it closes the dialog.
    pub(super) fn click(&mut self) -> bool {
        std::mem::take(&mut self.armed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_and_release_on_the_backdrop_is_a_backdrop_click_once() {
        let mut press = BackdropPress::default();
        press.down_on_backdrop();
        assert!(press.click());
        assert!(!press.click(), "a click with no press of its own");
    }

    #[test]
    fn a_press_that_starts_in_the_panel_is_not() {
        let mut press = BackdropPress::default();
        press.down_on_backdrop();
        press.down_in_panel();
        assert!(!press.click());
    }

    /// The browser gives such a click to the `<dialog>`, the two ends'
    /// common ancestor, so the panel cannot stop it there.
    #[test]
    fn a_press_released_in_the_panel_is_not() {
        let mut press = BackdropPress::default();
        press.down_on_backdrop();
        press.up_in_panel();
        assert!(!press.click());

        press.down_on_backdrop();
        assert!(press.click(), "the next backdrop click still closes");
    }
}
